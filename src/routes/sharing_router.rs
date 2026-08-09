use std::sync::atomic::{AtomicU64, Ordering};

use axum::{
    Json, Router,
    extract::{Query, RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::Html,
    routing::get,
};
use chrono::Utc;
use diesel::prelude::*;
use maud::{DOCTYPE, html};
use serde::Deserialize;

use crate::db::models::{NewShare, NewShareEntry, Share as ShareRow, Song};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{albums, app_settings, share_entries, shares, songs, users};
use crate::state::AppState;
use crate::types::browsing::{Child, Share as SharePayload, SharesBody, SharesContent};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

static SECRET_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn sharing_routes() -> Router<AppState> {
    Router::new()
        .open_route("/createShare", get(create_share).post(create_share))
        .open_route("/getShares", get(get_shares).post(get_shares))
        .open_route("/updateShare", get(update_share).post(update_share))
        .open_route("/deleteShare", get(delete_share).post(delete_share))
}

pub fn share_page_route() -> Router<AppState> {
    Router::new().route("/share.php", get(share_page))
}

fn ok_empty() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_response()),
    )
}

fn error(
    code: OpenSubsonicErrorCode,
    status: StatusCode,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        status,
        Json(OpenSubSonicResponses::open_subsonic_response_error(code)),
    )
}

fn not_found() -> (StatusCode, Json<OpenSubSonicResponses>) {
    error(OpenSubsonicErrorCode::NotFound, StatusCode::NOT_FOUND)
}

fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Parses a raw query string into (key, value) pairs, URL-decoded. Used by
/// `createShare` because `id` is a repeatable parameter and axum's `Query`
/// extractor (serde_urlencoded) cannot deserialize duplicate keys into a
/// `Vec`.
fn parse_raw_query(raw: Option<&str>) -> Vec<(String, String)> {
    fn url_decode(s: &str) -> String {
        let s = s.replace('+', " ");
        let mut bytes = Vec::new();
        let mut chars = s.bytes();
        while let Some(b) = chars.next() {
            if b == b'%' {
                let h1 = chars.next();
                let h2 = chars.next();
                if let (Some(h1), Some(h2)) = (h1, h2) {
                    let hex_str = format!("{}{}", h1 as char, h2 as char);
                    if let Ok(val) = u8::from_str_radix(&hex_str, 16) {
                        bytes.push(val);
                        continue;
                    }
                }
            }
            bytes.push(b);
        }
        String::from_utf8_lossy(&bytes).to_string()
    }

    let mut result = Vec::new();
    if let Some(query) = raw {
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let mut parts = pair.splitn(2, '=');
            let key = parts.next().unwrap_or("");
            let val = parts.next().unwrap_or("");
            result.push((url_decode(key), url_decode(val)));
        }
    }
    result
}

fn raw_param<'a>(params: &'a [(String, String)], key: &str) -> Option<&'a str> {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}

fn lookup_user_id(conn: &mut SqliteConnection, username: &str) -> Option<i32> {
    users::table
        .select(users::id)
        .filter(users::username.eq(username))
        .first(conn)
        .ok()
}

fn load_user(conn: &mut SqliteConnection, username: &str) -> Option<crate::db::models::User> {
    users::table
        .filter(users::username.eq(username))
        .first(conn)
        .ok()
}

fn song_to_child(song: &Song) -> Child {
    Child {
        id: SubsonicId::Song(song.id).encode(),
        parent: Some(SubsonicId::Album(song.albumId).encode()),
        is_dir: false,
        title: song.title.clone(),
        album: Some(song.albumName.clone()),
        artist: Some(song.artistName.clone()),
        track: song.track,
        year: song.year,
        genre: if song.genre.is_empty() {
            None
        } else {
            Some(song.genre.clone())
        },
        cover_art: if song.coverArt.is_empty() {
            None
        } else {
            Some(song.coverArt.clone())
        },
        size: Some(song.size as i64),
        content_type: if song.contentType.is_empty() {
            None
        } else {
            Some(song.contentType.clone())
        },
        suffix: if song.suffix.is_empty() {
            None
        } else {
            Some(song.suffix.clone())
        },
        duration: Some(song.duration),
        bit_rate: Some(song.bitRate),
        bit_depth: song.bitDepth,
        sampling_rate: song.samplingRate,
        channel_count: song.channelCount,
        path: if song.path.is_empty() {
            None
        } else {
            Some(song.path.clone())
        },
        is_video: Some(false),
        media_type: Some("music".to_string()),
        album_id: Some(SubsonicId::Album(song.albumId).encode()),
        artist_id: Some(SubsonicId::Artist(song.artistId).encode()),
        play_count: Some(song.playCount as i64),
        disc_number: song.discNumber,
        created: Some(song.createdAt.clone()),
        bookmark_position: None,
    }
}

