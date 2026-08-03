use crate::admin::views::{
    about, clients, dashboard, jobs, library, login, logs, playback, register, settings, users,
};
use crate::state::AppState;
use axum::{Router, routing::get};

pub fn admin_router() -> Router<AppState> {
    Router::new()
        .route("/login", get(login::login_form).post(login::login_post))
        .route(
            "/register",
            get(register::register_form).post(register::register_post),
        )
        .route("/logout", get(login::logout))
        .route("/", get(dashboard::index))
        .route("/users", get(users::users).post(users::user_create_post))
        .route("/users/new", get(users::user_create))
        .route("/users/{id}/edit", get(users::user_edit))
        .route("/users/{id}", axum::routing::post(users::user_update_post))
        .route(
            "/users/{id}/delete",
            axum::routing::post(users::user_delete_post),
        )
        .route("/library", get(library::library))
        .route(
            "/library/folders",
            axum::routing::post(library::folder_create_post),
        )
        .route(
            "/library/folders/{id}/delete",
            axum::routing::post(library::folder_delete_post),
        )
        .route(
            "/library/scan",
            axum::routing::post(library::scan_post),
        )
        .route(
            "/playback",
            get(playback::playback).post(playback::playback_save),
        )
        .route(
            "/settings",
            get(settings::settings).post(settings::settings_save),
        )
        .route("/logs", get(logs::logs))
        .route("/clients", get(clients::clients))
        .route("/jobs", get(jobs::jobs))
        .route("/about", get(about::about))
}
