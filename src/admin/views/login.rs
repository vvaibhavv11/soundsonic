use axum::{
    Form,
    extract::{Query, State},
    http::{HeaderMap, header::SET_COOKIE},
    response::{IntoResponse, Redirect, Response},
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use serde::Deserialize;

use crate::{
    admin::{
        auth::{
            LoginOutcome, authenticate_login, clear_session_cookie, login_session_cookie,
            logout_response, try_restore_session,
        },
        service::admin_user_count,
    },
    state::AppState,
};

#[derive(Default, Deserialize)]
pub struct LoginQuery {
    pub registered: Option<String>,
}

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

pub async fn login_form(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<LoginQuery>,
) -> Response {
    if try_restore_session(&headers, &state).is_some() {
        return Redirect::to("/admin").into_response();
    }

    let bootstrap_available = admin_user_count(&state).unwrap_or_default() == 0;

    let success = query.registered.as_deref().and_then(|v| {
        if v == "1" {
            Some("Account created successfully! Sign in with your new credentials.")
        } else {
            None
        }
    });

    render_login(None, bootstrap_available, success).into_response()
}

pub async fn login_post(
    State(state): State<AppState>,
    Form(payload): Form<LoginPayload>,
) -> Response {
    let username = payload.username.trim();
    let password = payload.password.trim();

    if username.is_empty() || password.is_empty() {
        let bootstrap_available = admin_user_count(&state).unwrap_or_default() == 0;
        return render_login(
            Some("Enter both a username and a password."),
            bootstrap_available,
            None,
        )
        .into_response();
    }

    match authenticate_login(&state, username, password) {
        Ok(LoginOutcome::Authenticated(admin_user)) => {
            let mut response = Redirect::to("/admin").into_response();
            match login_session_cookie(&admin_user.session_token) {
                Ok(cookie) => {
                    response.headers_mut().insert(SET_COOKIE, cookie);
                    response
                }
                Err(_) => render_login(
                    Some("SoundSonic created the session but could not write the session cookie."),
                    false,
                    None,
                )
                .into_response(),
            }
        }
        Ok(LoginOutcome::InvalidCredentials) => {
            state.record_event(
                crate::state::AdminEventLevel::Warn,
                format!("Rejected admin login attempt for username '{}'.", username),
            );
            let bootstrap_available = admin_user_count(&state).unwrap_or_default() == 0;
            render_login(
                Some("Invalid administrator credentials."),
                bootstrap_available,
                None,
            )
            .into_response()
        }
        Err(error) => {
            state.record_event(
                crate::state::AdminEventLevel::Error,
                format!("Admin login failed due to an internal error: {error}"),
            );
            render_login(Some(&error), false, None).into_response()
        }
    }
}

pub async fn logout(State(state): State<AppState>, headers: HeaderMap) -> Response {
    if let Some(admin_user) = try_restore_session(&headers, &state) {
        crate::admin::auth::remove_session(&state, &admin_user.session_token);
    }

    let mut response = logout_response();
    response
        .headers_mut()
        .insert(SET_COOKIE, clear_session_cookie());
    response
}

fn render_login(error: Option<&str>, bootstrap_available: bool, success: Option<&str>) -> Markup {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "SoundSonic Admin - Login" }
                script src="https://cdn.tailwindcss.com" {}
                script {
                    (PreEscaped(r##"
                    tailwind.config = {
                        darkMode: 'class',
                        theme: {
                            extend: {
                                colors: {
                                    primary: {"50":"#eff6ff","100":"#dbeafe","200":"#bfdbfe","300":"#93c5fd","400":"#60a5fa","500":"#3b82f6","600":"#2563eb","700":"#1d4ed8","800":"#1e40af","900":"#1e3a8a","950":"#172554"}
                                },
                                fontFamily: { sans: ['Inter', 'sans-serif'] }
                            }
                        }
                    }
                    "##))
                }
                link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&display=swap" rel="stylesheet";
                script src="https://unpkg.com/@phosphor-icons/web" {}
                style {
                    (PreEscaped(r##"
                        body { font-family: 'Inter', sans-serif; background-color: #0f172a; color: #f8fafc; }
                        .glass-card {
                            background: rgba(30, 41, 59, 0.6);
                            backdrop-filter: blur(16px);
                            border: 1px solid rgba(255, 255, 255, 0.08);
                            box-shadow: 0 20px 25px -5px rgba(0, 0, 0, 0.5), 0 10px 10px -5px rgba(0, 0, 0, 0.2);
                        }
                    "##))
                }
            }
            body class="min-h-screen flex items-center justify-center relative overflow-hidden antialiased selection:bg-primary-500 selection:text-white p-6" {
                div class="absolute top-[20%] left-[20%] w-[30%] h-[30%] rounded-full bg-primary-900/30 blur-[120px] pointer-events-none" {}
                div class="absolute bottom-[20%] right-[20%] w-[30%] h-[30%] rounded-full bg-blue-900/20 blur-[120px] pointer-events-none" {}

                div class="w-full max-w-md glass-card rounded-2xl p-8 z-10 relative" {
                    div class="flex flex-col items-center mb-8" {
                        div class="w-16 h-16 rounded-full bg-gradient-to-tr from-primary-500 to-indigo-600 flex items-center justify-center border-4 border-black/40 shadow-xl shadow-primary-500/20 mb-4" {
                            i class="ph-fill ph-waves text-3xl text-white" {}
                        }
                        h1 class="text-2xl font-bold text-white tracking-tight" { "SoundSonic Admin" }
                        p class="text-slate-400 text-sm mt-1 text-center" { "Sign in with an administrator account to access the control panel." }
                    }

                    @if let Some(message) = success {
                        div class="bg-emerald-500/10 border border-emerald-500/20 rounded-lg p-3 mb-6 flex items-start gap-3" {
                            i class="ph-fill ph-check-circle text-emerald-400 text-lg mt-0.5" {}
                            p class="text-sm text-emerald-200" { (message) }
                        }
                    }

                    @if let Some(message) = error {
                        div class="bg-rose-500/10 border border-rose-500/20 rounded-lg p-3 mb-6 flex items-start gap-3" {
                            i class="ph-fill ph-warning-circle text-rose-400 text-lg mt-0.5" {}
                            p class="text-sm text-rose-200" { (message) }
                        }
                    }

                    @if bootstrap_available {
                        div class="bg-amber-500/10 border border-amber-500/20 rounded-lg p-3 mb-6 flex items-start gap-3" {
                            i class="ph-fill ph-warning-circle text-amber-300 text-lg mt-0.5" {}
                            div class="space-y-1" {
                                p class="text-sm text-amber-100 font-medium" { "Bootstrap mode is available." }
                                p class="text-xs text-amber-200/80 leading-5" {
                                    "No administrator account exists yet. Use "
                                    span class="font-mono" { "admin / admin" }
                                    " once, then create a real administrator account immediately."
                                }
                            }
                        }
                    }

                    form action="/admin/login" method="POST" class="space-y-5" {
                        div {
                            label for="username" class="block text-sm font-medium text-slate-300 mb-1.5" { "Username" }
                            div class="relative" {
                                div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none" {
                                    i class="ph ph-user text-slate-500 text-lg" {}
                                }
                                input type="text" name="username" id="username" required class="block w-full pl-10 pr-4 py-2.5 bg-black/40 border border-white/10 rounded-lg text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all sm:text-sm" placeholder=(if bootstrap_available { "admin" } else { "Administrator username" }) {}
                            }
                        }

                        div {
                            label for="password" class="block text-sm font-medium text-slate-300 mb-1.5" { "Password" }
                            div class="relative" {
                                div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none" {
                                    i class="ph ph-lock-key text-slate-500 text-lg" {}
                                }
                                input type="password" name="password" id="password" required class="block w-full pl-10 pr-4 py-2.5 bg-black/40 border border-white/10 rounded-lg text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all sm:text-sm" placeholder="••••••••" {}
                            }
                        }

                        button type="submit" class="w-full flex justify-center py-2.5 px-4 border border-transparent rounded-lg shadow-sm shadow-primary-900/20 text-sm font-medium text-white bg-primary-600 hover:bg-primary-500 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500 transition-colors mt-2" {
                            "Sign In"
                        }
                    }
                    div class="mt-6 text-center" {
                        p class="text-sm text-slate-400" {
                            "Don't have an account? "
                            a href="/admin/register" class="text-primary-400 hover:text-primary-300 font-medium transition-colors" { "Create one" }
                        }
                    }
                }
            }
        }
    }
}
