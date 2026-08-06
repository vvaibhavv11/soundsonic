use axum::{
    Json, Router,
    extract::{Query, RawQuery, State},
    http::StatusCode,
    routing::get,
};
use diesel::SqliteConnection;
use diesel::prelude::*;
use serde::Deserialize;

use crate::db::models::{NewBookmark, NewPlayQueue, NewPlayQueueEntry, Song};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{bookmarks, play_queue_entries, play_queues, songs, users};
use crate::state::AppState;
use crate::types::browsing::{
    Bookmark as BookmarkPayload, BookmarksBody, BookmarksContent, Child, PlayQueueBody,
    PlayQueueByIndexBody, PlayQueueByIndexContent, PlayQueueContent,
};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn bookmark_routes() -> Router<AppState> {
    Router::new()
        .open_route(
            "/createBookmark",
            get(create_bookmark).post(create_bookmark),
        )
        .open_route(
            "/deleteBookmark",
            get(delete_bookmark).post(delete_bookmark),
        )
        .open_route("/getBookmarks", get(get_bookmarks).post(get_bookmarks))
        .open_route("/getPlayQueue", get(get_play_queue).post(get_play_queue))
        .open_route("/savePlayQueue", get(save_play_queue).post(save_play_queue))
        .open_route(
            "/getPlayQueueByIndex",
            get(get_play_queue_by_index).post(get_play_queue_by_index),
        )
        .open_route(
            "/savePlayQueueByIndex",
            get(save_play_queue_by_index).post(save_play_queue_by_index),
        )
}

#[derive(Deserialize)]
struct CreateBookmarkQuery {
    id: String,
    position: i64,
    comment: Option<String>,
}

#[derive(Deserialize)]
struct DeleteBookmarkQuery {
    id: String,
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
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Parses a raw query string into (key, value) pairs, URL-decoded. Used by the
/// play queue endpoints because `id` is a repeatable parameter and axum's
/// `Query` extractor (serde_urlencoded) cannot deserialize duplicate keys
/// into a `Vec`.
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

async fn create_bookmark(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<CreateBookmarkQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    if !songs::table
        .filter(songs::id.eq(song_id))
        .first::<Song>(conn)
        .optional()
        .ok()
        .flatten()
        .is_some()
    {
        return not_found();
    }

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let comment = query.comment.unwrap_or_default();
    let position = query.position as i32;
    let now = now_iso();

    let existing: Option<i32> = bookmarks::table
        .select(bookmarks::id)
        .filter(
            bookmarks::userId
                .eq(user_id)
                .and(bookmarks::songId.eq(song_id)),
        )
        .first(conn)
        .optional()
        .unwrap_or(None);

    if let Some(bookmark_id) = existing {
        diesel::update(bookmarks::table.filter(bookmarks::id.eq(bookmark_id)))
            .set((
                bookmarks::position.eq(position),
                bookmarks::comment.eq(comment),
                bookmarks::changedAt.eq(now),
            ))
            .execute(conn)
            .ok();
    } else {
        diesel::insert_into(bookmarks::table)
            .values(NewBookmark {
                userId: user_id,
                songId: song_id,
                position,
                comment,
            })
            .execute(conn)
            .ok();
    }

    ok_empty()
}

async fn delete_bookmark(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<DeleteBookmarkQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    diesel::delete(
        bookmarks::table.filter(
            bookmarks::userId
                .eq(user_id)
                .and(bookmarks::songId.eq(song_id)),
        ),
    )
    .execute(conn)
    .ok();

    ok_empty()
}

async fn get_bookmarks(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let items: Vec<(crate::db::models::Bookmark, Song)> = bookmarks::table
        .inner_join(songs::table.on(songs::id.eq(bookmarks::songId)))
        .filter(bookmarks::userId.eq(user_id))
        .order(bookmarks::id.asc())
        .load(conn)
        .unwrap_or_default();

    let bookmark_payloads: Vec<BookmarkPayload> = items
        .iter()
        .map(|(b, s)| {
            let mut entry = song_to_child(s);
            entry.bookmark_position = Some(b.position as i64);
            BookmarkPayload {
                position: b.position as i64,
                username: user.username.clone(),
                comment: b.comment.clone(),
                created: b.createdAt.clone(),
                changed: b.changedAt.clone(),
                entry,
            }
        })
        .collect();

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::bookmarks_response(BookmarksBody {
            bookmarks: BookmarksContent {
                bookmark: bookmark_payloads,
            },
        })),
    )
}

