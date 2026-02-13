use crate::state::AppState;
use crate::types::types::OpenSubSonicResponses;
use axum::{Json, Router, http::StatusCode, routing::get};

pub fn system_routers() -> Router<AppState> {
    Router::new().route(
        "/getOpenSubsonicExtensions",
        get(get_opensubsonic_extentions).post(get_opensubsonic_extentions),
    )
}

async fn get_opensubsonic_extentions() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_extentions()),
    )
}
