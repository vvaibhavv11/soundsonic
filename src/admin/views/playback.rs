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
        service::{PlaybackSettingsPayload, get_app_settings, update_playback_settings},
    },
    state::{AdminEventLevel, AppState},
};

#[derive(Default, Deserialize)]
pub struct PlaybackQuery {
    pub status: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct PlaybackForm {
    pub transcoding_enabled: Option<String>,
    pub default_max_bitrate: i32,
    pub preferred_transcode_format: String,
    pub strict_api_mode: Option<String>,
    pub reported_api_version: String,
}

pub async fn playback(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<PlaybackQuery>,
) -> Markup {
    match get_app_settings(&state) {
        Ok(settings) => {
            let form = PlaybackForm {
                transcoding_enabled: settings.transcodingEnabled.then_some("on".to_string()),
                default_max_bitrate: settings.defaultMaxBitrate,
                preferred_transcode_format: settings.preferredTranscodeFormat,
                strict_api_mode: settings.strictApiMode.then_some("on".to_string()),
                reported_api_version: settings.reportedApiVersion,
            };
            let notice_data = playback_notice(&query);
            let notice = notice_data.as_ref().map(|(tone, message)| PageNotice {
                tone: *tone,
                message,
            });
            render_playback_form(&admin_user, notice, &form)
        }
        Err(error) => layout(
            "Playback & Streaming",
            "playback",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "SoundSonic could not load playback settings from SQLite.",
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

pub async fn playback_save(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Form(form): Form<PlaybackForm>,
) -> Response {
    let payload = PlaybackSettingsPayload {
        transcoding_enabled: form.transcoding_enabled.is_some(),
        default_max_bitrate: form.default_max_bitrate,
        preferred_transcode_format: form.preferred_transcode_format.clone(),
        strict_api_mode: form.strict_api_mode.is_some(),
        reported_api_version: form.reported_api_version.clone(),
    };

    match update_playback_settings(&state, &payload) {
        Ok(_) => {
            state.record_event(
                AdminEventLevel::Info,
                format!(
                    "Administrator '{}' updated playback settings.",
                    admin_user.username
                ),
            );
            Redirect::to("/admin/playback?status=playback-saved").into_response()
        }
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to update playback settings: {}",
                    admin_user.username, error
                ),
            );
            render_playback_form(
                &admin_user,
                Some(PageNotice {
                    tone: NoticeTone::Error,
                    message: "SoundSonic could not save the submitted playback settings.",
                }),
                &form,
            )
            .into_response()
        }
    }
}

fn render_playback_form(
    admin_user: &AdminUser,
    notice: Option<PageNotice<'_>>,
    form: &PlaybackForm,
) -> Markup {
    layout(
        "Playback & Streaming",
        "playback",
        admin_user,
        notice,
        html! {
            form action="/admin/playback" method="POST" class="max-w-5xl mx-auto space-y-6" {
                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-waveform text-purple-400" {}
                            "Transcoding"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6 p-6" {
                        (checkbox("Enable server-side transcoding", "transcoding_enabled", form.transcoding_enabled.is_some(), "This controls the persisted preference; the transcoder backend still needs implementation."))
                        div {
                            label for="default_max_bitrate" class="block text-sm font-medium text-slate-300 mb-1.5" { "Default Max Bitrate" }
                            select name="default_max_bitrate" id="default_max_bitrate" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {
                                (bitrate_option(0, form.default_max_bitrate, "No limit (original)"))
                                (bitrate_option(320, form.default_max_bitrate, "320 kbps"))
                                (bitrate_option(256, form.default_max_bitrate, "256 kbps"))
                                (bitrate_option(192, form.default_max_bitrate, "192 kbps"))
                                (bitrate_option(128, form.default_max_bitrate, "128 kbps"))
                            }
                        }
                        div class="md:col-span-2" {
                            label for="preferred_transcode_format" class="block text-sm font-medium text-slate-300 mb-1.5" { "Preferred Transcode Format" }
                            select name="preferred_transcode_format" id="preferred_transcode_format" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {
                                (format_option("mp3", &form.preferred_transcode_format, "MP3"))
                                (format_option("opus", &form.preferred_transcode_format, "Opus"))
                                (format_option("aac", &form.preferred_transcode_format, "AAC"))
                            }
                        }
                    }
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-plugs-connected text-amber-400" {}
                            "API Compatibility"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-6 p-6" {
                        (checkbox("Strict API mode", "strict_api_mode", form.strict_api_mode.is_some(), "Keep responses closer to the subset SoundSonic intentionally supports."))
                        div {
                            label for="reported_api_version" class="block text-sm font-medium text-slate-300 mb-1.5" { "Reported API Version" }
                            select name="reported_api_version" id="reported_api_version" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {
                                (version_option("1.16.1", &form.reported_api_version))
                                (version_option("1.15.0", &form.reported_api_version))
                                (version_option("1.13.0", &form.reported_api_version))
                            }
                        }
                    }
                }

                div class="flex justify-end" {
                    button type="submit" class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-6 py-2.5 text-sm font-medium text-white shadow-lg shadow-primary-900/20 transition-colors hover:bg-primary-500" {
                        i class="ph ph-floppy-disk" {}
                        "Save Playback Options"
                    }
                }
            }
        },
    )
}

fn playback_notice(query: &PlaybackQuery) -> Option<(NoticeTone, &'static str)> {
    if let Some(status) = query.status.as_deref() {
        if status == "playback-saved" {
            return Some((NoticeTone::Info, "Playback settings saved successfully."));
        }
    }

    if query.error.is_some() {
        return Some((NoticeTone::Error, "The requested playback action failed."));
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

fn bitrate_option(value: i32, selected: i32, label: &str) -> Markup {
    html! {
        option value=(value) selected[(value == selected)] { (label) }
    }
}

fn format_option(value: &str, selected: &str, label: &str) -> Markup {
    html! {
        option value=(value) selected[(value == selected)] { (label) }
    }
}

fn version_option(value: &str, selected: &str) -> Markup {
    html! {
        option value=(value) selected[(value == selected)] { (value) }
    }
}
