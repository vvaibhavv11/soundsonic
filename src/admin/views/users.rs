use axum::{
    Form,
    extract::{Path, Query, State},
    http::header::SET_COOKIE,
    response::{IntoResponse, Redirect, Response},
};
use maud::{Markup, html};
use serde::Deserialize;

use crate::{
    admin::{
        auth::{AdminUser, clear_session_cookie, remove_session},
        layout::{NoticeTone, PageNotice, layout},
        service::{
            AdminUserPayload, admin_overview, admin_user_count, create_user, delete_user,
            get_user, update_user,
        },
    },
    db::models::User,
    state::{AdminEventLevel, AppState},
};

#[derive(Default, Deserialize)]
pub struct UsersPageQuery {
    pub status: Option<String>,
    pub error: Option<String>,
}

#[derive(Clone, Default, Deserialize)]
pub struct UserFormInput {
    pub username: String,
    pub email: String,
    pub password: String,
    pub ldap_authenticated: Option<String>,
    pub admin_role: Option<String>,
    pub settings_role: Option<String>,
    pub stream_role: Option<String>,
    pub jukebox_role: Option<String>,
    pub download_role: Option<String>,
    pub upload_role: Option<String>,
    pub playlist_role: Option<String>,
    pub cover_art_role: Option<String>,
    pub comment_role: Option<String>,
    pub podcast_role: Option<String>,
    pub share_role: Option<String>,
    pub video_conversion_role: Option<String>,
}

