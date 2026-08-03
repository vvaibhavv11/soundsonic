use diesel::{
    ExpressionMethods, OptionalExtension, QueryDsl, QueryableByName, RunQueryDsl, sql_types::Text,
};

use crate::{
    db::models::{AppSettings, MediaFolder, NewMediaFolder, NewUser, User},
    schema::{albums, app_settings, artists, media_folders, songs, user_music_folders, users},
    state::AppState,
};

#[derive(Clone)]
pub struct AdminOverview {
    pub users: Vec<User>,
    pub total_users: usize,
    pub admin_users: usize,
    pub stream_users: usize,
    pub upload_users: usize,
    pub media_folder_count: usize,
}

#[derive(Clone)]
pub struct AdminUserPayload {
    pub username: String,
    pub email: String,
    pub password: String,
    pub ldap_authenticated: bool,
    pub admin_role: bool,
    pub settings_role: bool,
    pub stream_role: bool,
    pub jukebox_role: bool,
    pub download_role: bool,
    pub upload_role: bool,
    pub playlist_role: bool,
    pub cover_art_role: bool,
    pub comment_role: bool,
    pub podcast_role: bool,
    pub share_role: bool,
    pub video_conversion_role: bool,
}

#[derive(Clone)]
pub struct GeneralSettingsPayload {
    pub public_server_url: String,
    pub trust_proxy_headers: bool,
    pub allow_public_registration: bool,
    pub session_timeout_days: i32,
    pub failed_login_threshold: i32,
    pub lockout_duration_minutes: i32,
    pub temp_directory: String,
    pub artwork_cache_size_gb: f64,
}

#[derive(Clone)]
pub struct PlaybackSettingsPayload {
    pub transcoding_enabled: bool,
    pub default_max_bitrate: i32,
    pub preferred_transcode_format: String,
    pub strict_api_mode: bool,
    pub reported_api_version: String,
}

#[derive(QueryableByName)]
struct SqliteVersionRow {
    #[diesel(sql_type = Text)]
    version: String,
}

pub fn admin_overview(state: &AppState) -> Result<AdminOverview, String> {
    let users = list_users(state)?;

    Ok(AdminOverview {
        total_users: users.len(),
        admin_users: users.iter().filter(|user| user.adminRole).count(),
        stream_users: users.iter().filter(|user| user.streamRole).count(),
        upload_users: users.iter().filter(|user| user.uploadRole).count(),
        media_folder_count: list_media_folders(state)?.len(),
        users,
    })
}

pub fn list_users(state: &AppState) -> Result<Vec<User>, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    users::table
        .order((users::adminRole.desc(), users::username.asc()))
        .load::<User>(conn)
        .map_err(|error| format!("failed to load users: {error}"))
}

pub fn get_user(state: &AppState, user_id: i32) -> Result<Option<User>, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    users::table
        .filter(users::id.eq(user_id))
        .first::<User>(conn)
        .optional()
        .map_err(|error| format!("failed to load user: {error}"))
}

pub fn admin_user_count(state: &AppState) -> Result<i64, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    users::table
        .filter(users::adminRole.eq(true))
        .count()
        .get_result::<i64>(conn)
        .map_err(|error| format!("failed to count administrator accounts: {error}"))
}

pub fn authenticate_admin_credentials(
    state: &AppState,
    username: &str,
    password: &str,
) -> Result<Option<User>, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    users::table
        .filter(users::username.eq(username))
        .filter(users::password.eq(password))
        .filter(users::adminRole.eq(true))
        .first::<User>(conn)
        .optional()
        .map_err(|error| format!("failed to authenticate admin user: {error}"))
}