async fn save_play_queue(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let params = parse_raw_query(raw_query.as_deref());
    let ids: Vec<String> = params
        .iter()
        .filter(|(k, _)| k == "id")
        .map(|(_, v)| v.clone())
        .collect();
    let current = raw_param(&params, "current").map(|s| s.to_string());
    let position = raw_param(&params, "position")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);

    if ids.is_empty() {
        diesel::delete(play_queues::table.filter(play_queues::userId.eq(user_id)))
            .execute(conn)
            .ok();
        return ok_empty();
    }

    let mut song_ids: Vec<i32> = Vec::with_capacity(ids.len());
    for id in &ids {
        match SubsonicId::decode(id) {
            Some(SubsonicId::Song(song_id)) => song_ids.push(song_id),
            _ => return not_found(),
        }
    }

    let current_song_id: i32 = match &current {
        Some(current) => match SubsonicId::decode(current) {
            Some(SubsonicId::Song(song_id)) if song_ids.contains(&song_id) => song_id,
            _ => {
                return error(
                    OpenSubsonicErrorCode::MissingParameter,
                    StatusCode::BAD_REQUEST,
                );
            }
        },
        None => {
            return error(
                OpenSubsonicErrorCode::MissingParameter,
                StatusCode::BAD_REQUEST,
            );
        }
    };

    let found: i64 = songs::table
        .filter(songs::id.eq_any(&song_ids))
        .count()
        .get_result(conn)
        .unwrap_or(0);
    if found != song_ids.len() as i64 {
        return not_found();
    }

    let position = position as i32;
    let now = now_iso();

    let existing: Option<i32> = play_queues::table
        .select(play_queues::id)
        .filter(play_queues::userId.eq(user_id))
        .first(conn)
        .optional()
        .unwrap_or(None);

    let queue_id: i32 = if let Some(qid) = existing {
        diesel::update(play_queues::table.filter(play_queues::id.eq(qid)))
            .set((
                play_queues::currentSongId.eq(current_song_id),
                play_queues::currentIndex.eq(None::<i32>),
                play_queues::position.eq(position),
                play_queues::changedAt.eq(&now),
                play_queues::changedBy.eq(&user.client),
            ))
            .execute(conn)
            .ok();
        qid
    } else {
        diesel::insert_into(play_queues::table)
            .values(NewPlayQueue {
                userId: user_id,
                currentSongId: Some(current_song_id),
                currentIndex: None,
                position,
                changedBy: Some(user.client.clone()),
            })
            .returning(play_queues::id)
            .get_result(conn)
            .unwrap_or_default()
    };

    diesel::delete(play_queue_entries::table.filter(play_queue_entries::queueId.eq(queue_id)))
        .execute(conn)
        .ok();

    for (sort_order, song_id) in song_ids.iter().enumerate() {
        diesel::insert_into(play_queue_entries::table)
            .values(NewPlayQueueEntry {
                queueId: queue_id,
                songId: *song_id,
                sortOrder: sort_order as i32,
            })
            .execute(conn)
            .ok();
    }

    ok_empty()
}

async fn get_play_queue(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let queue: Option<crate::db::models::PlayQueue> = play_queues::table
        .filter(play_queues::userId.eq(user_id))
        .first(conn)
        .optional()
        .unwrap_or(None);

    let (current, position, changed, changed_by, songs) = match queue {
        Some(q) => {
            let entry_songs: Vec<Song> = play_queue_entries::table
                .inner_join(songs::table.on(songs::id.eq(play_queue_entries::songId)))
                .filter(play_queue_entries::queueId.eq(q.id))
                .order(play_queue_entries::sortOrder.asc())
                .select(songs::all_columns)
                .load(conn)
                .unwrap_or_default();
            (
                q.currentSongId.map(|sid| SubsonicId::Song(sid).encode()),
                Some(q.position as i64),
                q.changedAt,
                q.changedBy,
                entry_songs,
            )
        }
        None => (None, None, now_iso(), String::new(), Vec::new()),
    };

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::play_queue_response(PlayQueueBody {
            play_queue: PlayQueueContent {
                current,
                position,
                username: user.username,
                changed,
                changed_by,
                entry: songs.iter().map(song_to_child).collect(),
            },
        })),
    )
}

