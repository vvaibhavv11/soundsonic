#![cfg(test)]

use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU32, Ordering},
};

use axum::{
    Router,
    body::Body,
    http::{HeaderMap, Request, StatusCode, header},
};
use diesel::{
    SqliteConnection,
    prelude::*,
    r2d2::{ConnectionManager, Pool},
};
use diesel_migrations::MigrationHarness;
use serde_json::Value;
use tower::ServiceExt;

use crate::db::models::{NewAlbum, NewArtist, NewMediaFolder, NewSong, NewUser};
use crate::routes::annotation_router::annotation_routes;
use crate::routes::bookmark_router::bookmark_routes;
use crate::routes::browsing_router::browsing_routes;
use crate::routes::lists_router::lists_routes;
use crate::routes::media_retrieval_router::media_retrieval_routes;
use crate::routes::playlist_router::playlist_routes;
use crate::routes::scanning_router::scanning_routes;
use crate::routes::search_router::search_routes;
use crate::routes::sharing_router::{share_page_route, sharing_routes};
use crate::routes::system_router::system_routers;
use crate::routes::user_management_router::user_management_routs;
use crate::schema::{albums, artists, media_folders, songs, users};
use crate::state::AppState;
use crate::types::subsonic_id::SubsonicId;

static DB_COUNTER: AtomicU32 = AtomicU32::new(0);

/// Minimal 1x1 RGBA PNG used as cover-art fixture.
const PNG_1PX: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4,
    0x89, 0x00, 0x00, 0x00, 0x0C, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9C, 0x63, 0x60, 0x60, 0x60, 0x00,
    0x00, 0x00, 0x04, 0x00, 0x01, 0xF6, 0x17, 0x38, 0x55, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E,
    0x44, 0xAE, 0x42, 0x60, 0x82,
];

pub const LYRICS_VALUE: &str = "First line of lyrics\nSecond line of lyrics";

#[derive(Clone, Debug)]
pub struct Creds {
    pub username: String,
    pub password: String,
}

pub struct TestApp {
    pub app: Router,
    pub state: AppState,
    pub admin: Creds,
    pub user: Creds,
    pub fixture_dir: PathBuf,
}

/// Builds a fresh server with its own temp-file database and seeded catalog.
///
/// `seed_music` controls whether artists/albums/songs and on-disk fixture
/// media files are created. All tests are fully isolated (unique DB + fixture
/// dirs), so they can run in parallel.
pub async fn setup(seed_music: bool) -> TestApp {
    let id = DB_COUNTER.fetch_add(1, Ordering::SeqCst);
    let name = format!("soundsonic_test_{}_{}", std::process::id(), id);
    let db_path = std::env::temp_dir().join(format!("{name}.db"));
    let _ = std::fs::remove_file(&db_path);

    let manager = ConnectionManager::<SqliteConnection>::new(db_path.to_str().unwrap());
    let pool = Pool::builder().build(manager).expect("migration pool");
    {
        let mut conn = pool.get().expect("migration connection");
        conn.run_pending_migrations(crate::MIGRATIONS)
            .expect("run migrations");
    }
    drop(pool);

    let state = AppState::new(db_path.to_str().unwrap(), "0.0.0.0:0").expect("app state");

    let admin = Creds {
        username: "admin".into(),
        password: "adminpass".into(),
    };
    let user = Creds {
        username: "bob".into(),
        password: "bobpass".into(),
    };

    let fixture_dir = std::env::temp_dir().join(format!("{name}_media"));
    let empty_dir = std::env::temp_dir().join(format!("{name}_empty"));
    std::fs::create_dir_all(&fixture_dir).unwrap();
    std::fs::create_dir_all(&empty_dir).unwrap();

    let mut conn = state.pool.get().expect("seed connection");

    diesel::insert_into(users::table)
        .values(NewUser {
            username: admin.username.clone(),
            password: admin.password.clone(),
            email: "admin@example.com".into(),
            ldapAuthenticated: Some(false),
            adminRole: Some(true),
            settingsRole: Some(true),
            streamRole: Some(true),
            jukeboxRole: None,
            downloadRole: Some(true),
            uploadRole: None,
            playlistRole: Some(true),
            coverArtRole: None,
            commentRole: Some(true),
            podcastRole: None,
            shareRole: None,
            videoConversionRole: None,
        })
        .execute(&mut conn)
        .unwrap();

    diesel::insert_into(users::table)
        .values(NewUser {
            username: user.username.clone(),
            password: user.password.clone(),
            email: "bob@example.com".into(),
            ldapAuthenticated: Some(false),
            adminRole: Some(false),
            settingsRole: Some(false),
            streamRole: Some(true),
            jukeboxRole: None,
            downloadRole: Some(true),
            uploadRole: None,
            playlistRole: Some(true),
            coverArtRole: None,
            commentRole: Some(true),
            podcastRole: None,
            shareRole: None,
            videoConversionRole: None,
        })
        .execute(&mut conn)
        .unwrap();

    let folder_path = if seed_music {
        fixture_dir.clone()
    } else {
        empty_dir.clone()
    };
    diesel::insert_into(media_folders::table)
        .values(NewMediaFolder {
            path: folder_path.to_string_lossy().to_string(),
            scanMode: "scheduled".into(),
        })
        .execute(&mut conn)
        .unwrap();

    if seed_music {
        write_wav(&fixture_dir.join("song_1.wav"));
        write_wav(&fixture_dir.join("song_2.wav"));
        write_wav(&fixture_dir.join("song_3.wav"));
        std::fs::write(fixture_dir.join("cover.png"), PNG_1PX).unwrap();
        write_lrc(&fixture_dir.join("song_1.lrc"));

        diesel::insert_into(artists::table)
            .values(NewArtist {
                name: "Test Artist".into(),
                mediaFolderId: 1,
                sortName: None,
            })
            .execute(&mut conn)
            .unwrap();

        diesel::insert_into(albums::table)
            .values(NewAlbum {
                name: "Test Album".into(),
                artistId: 1,
                mediaFolderId: 1,
                artistName: Some("Test Artist".into()),
                year: Some(2020),
                genre: Some("Rock".into()),
            })
            .execute(&mut conn)
            .unwrap();

        let specs: &[(&str, &str, i32, Option<i32>, &str, i32, i32)] = &[
            ("Song One", "song_1.wav", 1, Some(2020), "Rock", 180, 128),
            ("Song Two", "song_2.wav", 2, Some(2021), "Rock", 200, 192),
            ("Song Three", "song_3.wav", 3, Some(2022), "Jazz", 220, 320),
        ];

        for (title, fname, track, year, genre, duration, bit_rate) in specs {
            let path = fixture_dir.join(fname);
            let size = std::fs::metadata(&path).unwrap().len() as i32;
            diesel::insert_into(songs::table)
                .values(NewSong {
                    title: title.to_string(),
                    albumId: 1,
                    artistId: 1,
                    mediaFolderId: 1,
                    path: path.to_string_lossy().to_string(),
                    suffix: "wav".into(),
                    contentType: "audio/wav".into(),
                    artistName: Some("Test Artist".into()),
                    albumName: Some("Test Album".into()),
                    track: Some(*track),
                    discNumber: None,
                    year: *year,
                    genre: Some(genre.to_string()),
                    duration: Some(*duration),
                    bitRate: Some(*bit_rate),
                    bitDepth: None,
                    samplingRate: None,
                    channelCount: None,
                    size: Some(size),
                })
                .execute(&mut conn)
                .unwrap();
        }
    }

    let app = build_app(state.clone());

    TestApp {
        app,
        state,
        admin,
        user,
        fixture_dir,
    }
}

