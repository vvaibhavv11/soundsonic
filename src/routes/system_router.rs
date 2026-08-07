use crate::routes::OpenSubsonicRouterExt;
use crate::schema::users;
use crate::types::types::OpenSubSonicResponses;
use crate::{state::AppState, types::types::OpenSubsonicAuth};
use axum::extract::State;
use axum::{Json, Router, http::StatusCode, routing::get};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};

pub fn system_routers() -> Router<AppState> {
    Router::new()
        .open_route(
            "/getOpenSubsonicExtensions",
            get(get_opensubsonic_extensions).post(get_opensubsonic_extensions),
        )
        .open_route("/ping", get(ping).post(ping))
        .open_route("/license", get(license).post(license))
}

async fn license(
    State(db_con): State<AppState>,
    user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut db_con.pool.get().unwrap();
    let result = users::table
        .select(users::email)
        .filter(users::username.eq(user.username))
        .first::<String>(conn);
    match result {
        Ok(e) => (
            StatusCode::OK,
            Json(OpenSubSonicResponses::license_response(Some(e))),
        ),
        Err(_) => (
            StatusCode::OK,
            Json(OpenSubSonicResponses::license_response(None)),
        ),
    }
}

async fn ping(_user: OpenSubsonicAuth) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_response()),
    )
}

async fn get_opensubsonic_extensions() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_extensions()),
    )
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, status_of};

    #[tokio::test]
    async fn ping_returns_ok() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("ping", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        assert_eq!(json["subsonic-response"]["version"], "1.16.1");
    }

    #[tokio::test]
    async fn license_returns_email() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("license", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        assert_eq!(
            json["subsonic-response"]["license"]["email"],
            "bob@example.com"
        );
    }

    #[tokio::test]
    async fn extensions_include_index_based_queue() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getOpenSubsonicExtensions", &t.user, ""),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let names: Vec<&str> = json["subsonic-response"]["openSubsonicExtensions"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e["name"].as_str())
            .collect();
        assert!(names.contains(&"indexBasedQueue"));
    }

    #[tokio::test]
    async fn missing_credentials_rejected() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, "/rest/ping?u=bob&v=1.16.1&c=test&f=json").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(testing::error_code(&json), 10);
    }

    #[tokio::test]
    async fn wrong_token_rejected() {
        let t = testing::setup(true).await;
        let uri = format!("/rest/ping?u=bob&t=deadbeef&s=salt&v=1.16.1&c=test&f=json");
        let (status, json) = testing::get_json(&t.app, &uri).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
        assert_eq!(testing::error_code(&json), 40);
    }
}
