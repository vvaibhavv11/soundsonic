use axum::{
    Form,
    extract::{Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::{Markup, html};
use serde::Deserialize;

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
        service::{GeneralSettingsPayload, get_app_settings, update_general_settings},
    },
    state::{AdminEventLevel, AppState},
};

#[derive(Default, Deserialize)]
pub struct SettingsQuery {
    pub status: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct SettingsForm {
    pub public_server_url: String,
    pub trust_proxy_headers: Option<String>,
    pub allow_public_registration: Option<String>,
    pub session_timeout_days: i32,
    pub failed_login_threshold: i32,
    pub lockout_duration_minutes: i32,
    pub temp_directory: String,
    pub artwork_cache_size_gb: f64,
}

pub async fn settings(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<SettingsQuery>,
) -> Markup {
    match get_app_settings(&state) {
        Ok(settings) => {
            let form = SettingsForm {
                public_server_url: settings.publicServerUrl,
                trust_proxy_headers: settings.trustProxyHeaders.then_some("on".to_string()),
                allow_public_registration: settings
                    .allowPublicRegistration
                    .then_some("on".to_string()),
                session_timeout_days: settings.sessionTimeoutDays,
                failed_login_threshold: settings.failedLoginThreshold,
                lockout_duration_minutes: settings.lockoutDurationMinutes,
                temp_directory: settings.tempDirectory,
                artwork_cache_size_gb: settings.artworkCacheSizeGb,
            };
            let notice_data = settings_notice(&query);
            let notice = notice_data.as_ref().map(|(tone, message)| PageNotice {
                tone: *tone,
                message,
            });
            render_settings_form(&admin_user, notice, &form)
        }
        Err(error) => layout(
            "System Settings",
            "settings",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "SoundSonic could not load system settings from SQLite.",
            }),
            html! {
                div class="glass-card rounded-xl p-6 border border-white/5 text-sm text-slate-300" {
                    p class="font-medium text-white mb-2" { "Database error" }
                    p class="font-mono text-slate-400 break-all" { (error) }
                }
            },
        ),
    }
}

pub async fn settings_save(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Form(form): Form<SettingsForm>,
) -> Response {
    let payload = GeneralSettingsPayload {
        public_server_url: form.public_server_url.clone(),
        trust_proxy_headers: form.trust_proxy_headers.is_some(),
        allow_public_registration: form.allow_public_registration.is_some(),
        session_timeout_days: form.session_timeout_days,
        failed_login_threshold: form.failed_login_threshold,
        lockout_duration_minutes: form.lockout_duration_minutes,
        temp_directory: form.temp_directory.clone(),
        artwork_cache_size_gb: form.artwork_cache_size_gb,
    };

    match update_general_settings(&state, &payload) {
        Ok(_) => {
            state.record_event(
                AdminEventLevel::Info,
                format!(
                    "Administrator '{}' updated general settings.",
                    admin_user.username
                ),
            );
            Redirect::to("/admin/settings?status=settings-saved").into_response()
        }
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to update general settings: {}",
                    admin_user.username, error
                ),
            );
            render_settings_form(
                &admin_user,
                Some(PageNotice {
                    tone: NoticeTone::Error,
                    message: "SoundSonic could not save the submitted settings.",
                }),
                &form,
            )
            .into_response()
        }
    }
}

fn render_settings_form(
    admin_user: &AdminUser,
    notice: Option<PageNotice<'_>>,
    form: &SettingsForm,
) -> Markup {
    layout(
        "System Settings",
        "settings",
        admin_user,
        notice,
        html! {
            form action="/admin/settings" method="POST" class="max-w-5xl mx-auto space-y-6" {
                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-globe text-primary-400" {}
                            "Network & Domain"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6 p-6" {
                        div class="md:col-span-2" {
                            label for="public_server_url" class="block text-sm font-medium text-slate-300 mb-1.5" { "Public Server URL" }
                            input type="url" name="public_server_url" id="public_server_url" value=(form.public_server_url) placeholder="https://music.example.com" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white placeholder-slate-500 transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
                        }
                        (checkbox("Trust Proxy Headers", "trust_proxy_headers", form.trust_proxy_headers.is_some(), "Trust X-Forwarded-* headers from a reverse proxy."))
                    }
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-shield-check text-rose-400" {}
                            "Security Limits"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6 p-6" {
                        (checkbox("Allow Public Registration", "allow_public_registration", form.allow_public_registration.is_some(), "Allow self-service user signup when that backend exists."))
                        (number_field("Session Timeout (days)", "session_timeout_days", form.session_timeout_days, "How long admin sessions should be considered valid."))
                        (number_field("Failed Login Threshold", "failed_login_threshold", form.failed_login_threshold, "Number of bad attempts before lockout."))
                        (number_field("Lockout Duration (minutes)", "lockout_duration_minutes", form.lockout_duration_minutes, "How long to lock a user after too many failed attempts."))
                    }
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-database text-emerald-400" {}
                            "Internal Storage"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6 p-6" {
                        div class="md:col-span-2" {
                            label for="temp_directory" class="block text-sm font-medium text-slate-300 mb-1.5" { "Temp Directory" }
                            input type="text" name="temp_directory" id="temp_directory" value=(form.temp_directory) class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 font-mono text-sm text-white placeholder-slate-500 transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
                        }
                        div {
                            label for="artwork_cache_size_gb" class="block text-sm font-medium text-slate-300 mb-1.5" { "Artwork Cache Size (GB)" }
                            input type="number" step="0.1" min="0.1" name="artwork_cache_size_gb" id="artwork_cache_size_gb" value=(form.artwork_cache_size_gb) class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white placeholder-slate-500 transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
                        }
                    }
                }

                div class="flex justify-end" {
                    button type="submit" class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-6 py-2.5 text-sm font-medium text-white shadow-lg shadow-primary-900/20 transition-colors hover:bg-primary-500" {
                        i class="ph ph-floppy-disk" {}
                        "Save Settings"
                    }
                }
            }
        },
    )
}

fn settings_notice(query: &SettingsQuery) -> Option<(NoticeTone, &'static str)> {
    if let Some(status) = query.status.as_deref() {
        if status == "settings-saved" {
            return Some((NoticeTone::Info, "General settings saved successfully."));
        }
    }

    if query.error.is_some() {
        return Some((NoticeTone::Error, "The requested settings action failed."));
    }

    None
}

fn checkbox(label: &str, name: &str, checked: bool, description: &str) -> Markup {
    html! {
        label class="rounded-xl border border-white/5 bg-black/20 p-4" {
            div class="flex items-center gap-3" {
                input type="checkbox" name=(name) checked[checked] class="h-4 w-4 rounded border-white/20 bg-slate-800 text-primary-500 focus:ring-primary-500/50" {}
                span class="text-sm font-medium text-slate-200" { (label) }
            }
            p class="mt-2 text-sm leading-6 text-slate-400" { (description) }
        }
    }
}

fn number_field(label: &str, name: &str, value: i32, description: &str) -> Markup {
    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4" {
            label for=(name) class="block text-sm font-medium text-slate-300 mb-1.5" { (label) }
            input type="number" min="1" name=(name) id=(name) value=(value) class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
            p class="mt-2 text-sm leading-6 text-slate-400" { (description) }
        }
    }
}
