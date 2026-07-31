use axum::{
    Form,
    extract::State,
    response::{IntoResponse, Redirect, Response},
};
use maud::{DOCTYPE, Markup, PreEscaped, html};
use serde::Deserialize;

use crate::{
    admin::{
        auth::AdminUser,
        service::{AdminUserPayload, create_user, get_app_settings},
    },
    state::{AdminEventLevel, AppState},
};

#[derive(Deserialize)]
pub struct RegisterForm {
    pub username: String,
    pub email: String,
    pub password: String,
    pub password_confirm: String,
}

pub async fn register_form(State(state): State<AppState>) -> Response {
    match get_app_settings(&state) {
        Ok(settings) if settings.allowPublicRegistration => {
            render_register_form(None, None).into_response()
        }
        Ok(_) => {
            render_register_form(Some("Public registration is currently disabled by the administrator."), None)
                .into_response()
        }
        Err(_) => {
            render_register_form(Some("Could not verify registration settings."), None)
                .into_response()
        }
    }
}

pub async fn register_post(
    State(state): State<AppState>,
    Form(form): Form<RegisterForm>,
) -> Response {
    let settings = match get_app_settings(&state) {
        Ok(s) if s.allowPublicRegistration => s,
        Ok(_) => {
            return render_register_form(
                Some("Public registration is currently disabled by the administrator."),
                Some(&form),
            )
            .into_response()
        }
        Err(_) => {
            return render_register_form(
                Some("Could not verify registration settings."),
                Some(&form),
            )
            .into_response()
        }
    };

    let username = form.username.trim();
    let email = form.email.trim();

    if username.is_empty() {
        return render_register_form(Some("Username is required."), Some(&form)).into_response();
    }
    if form.password.is_empty() {
        return render_register_form(Some("Password is required."), Some(&form)).into_response();
    }
    if form.password.len() < 4 {
        return render_register_form(
            Some("Password must be at least 4 characters."),
            Some(&form),
        )
        .into_response();
    }
    if form.password != form.password_confirm {
        return render_register_form(
            Some("Passwords do not match."),
            Some(&form),
        )
        .into_response();
    }

    let payload = AdminUserPayload {
        username: username.to_string(),
        email: email.to_string(),
        password: form.password.clone(),
        ldap_authenticated: false,
        admin_role: false,
        settings_role: false,
        stream_role: true,
        jukebox_role: false,
        download_role: false,
        upload_role: false,
        playlist_role: true,
        cover_art_role: true,
        comment_role: false,
        podcast_role: false,
        share_role: false,
        video_conversion_role: false,
    };

    match create_user(&state, &payload) {
        Ok(user) => {
            state.record_event(
                AdminEventLevel::Info,
                format!("New user '{}' registered via the public signup form.", user.username),
            );
            Redirect::to("/admin/login?registered=1").into_response()
        }
        Err(error) => {
            render_register_form(Some(&error), Some(&form)).into_response()
        }
    }
}

fn render_register_form(error: Option<&str>, form: Option<&RegisterForm>) -> Markup {
    let u = form.map(|f| f.username.as_str()).unwrap_or("");
    let e = form.map(|f| f.email.as_str()).unwrap_or("");

    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "SoundSonic Admin - Register" }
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
                        h1 class="text-2xl font-bold text-white tracking-tight" { "Create Account" }
                        p class="text-slate-400 text-sm mt-1 text-center" { "Register a new account to start streaming." }
                    }

                    @if let Some(message) = error {
                        div class="bg-rose-500/10 border border-rose-500/20 rounded-lg p-3 mb-6 flex items-start gap-3" {
                            i class="ph-fill ph-warning-circle text-rose-400 text-lg mt-0.5" {}
                            p class="text-sm text-rose-200" { (message) }
                        }
                    }

                    form action="/admin/register" method="POST" class="space-y-5" {
                        div {
                            label for="username" class="block text-sm font-medium text-slate-300 mb-1.5" { "Username" }
                            div class="relative" {
                                div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none" {
                                    i class="ph ph-user text-slate-500 text-lg" {}
                                }
                                input type="text" name="username" id="username" value=(u) required class="block w-full pl-10 pr-4 py-2.5 bg-black/40 border border-white/10 rounded-lg text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all sm:text-sm" placeholder="music_lover" {}
                            }
                        }

                        div {
                            label for="email" class="block text-sm font-medium text-slate-300 mb-1.5" { "Email" }
                            div class="relative" {
                                div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none" {
                                    i class="ph ph-envelope text-slate-500 text-lg" {}
                                }
                                input type="email" name="email" id="email" value=(e) class="block w-full pl-10 pr-4 py-2.5 bg-black/40 border border-white/10 rounded-lg text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all sm:text-sm" placeholder="user@example.com" {}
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

                        div {
                            label for="password_confirm" class="block text-sm font-medium text-slate-300 mb-1.5" { "Confirm Password" }
                            div class="relative" {
                                div class="absolute inset-y-0 left-0 pl-3 flex items-center pointer-events-none" {
                                    i class="ph ph-lock-key text-slate-500 text-lg" {}
                                }
                                input type="password" name="password_confirm" id="password_confirm" required class="block w-full pl-10 pr-4 py-2.5 bg-black/40 border border-white/10 rounded-lg text-white placeholder-slate-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50 focus:border-primary-500 transition-all sm:text-sm" placeholder="••••••••" {}
                            }
                        }

                        button type="submit" class="w-full flex justify-center py-2.5 px-4 border border-transparent rounded-lg shadow-sm shadow-primary-900/20 text-sm font-medium text-white bg-primary-600 hover:bg-primary-500 focus:outline-none focus:ring-2 focus:ring-offset-2 focus:ring-primary-500 transition-colors mt-2" {
                            "Create Account"
                        }
                    }

                    div class="mt-6 text-center" {
                        p class="text-sm text-slate-400" {
                            "Already have an account? "
                            a href="/admin/login" class="text-primary-400 hover:text-primary-300 font-medium transition-colors" { "Sign in" }
                        }
                    }
                }
            }
        }
    }
}