pub fn create_user(state: &AppState, payload: &AdminUserPayload) -> Result<User, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    ensure_unique_user_fields(conn, None, &payload.username, &payload.email)?;

    let new_user = NewUser {
        username: payload.username.clone(),
        password: payload.password.clone(),
        email: normalized_email(&payload.username, &payload.email),
        ldapAuthenticated: Some(payload.ldap_authenticated),
        adminRole: Some(payload.admin_role),
        settingsRole: Some(payload.settings_role),
        streamRole: Some(payload.stream_role),
        jukeboxRole: Some(payload.jukebox_role),
        downloadRole: Some(payload.download_role),
        uploadRole: Some(payload.upload_role),
        playlistRole: Some(payload.playlist_role),
        coverArtRole: Some(payload.cover_art_role),
        commentRole: Some(payload.comment_role),
        podcastRole: Some(payload.podcast_role),
        shareRole: Some(payload.share_role),
        videoConversionRole: Some(payload.video_conversion_role),
    };

    diesel::insert_into(users::table)
        .values(new_user)
        .execute(conn)
        .map_err(|error| format!("failed to create user: {error}"))?;

    users::table
        .filter(users::username.eq(&payload.username))
        .first::<User>(conn)
        .map_err(|error| format!("failed to load created user: {error}"))
}

pub fn update_user(
    state: &AppState,
    user_id: i32,
    payload: &AdminUserPayload,
    actor_username: &str,
) -> Result<Option<User>, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    let Some(existing_user) = users::table
        .filter(users::id.eq(user_id))
        .first::<User>(conn)
        .optional()
        .map_err(|error| format!("failed to load user: {error}"))?
    else {
        return Ok(None);
    };

    if existing_user.username == actor_username && payload.username != existing_user.username {
        return Err(
            "Rename the current administrator account after signing in with a different admin."
                .to_string(),
        );
    }

    if existing_user.username == actor_username && !payload.admin_role {
        return Err(
            "The currently signed-in administrator cannot remove their own admin access."
                .to_string(),
        );
    }

    if existing_user.adminRole && !payload.admin_role && admin_user_count(state)? <= 1 {
        return Err("SoundSonic needs at least one administrator account.".to_string());
    }

    ensure_unique_user_fields(conn, Some(user_id), &payload.username, &payload.email)?;

    let password = if payload.password.is_empty() {
        existing_user.password
    } else {
        payload.password.clone()
    };

    diesel::update(users::table.filter(users::id.eq(user_id)))
        .set((
            users::username.eq(&payload.username),
            users::email.eq(normalized_email(&payload.username, &payload.email)),
            users::password.eq(password),
            users::ldapAuthenticated.eq(payload.ldap_authenticated),
            users::adminRole.eq(payload.admin_role),
            users::settingsRole.eq(payload.settings_role),
            users::streamRole.eq(payload.stream_role),
            users::jukeboxRole.eq(payload.jukebox_role),
            users::downloadRole.eq(payload.download_role),
            users::uploadRole.eq(payload.upload_role),
            users::playlistRole.eq(payload.playlist_role),
            users::coverArtRole.eq(payload.cover_art_role),
            users::commentRole.eq(payload.comment_role),
            users::podcastRole.eq(payload.podcast_role),
            users::shareRole.eq(payload.share_role),
            users::videoConversionRole.eq(payload.video_conversion_role),
        ))
        .execute(conn)
        .map_err(|error| format!("failed to update user: {error}"))?;

    users::table
        .filter(users::id.eq(user_id))
        .first::<User>(conn)
        .optional()
        .map_err(|error| format!("failed to load updated user: {error}"))
}

pub fn delete_user(state: &AppState, user_id: i32, actor_username: &str) -> Result<bool, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    let Some(user) = users::table
        .filter(users::id.eq(user_id))
        .first::<User>(conn)
        .optional()
        .map_err(|error| format!("failed to load user: {error}"))?
    else {
        return Ok(false);
    };

    if user.username == actor_username {
        return Err(
            "Delete the current administrator account after signing in with a different admin."
                .to_string(),
        );
    }

    if user.adminRole && admin_user_count(state)? <= 1 {
        return Err("SoundSonic needs at least one administrator account.".to_string());
    }

    diesel::delete(users::table.filter(users::id.eq(user_id)))
        .execute(conn)
        .map(|rows| rows > 0)
        .map_err(|error| format!("failed to delete user: {error}"))
}

