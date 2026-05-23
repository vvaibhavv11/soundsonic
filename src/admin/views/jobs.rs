use axum::extract::State;
use maud::{Markup, html};

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
    },
    state::AppState,
};

pub async fn jobs(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    layout(
        "Background Jobs",
        "jobs",
        &admin_user,
        Some(PageNotice {
            tone: NoticeTone::Info,
            message: "Background workers are not implemented yet. This page now reports the current state honestly instead of showing fake running jobs.",
        }),
        html! {
            div class="space-y-6" {
                div class="grid grid-cols-1 md:grid-cols-3 gap-6" {
                    (metric("Queued Jobs", "0", "ph-hourglass-medium"))
                    (metric("Running Jobs", "0", "ph-spinner-gap"))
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
                        (job_status("Library scanning", "Not implemented yet", "The admin panel can describe the scanner, but no worker queue exists behind it yet.", "text-amber-300"))
                        (job_status("Artwork rebuilds", "Not implemented yet", "No scheduled or manual media maintenance tasks are wired into the backend.", "text-amber-300"))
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