async fn save_play_queue_by_index(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let params = parse_raw_query(raw_query.as_deref());
    let ids: Vec<String> = params
        .iter()
        .filter(|(k, _)| k == "id")
        .map(|(_, v)| v.clone())
        .collect();
    let current_index_raw = raw_param(&params, "currentIndex");
    let position = raw_param(&params, "position")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0);

    if ids.is_empty() {
        if current_index_raw.is_some() {
            return error(
                OpenSubsonicErrorCode::MissingParameter,
                StatusCode::BAD_REQUEST,
            );
        }
        diesel::delete(play_queues::table.filter(play_queues::userId.eq(user_id)))
            .execute(conn)
            .ok();
        return ok_empty();
    }

    let mut song_ids: Vec<i32> = Vec::with_capacity(ids.len());
    for id in &ids {
        match SubsonicId::decode(id) {
            Some(SubsonicId::Song(song_id)) => song_ids.push(song_id),
            _ => return not_found(),
        }
    }

    let Some(current_index) = current_index_raw.and_then(|v| v.parse::<usize>().ok()) else {
        return error(
            OpenSubsonicErrorCode::MissingParameter,
            StatusCode::BAD_REQUEST,
        );
    };

    let found: i64 = songs::table
        .filter(songs::id.eq_any(&song_ids))
        .count()
        .get_result(conn)
        .unwrap_or(0);
    if found != song_ids.len() as i64 {
        return not_found();
    }

    if current_index >= song_ids.len() {
        return error(
            OpenSubsonicErrorCode::MissingParameter,
            StatusCode::BAD_REQUEST,
        );
    }

    let position = position as i32;
    let now = now_iso();

    let existing: Option<i32> = play_queues::table
        .select(play_queues::id)
        .filter(play_queues::userId.eq(user_id))
        .first(conn)
        .optional()
        .unwrap_or(None);

    let queue_id: i32 = if let Some(qid) = existing {
        diesel::update(play_queues::table.filter(play_queues::id.eq(qid)))
            .set((
                play_queues::currentSongId.eq(song_ids[current_index]),
                play_queues::currentIndex.eq(current_index as i32),
                play_queues::position.eq(position),
                play_queues::changedAt.eq(&now),
                play_queues::changedBy.eq(&user.client),
            ))
            .execute(conn)
            .ok();
        qid
    } else {
        diesel::insert_into(play_queues::table)
            .values(NewPlayQueue {
                userId: user_id,
                currentSongId: Some(song_ids[current_index]),
                currentIndex: Some(current_index as i32),
                position,
                changedBy: Some(user.client.clone()),
            })
            .returning(play_queues::id)
            .get_result(conn)
            .unwrap_or_default()
    };

    diesel::delete(play_queue_entries::table.filter(play_queue_entries::queueId.eq(queue_id)))
        .execute(conn)
        .ok();

    for (sort_order, song_id) in song_ids.iter().enumerate() {
        diesel::insert_into(play_queue_entries::table)
            .values(NewPlayQueueEntry {
                queueId: queue_id,
                songId: *song_id,
                sortOrder: sort_order as i32,
            })
            .execute(conn)
            .ok();
    }

    ok_empty()
}

