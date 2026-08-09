use crate::schema::{
    albums, app_settings, artists, bookmarks, genres, media_folders, play_queue_entries,
    play_queues, playlist_songs, playlists, share_entries, shares, songs, starred_items,
    user_music_folders, user_ratings, users,
};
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

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = artists)]
#[derive(Serialize, Deserialize)]
pub struct Artist {
    pub id: i32,
    pub name: String,
    pub sortName: String,
    pub coverArt: String,
    pub artistImageUrl: String,
    pub biography: String,
    pub musicBrainzId: String,
    pub smallImageUrl: String,
    pub mediumImageUrl: String,
    pub largeImageUrl: String,
    pub lastFmUrl: String,
    pub mediaFolderId: i32,
    pub createdAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = artists)]
#[diesel(treat_none_as_default_value = true)]
pub struct NewArtist {
    pub name: String,
    pub mediaFolderId: i32,
    pub sortName: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = albums)]
#[derive(Serialize, Deserialize)]
pub struct Album {
    pub id: i32,
    pub name: String,
    pub sortName: String,
    pub artistId: i32,
    pub artistName: String,
    pub coverArt: String,
    pub year: Option<i32>,
    pub genre: String,
    pub duration: i32,
    pub songCount: i32,
    pub playCount: i32,
    pub musicBrainzId: String,
    pub notes: String,
    pub smallImageUrl: String,
    pub mediumImageUrl: String,
    pub largeImageUrl: String,
    pub lastFmUrl: String,
    pub mediaFolderId: i32,
    pub createdAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = albums)]
#[diesel(treat_none_as_default_value = true)]
pub struct NewAlbum {
    pub name: String,
    pub artistId: i32,
    pub mediaFolderId: i32,
    pub artistName: Option<String>,
    pub year: Option<i32>,
    pub genre: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = songs)]
#[derive(Serialize, Deserialize)]
pub struct Song {
    pub id: i32,
    pub title: String,
    pub albumId: i32,
    pub artistId: i32,
    pub artistName: String,
    pub albumName: String,
    pub coverArt: String,
    pub track: Option<i32>,
    pub discNumber: Option<i32>,
    pub year: Option<i32>,
    pub genre: String,
    pub duration: i32,
    pub bitRate: i32,
    pub bitDepth: Option<i32>,
    pub samplingRate: Option<i32>,
    pub channelCount: Option<i32>,
    pub size: i32,
    pub contentType: String,
    pub suffix: String,
    pub path: String,
    pub playCount: i32,
    pub mediaFolderId: i32,
    pub createdAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = songs)]
#[diesel(treat_none_as_default_value = true)]
pub struct NewSong {
    pub title: String,
    pub albumId: i32,
    pub artistId: i32,
    pub mediaFolderId: i32,
    pub path: String,
    pub suffix: String,
    pub contentType: String,
    pub artistName: Option<String>,
    pub albumName: Option<String>,
    pub track: Option<i32>,
    pub discNumber: Option<i32>,
    pub year: Option<i32>,
    pub genre: Option<String>,
    pub duration: Option<i32>,
    pub bitRate: Option<i32>,
    pub bitDepth: Option<i32>,
    pub samplingRate: Option<i32>,
    pub channelCount: Option<i32>,
    pub size: Option<i32>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = genres)]
#[derive(Serialize, Deserialize)]
pub struct Genre {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = starred_items)]
pub struct StarredItem {
    pub id: i32,
    pub userId: i32,
    pub itemId: String,
    pub itemType: String,
    pub createdAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = starred_items)]
pub struct NewStarredItem {
    pub userId: i32,
    pub itemId: String,
    pub itemType: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = user_ratings)]
pub struct UserRating {
    pub id: i32,
    pub userId: i32,
    pub itemId: String,
    pub rating: i32,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = user_ratings)]
pub struct NewUserRating {
    pub userId: i32,
    pub itemId: String,
    pub rating: i32,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = playlists)]
#[derive(Serialize, Deserialize)]
pub struct Playlist {
    pub id: i32,
    pub name: String,
    pub comment: String,
    pub ownerId: i32,
    pub public: bool,
    pub createdAt: String,
    pub changedAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = playlists)]
#[diesel(treat_none_as_default_value = true)]
pub struct NewPlaylist {
    pub name: String,
    pub ownerId: i32,
    pub comment: Option<String>,
    pub public: Option<bool>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = playlist_songs)]
pub struct PlaylistSong {
    pub id: i32,
    pub playlistId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = playlist_songs)]
pub struct NewPlaylistSong {
    pub playlistId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = bookmarks)]
pub struct Bookmark {
    pub id: i32,
    pub userId: i32,
    pub songId: i32,
    pub position: i32,
    pub comment: String,
    pub createdAt: String,
    pub changedAt: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = bookmarks)]
pub struct NewBookmark {
    pub userId: i32,
    pub songId: i32,
    pub position: i32,
    pub comment: String,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = play_queues)]
pub struct PlayQueue {
    pub id: i32,
    pub userId: i32,
    pub currentSongId: Option<i32>,
    pub currentIndex: Option<i32>,
    pub position: i32,
    pub changedAt: String,
    pub changedBy: String,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = play_queues)]
#[diesel(treat_none_as_default_value = true)]
pub struct NewPlayQueue {
    pub userId: i32,
    pub currentSongId: Option<i32>,
    pub currentIndex: Option<i32>,
    pub position: i32,
    pub changedBy: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = play_queue_entries)]
pub struct PlayQueueEntry {
    pub id: i32,
    pub queueId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = play_queue_entries)]
pub struct NewPlayQueueEntry {
    pub queueId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = shares)]
#[derive(Serialize, Deserialize)]
pub struct Share {
    pub id: i32,
    pub userId: i32,
    pub secret: String,
    pub description: String,
    pub visitCount: i32,
    pub createdAt: String,
    pub expiresAt: Option<String>,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = shares)]
pub struct NewShare {
    pub userId: i32,
    pub secret: String,
    pub description: String,
    pub expiresAt: Option<String>,
}

#[derive(Debug, Clone, Queryable, Selectable, Identifiable)]
#[diesel(table_name = share_entries)]
pub struct ShareEntry {
    pub id: i32,
    pub shareId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}

#[derive(Debug, Clone, Insertable)]
#[diesel(table_name = share_entries)]
pub struct NewShareEntry {
    pub shareId: i32,
    pub songId: i32,
    pub sortOrder: i32,
}
