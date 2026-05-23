use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
        service::admin_overview,
    },
    state::{AdminEvent, AdminEventLevel, AppState},
};
use axum::extract::State;

pub async fn index(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    match admin_overview(&state) {
        Ok(overview) => {
            let active_sessions = state.list_sessions();
            let recent_events = state.recent_events(6);
            let notice = admin_user.is_bootstrap.then_some(PageNotice {
                tone: NoticeTone::Warn,
                message: "Bootstrap mode is active because the database has no administrator accounts yet. Create a real admin account from Users & Roles, then sign back in with that account.",
            });

            layout(
                "Dashboard Overview",
                "dashboard",
                &admin_user,
                notice,
                html! {
                    div class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-6" {
                        (stat_card("Total Users", &overview.total_users.to_string(), "Accounts stored in SQLite", "ph-users", "text-primary-400"))
                        (stat_card("Admin Accounts", &overview.admin_users.to_string(), "Users with panel access", "ph-shield-check", "text-amber-400"))
                        (stat_card("Streaming Enabled", &overview.stream_users.to_string(), "Accounts allowed to stream", "ph-play-circle", "text-emerald-400"))
                        (stat_card("Active Panel Sessions", &active_sessions.len().to_string(), "Current signed-in admins", "ph-desktop", "text-pink-400"))
                    }

                    div class="grid grid-cols-1 lg:grid-cols-3 gap-6" {
                        div class="lg:col-span-2 glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                                h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                    i class="ph ph-activity text-primary-400" {}
                                    "Runtime Snapshot"
                                }
                                span class="inline-flex items-center gap-2 rounded-full border border-emerald-500/20 bg-emerald-500/10 px-3 py-1 text-xs font-semibold text-emerald-300" {
                                    div class="h-2 w-2 rounded-full bg-emerald-400" {}
                                    "Online"
                                }
                            }
                            div class="p-6 grid grid-cols-1 md:grid-cols-2 gap-6 text-sm" {
                                (detail_block("Bind Address", &state.bind_address, "ph-plugs-connected"))
                                (detail_block("Database", &state.database_url, "ph-database"))
                                (detail_block("Uptime", &format_duration(state.started_at.elapsed()), "ph-timer"))
                                (detail_block("Registered Media Folders", &overview.media_folder_count.to_string(), "ph-folders"))
                                (detail_block("Upload Enabled Users", &overview.upload_users.to_string(), "ph-upload-simple"))
                                (detail_block("Current Session", if admin_user.is_bootstrap { "Bootstrap" } else { "Authenticated admin" }, "ph-identification-card"))
                            }
                        }

                        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                                h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                    i class="ph ph-lightning text-amber-400" {}
                                    "Quick Links"
                                }
                            }
                            div class="p-6 space-y-3" {
                                (quick_link("/admin/users", "Manage users and roles", "Inspect accounts and change permissions.", "ph-users"))
                                (quick_link("/admin/logs", "Review audit trail", "See recent admin events and active sessions.", "ph-terminal-window"))
                                (quick_link("/admin/about", "Server diagnostics", "Check version, SQLite, and API support.", "ph-info"))
                            }
                        }
                    }

                    div class="grid grid-cols-1 xl:grid-cols-2 gap-6" {
                        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                                h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                    i class="ph ph-list-checks text-sky-400" {}
                                    "Recent Admin Events"
                                }
                                span class="text-xs uppercase tracking-wider text-slate-500" { "Newest first" }
                            }
                            div class="p-6 space-y-3" {
                                @if recent_events.is_empty() {
                                    p class="text-sm text-slate-400" { "No admin events have been recorded yet." }
                                } @else {
                                    @for event in recent_events {
                                        (event_row(&event))
                                    }
                                }
                            }
                        }

                        div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                            div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                                h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                    i class="ph ph-users-three text-primary-400" {}
                                    "Administrators"
                                }
                                span class="text-xs uppercase tracking-wider text-slate-500" {
                                    (overview.admin_users) " total"
                                }
                            }
                            div class="divide-y divide-white/5" {
                                @for user in overview.users.iter().filter(|user| user.adminRole) {
                                    div class="px-6 py-4 flex items-center justify-between gap-4" {
                                        div {
                                            p class="text-sm font-medium text-white" { (&user.username) }
                                            p class="text-xs text-slate-500" { (&user.email) }
                                        }
                                        a href=(format!("/admin/users/{}/edit", user.id)) class="inline-flex items-center gap-2 rounded-lg border border-white/10 px-3 py-2 text-xs font-medium text-slate-300 transition-colors hover:bg-white/5 hover:text-white" {
                                            i class="ph ph-note-pencil" {}
                                            "Edit"
                                        }
                                    }
                                }
                                @if overview.admin_users == 0 {
                                    div class="px-6 py-6 text-sm text-slate-400" {
                                        "No administrator accounts exist yet."
                                    }
                                }
                            }
                        }
                    }
                },
            )
        }
        Err(error) => layout(
            "Dashboard Overview",
            "dashboard",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "SoundSonic could not load dashboard data from the database.",
            }),
            html! {
                div class="glass-card rounded-xl p-6 border border-white/5 text-sm text-slate-300" {
                    p class="font-medium text-white mb-2" { "Database error" }
                    p class="text-slate-400 font-mono break-all" { (error) }
                }
            },
        ),
    }
}

