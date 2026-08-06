use axum::{
    Json, Router,
    extract::{Query, State},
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

#[derive(Deserialize)]
struct SavePlayQueueQuery {
    #[serde(default)]
    id: Vec<String>,
    current: Option<String>,
    position: Option<i64>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct SavePlayQueueByIndexQuery {
    #[serde(default)]
    id: Vec<String>,
    currentIndex: Option<i64>,
    position: Option<i64>,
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
    Query(query): Query<SavePlayQueueQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    if query.id.is_empty() {
        diesel::delete(play_queues::table.filter(play_queues::userId.eq(user_id)))
            .execute(conn)
            .ok();
        return ok_empty();
    }

    let mut song_ids: Vec<i32> = Vec::with_capacity(query.id.len());
    for id in &query.id {
        match SubsonicId::decode(id) {
            Some(SubsonicId::Song(song_id)) => song_ids.push(song_id),
            _ => return not_found(),
        }
    }

    let current_song_id: i32 = match &query.current {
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

    let position = query.position.unwrap_or(0) as i32;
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
    Query(query): Query<SavePlayQueueByIndexQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let Some(user_id) = lookup_user_id(conn, &user.username) else {
        return not_found();
    };

    if query.id.is_empty() {
        if query.currentIndex.is_some() {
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

    let mut song_ids: Vec<i32> = Vec::with_capacity(query.id.len());
    for id in &query.id {
        match SubsonicId::decode(id) {
            Some(SubsonicId::Song(song_id)) => song_ids.push(song_id),
            _ => return not_found(),
        }
    }

    let Some(current_index) = query.currentIndex else {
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

    let current_index: usize = current_index as usize;
    if current_index >= song_ids.len() {
        return error(
            OpenSubsonicErrorCode::MissingParameter,
            StatusCode::BAD_REQUEST,
        );
    }

    let position = query.position.unwrap_or(0) as i32;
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
