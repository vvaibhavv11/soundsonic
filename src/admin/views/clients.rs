use axum::extract::State;
use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
    },
    state::{AdminSession, AppState},
};

pub async fn clients(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    let sessions = state.list_sessions();

    layout(
        "Clients & Sessions",
        "clients",
        &admin_user,
        Some(PageNotice {
            tone: NoticeTone::Info,
            message: "SoundSonic does not persist API client registrations yet. This page shows active admin-panel sessions and the authentication mechanisms implemented by the server today.",
        }),
        html! {
            div class="space-y-6" {
                div class="grid grid-cols-1 lg:grid-cols-3 gap-6" {
                    (summary_card("Active Admin Sessions", &sessions.len().to_string(), "ph-users-three"))
                    (summary_card("Auth Flow", "Token + Salt", "ph-key"))
                    (summary_card("Form Posts", "Supported", "ph-paper-plane-tilt"))
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-monitor-play text-primary-400" {}
                            "Signed-In Admin Sessions"
                        }
                        span class="text-xs uppercase tracking-wider text-slate-500" { "In-memory only" }
                    }
                    div class="overflow-x-auto" {
                        table class="w-full text-left text-sm" {
                            thead class="bg-black/20 text-xs uppercase tracking-wider text-slate-500" {
                                tr {
                                    th class="px-6 py-4 font-semibold" { "Identity" }
                                    th class="px-6 py-4 font-semibold" { "Mode" }
                                    th class="px-6 py-4 font-semibold" { "Created" }
                                    th class="px-6 py-4 font-semibold" { "Last Seen" }
                                }
                            }
                            tbody class="divide-y divide-white/5" {
                                @if sessions.is_empty() {
                                    tr {
                                        td colspan="4" class="px-6 py-10 text-center text-slate-400" {
                                            "No admin sessions are active."
                                        }
                                    }
                                } @else {
                                    @for session in sessions {
                                        (session_row(&session))
                                    }
                                }
                            }
                        }
                    }
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-plugs-connected text-amber-400" {}
                            "Implemented Client Compatibility"
                        }
                    }
                    div class="grid grid-cols-1 md:grid-cols-2 gap-4 p-6 text-sm" {
                        (capability("OpenSubsonic version", "1.16.1"))
                        (capability("Password auth", "Token + salt only in protected REST routes"))
                        (capability("API key auth extension", "Advertised but not yet backed by a token registry"))
                        (capability("Session storage", "In-memory only; resets when the process restarts"))
                    }
                }
            }
        },
    )
}

fn summary_card(title: &str, value: &str, icon: &str) -> Markup {
    html! {
        div class="glass-card rounded-xl border border-white/5 p-6" {
            p class="text-xs uppercase tracking-wider text-slate-500 flex items-center gap-2" {
                i class=(format!("ph {icon}")) {}
                (title)
            }
            p class="mt-3 text-2xl font-semibold text-white" { (value) }
        }
    }
}

fn session_row(session: &AdminSession) -> Markup {
    html! {
        tr class="hover:bg-white/[0.02] transition-colors" {
            td class="px-6 py-4" {
                p class="font-medium text-white" { (&session.username) }
                p class="mt-1 text-xs text-slate-500" { (&session.email) }
            }
            td class="px-6 py-4" {
                span class=(if session.is_bootstrap {
                    "inline-flex rounded-full border border-amber-500/20 bg-amber-500/10 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-amber-300"
                } else {
                    "inline-flex rounded-full border border-primary-500/20 bg-primary-500/10 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-primary-300"
                }) {
                    @if session.is_bootstrap { "Bootstrap" } @else { "Admin" }
                }
            }
            td class="px-6 py-4 text-slate-400" { (format!("{} ago", format_duration(session.created_at.elapsed()))) }
            td class="px-6 py-4 text-slate-400" { (format!("{} ago", format_duration(session.last_seen.elapsed()))) }
        }
    }
}

fn capability(label: &str, value: &str) -> Markup {
    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4" {
            p class="text-xs uppercase tracking-wider text-slate-500" { (label) }
            p class="mt-2 text-sm text-white leading-6" { (value) }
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
