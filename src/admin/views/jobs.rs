use axum::extract::State;
use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::layout,
    },
    state::AppState,
};

pub async fn jobs(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    let is_scanning = state.is_scanning();
    let scan_count = state.scan_count();

    layout(
        "Background Jobs",
        "jobs",
        &admin_user,
        None,
        html! {
            div class="space-y-6" {
                div class="grid grid-cols-1 md:grid-cols-3 gap-6" {
                    @if is_scanning {
                        (metric("Running Jobs", "1", "ph-spinner-gap"))
                    } @else {
                        (metric("Running Jobs", "0", "ph-spinner-gap"))
                    }
                    (metric("Tracks Indexed", &scan_count.to_string(), "ph-music-note"))
                    (metric("Admin Events Logged", &state.recent_events(200).len().to_string(), "ph-list-checks"))
                }

                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-stack text-primary-400" {}
                            "Job System Status"
                        }
                    }
                    div class="p-6 space-y-4 text-sm" {
                        @if is_scanning {
                            (job_status("Library scanning", "Running", &format!("{} tracks indexed so far", scan_count), "text-sky-300"))
                        } @else {
                            (job_status("Library scanning", "Available", "Trigger from Library Management or via the OpenSubsonic startScan endpoint.", "text-emerald-300"))
                        }
                        (job_status("Admin audit trail", "Available", "Admin sign-in, sign-out, and user-management actions are recorded in memory.", "text-emerald-300"))
                    }
                }
            }
        },
    )
}

fn metric(title: &str, value: &str, icon: &str) -> Markup {
    html! {
        div class="glass-card rounded-xl border border-white/5 p-6" {
            p class="text-xs uppercase tracking-wider text-slate-500 flex items-center gap-2" {
                i class=(format!("ph {icon}")) {}
                (title)
            }
            p class="mt-3 text-3xl font-semibold text-white" { (value) }
        }
    }
}

fn job_status(title: &str, status: &str, description: &str, status_color: &str) -> Markup {
    html! {
        div class="rounded-xl border border-white/5 bg-black/20 p-4" {
            div class="flex items-center justify-between gap-4" {
                p class="text-sm font-medium text-white" { (title) }
                span class=(format!("text-xs font-semibold uppercase tracking-wider {status_color}")) { (status) }
            }
            p class="mt-2 text-sm leading-6 text-slate-400" { (description) }
        }
    }
}