fn stat_card(title: &str, value: &str, subtitle: &str, icon: &str, icon_color: &str) -> Markup {
    html! {
        div class="glass-card rounded-xl p-6 relative overflow-hidden" {
            div class="absolute top-0 right-0 p-4 opacity-25" {
                i class=(format!("ph-fill {icon} text-6xl {icon_color}")) {}
            }
            h3 class="text-slate-400 text-sm font-medium uppercase tracking-wider mb-2" { (title) }
            p class="text-4xl font-bold text-white mb-2" { (value) }
            p class="text-xs text-slate-400" { (subtitle) }
        }
    }
}

fn detail_block(title: &str, value: &str, icon: &str) -> Markup {
    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4" {
            p class="text-xs uppercase tracking-wider text-slate-500 mb-3 flex items-center gap-2" {
                i class=(format!("ph {icon}")) {}
                (title)
            }
            p class="text-sm text-white break-all" { (value) }
        }
    }
}

fn quick_link(href: &str, title: &str, description: &str, icon: &str) -> Markup {
    html! {
        a href=(href) class="block rounded-xl border border-white/5 bg-black/20 p-4 transition-colors hover:bg-white/5" {
            div class="flex items-start gap-3" {
                i class=(format!("ph {icon} text-lg text-primary-400 mt-0.5")) {}
                div {
                    p class="text-sm font-medium text-white" { (title) }
                    p class="text-xs text-slate-400 mt-1 leading-5" { (description) }
                }
            }
        }
    }
}

fn event_row(event: &AdminEvent) -> Markup {
    let (badge_classes, label) = match event.level {
        AdminEventLevel::Info => ("bg-sky-500/10 text-sky-300 border-sky-500/20", "INFO"),
        AdminEventLevel::Warn => ("bg-amber-500/10 text-amber-300 border-amber-500/20", "WARN"),
        AdminEventLevel::Error => ("bg-rose-500/10 text-rose-300 border-rose-500/20", "ERROR"),
    };

    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4 flex gap-3" {
            span class=(format!("mt-0.5 inline-flex h-fit rounded-full border px-2 py-1 text-[10px] font-bold tracking-wider {badge_classes}")) {
                (label)
            }
            div class="min-w-0 flex-1" {
                p class="text-sm text-slate-200 leading-6" { (&event.message) }
                p class="text-xs text-slate-500 mt-1" { (format!("{} ago", format_duration(event.at.elapsed()))) }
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