/// Mirrors the `/rest` assembly in `main.rs`.
pub fn build_app(state: AppState) -> Router {
    Router::new()
        .nest(
            "/rest",
            system_routers()
                .merge(user_management_routs())
                .merge(browsing_routes())
                .merge(media_retrieval_routes())
                .merge(scanning_routes())
                .merge(search_routes())
                .merge(lists_routes())
                .merge(annotation_routes())
                .merge(playlist_routes())
                .merge(bookmark_routes())
                .merge(sharing_routes()),
        )
        .merge(share_page_route())
        .with_state(state)
}

pub fn song_id(id: i32) -> String {
    SubsonicId::Song(id).encode()
}

pub fn album_id(id: i32) -> String {
    SubsonicId::Album(id).encode()
}

pub fn artist_id(id: i32) -> String {
    SubsonicId::Artist(id).encode()
}

/// Builds a `/rest/<endpoint>` URI with valid token auth for `creds`.
pub fn auth_uri(endpoint: &str, creds: &Creds, extra: &str) -> String {
    let salt = "test-salt";
    let token = format!("{:x}", md5::compute(format!("{}{}", creds.password, salt)));
    let mut uri = format!(
        "/rest/{endpoint}?u={}&t={token}&s={salt}&v=1.16.1&c=test&f=json",
        creds.username
    );
    if !extra.is_empty() {
        uri.push('&');
        uri.push_str(extra);
    }
    uri
}

pub async fn get_json(app: &Router, uri: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("oneshot request");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .expect("read body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

pub async fn get_bytes(app: &Router, uri: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let response = app
        .clone()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .expect("oneshot request");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = axum::body::to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .expect("read body")
        .to_vec();
    (status, headers, bytes)
}

pub async fn post_form(app: &Router, uri: &str, form: &str) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(form.to_string()))
                .unwrap(),
        )
        .await
        .expect("oneshot request");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 16 * 1024 * 1024)
        .await
        .expect("read body");
    let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, json)
}

pub fn status_of(json: &Value) -> String {
    json["subsonic-response"]["status"]
        .as_str()
        .unwrap_or("")
        .to_string()
}

pub fn error_code(json: &Value) -> i64 {
    json["subsonic-response"]["error"]["code"]
        .as_i64()
        .unwrap_or(-1)
}

/// Writes a small but valid 16-bit PCM mono WAV file.
fn write_wav(path: &Path) {
    let sample_rate = 8000u32;
    let samples = sample_rate * 300 / 1000;
    let data_len = samples * 2;

    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    for i in 0..samples {
        let v = ((i as f32 * 0.5).sin() * 8000.0) as i16;
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, bytes).unwrap();
}

/// Writes a timed-LRC sidecar next to a song fixture (the external-lyrics
/// fallback path used by `getLyrics`/`getLyricsBySongId`).
fn write_lrc(path: &Path) {
    std::fs::write(
        path,
        "[ti:Song One]\n[00:01.00]First line of lyrics\n[00:05.00]Second line of lyrics\n",
    )
    .unwrap();
}