pub fn music_folder_assignment_count(state: &AppState) -> Result<i64, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    user_music_folders::table
        .count()
        .get_result::<i64>(conn)
        .map_err(|error| format!("failed to count music folder assignments: {error}"))
}

pub struct LibraryStats {
    pub total_songs: i64,
    pub total_albums: i64,
    pub total_artists: i64,
}

pub fn library_stats(state: &AppState) -> Result<LibraryStats, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    let total_songs = songs::table
        .count()
        .get_result::<i64>(conn)
        .map_err(|e| e.to_string())?;
    let total_albums = albums::table
        .count()
        .get_result::<i64>(conn)
        .map_err(|e| e.to_string())?;
    let total_artists = artists::table
        .count()
        .get_result::<i64>(conn)
        .map_err(|e| e.to_string())?;

    Ok(LibraryStats {
        total_songs,
        total_albums,
        total_artists,
    })
}

pub fn list_media_folders(state: &AppState) -> Result<Vec<MediaFolder>, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    media_folders::table
        .order(media_folders::path.asc())
        .load::<MediaFolder>(conn)
        .map_err(|error| format!("failed to load media folders: {error}"))
}

pub fn create_media_folder(
    state: &AppState,
    path: &str,
    scan_mode: &str,
) -> Result<MediaFolder, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("Folder path is required.".to_string());
    }

    if !matches!(scan_mode, "scheduled" | "watch") {
        return Err("Scan mode must be either 'scheduled' or 'watch'.".to_string());
    }

    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    let existing_count = media_folders::table
        .filter(media_folders::path.eq(path))
        .count()
        .get_result::<i64>(conn)
        .map_err(|error| format!("failed to validate media folder path: {error}"))?;
    if existing_count > 0 {
        return Err("That media folder path is already registered.".to_string());
    }

    diesel::insert_into(media_folders::table)
        .values(NewMediaFolder {
            path: path.to_string(),
            scanMode: scan_mode.to_string(),
        })
        .execute(conn)
        .map_err(|error| format!("failed to create media folder: {error}"))?;

    media_folders::table
        .filter(media_folders::path.eq(path))
        .first::<MediaFolder>(conn)
        .map_err(|error| format!("failed to load created media folder: {error}"))
}

pub fn delete_media_folder(state: &AppState, folder_id: i32) -> Result<bool, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    diesel::delete(media_folders::table.filter(media_folders::id.eq(folder_id)))
        .execute(conn)
        .map(|rows| rows > 0)
        .map_err(|error| format!("failed to delete media folder: {error}"))
}

pub fn get_app_settings(state: &AppState) -> Result<AppSettings, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    app_settings::table
        .filter(app_settings::id.eq(1))
        .first::<AppSettings>(conn)
        .map_err(|error| format!("failed to load app settings: {error}"))
}

pub fn update_general_settings(
    state: &AppState,
    payload: &GeneralSettingsPayload,
) -> Result<AppSettings, String> {
    if payload.session_timeout_days <= 0 {
        return Err("Session timeout must be greater than zero.".to_string());
    }
    if payload.failed_login_threshold <= 0 {
        return Err("Failed login threshold must be greater than zero.".to_string());
    }
    if payload.lockout_duration_minutes <= 0 {
        return Err("Lockout duration must be greater than zero.".to_string());
    }
    if payload.temp_directory.trim().is_empty() {
        return Err("Temp directory is required.".to_string());
    }
    if payload.artwork_cache_size_gb <= 0.0 {
        return Err("Artwork cache size must be greater than zero.".to_string());
    }

    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    diesel::update(app_settings::table.filter(app_settings::id.eq(1)))
        .set((
            app_settings::publicServerUrl.eq(payload.public_server_url.trim()),
            app_settings::trustProxyHeaders.eq(payload.trust_proxy_headers),
            app_settings::allowPublicRegistration.eq(payload.allow_public_registration),
            app_settings::sessionTimeoutDays.eq(payload.session_timeout_days),
            app_settings::failedLoginThreshold.eq(payload.failed_login_threshold),
            app_settings::lockoutDurationMinutes.eq(payload.lockout_duration_minutes),
            app_settings::tempDirectory.eq(payload.temp_directory.trim()),
            app_settings::artworkCacheSizeGb.eq(payload.artwork_cache_size_gb),
        ))
        .execute(conn)
        .map_err(|error| format!("failed to update general settings: {error}"))?;

    get_app_settings(state)
}