async fn get_play_queue_by_index(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    let queue: Option<crate::db::models::PlayQueue> = play_queues::table
        .filter(play_queues::userId.eq(user_id))
        .first(conn)
        .optional()
        .unwrap_or(None);

    let (current_index, position, changed, changed_by, entry_songs) = match queue {
        Some(q) => {
            let entry_songs: Vec<Song> = play_queue_entries::table
                .inner_join(songs::table.on(songs::id.eq(play_queue_entries::songId)))
                .filter(play_queue_entries::queueId.eq(q.id))
                .order(play_queue_entries::sortOrder.asc())
                .select(songs::all_columns)
                .load(conn)
                .unwrap_or_default();
            (
                q.currentIndex.map(|i| i as i64),
                Some(q.position as i64),
                q.changedAt,
                q.changedBy,
                entry_songs,
            )
        }
        None => (None, None, now_iso(), String::new(), Vec::new()),
    };

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::play_queue_by_index_response(
            PlayQueueByIndexBody {
                play_queue_by_index: PlayQueueByIndexContent {
                    current_index,
                    position,
                    username: user.username,
                    changed,
                    changed_by,
                    entry: entry_songs.iter().map(song_to_child).collect(),
                },
            },
        )),
    )
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use serde_json::Value;

    use crate::testing::{self, song_id, status_of};

    #[tokio::test]
    async fn create_bookmark_then_list() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=123", song_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getBookmarks", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let bookmarks = json["subsonic-response"]["bookmarks"]["bookmark"]
            .as_array()
            .unwrap();
        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0]["position"], 123);
        assert_eq!(bookmarks[0]["username"], "bob");
        assert_eq!(bookmarks[0]["comment"], "");
        assert_eq!(bookmarks[0]["entry"]["id"], song_id(1));
        assert_eq!(bookmarks[0]["entry"]["title"], "Song One");
        assert_eq!(bookmarks[0]["entry"]["bookmarkPosition"], 123);
    }

    #[tokio::test]
    async fn create_bookmark_upserts_position() {
        let t = testing::setup(true).await;
        let uri = testing::auth_uri(
            "createBookmark",
            &t.user,
            &format!("&id={}&position=100", song_id(1)),
        );
        let (status, _) = testing::get_json(&t.app, &uri).await;
        assert_eq!(status, StatusCode::OK);

        let (status, _) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=456&comment=halfway", song_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getBookmarks", &t.user, "")).await;
        let bookmarks = json["subsonic-response"]["bookmarks"]["bookmark"]
            .as_array()
            .unwrap();
        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0]["position"], 456);
        assert_eq!(bookmarks[0]["comment"], "halfway");

        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSong", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(json["subsonic-response"]["song"]["bookmarkPosition"], 456);
    }

    #[tokio::test]
    async fn bookmarks_are_per_user() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=10", song_id(1)),
            ),
        )
        .await;

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getBookmarks", &t.admin, "")).await;
        assert_eq!(
            json["subsonic-response"]["bookmarks"]["bookmark"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn delete_bookmark_removes_it() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=10", song_id(1)),
            ),
        )
        .await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=20", song_id(2)),
            ),
        )
        .await;

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("deleteBookmark", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getBookmarks", &t.user, "")).await;
        let bookmarks = json["subsonic-response"]["bookmarks"]["bookmark"]
            .as_array()
            .unwrap();
        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0]["entry"]["id"], song_id(2));
    }

    #[tokio::test]
    async fn create_bookmark_unknown_song_returns_404() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createBookmark",
                &t.user,
                &format!("&id={}&position=10", song_id(999)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn save_and_get_play_queue() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "savePlayQueue",
                &t.user,
                &format!(
                    "&id={}&id={}&current={}&position=30",
                    song_id(1),
                    song_id(2),
                    song_id(1)
                ),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlayQueue", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let queue = &json["subsonic-response"]["playQueue"];
        assert_eq!(queue["current"], song_id(1));
        assert_eq!(queue["position"], 30);
        assert_eq!(queue["username"], "bob");
        assert_eq!(queue["changedBy"], "test");
        assert_eq!(queue["entry"].as_array().unwrap().len(), 2);
        assert_eq!(queue["entry"][1]["title"], "Song Two");
    }

    #[tokio::test]
    async fn save_play_queue_missing_current_returns_400() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "savePlayQueue",
                &t.user,
                &format!("&id={}&id={}", song_id(1), song_id(2)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(testing::error_code(&json), 10);
    }

    #[tokio::test]
    async fn save_play_queue_by_index_round_trip() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "savePlayQueueByIndex",
                &t.user,
                &format!(
                    "&id={}&id={}&currentIndex=1&position=15",
                    song_id(1),
                    song_id(2)
                ),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getPlayQueueByIndex", &t.user, ""),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let queue = &json["subsonic-response"]["playQueueByIndex"];
        assert_eq!(queue["currentIndex"], 1);
        assert_eq!(queue["position"], 15);
        assert_eq!(queue["username"], "bob");
        assert_eq!(queue["entry"].as_array().unwrap().len(), 2);
        assert_eq!(queue["entry"][1]["id"], song_id(2));
    }

    #[tokio::test]
    async fn save_play_queue_by_index_out_of_range_returns_400() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "savePlayQueueByIndex",
                &t.user,
                &format!("&id={}&currentIndex=5", song_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(testing::error_code(&json), 10);
    }

    #[tokio::test]
    async fn save_play_queue_clears_when_empty() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "savePlayQueue",
                &t.user,
                &format!("&id={}&current={}&position=5", song_id(1), song_id(1)),
            ),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("savePlayQueue", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlayQueue", &t.user, "")).await;
        let queue = &json["subsonic-response"]["playQueue"];
        assert_eq!(queue["current"], Value::Null);
        assert_eq!(queue["entry"].as_array().unwrap().len(), 0);
    }
}
