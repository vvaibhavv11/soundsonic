use crate::schema::{app_settings, media_folders, user_music_folders, users};
use diesel::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = users)]
#[derive(Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub password: String,
    pub email: String,

    pub ldapAuthenticated: bool,
    pub adminRole: bool,
    pub settingsRole: bool,
    pub streamRole: bool,
    pub jukeboxRole: bool,
    pub downloadRole: bool,
    pub uploadRole: bool,
    pub playlistRole: bool,
    pub coverArtRole: bool,
    pub commentRole: bool,
    pub podcastRole: bool,
    pub shareRole: bool,
    pub videoConversionRole: bool,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = users)]
#[diesel(treat_none_as_default_value = true)]
#[derive(Serialize, Deserialize)]
pub struct NewUser {
    pub username: String,
    pub password: String,
    pub email: String,

    pub ldapAuthenticated: Option<bool>,
    pub adminRole: Option<bool>,
    pub settingsRole: Option<bool>,
    pub streamRole: Option<bool>,
    pub jukeboxRole: Option<bool>,
    pub downloadRole: Option<bool>,
    pub uploadRole: Option<bool>,
    pub playlistRole: Option<bool>,
    pub coverArtRole: Option<bool>,
    pub commentRole: Option<bool>,
    pub podcastRole: Option<bool>,
    pub shareRole: Option<bool>,
    pub videoConversionRole: Option<bool>,
}

#[derive(Debug, Clone, Queryable, Selectable, Insertable)]
#[diesel(table_name = user_music_folders)]
#[derive(Serialize, Deserialize)]
pub struct UserMusicFolder {
    pub user_id: i32,
    pub music_folder_id: i32,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = app_settings)]
#[derive(Serialize, Deserialize)]
pub struct AppSettings {
    pub id: i32,
    pub publicServerUrl: String,
    pub trustProxyHeaders: bool,
    pub allowPublicRegistration: bool,
    pub sessionTimeoutDays: i32,
    pub failedLoginThreshold: i32,
    pub lockoutDurationMinutes: i32,
    pub tempDirectory: String,
    pub artworkCacheSizeGb: f64,
    pub transcodingEnabled: bool,
    pub defaultMaxBitrate: i32,
    pub preferredTranscodeFormat: String,
    pub strictApiMode: bool,
    pub reportedApiVersion: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = media_folders)]
#[derive(Serialize, Deserialize)]
pub struct MediaFolder {
    pub id: i32,
    pub path: String,
    pub scanMode: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = media_folders)]
#[derive(Serialize, Deserialize)]
pub struct NewMediaFolder {
    pub path: String,
    pub scanMode: String,
}