pub async fn users(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<UsersPageQuery>,
) -> Markup {
    match admin_overview(&state) {
        Ok(overview) => {
            let page_notice = users_notice(&query, admin_user.is_bootstrap, overview.admin_users == 0);
            let notice = page_notice.as_ref().map(|(tone, message)| PageNotice {
                tone: *tone,
                message,
            });

            layout(
                "Users & Roles",
                "users",
                &admin_user,
                notice,
                html! {
                    div class="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4" {
                        div {
                            h2 class="text-lg font-medium text-white" { "Accounts" }
                            p class="text-sm text-slate-400 mt-1" { "Create administrator and listener accounts, then manage each user’s permissions from one place." }
                        }
                        a href="/admin/users/new" class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-4 py-2 text-sm font-medium text-white shadow-lg shadow-primary-900/20 transition-colors hover:bg-primary-500" {
                            i class="ph ph-plus-circle text-lg" {}
                            "Create User"
                        }
                    }

                    div class="glass-card rounded-xl border border-white/5 overflow-hidden" {
                        div class="overflow-x-auto" {
                            table class="w-full text-left border-collapse" {
                                thead class="bg-black/30 text-xs uppercase tracking-wider text-slate-400" {
                                    tr {
                                        th class="px-6 py-4 font-semibold" { "User" }
                                        th class="px-6 py-4 font-semibold" { "Permissions" }
                                        th class="px-6 py-4 font-semibold" { "Authentication" }
                                        th class="px-6 py-4 font-semibold text-right" { "Actions" }
                                    }
                                }
                                tbody class="divide-y divide-white/5 text-sm" {
                                    @if overview.users.is_empty() {
                                        tr {
                                            td colspan="4" class="px-6 py-10 text-center text-slate-400" {
                                                "No users have been created yet."
                                            }
                                        }
                                    } @else {
                                        @for user in &overview.users {
                                            tr class="hover:bg-white/[0.02] transition-colors" {
                                                td class="px-6 py-4" {
                                                    div class="flex items-center gap-3" {
                                                        div class=(avatar_classes(user.adminRole)) {
                                                            (user.username.chars().next().unwrap_or('U').to_ascii_uppercase())
                                                        }
                                                        div {
                                                            div class="font-medium text-white flex items-center gap-2" {
                                                                (&user.username)
                                                                @if user.adminRole {
                                                                    span class="inline-flex items-center gap-1 rounded-full border border-amber-500/20 bg-amber-500/10 px-2 py-0.5 text-[10px] font-bold uppercase tracking-wider text-amber-300" {
                                                                        i class="ph-fill ph-shield-check" {}
                                                                        "Admin"
                                                                    }
                                                                }
                                                            }
                                                            p class="text-xs text-slate-500 mt-0.5" { (&user.email) }
                                                        }
                                                    }
                                                }
                                                td class="px-6 py-4" {
                                                    div class="flex flex-wrap gap-2" {
                                                        @for role in role_badges(user) {
                                                            (role)
                                                        }
                                                    }
                                                }
                                                td class="px-6 py-4" {
                                                    div class="space-y-1" {
                                                        p class="text-xs text-slate-300" {
                                                            @if user.ldapAuthenticated { "LDAP authenticated" } @else { "Local password" }
                                                        }
                                                        p class="text-xs text-slate-500" {
                                                            @if user.password.is_empty() { "No password set" } @else { "Password stored" }
                                                        }
                                                    }
                                                }
                                                td class="px-6 py-4" {
                                                    div class="flex items-center justify-end gap-2" {
                                                        a href=(format!("/admin/users/{}/edit", user.id)) class="inline-flex items-center gap-2 rounded-lg border border-white/10 px-3 py-2 text-xs font-medium text-slate-300 transition-colors hover:bg-white/5 hover:text-white" {
                                                            i class="ph ph-note-pencil" {}
                                                            "Edit"
                                                        }
                                                        form action=(format!("/admin/users/{}/delete", user.id)) method="POST" {
                                                            button type="submit" class="inline-flex items-center gap-2 rounded-lg border border-rose-500/20 bg-rose-500/10 px-3 py-2 text-xs font-medium text-rose-300 transition-colors hover:bg-rose-500/20" {
                                                                i class="ph ph-trash" {}
                                                                "Delete"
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
                    }
                },
            )
        }
        Err(error) => layout(
            "Users & Roles",
            "users",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "SoundSonic could not load the user list.",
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

pub async fn user_create(admin_user: AdminUser, State(state): State<AppState>) -> Markup {
    let bootstrap_required = admin_user.is_bootstrap && admin_user_count(&state).unwrap_or_default() == 0;
    let form = UserFormInput::new(bootstrap_required);

    render_user_form(
        &admin_user,
        "Create User",
        true,
        None,
        &form,
        bootstrap_required,
        None,
    )
}

pub async fn user_edit(
    Path(id): Path<i32>,
    admin_user: AdminUser,
    State(state): State<AppState>,
) -> Markup {
    match get_user(&state, id) {
        Ok(Some(user)) => {
            let title = format!("Edit User: {}", user.username);
            let form = UserFormInput::from_user(&user);
            render_user_form(
                &admin_user,
                &title,
                false,
                Some(id),
                &form,
                false,
                None,
            )
        }
        Ok(None) => layout(
            "Edit User",
            "users",
            &admin_user,
            Some(PageNotice {
                tone: NoticeTone::Error,
                message: "That user no longer exists.",
            }),
            html! {
                a href="/admin/users" class="inline-flex items-center gap-2 rounded-lg border border-white/10 px-4 py-2 text-sm font-medium text-slate-300 transition-colors hover:bg-white/5 hover:text-white" {
                    i class="ph ph-arrow-left" {}
                    "Back to Users"
                }
            },
        ),
        Err(error) => render_error_form(&admin_user, "Edit User", &error),
    }
}

pub async fn user_create_post(
    admin_user: AdminUser,
    State(state): State<AppState>,
    Form(form): Form<UserFormInput>,
) -> Response {
    let bootstrap_required = admin_user.is_bootstrap && admin_user_count(&state).unwrap_or_default() == 0;

    let payload = match form.to_payload(true, bootstrap_required) {
        Ok(payload) => payload,
        Err(error) => {
            return render_user_form(
                &admin_user,
                "Create User",
                true,
                None,
                &form,
                bootstrap_required,
                Some(&error),
            )
            .into_response();
        }
    };

    match create_user(&state, &payload) {
        Ok(created_user) => {
            state.record_event(
                AdminEventLevel::Info,
                format!(
                    "Administrator '{}' created user '{}'.",
                    admin_user.username, created_user.username
                ),
            );

            if bootstrap_required && created_user.adminRole {
                remove_session(&state, &admin_user.session_token);
                let mut response = Redirect::to("/admin/login").into_response();
                response
                    .headers_mut()
                    .insert(SET_COOKIE, clear_session_cookie());
                return response;
            }

            Redirect::to("/admin/users?status=user-created").into_response()
        }
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to create user '{}': {}",
                    admin_user.username,
                    form.username.trim(),
                    error
                ),
            );
            render_user_form(
                &admin_user,
                "Create User",
                true,
                None,
                &form,
                bootstrap_required,
                Some(&error),
            )
            .into_response()
        }
    }
}

pub async fn user_update_post(
    Path(id): Path<i32>,
    admin_user: AdminUser,
    State(state): State<AppState>,
    Form(form): Form<UserFormInput>,
) -> Response {
    let payload = match form.to_payload(false, false) {
        Ok(payload) => payload,
        Err(error) => {
            let title = format!("Edit User: {}", form.username.trim());
            return render_user_form(
                &admin_user,
                &title,
                false,
                Some(id),
                &form,
                false,
                Some(&error),
            )
            .into_response();
        }
    };

    match update_user(&state, id, &payload, &admin_user.username) {
        Ok(Some(updated_user)) => {
            state.record_event(
                AdminEventLevel::Info,
                format!(
                    "Administrator '{}' updated user '{}'.",
                    admin_user.username, updated_user.username
                ),
            );
            Redirect::to("/admin/users?status=user-updated").into_response()
        }
        Ok(None) => Redirect::to("/admin/users?error=user-not-found").into_response(),
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to update user id {}: {}",
                    admin_user.username, id, error
                ),
            );
            let title = format!("Edit User: {}", form.username.trim());
            render_user_form(
                &admin_user,
                &title,
                false,
                Some(id),
                &form,
                false,
                Some(&error),
            )
            .into_response()
        }
    }
}

pub async fn user_delete_post(
    Path(id): Path<i32>,
    admin_user: AdminUser,
    State(state): State<AppState>,
) -> Response {
    match delete_user(&state, id, &admin_user.username) {
        Ok(true) => {
            state.record_event(
                AdminEventLevel::Warn,
                format!(
                    "Administrator '{}' deleted user id {}.",
                    admin_user.username, id
                ),
            );
            Redirect::to("/admin/users?status=user-deleted").into_response()
        }
        Ok(false) => Redirect::to("/admin/users?error=user-not-found").into_response(),
        Err(error) => {
            state.record_event(
                AdminEventLevel::Error,
                format!(
                    "Administrator '{}' failed to delete user id {}: {}",
                    admin_user.username, id, error
                ),
            );
            Redirect::to("/admin/users?error=user-delete-failed").into_response()
        }
    }
}

impl UserFormInput {
    fn new(force_admin: bool) -> Self {
        Self {
            settings_role: Some("on".to_string()),
            stream_role: Some("on".to_string()),
            admin_role: force_admin.then_some("on".to_string()),
            ..Self::default()
        }
    }

    fn from_user(user: &User) -> Self {
        Self {
            username: user.username.clone(),
            email: user.email.clone(),
            password: String::new(),
            ldap_authenticated: user.ldapAuthenticated.then_some("on".to_string()),
            admin_role: user.adminRole.then_some("on".to_string()),
            settings_role: user.settingsRole.then_some("on".to_string()),
            stream_role: user.streamRole.then_some("on".to_string()),
            jukebox_role: user.jukeboxRole.then_some("on".to_string()),
            download_role: user.downloadRole.then_some("on".to_string()),
            upload_role: user.uploadRole.then_some("on".to_string()),
            playlist_role: user.playlistRole.then_some("on".to_string()),
            cover_art_role: user.coverArtRole.then_some("on".to_string()),
            comment_role: user.commentRole.then_some("on".to_string()),
            podcast_role: user.podcastRole.then_some("on".to_string()),
            share_role: user.shareRole.then_some("on".to_string()),
            video_conversion_role: user.videoConversionRole.then_some("on".to_string()),
        }
    }

    fn to_payload(
        &self,
        is_new: bool,
        bootstrap_requires_admin: bool,
    ) -> Result<AdminUserPayload, String> {
        let username = self.username.trim();
        if username.is_empty() {
            return Err("Username is required.".to_string());
        }

        if is_new && self.password.trim().is_empty() {
            return Err("Password is required for a new user.".to_string());
        }

        let admin_role = self.admin_role.is_some();
        if bootstrap_requires_admin && !admin_role {
            return Err("Bootstrap mode must create an administrator account first.".to_string());
        }

        Ok(AdminUserPayload {
            username: username.to_string(),
            email: self.email.trim().to_string(),
            password: self.password.clone(),
            ldap_authenticated: self.ldap_authenticated.is_some(),
            admin_role,
            settings_role: self.settings_role.is_some(),
            stream_role: self.stream_role.is_some(),
            jukebox_role: self.jukebox_role.is_some(),
            download_role: self.download_role.is_some(),
            upload_role: self.upload_role.is_some(),
            playlist_role: self.playlist_role.is_some(),
            cover_art_role: self.cover_art_role.is_some(),
            comment_role: self.comment_role.is_some(),
            podcast_role: self.podcast_role.is_some(),
            share_role: self.share_role.is_some(),
            video_conversion_role: self.video_conversion_role.is_some(),
        })
    }
}

fn render_user_form(
    admin_user: &AdminUser,
    title_text: &str,
    is_new: bool,
    user_id: Option<i32>,
    form: &UserFormInput,
    bootstrap_required: bool,
    error: Option<&str>,
) -> Markup {
    let notice = if let Some(error) = error {
        Some(PageNotice {
            tone: NoticeTone::Error,
            message: error,
        })
    } else if bootstrap_required {
        Some(PageNotice {
            tone: NoticeTone::Warn,
            message: "Bootstrap mode is active. The first account you create must keep Administrator Privileges enabled.",
        })
    } else {
        None
    };

    let form_action = if let Some(user_id) = user_id {
        format!("/admin/users/{user_id}")
    } else {
        "/admin/users".to_string()
    };

    layout(
        title_text,
        "users",
        admin_user,
        notice,
        html! {
            div class="max-w-5xl mx-auto space-y-6" {
                div class="flex items-center gap-4" {
                    a href="/admin/users" class="inline-flex items-center gap-2 rounded-lg border border-white/10 px-4 py-2 text-sm font-medium text-slate-300 transition-colors hover:bg-white/5 hover:text-white" {
                        i class="ph ph-arrow-left" {}
                        "Back to Users"
                    }
                    div {
                        h2 class="text-xl font-medium text-white" { (title_text) }
                        p class="text-sm text-slate-400 mt-1" { "Passwords are stored exactly as entered in the current prototype. Use temporary credentials only." }
                    }
                }

                form action=(form_action) method="POST" class="space-y-6" {
                    div class="grid grid-cols-1 lg:grid-cols-2 gap-6" {
                        div class="space-y-6" {
                            div class="glass-card rounded-xl p-6 border border-white/5" {
                                h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5" { "Credentials" }
                                div class="space-y-4" {
                                    (text_field("Username", "username", &form.username, "music_lover", false))
                                    (text_field("Email", "email", &form.email, "user@example.com", false))
                                    (text_field(
                                        if is_new { "Password" } else { "Password (leave blank to keep the current one)" },
                                        "password",
                                        &form.password,
                                        "••••••••",
                                        true,
                                    ))
                                }
                            }

                            div class="glass-card rounded-xl p-6 border border-white/5" {
                                h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5" { "Access Summary" }
                                div class="grid grid-cols-1 sm:grid-cols-2 gap-3" {
                                    (mini_stat("Administrator", yes_no(form.admin_role.is_some())))
                                    (mini_stat("Settings", yes_no(form.settings_role.is_some())))
                                    (mini_stat("Streaming", yes_no(form.stream_role.is_some())))
                                    (mini_stat("Uploads", yes_no(form.upload_role.is_some())))
                                    (mini_stat("Downloads", yes_no(form.download_role.is_some())))
                                    (mini_stat("LDAP", yes_no(form.ldap_authenticated.is_some())))
                                }
                            }
                        }

                        div class="glass-card rounded-xl p-6 border border-white/5" {
                            h3 class="text-sm font-semibold uppercase tracking-wider text-slate-400 mb-4 pb-3 border-b border-white/5" { "Permissions" }
                            div class="space-y-3" {
                                (toggle("Administrator Privileges", "Full access to the admin panel and user management.", "admin_role", form.admin_role.is_some(), "ph-shield-check", "amber"))
                                (toggle("Settings Access", "Can change system and playback configuration pages.", "settings_role", form.settings_role.is_some(), "ph-gear", "sky"))
                                (toggle("Stream Media", "Allows OpenSubsonic streaming requests.", "stream_role", form.stream_role.is_some(), "ph-play-circle", "emerald"))
                                (toggle("Download Files", "Allows original file downloads.", "download_role", form.download_role.is_some(), "ph-download-simple", "slate"))
                                (toggle("Upload Media", "Allows file uploads and library writes.", "upload_role", form.upload_role.is_some(), "ph-upload-simple", "slate"))
                                (toggle("Playlist Access", "Can create and edit playlists.", "playlist_role", form.playlist_role.is_some(), "ph-list-dashes", "slate"))
                                (toggle("Cover Art", "Can fetch or manage cover art.", "cover_art_role", form.cover_art_role.is_some(), "ph-image-square", "slate"))
                                (toggle("Comments", "Can add and edit comments.", "comment_role", form.comment_role.is_some(), "ph-chat-circle-text", "slate"))
                                (toggle("Podcasts", "Can access podcast endpoints.", "podcast_role", form.podcast_role.is_some(), "ph-microphone-stage", "slate"))
                                (toggle("Sharing", "Can create public share links.", "share_role", form.share_role.is_some(), "ph-share-network", "slate"))
                                (toggle("Jukebox", "Can control shared playback devices.", "jukebox_role", form.jukebox_role.is_some(), "ph-speaker-high", "slate"))
                                (toggle("Video Conversion", "Can request server-side video conversion.", "video_conversion_role", form.video_conversion_role.is_some(), "ph-film-strip", "slate"))
                                (toggle("LDAP Authenticated", "Marks this user as externally managed.", "ldap_authenticated", form.ldap_authenticated.is_some(), "ph-buildings", "slate"))
                            }
                        }
                    }

                    div class="flex items-center justify-end gap-4 pt-2" {
                        a href="/admin/users" class="px-5 py-2.5 rounded-lg text-sm font-medium text-slate-300 transition-colors hover:bg-white/5 hover:text-white" {
                            "Cancel"
                        }
                        button type="submit" class="inline-flex items-center gap-2 rounded-lg bg-primary-600 px-6 py-2.5 text-sm font-medium text-white shadow-lg shadow-primary-900/20 transition-colors hover:bg-primary-500" {
                            i class="ph ph-floppy-disk text-lg" {}
                            @if is_new { "Create User" } @else { "Save Changes" }
                        }
                    }
                }
            }
        },
    )
}

fn render_error_form(admin_user: &AdminUser, title: &str, error: &str) -> Markup {
    layout(
        title,
        "users",
        admin_user,
        Some(PageNotice {
            tone: NoticeTone::Error,
            message: "SoundSonic could not load that user from the database.",
        }),
        html! {
            div class="glass-card rounded-xl p-6 border border-white/5 text-sm text-slate-300" {
                p class="font-medium text-white mb-2" { "Database error" }
                p class="font-mono text-slate-400 break-all" { (error) }
            }
        },
    )
}

fn users_notice(
    query: &UsersPageQuery,
    is_bootstrap: bool,
    no_admins: bool,
) -> Option<(NoticeTone, &'static str)> {
    if let Some(status) = query.status.as_deref() {
        return match status {
            "user-created" => Some((NoticeTone::Info, "User created successfully.")),
            "user-updated" => Some((NoticeTone::Info, "User updated successfully.")),
            "user-deleted" => Some((NoticeTone::Info, "User deleted successfully.")),
            _ => None,
        };
    }

    if let Some(error) = query.error.as_deref() {
        return match error {
            "user-not-found" => Some((NoticeTone::Error, "That user could not be found.")),
            "user-delete-failed" => Some((NoticeTone::Error, "SoundSonic could not delete that user. Check the admin logs for details.")),
            _ => Some((NoticeTone::Error, "The requested user action failed.")),
        };
    }

    if is_bootstrap && no_admins {
        return Some((
            NoticeTone::Warn,
            "Bootstrap mode is active. Create the first administrator account, then sign back in with it.",
        ));
    }

    None
}

fn avatar_classes(is_admin: bool) -> &'static str {
    if is_admin {
        "flex h-9 w-9 items-center justify-center rounded-full bg-gradient-to-tr from-amber-500 to-amber-700 text-xs font-bold text-white shadow-lg shadow-amber-500/20"
    } else {
        "flex h-9 w-9 items-center justify-center rounded-full border border-white/10 bg-slate-800 text-xs font-bold text-slate-300"
    }
}

fn role_badges(user: &User) -> Vec<Markup> {
    let mut badges = Vec::new();
    if user.adminRole {
        badges.push(badge("Admin", "amber"));
    }
    if user.settingsRole {
        badges.push(badge("Settings", "sky"));
    }
    if user.streamRole {
        badges.push(badge("Stream", "emerald"));
    }
    if user.downloadRole {
        badges.push(badge("Download", "slate"));
    }
    if user.uploadRole {
        badges.push(badge("Upload", "slate"));
    }
    if user.playlistRole {
        badges.push(badge("Playlist", "slate"));
    }
    if user.shareRole {
        badges.push(badge("Share", "slate"));
    }
    if user.ldapAuthenticated {
        badges.push(badge("LDAP", "violet"));
    }
    if badges.is_empty() {
        badges.push(html! {
            span class="rounded border border-white/10 px-2 py-1 text-[10px] font-medium uppercase tracking-wider text-slate-500" {
                "No roles"
            }
        });
    }
    badges
}

fn badge(label: &str, tone: &str) -> Markup {
    let classes = match tone {
        "amber" => "border-amber-500/20 bg-amber-500/10 text-amber-300",
        "emerald" => "border-emerald-500/20 bg-emerald-500/10 text-emerald-300",
        "sky" => "border-sky-500/20 bg-sky-500/10 text-sky-300",
        "violet" => "border-violet-500/20 bg-violet-500/10 text-violet-300",
        _ => "border-white/10 bg-black/20 text-slate-300",
    };

    html! {
        span class=(format!("rounded border px-2 py-1 text-[10px] font-bold uppercase tracking-wider {classes}")) {
            (label)
        }
    }
}

fn text_field(label: &str, name: &str, value: &str, placeholder: &str, password: bool) -> Markup {
    html! {
        div {
            label class="block text-sm font-medium text-slate-300 mb-1.5" for=(name) { (label) }
            input
                type=(if password { "password" } else { "text" })
                name=(name)
                id=(name)
                value=(value)
                placeholder=(placeholder)
                class="w-full rounded-lg border border-white/10 bg-black/30 px-4 py-2.5 text-sm text-white placeholder-slate-500 transition-all focus:border-primary-500 focus:outline-none focus:ring-2 focus:ring-primary-500/50" {}
        }
    }
}

fn mini_stat(label: &str, value: &str) -> Markup {
    html! {
        div class="rounded-lg border border-white/5 bg-black/20 px-4 py-3" {
            p class="text-xs uppercase tracking-wider text-slate-500" { (label) }
            p class="mt-2 text-sm font-medium text-white" { (value) }
        }
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "Enabled" } else { "Disabled" }
}

fn toggle(title: &str, description: &str, name: &str, checked: bool, icon: &str, tone: &str) -> Markup {
    let accent_classes = match tone {
        "amber" => "peer-checked:bg-amber-500 peer-checked:border-amber-400",
        "sky" => "peer-checked:bg-sky-500 peer-checked:border-sky-400",
        "emerald" => "peer-checked:bg-emerald-500 peer-checked:border-emerald-400",
        _ => "peer-checked:bg-primary-500 peer-checked:border-primary-400",
    };

    html! {
        label class="flex items-start gap-4 rounded-xl border border-transparent p-3 transition-all hover:border-white/10 hover:bg-white/5" {
            div class="relative flex items-center mt-0.5" {
                input type="checkbox" name=(name) checked[checked] class="peer sr-only" {}
                div class=(format!("h-6 w-11 rounded-full border border-white/10 bg-slate-800 transition-all {accent_classes}")) {}
                div class="absolute left-[3px] top-[3px] h-[18px] w-[18px] rounded-full bg-white shadow-sm transition-all peer-checked:translate-x-[20px]" {}
            }
            div class="flex items-start gap-3" {
                i class=(format!("ph {icon} mt-0.5 text-lg text-slate-400")) {}
                div {
                    p class="text-sm font-medium text-slate-200" { (title) }
                    p class="text-xs text-slate-500 mt-1 leading-5" { (description) }
                }
            }
        }
    }
}
