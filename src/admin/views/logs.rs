use axum::extract::State;
use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
    },
    state::{AdminEvent, AdminEventLevel, AdminSession, AppState},
};

pub async fn logs(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    let events = state.recent_events(50);
    let sessions = state.list_sessions();

    layout(
        "Logs & Diagnostics",
        "logs",
        &admin_user,
        Some(PageNotice {
            tone: NoticeTone::Info,
            message: "This page currently shows the in-memory admin audit trail. Server-wide tracing output is not persisted into a log store yet.",
        }),
        html! {
            div class="grid grid-cols-1 xl:grid-cols-3 gap-6 min-h-[36rem]" {
                div class="xl:col-span-2 glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-terminal-window text-emerald-400" {}
                            "Admin Audit Trail"
                        }
                        span class="text-xs uppercase tracking-wider text-slate-500" { (events.len()) " entries" }
                    }
                    div class="flex-1 bg-[#0a0f18] p-4 font-mono text-sm overflow-y-auto" {
                        div class="space-y-2" {
                            @if events.is_empty() {
                                p class="text-slate-500" { "No audit events recorded." }
                            } @else {
                                @for event in events {
                                    (log_line(&event))
                                }
                            }
                        }
                    }
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden flex flex-col" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-users-three text-primary-400" {}
                            "Active Sessions"
                        }
                        span class="text-xs uppercase tracking-wider text-slate-500" { (sessions.len()) " online" }
                    }
                    div class="divide-y divide-white/5 overflow-y-auto" {
                        @if sessions.is_empty() {
                            div class="p-6 text-sm text-slate-400" { "No active sessions." }
                        } @else {
                            @for session in sessions {
                                (session_card(&session))
                            }
                        }
                    }
                }
            }
        },
    )
}

fn log_line(event: &AdminEvent) -> Markup {
    let (label, color) = match event.level {
        AdminEventLevel::Info => ("INFO", "text-sky-400"),
        AdminEventLevel::Warn => ("WARN", "text-amber-400"),
        AdminEventLevel::Error => ("ERROR", "text-rose-400"),
    };

    html! {
        div class="flex gap-3 rounded px-2 py-1 hover:bg-white/5 transition-colors" {
            span class="w-20 shrink-0 text-xs text-slate-500" { (format!("{} ago", format_duration(event.at.elapsed()))) }
            span class=(format!("w-12 shrink-0 text-xs font-bold {color}")) { (label) }
            span class="break-all text-slate-300" { (&event.message) }
        }
    }
}

fn session_card(session: &AdminSession) -> Markup {
    html! {
        div class="p-4 hover:bg-white/[0.02] transition-colors" {
            div class="flex items-center justify-between gap-3" {
                p class="text-sm font-medium text-white" { (&session.username) }
                span class="text-xs text-slate-500" { (format!("{} ago", format_duration(session.last_seen.elapsed()))) }
            }
            p class="mt-1 text-xs text-slate-500" { (&session.email) }
            div class="mt-3 flex items-center gap-2" {
                span class=(if session.is_bootstrap {
                    "inline-flex rounded-full border border-amber-500/20 bg-amber-500/10 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-amber-300"
                } else {
                    "inline-flex rounded-full border border-primary-500/20 bg-primary-500/10 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-primary-300"
                }) {
                    @if session.is_bootstrap { "Bootstrap" } @else { "Admin" }
                }
                span class="text-xs text-slate-500" { "Created " (format!("{} ago", format_duration(session.created_at.elapsed()))) }
            }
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
