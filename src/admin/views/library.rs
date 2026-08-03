use axum::{
    Form,
    extract::{Path, Query, State},
    response::{IntoResponse, Redirect, Response},
};
use maud::{Markup, html};
use serde::Deserialize;

use crate::{
    admin::{
        auth::AdminUser,
        layout::{NoticeTone, PageNotice, layout},
        service::{
            admin_overview, create_media_folder, delete_media_folder, library_stats,
            list_media_folders, music_folder_assignment_count,
        },
    },
    scanner,
    state::{AdminEventLevel, AppState},
};

#[derive(Default, Deserialize)]
pub struct LibraryQuery {
    pub status: Option<String>,
    pub error: Option<String>,
}

#[derive(Default, Deserialize)]
pub struct MediaFolderForm {
    pub path: String,
    pub scan_mode: String,
}

pub async fn library(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<LibraryQuery>,
) -> Markup {
    let folders = list_media_folders(&state).unwrap_or_default();
    let overview = admin_overview(&state).ok();
    let folder_links = music_folder_assignment_count(&state).unwrap_or_default();
    let stats = library_stats(&state).ok();
    let is_scanning = state.is_scanning();
    let scan_count = state.scan_count();
    let notice_data = library_notice(&query);
    let notice = notice_data.as_ref().map(|(tone, message)| PageNotice {
        tone: *tone,
        message,
    });

    layout(
        "Library Management",
        "library",
        &admin_user,
        notice,
        html! {
            div class="space-y-6" {
                // Scan status banner
                @if is_scanning {
                    div class="rounded-xl border border-sky-500/20 bg-sky-500/10 p-4 flex items-center justify-between" {
                        div class="flex items-center gap-3" {
                            div class="relative flex h-3 w-3" {
                                span class="absolute inline-flex h-full w-full animate-ping rounded-full bg-sky-400 opacity-75" {}
                                span class="relative inline-flex h-3 w-3 rounded-full bg-sky-500" {}
                            }
                            div {
                                p class="text-sm font-medium text-sky-200" { "Library scan in progress" }
                                p class="text-xs text-sky-300/70 mt-0.5" {
                                    (scan_count) " tracks indexed so far"
                                }
                            }
                        }
                        span class="text-xs uppercase tracking-wider text-sky-300 font-semibold" { "Scanning" }
                    }
                }

                div class="grid grid-cols-1 md:grid-cols-5 gap-6" {
                    (metric("Songs", &stats.as_ref().map(|s| s.total_songs.to_string()).unwrap_or_else(|| "0".into()), "ph-music-note"))
                    (metric("Albums", &stats.as_ref().map(|s| s.total_albums.to_string()).unwrap_or_else(|| "0".into()), "ph-vinyl-record"))
                    (metric("Artists", &stats.as_ref().map(|s| s.total_artists.to_string()).unwrap_or_else(|| "0".into()), "ph-microphone-stage"))
                    (metric("Media Folders", &folders.len().to_string(), "ph-folders"))
                    (metric("Users", &overview.as_ref().map(|data| data.total_users).unwrap_or_default().to_string(), "ph-users"))
                }

                // Scan action card
                div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                    div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                        h2 class="text-lg font-medium text-white flex items-center gap-2" {
                            i class="ph ph-magnifying-glass text-sky-400" {}
                            "Library Scanner"
                        }
                        @if is_scanning {
                            span class="inline-flex items-center gap-2 rounded-full border border-sky-500/20 bg-sky-500/10 px-3 py-1 text-xs font-semibold text-sky-300" {
                                div class="h-2 w-2 rounded-full bg-sky-400 animate-pulse" {}
                                "Scanning"
                            }
                        } @else {
                            span class="inline-flex items-center gap-2 rounded-full border border-white/10 bg-black/20 px-3 py-1 text-xs font-semibold text-slate-400" {
                                div class="h-2 w-2 rounded-full bg-slate-500" {}
                                "Idle"
                            }
                        }
                    }
                    div class="p-6 flex items-center justify-between gap-4" {
                        div class="text-sm text-slate-400 leading-6" {
                            "Scan all registered media folders for audio files. Reads metadata tags to populate artists, albums, songs, and genres."
                        }
                        form action="/admin/library/scan" method="POST" {
                            @if is_scanning {
                                button type="submit" disabled class="inline-flex items-center gap-2 rounded-lg bg-slate-700 px-4 py-2.5 text-sm font-medium text-slate-400 cursor-not-allowed" {
                                    i class="ph ph-spinner-gap animate-spin" {}
                                    "Scanning..."
                                }
                            } @else {
                                button type="submit" class="inline-flex items-center gap-2 rounded-lg bg-sky-600 px-4 py-2.5 text-sm font-medium text-white shadow-lg shadow-sky-900/20 transition-colors hover:bg-sky-500" {
                                    i class="ph ph-arrows-clockwise" {}
                                    "Scan Now"
                                }
                            }
                        }
                    }
                }

                div class="grid grid-cols-1 xl:grid-cols-[1.3fr_0.7fr] gap-6" {
                    div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                        div class="px-6 py-4 border-b border-white/5 bg-black/20 flex items-center justify-between" {
                            h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                i class="ph ph-hard-drives text-primary-400" {}
                                "Registered Media Folders"
                            }
                            span class="text-xs uppercase tracking-wider text-slate-500" { "Persisted in SQLite" }
                        }
                        div class="overflow-x-auto" {
                            table class="w-full text-left text-sm" {
                                thead class="bg-black/20 text-xs uppercase tracking-wider text-slate-500" {
                                    tr {
                                        th class="px-6 py-4 font-semibold" { "Path" }
                                        th class="px-6 py-4 font-semibold" { "Scan Mode" }
                                        th class="px-6 py-4 font-semibold text-right" { "Actions" }
                                    }
                                }
                                tbody class="divide-y divide-white/5" {
                                    @if folders.is_empty() {
                                        tr {
                                            td colspan="3" class="px-6 py-10 text-center text-slate-400" {
                                                "No media folders have been registered yet."
                                            }
                                        }
                                    } @else {
                                        @for folder in &folders {
                                            tr class="hover:bg-white/[0.02] transition-colors" {
                                                td class="px-6 py-4 font-mono text-slate-200" { (&folder.path) }
                                                td class="px-6 py-4" {
                                                    span class=(if folder.scanMode == "watch" {
                                                        "inline-flex rounded-full border border-sky-500/20 bg-sky-500/10 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-sky-300"
                                                    } else {
                                                        "inline-flex rounded-full border border-white/10 bg-black/20 px-2 py-1 text-[10px] font-bold uppercase tracking-wider text-slate-300"
                                                    }) {
                                                        @if folder.scanMode == "watch" { "Inotify Watch" } @else { "Scheduled" }
                                                    }
                                                }
                                                td class="px-6 py-4 text-right" {
                                                    form action=(format!("/admin/library/folders/{}/delete", folder.id)) method="POST" {
                                                        button type="submit" class="inline-flex items-center gap-2 rounded-lg border border-rose-500/20 bg-rose-500/10 px-3 py-2 text-xs font-medium text-rose-300 transition-colors hover:bg-rose-500/20" {
                                                            i class="ph ph-trash" {}
                                                            "Remove"
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                        div class="px-6 py-4 border-b border-white/5 bg-black/20" {
                            h2 class="text-lg font-medium text-white flex items-center gap-2" {
                                i class="ph ph-plus text-emerald-400" {}
                                "Add Folder"
                            }
                        }
                        div class="p-6 space-y-4" {
                            form action="/admin/library/folders" method="POST" class="space-y-4" {
                                div {
                                    label for="path" class="block text-sm font-medium text-slate-300 mb-1.5" { "Absolute path" }
                                    input type="text" name="path" id="path" placeholder="/data/music" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 font-mono text-sm text-white placeholder-slate-500 transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
                                }
                                div {
                                    label for="scan_mode" class="block text-sm font-medium text-slate-300 mb-1.5" { "Scan mode" }
                                    select name="scan_mode" id="scan_mode" class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {
                                        option value="scheduled" { "Scheduled" }
                                        option value="watch" { "Watch for changes" }
                                    }
                                }
                                button type="submit" class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-4 py-2.5 text-sm font-medium text-white shadow-lg shadow-primary-900/20 transition-colors hover:bg-primary-500" {
                                    i class="ph ph-plus-circle" {}
                                    "Register Folder"
                                }
                            }

                            div class="rounded-xl border border-white/5 bg-black/20 p-4 text-sm text-slate-400 leading-6" {
                                "Folder paths must be absolute. The scanner will recursively walk the folder looking for audio files (mp3, flac, ogg, opus, m4a, etc.)."
                            }
                        }
                    }
                }
            }
        },
    )
}

pub async fn scan_post(admin_user: AdminUser, State(state): State<AppState>) -> Response {
    scanner::start_scan(state.clone());
    state.record_event(
        AdminEventLevel::Info,
        format!(
            "Administrator '{}' triggered a library scan.",
            admin_user.username
        ),
    );
    Redirect::to("/admin/library?status=scan-started").into_response()
}

pub async fn folder_create_post(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Form(form): Form<MediaFolderForm>,
) -> Response {
    match create_media_folder(&state, &form.path, &form.scan_mode) {
        Ok(folder) => {
            state.record_event(
                AdminEventLevel::Info,
                format!(
                    "Administrator '{}' registered media folder '{}' ({})",
                    admin_user.username, folder.path, folder.scanMode
                ),
            );
            Redirect::to("/admin/library?status=folder-created").into_response()
        }
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to register media folder '{}': {}",
                    admin_user.username, form.path, error
                ),
            );
            Redirect::to("/admin/library?error=folder-create-failed").into_response()
        }
    }
}

pub async fn folder_delete_post(
    Path(id): Path<i32>,
    admin_user: AdminUser,
    State(state): State<AppState>,
) -> Response {
    match delete_media_folder(&state, id) {
        Ok(true) => {
            state.record_event(
                AdminEventLevel::Warn,
                format!(
                    "Administrator '{}' removed media folder id {}.",
                    admin_user.username, id
                ),
            );
            Redirect::to("/admin/library?status=folder-deleted").into_response()
        }
        Ok(false) => Redirect::to("/admin/library?error=folder-not-found").into_response(),
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to remove media folder id {}: {}",
                    admin_user.username, id, error
                ),
            );
            Redirect::to("/admin/library?error=folder-delete-failed").into_response()
        }
    }
}

fn library_notice(query: &LibraryQuery) -> Option<(NoticeTone, &'static str)> {
    if let Some(status) = query.status.as_deref() {
        return match status {
            "folder-created" => Some((NoticeTone::Info, "Media folder registered successfully.")),
            "folder-deleted" => Some((NoticeTone::Info, "Media folder removed successfully.")),
            "scan-started" => Some((
                NoticeTone::Info,
                "Library scan has been started. Refresh to see progress.",
            )),
            _ => None,
        };
    }

    if let Some(error) = query.error.as_deref() {
        return match error {
            "folder-not-found" => Some((NoticeTone::Error, "That media folder no longer exists.")),
            "folder-create-failed" => Some((
                NoticeTone::Error,
                "SoundSonic could not register that media folder. Check the folder path and try again.",
            )),
            "folder-delete-failed" => Some((
                NoticeTone::Error,
                "SoundSonic could not remove that media folder.",
            )),
            _ => Some((
                NoticeTone::Error,
                "The requested media-folder operation failed.",
            )),
        };
    }

    None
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
