use axum::extract::State;
use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
        service::sqlite_version,
    },
    state::AppState,
};

const SUPPORTED_EXTENSIONS: &[&str] = &[
    "apiKeyAuthentication",
    "formPost",
    "indexBasedQueue",
    "songLyrics",
    "transcodeOffset",
    "transcoding",
];

pub async fn about(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    match sqlite_version(&state) {
        Ok(sqlite_version) => layout(
            "About & Diagnostics",
            "about",
            &admin_user,
            None,
            html! {
                div class="max-w-5xl mx-auto space-y-6" {
                    div class="glass-card rounded-xl border border-white/5 overflow-hidden p-8 text-center" {
                        div class="mx-auto flex h-24 w-24 items-center justify-center rounded-full border-4 border-black/40 bg-gradient-to-tr from-primary-500 to-indigo-600 shadow-xl shadow-primary-500/20" {
                            i class="ph-fill ph-waves text-5xl text-white" {}
                        }
                        h2 class="mt-5 text-2xl font-bold tracking-tight text-white" { "SoundSonic" }
                        p class="mt-2 font-mono text-sm text-primary-300" { "v" (env!("CARGO_PKG_VERSION")) }
                        p class="mx-auto mt-4 max-w-2xl text-sm leading-6 text-slate-400" {
                            "A Rust OpenSubsonic server prototype with a now-functional admin surface for authentication, user management, and runtime diagnostics."
                        }
                    }

                    div class="grid grid-cols-1 lg:grid-cols-2 gap-6" {
                        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                                h3 class="text-sm font-medium uppercase tracking-wider text-white flex items-center gap-2" {
                                    i class="ph ph-info" {}
                                    "Build Details"
                                }
                            }
                            div class="divide-y divide-white/5 text-sm" {
                                (detail_row("Package Version", env!("CARGO_PKG_VERSION")))
                                (detail_row("OS", std::env::consts::OS))
                                (detail_row("Architecture", std::env::consts::ARCH))
                                (detail_row("Bind Address", &state.bind_address))
                                (detail_row("Database", &state.database_url))
                                (detail_row("SQLite", &sqlite_version))
                            }
                        }

                        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                                h3 class="text-sm font-medium uppercase tracking-wider text-white flex items-center gap-2" {
                                    i class="ph ph-plugs-connected" {}
                                    "OpenSubsonic Extensions"
                                }
                            }
                            ul class="p-6 space-y-3 text-sm" {
                                @for extension in SUPPORTED_EXTENSIONS {
                                    li class="flex items-center gap-3 text-slate-300" {
                                        i class="ph-fill ph-check-circle text-emerald-400" {}
                                        (extension)
                                    }
                                }
                            }
                        }
                    }

                    div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                        div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                            h3 class="text-sm font-medium uppercase tracking-wider text-white flex items-center gap-2" {
                                i class="ph ph-list-checks" {}
                                "Current Admin Runtime"
                            }
                        }
                        div class="grid grid-cols-1 md:grid-cols-3 gap-4 p-6 text-sm" {
                            (runtime_card("Uptime", &format_duration(state.started_at.elapsed()), "ph-timer"))
                            (runtime_card("Panel Sessions", &state.session_count().to_string(), "ph-users-three"))
                            (runtime_card("Audit Events", &state.recent_events(200).len().to_string(), "ph-terminal-window"))
                        }
                    }
                }
            },
        ),
        Err(error) => layout(
            "About & Diagnostics",
            "about",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "SoundSonic could not inspect SQLite for diagnostics.",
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

fn detail_row(label: &str, value: &str) -> Markup {
    html! {
        div class="flex items-start justify-between gap-4 px-6 py-4" {
            p class="text-slate-500" { (label) }
            p class="text-right font-mono text-slate-200 break-all" { (value) }
        }
    }
}

fn runtime_card(label: &str, value: &str, icon: &str) -> Markup {
    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4" {
            p class="text-xs uppercase tracking-wider text-slate-500 flex items-center gap-2" {
                i class=(format!("ph {icon}")) {}
                (label)
            }
            p class="mt-3 text-lg font-medium text-white" { (value) }
        }
    }
}

fn format_duration(duration: std::time::Duration) -> String {
    let seconds = duration.as_secs();
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3_600 {
        format!("{}m {}s", seconds / 60, seconds % 60)
    } else if seconds < 86_400 {
        format!("{}h {}m", seconds / 3_600, (seconds % 3_600) / 60)
    } else {
        format!("{}d {}h", seconds / 86_400, (seconds % 86_400) / 3_600)
    }
}
