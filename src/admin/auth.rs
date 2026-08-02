use std::time::{Instant, SystemTime, UNIX_EPOCH};

use axum::{
    extract::FromRequestParts,
    http::{
        HeaderMap, HeaderValue,
        header::{COOKIE, SET_COOKIE},
        request::Parts,
    },
    response::{IntoResponse, Redirect, Response},
};

use crate::{
    admin::service::{admin_user_count, authenticate_admin_credentials},
    schema::users,
    state::{AdminEventLevel, AdminSession, AppState},
};
use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, RunQueryDsl};

pub const ADMIN_SESSION_COOKIE: &str = "soundsonic_admin_session";

#[derive(Clone, Debug)]
pub struct AdminUser {
    pub username: String,
    pub email: String,
    pub session_token: String,
    pub is_bootstrap: bool,
}

pub enum LoginOutcome {
    Authenticated(AdminUser),
    InvalidCredentials,
}

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = Response;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = session_cookie(parts) else {
            return Err(login_redirect_response());
        };

        let Some(session) = state.touch_session(&token) else {
            return Err(login_redirect_response());
        };

        if session.is_bootstrap {
            match admin_user_count(state) {
                Ok(0) => {
                    return Ok(AdminUser {
                        username: session.username,
                        email: session.email,
                        session_token: session.token,
                        is_bootstrap: true,
                    });
                }
                Ok(_) | Err(_) => {
                    state.remove_session(&token);
                    return Err(login_redirect_response());
                }
            }
        }

        let conn = &mut state.pool.get().map_err(|_| login_redirect_response())?;
        let Some((username, email)) = users::table
            .filter(users::username.eq(&session.username))
            .filter(users::adminRole.eq(true))
            .select((users::username, users::email))
            .first::<(String, String)>(conn)
            .optional()
            .map_err(|_| login_redirect_response())?
        else {
            state.remove_session(&token);
            return Err(login_redirect_response());
        };

        Ok(AdminUser {
            username,
            email,
            session_token: token,
            is_bootstrap: false,
        })
    }
}

pub fn try_restore_session(headers: &HeaderMap, state: &AppState) -> Option<AdminUser> {
    let token = parse_cookie(headers.get(COOKIE)?.to_str().ok()?, ADMIN_SESSION_COOKIE)?;
    let session = state.touch_session(&token)?;

    if session.is_bootstrap && admin_user_count(state).ok()? == 0 {
        return Some(AdminUser {
            username: session.username,
            email: session.email,
            session_token: session.token,
            is_bootstrap: true,
        });
    }

    if session.is_bootstrap {
        state.remove_session(&token);
        return None;
    }

    Some(AdminUser {
        username: session.username,
        email: session.email,
        session_token: session.token,
        is_bootstrap: false,
    })
}

pub fn clear_session_cookie() -> HeaderValue {
    HeaderValue::from_static(
        "soundsonic_admin_session=; Path=/admin; HttpOnly; SameSite=Lax; Max-Age=0",
    )
}

pub fn login_redirect_response() -> Response {
    let mut response = Redirect::to("/admin/login").into_response();
    response
        .headers_mut()
        .insert(SET_COOKIE, clear_session_cookie());
    response
}

pub fn login_session_cookie(token: &str) -> Result<HeaderValue, String> {
    HeaderValue::from_str(&format!(
        "{ADMIN_SESSION_COOKIE}={token}; Path=/admin; HttpOnly; SameSite=Lax"
    ))
    .map_err(|error| format!("failed to build session cookie: {error}"))
}

pub fn logout_response() -> Response {
    let mut response = Redirect::to("/admin/login").into_response();
    response
        .headers_mut()
        .insert(SET_COOKIE, clear_session_cookie());
    response
}

pub fn authenticate_login(
    state: &AppState,
    username: &str,
    password: &str,
) -> Result<LoginOutcome, String> {
    if let Some(user) = authenticate_admin_credentials(state, username, password)? {
        let session = new_session(&user.username, &user.email, false);
        state.insert_session(session.clone());
        state.record_event(
            AdminEventLevel::Info,
            format!(
                "Administrator '{}' signed in to the admin panel.",
                user.username
            ),
        );

        return Ok(LoginOutcome::Authenticated(AdminUser {
            username: session.username,
            email: session.email,
            session_token: session.token,
            is_bootstrap: false,
        }));
    }

    if admin_user_count(state)? == 0 && username == "admin" && password == "admin" {
        let session = new_session("bootstrap", "admin@local", true);
        state.insert_session(session.clone());
        state.record_event(
            AdminEventLevel::Warn,
            "Bootstrap admin session opened because no administrator accounts exist yet.",
        );

        return Ok(LoginOutcome::Authenticated(AdminUser {
            username: "bootstrap".to_string(),
            email: "admin@local".to_string(),
            session_token: session.token,
            is_bootstrap: true,
        }));
    }

    Ok(LoginOutcome::InvalidCredentials)
}

pub fn remove_session(state: &AppState, token: &str) {
    if let Some(session) = state.remove_session(token) {
        state.record_event(
            AdminEventLevel::Info,
            format!(
                "Administrator '{}' signed out of the admin panel.",
                session.username
            ),
        );
    }
}

fn new_session(username: &str, email: &str, is_bootstrap: bool) -> AdminSession {
    let now = Instant::now();
    let entropy = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let token = format!(
        "{:x}",
        md5::compute(format!("{username}:{email}:{entropy}:{is_bootstrap}"))
    );

    AdminSession {
        token,
        username: username.to_string(),
        email: email.to_string(),
        is_bootstrap,
        created_at: now,
        last_seen: now,
    }
}

fn session_cookie(parts: &Parts) -> Option<String> {
    parse_cookie(
        parts.headers.get(COOKIE)?.to_str().ok()?,
        ADMIN_SESSION_COOKIE,
    )
}

fn parse_cookie(cookie_header: &str, target_key: &str) -> Option<String> {
    cookie_header.split(';').find_map(|entry| {
        let (key, value) = entry.trim().split_once('=')?;
        (key == target_key).then(|| value.to_string())
    })
}