/// Generates a share `secret`: an md5 digest over high-entropy inputs
/// (process-lifetime counter + wall-clock nanos + owner), hex-encoded.
fn generate_secret(username: &str) -> String {
    let counter = SECRET_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!(
        "{:x}",
        md5::compute(format!("{nanos}-{counter}-{username}-soundsonic-share"))
    )
}

/// Resolves the external base URL for share links: `publicServerUrl` setting
/// if configured, otherwise `http://<Host header>`.
fn share_base_url(conn: &mut SqliteConnection, host: Option<&str>) -> String {
    let configured: Option<String> = app_settings::table
        .filter(app_settings::id.eq(1))
        .select(app_settings::publicServerUrl)
        .first(conn)
        .ok();
    if let Some(url) = configured {
        if !url.trim().is_empty() {
            return url.trim_end_matches('/').to_string();
        }
    }
    match host {
        Some(host) => format!("http://{host}"),
        None => "http://localhost:3311".to_string(),
    }
}

/// Resolves repeatable `id` params into concrete song IDs. Song IDs are used
/// directly; album IDs expand to all of the album's songs (track order).
fn resolve_share_song_ids(conn: &mut SqliteConnection, ids: &[String]) -> Result<Vec<i32>, ()> {
    let mut song_ids: Vec<i32> = Vec::new();
    for id in ids {
        match SubsonicId::decode(id) {
            Some(SubsonicId::Song(song_id)) => {
                let exists: bool = songs::table
                    .filter(songs::id.eq(song_id))
                    .select(songs::id)
                    .first::<i32>(conn)
                    .optional()
                    .ok()
                    .flatten()
                    .is_some();
                if !exists {
                    return Err(());
                }
                song_ids.push(song_id);
            }
            Some(SubsonicId::Album(album_id)) => {
                let album_exists: bool = albums::table
                    .filter(albums::id.eq(album_id))
                    .select(albums::id)
                    .first::<i32>(conn)
                    .optional()
                    .ok()
                    .flatten()
                    .is_some();
                if !album_exists {
                    return Err(());
                }
                let mut album_songs: Vec<i32> = songs::table
                    .filter(songs::albumId.eq(album_id))
                    .order((songs::discNumber.asc(), songs::track.asc(), songs::id.asc()))
                    .select(songs::id)
                    .load(conn)
                    .unwrap_or_default();
                song_ids.append(&mut album_songs);
            }
            _ => return Err(()),
        }
    }
    Ok(song_ids)
}

fn share_payload(conn: &mut SqliteConnection, share: &ShareRow, base: &str) -> SharePayload {
    let songs: Vec<Song> = share_entries::table
        .inner_join(songs::table.on(songs::id.eq(share_entries::songId)))
        .filter(share_entries::shareId.eq(share.id))
        .order(share_entries::sortOrder.asc())
        .select(songs::all_columns)
        .load(conn)
        .unwrap_or_default();
    SharePayload {
        id: share.id.to_string(),
        url: format!("{base}/share.php?id={}&secret={}", share.id, share.secret),
        description: share.description.clone(),
        username: users::table
            .select(users::username)
            .filter(users::id.eq(share.userId))
            .first(conn)
            .unwrap_or_default(),
        created: share.createdAt.clone(),
        visit_count: share.visitCount as i64,
        entry: songs.iter().map(song_to_child).collect(),
    }
}

fn load_share_payloads(
    conn: &mut SqliteConnection,
    rows: Vec<ShareRow>,
    base: &str,
) -> Vec<SharePayload> {
    rows.iter()
        .map(|share| share_payload(conn, share, base))
        .collect()
}

