use axum::{routing::get, Router};
use crate::state::AppState;
use crate::admin::views::{
    dashboard, users, library, playback, settings, logs, clients, jobs, about, login
};

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login::login_form).post(login::login_post))
        .route("/", get(dashboard::index))
        
        .route("/users", get(users::users))
        .route("/users/new", get(users::user_create))
        .route("/users/{id}/edit", get(users::user_edit))
        
        .route("/library", get(library::library))
        .route("/playback", get(playback::playback))
        .route("/settings", get(settings::settings))
        
        .route("/logs", get(logs::logs))
        .route("/clients", get(clients::clients))
        .route("/jobs", get(jobs::jobs))
        .route("/about", get(about::about))
}