pub fn update_playback_settings(
    state: &AppState,
    payload: &PlaybackSettingsPayload,
) -> Result<AppSettings, String> {
    if payload.default_max_bitrate < 0 {
        return Err("Default max bitrate cannot be negative.".to_string());
    }
    if !matches!(
        payload.preferred_transcode_format.as_str(),
        "mp3" | "opus" | "aac"
    ) {
        return Err("Preferred transcode format must be mp3, opus, or aac.".to_string());
    }
    if !matches!(
        payload.reported_api_version.as_str(),
        "1.16.1" | "1.15.0" | "1.13.0"
    ) {
        return Err("Reported API version must be one of the supported values.".to_string());
    }

    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    diesel::update(app_settings::table.filter(app_settings::id.eq(1)))
        .set((
            app_settings::transcodingEnabled.eq(payload.transcoding_enabled),
            app_settings::defaultMaxBitrate.eq(payload.default_max_bitrate),
            app_settings::preferredTranscodeFormat.eq(payload.preferred_transcode_format.trim()),
            app_settings::strictApiMode.eq(payload.strict_api_mode),
            app_settings::reportedApiVersion.eq(payload.reported_api_version.trim()),
        ))
        .execute(conn)
        .map_err(|error| format!("failed to update playback settings: {error}"))?;

    get_app_settings(state)
}

pub fn sqlite_version(state: &AppState) -> Result<String, String> {
    let conn = &mut state
        .pool
        .get()
        .map_err(|error| format!("failed to get database connection: {error}"))?;

    diesel::sql_query("SELECT sqlite_version() AS version")
        .get_result::<SqliteVersionRow>(conn)
        .map(|row| row.version)
        .map_err(|error| format!("failed to read sqlite version: {error}"))
}

fn normalized_email(username: &str, email: &str) -> String {
    let email = email.trim();
    if email.is_empty() {
        format!("{}@local", username.trim())
    } else {
        email.to_string()
    }
}

fn ensure_unique_user_fields(
    conn: &mut diesel::SqliteConnection,
    current_user_id: Option<i32>,
    username: &str,
    email: &str,
) -> Result<(), String> {
    let mut username_query = users::table
        .into_boxed()
        .filter(users::username.eq(username));
    if let Some(current_user_id) = current_user_id {
        username_query = username_query.filter(users::id.ne(current_user_id));
    }
    let username_conflicts = username_query
        .count()
        .get_result::<i64>(conn)
        .map_err(|error| format!("failed to validate username uniqueness: {error}"))?;
    if username_conflicts > 0 {
        return Err("That username already exists.".to_string());
    }

    let email = normalized_email(username, email);
    let mut email_query = users::table.into_boxed().filter(users::email.eq(email));
    if let Some(current_user_id) = current_user_id {
        email_query = email_query.filter(users::id.ne(current_user_id));
    }
    let email_conflicts = email_query
        .count()
        .get_result::<i64>(conn)
        .map_err(|error| format!("failed to validate email uniqueness: {error}"))?;
    if email_conflicts > 0 {
        return Err("That email address is already in use.".to_string());
    }

    Ok(())
}