#[derive(Deserialize)]
struct SharePageQuery {
    id: String,
    secret: String,
}

async fn create_share(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
    headers: HeaderMap,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_row) = load_user(conn, &user.username) else {
        return not_found();
    };
    if !user_row.adminRole && !user_row.shareRole {
        return error(OpenSubsonicErrorCode::NotAuthorized, StatusCode::FORBIDDEN);
    }

    let params = parse_raw_query(raw_query.as_deref());
    let ids: Vec<String> = params
        .iter()
        .filter(|(k, _)| k == "id")
        .map(|(_, v)| v.clone())
        .collect();
    if ids.is_empty() {
        return error(
            OpenSubsonicErrorCode::MissingParameter,
            StatusCode::BAD_REQUEST,
        );
    }
    let description = raw_param(&params, "description").unwrap_or("").to_string();
    let expires_at: Option<String> = raw_param(&params, "expires").and_then(|v| {
        v.parse::<i64>().ok().and_then(|ms| {
            if ms == 0 {
                None
            } else {
                chrono::DateTime::from_timestamp_millis(ms)
                    .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
            }
        })
    });

    let song_ids = match resolve_share_song_ids(conn, &ids) {
        Ok(ids) => ids,
        Err(()) => return not_found(),
    };

    let secret = generate_secret(&user.username);
    let base = share_base_url(conn, headers.get("host").and_then(|h| h.to_str().ok()));

    let share_id: i32 = diesel::insert_into(shares::table)
        .values(NewShare {
            userId: user_row.id,
            secret: secret.clone(),
            description: description.clone(),
            expiresAt: expires_at,
        })
        .returning(shares::id)
        .get_result(conn)
        .unwrap_or_default();

    for (sort_order, song_id) in song_ids.iter().enumerate() {
        diesel::insert_into(share_entries::table)
            .values(NewShareEntry {
                shareId: share_id,
                songId: *song_id,
                sortOrder: sort_order as i32,
            })
            .execute(conn)
            .ok();
    }

    let row = shares::table
        .filter(shares::id.eq(share_id))
        .first::<ShareRow>(conn)
        .unwrap_or(ShareRow {
            id: share_id,
            userId: user_row.id,
            secret,
            description: description.clone(),
            visitCount: 0,
            createdAt: now_iso(),
            expiresAt: None,
        });

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::shares_response(SharesBody {
            shares: SharesContent {
                share: vec![share_payload(conn, &row, &base)],
            },
        })),
    )
}

async fn get_shares(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    headers: HeaderMap,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_row) = load_user(conn, &user.username) else {
        return not_found();
    };

    let rows: Vec<ShareRow> = if user_row.adminRole {
        shares::table
            .order(shares::id.asc())
            .load(conn)
            .unwrap_or_default()
    } else {
        shares::table
            .filter(shares::userId.eq(user_row.id))
            .order(shares::id.asc())
            .load(conn)
            .unwrap_or_default()
    };

    let base = share_base_url(conn, headers.get("host").and_then(|h| h.to_str().ok()));

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::shares_response(SharesBody {
            shares: SharesContent {
                share: load_share_payloads(conn, rows, &base),
            },
        })),
    )
}

#[derive(Deserialize)]
struct UpdateShareQuery {
    id: String,
    description: Option<String>,
    expires: Option<String>,
}

async fn update_share(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<UpdateShareQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Ok(share_id) = query.id.parse::<i32>() else {
        return not_found();
    };

    let Some(user_row) = load_user(conn, &user.username) else {
        return not_found();
    };

    let Some(existing) = shares::table
        .filter(shares::id.eq(share_id))
        .first::<ShareRow>(conn)
        .optional()
        .ok()
        .flatten()
    else {
        return not_found();
    };
    if existing.userId != user_row.id && !user_row.adminRole {
        return not_found();
    }

    if let Some(description) = &query.description {
        diesel::update(shares::table.filter(shares::id.eq(share_id)))
            .set(shares::description.eq(description))
            .execute(conn)
            .ok();
    }
    if let Some(expires) = &query.expires {
        if let Ok(ms) = expires.parse::<i64>() {
            let value: Option<String> = if ms == 0 {
                None
            } else {
                chrono::DateTime::from_timestamp_millis(ms)
                    .map(|dt| dt.format("%Y-%m-%dT%H:%M:%SZ").to_string())
            };
            diesel::update(shares::table.filter(shares::id.eq(share_id)))
                .set(shares::expiresAt.eq(value))
                .execute(conn)
                .ok();
        }
    }

    ok_empty()
}

