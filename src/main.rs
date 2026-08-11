mod admin;
mod db;
mod lyrics;
mod routes;
mod scanner;
mod schema;
mod state;
mod types;

#[cfg(test)]
mod testing;
use axum::Router;
use diesel::SqliteConnection;
use diesel::r2d2::{ConnectionManager, Pool};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use dotenvy::dotenv;
use std::env;
use std::path::{Path, PathBuf};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use crate::admin::routes::admin_router;
use crate::routes::annotation_router::annotation_routes;
use crate::routes::bookmark_router::bookmark_routes;
use crate::routes::browsing_router::browsing_routes;
use crate::routes::lists_router::lists_routes;
use crate::routes::media_retrieval_router::media_retrieval_routes;
use crate::routes::playlist_router::playlist_routes;
use crate::routes::scanning_router::scanning_routes;
use crate::routes::search_router::search_routes;
use crate::routes::sharing_router::{share_page_route, sharing_routes};
use crate::routes::system_router::system_routers;
use crate::routes::user_management_router::user_management_routs;
use crate::state::AdminEventLevel;
use crate::state::AppState;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

fn run_migrations(database_url: &str) {
    let manager = ConnectionManager::<SqliteConnection>::new(database_url);
    let pool = Pool::builder()
        .build(manager)
        .expect("failed to create migration pool");
    let mut conn = pool.get().expect("failed to get migration connection");
    conn.run_pending_migrations(MIGRATIONS)
        .expect("failed to run database migrations");
}

#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
        let data_home = env::var("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let home = env::var("HOME").expect("HOME must be set");
                Path::new(&home).join(".local").join("share")
            });
        let dir = data_home.join("soundsonic");
        let _ = std::fs::create_dir_all(&dir);
        dir.join("soundsonic.db").to_string_lossy().to_string()
    });

    if let Some(parent) = Path::new(&database_url).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    run_migrations(&database_url);

    let bind_address = "0.0.0.0:3311";
    let state = AppState::new(&database_url, bind_address)
        .unwrap_or_else(|_| panic!("Error creating pool for {}", database_url));
    state.record_event(
        AdminEventLevel::Info,
        format!("Admin services initialized on {bind_address} using {database_url}."),
    );
    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "tower_http=debug,axum=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();
    let app = Router::new()
        .nest(
            "/rest",
            system_routers()
                .merge(user_management_routs())
                .merge(browsing_routes())
                .merge(media_retrieval_routes())
                .merge(scanning_routes())
                .merge(search_routes())
                .merge(lists_routes())
                .merge(annotation_routes())
                .merge(playlist_routes())
                .merge(bookmark_routes())
                .merge(sharing_routes()),
        )
        .merge(share_page_route())
        .nest("/admin", admin_router())
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(bind_address).await.unwrap();
    let _ = axum::serve(listener, app).await;
}