#[derive(Deserialize)]
struct DeleteShareQuery {
    id: String,
}

async fn delete_share(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<DeleteShareQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Ok(share_id) = query.id.parse::<i32>() else {
        return not_found();
    };

    let Some(user_row) = load_user(conn, &user.username) else {
        return not_found();
    };

    let Some(existing) = shares::table
        .filter(shares::id.eq(share_id))
        .first::<ShareRow>(conn)
        .optional()
        .ok()
        .flatten()
    else {
        return not_found();
    };
    if existing.userId != user_row.id && !user_row.adminRole {
        return not_found();
    }

    diesel::delete(shares::table.filter(shares::id.eq(share_id)))
        .execute(conn)
        .ok();

    ok_empty()
}

async fn share_page(
    State(state): State<AppState>,
    Query(query): Query<SharePageQuery>,
) -> Result<Html<String>, StatusCode> {
    let conn = &mut state.pool.get().map_err(|_| StatusCode::NOT_FOUND)?;

    let Ok(share_id) = query.id.parse::<i32>() else {
        return Err(StatusCode::NOT_FOUND);
    };

    let Some(share) = shares::table
        .filter(
            shares::id
                .eq(share_id)
                .and(shares::secret.eq(&query.secret)),
        )
        .first::<ShareRow>(conn)
        .optional()
        .ok()
        .flatten()
    else {
        return Err(StatusCode::NOT_FOUND);
    };

    if let Some(expires_at) = &share.expiresAt {
        if expires_at.as_str() <= now_iso().as_str() {
            return Err(StatusCode::NOT_FOUND);
        }
    }

    diesel::update(shares::table.filter(shares::id.eq(share_id)))
        .set(shares::visitCount.eq(share.visitCount + 1))
        .execute(conn)
        .ok();

    let owner: String = users::table
        .select(users::username)
        .filter(users::id.eq(share.userId))
        .first(conn)
        .unwrap_or_default();

    let songs: Vec<Song> = share_entries::table
        .inner_join(songs::table.on(songs::id.eq(share_entries::songId)))
        .filter(share_entries::shareId.eq(share_id))
        .order(share_entries::sortOrder.asc())
        .select(songs::all_columns)
        .load(conn)
        .unwrap_or_default();

    let html = html! {
        (DOCTYPE)
        html {
            head {
                meta charset="utf-8";
                title { "Shared music" }
                style {
                    "body { font-family: system-ui, sans-serif; max-width: 640px; margin: 2rem auto; padding: 0 1rem; color: #222; }"
                    "h1 { font-size: 1.4rem; }"
                    "ul { list-style: none; padding: 0; }"
                    "li { padding: 0.6rem 0; border-bottom: 1px solid #eee; }"
                    ".meta { color: #777; font-size: 0.85rem; }"
                }
            }
            body {
                h1 { "Shared music" }
                @if !share.description.is_empty() {
                    p { (share.description) }
                }
                p.meta { "Shared by " (owner) " on " (share.createdAt) }
                @if songs.is_empty() {
                    p { "This share is empty." }
                } @else {
                    ul {
                        @for song in &songs {
                            li {
                                strong { (song.title) }
                                " — " (song.artistName) " · " (song.albumName)
                            }
                        }
                    }
                }
            }
        }
    };
    Ok(Html(html.into_string()))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::Value;

    use crate::testing::{self, album_id, song_id, status_of};

    fn share_id_of(json: &Value) -> String {
        json["subsonic-response"]["shares"]["share"][0]["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    #[tokio::test]
    async fn create_share_then_list() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createShare",
                &t.admin,
                &format!(
                    "&id={}&id={}&description=weekend%20mix&expires=2000000000000",
                    song_id(1),
                    song_id(2)
                ),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        let share = &json["subsonic-response"]["shares"]["share"][0];
        assert_eq!(share["description"], "weekend mix");
        assert_eq!(share["username"], "admin");
        assert_eq!(share["visitCount"], 0);
        let url = share["url"].as_str().unwrap();
        assert!(url.contains("/share.php?id="));

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getShares", &t.admin, "")).await;
        assert_eq!(status, StatusCode::OK);
        let shares = json["subsonic-response"]["shares"]["share"]
            .as_array()
            .unwrap();
        assert_eq!(shares.len(), 1);
        assert_eq!(shares[0]["entry"].as_array().unwrap().len(), 2);
        assert_eq!(shares[0]["entry"][0]["id"], song_id(1));
        assert_eq!(shares[0]["entry"][1]["title"], "Song Two");
    }

    #[tokio::test]
    async fn create_share_album_expands_to_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createShare",
                &t.admin,
                &format!("&id={}&description=album%20share", album_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let share = &json["subsonic-response"]["shares"]["share"][0];
        assert_eq!(share["entry"].as_array().unwrap().len(), 3);
        assert_eq!(share["entry"][0]["title"], "Song One");
        assert_eq!(share["entry"][2]["title"], "Song Three");
    }

    #[tokio::test]
    async fn create_share_requires_share_role() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(testing::error_code(&json), 50);
    }

    #[tokio::test]
    async fn get_shares_is_scoped_to_owner() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(1))),
        )
        .await;

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getShares", &t.user, "")).await;
        assert_eq!(
            json["subsonic-response"]["shares"]["share"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn update_share_changes_description() {
        let t = testing::setup(true).await;
        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(1))),
        )
        .await;
        let id = share_id_of(&json);

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "updateShare",
                &t.admin,
                &format!("&id={id}&description=new%20description&expires=0"),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getShares", &t.admin, "")).await;
        let share = &json["subsonic-response"]["shares"]["share"][0];
        assert_eq!(share["description"], "new description");
    }

    #[tokio::test]
    async fn delete_share_removes_it() {
        let t = testing::setup(true).await;
        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(1))),
        )
        .await;
        let id = share_id_of(&json);

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("deleteShare", &t.admin, &format!("&id={id}")),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getShares", &t.admin, "")).await;
        assert_eq!(
            json["subsonic-response"]["shares"]["share"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn delete_share_unknown_id_returns_404() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("deleteShare", &t.admin, "&id=999"),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn create_share_unknown_song_returns_404() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(999))),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn create_share_missing_id_returns_400() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("createShare", &t.admin, "")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(testing::error_code(&json), 10);
    }

    #[tokio::test]
    async fn share_page_serves_public_page_and_counts_visit() {
        let t = testing::setup(true).await;
        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(1))),
        )
        .await;
        let url = json["subsonic-response"]["shares"]["share"][0]["url"]
            .as_str()
            .unwrap()
            .to_string();
        let path = url
            .split("http://")
            .nth(1)
            .unwrap()
            .splitn(2, '/')
            .nth(1)
            .unwrap();
        let uri = format!("/{path}");

        let (status, _, body) = testing::get_bytes(&t.app, &uri).await;
        assert_eq!(status, StatusCode::OK);
        let text = String::from_utf8_lossy(&body).to_string();
        assert!(text.contains("Song One"));
        assert!(text.contains("Shared by admin"));

        let (status, _, _) = testing::get_bytes(&t.app, &format!("{uri}x")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getShares", &t.admin, "")).await;
        assert_eq!(
            json["subsonic-response"]["shares"]["share"][0]["visitCount"],
            1
        );
    }

    #[tokio::test]
    async fn share_page_wrong_secret_returns_404() {
        let t = testing::setup(true).await;
        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("createShare", &t.admin, &format!("&id={}", song_id(1))),
        )
        .await;
        let url = json["subsonic-response"]["shares"]["share"][0]["url"]
            .as_str()
            .unwrap()
            .to_string();
        let path = url
            .split("http://")
            .nth(1)
            .unwrap()
            .splitn(2, '/')
            .nth(1)
            .unwrap();

        let secret = path.split("secret=").nth(1).unwrap();
        let uri = path.replace(&format!("secret={secret}"), "secret=deadbeef");
        let (status, _, _) = testing::get_bytes(&t.app, &format!("/{uri}")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }
}
