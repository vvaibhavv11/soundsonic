use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use diesel::prelude::*;
use serde::Deserialize;

use crate::db::models::{NewPlaylist, NewPlaylistSong, Playlist, PlaylistSong, Song};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{playlist_songs, playlists, songs, users};
use crate::state::AppState;
use crate::types::browsing::{
    Child, PlaylistBody, PlaylistContent, PlaylistEntry, PlaylistsBody, PlaylistsContent,
};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn playlist_routes() -> Router<AppState> {
    Router::new()
        .open_route("/getPlaylists", get(get_playlists).post(get_playlists))
        .open_route("/getPlaylist", get(get_playlist).post(get_playlist))
        .open_route(
            "/createPlaylist",
            get(create_playlist).post(create_playlist),
        )
        .open_route(
            "/updatePlaylist",
            get(update_playlist).post(update_playlist),
        )
        .open_route(
            "/deletePlaylist",
            get(delete_playlist).post(delete_playlist),
        )
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct PlaylistIdQuery {
    id: Option<i32>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct CreatePlaylistQuery {
    playlistId: Option<i32>,
    name: Option<String>,
    songId: Option<String>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct UpdatePlaylistQuery {
    playlistId: i32,
    name: Option<String>,
    comment: Option<String>,
    public: Option<String>,
    songIdToAdd: Option<String>,
    songIndexToRemove: Option<i32>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct DeletePlaylistQuery {
    id: i32,
}

fn ok(response: OpenSubSonicResponses) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (StatusCode::OK, Json(response))
}

fn ok_empty() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_response()),
    )
}

fn not_found() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::NOT_FOUND,
        Json(OpenSubSonicResponses::open_subsonic_response_error(
            OpenSubsonicErrorCode::NotFound,
        )),
    )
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
    }
}

fn playlist_to_entry(
    pl: &Playlist,
    owner_name: &str,
    song_count: i32,
    duration: i32,
) -> PlaylistEntry {
    PlaylistEntry {
        id: pl.id.to_string(),
        name: pl.name.clone(),
        comment: if pl.comment.is_empty() {
            None
        } else {
            Some(pl.comment.clone())
        },
        owner: Some(owner_name.to_string()),
        public: Some(pl.public),
        song_count: Some(song_count),
        duration: Some(duration),
        created: Some(pl.createdAt.clone()),
        changed: Some(pl.changedAt.clone()),
        cover_art: None,
    }
}

async fn get_playlists(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let all_playlists: Vec<Playlist> = playlists::table
        .order(playlists::name.asc())
        .load(conn)
        .unwrap_or_default();

    let entries: Vec<PlaylistEntry> = all_playlists
        .iter()
        .map(|pl| {
            let owner_name: String = users::table
                .select(users::username)
                .filter(users::id.eq(pl.ownerId))
                .first(conn)
                .unwrap_or_else(|_| "unknown".to_string());

            let stats = playlist_stats(conn, pl.id);
            playlist_to_entry(pl, &owner_name, stats.0, stats.1)
        })
        .collect();

    ok(OpenSubSonicResponses::playlists_response(PlaylistsBody {
        playlists: PlaylistsContent { playlist: entries },
    }))
}

async fn get_playlist(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<PlaylistIdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let playlist_id = match query.id {
        Some(id) => id,
        None => return not_found(),
    };

    let pl: Playlist = match playlists::table
        .filter(playlists::id.eq(playlist_id))
        .first(conn)
    {
        Ok(p) => p,
        Err(_) => return not_found(),
    };

    let owner_name: String = users::table
        .select(users::username)
        .filter(users::id.eq(pl.ownerId))
        .first(conn)
        .unwrap_or_else(|_| "unknown".to_string());

    let pl_songs: Vec<PlaylistSong> = playlist_songs::table
        .filter(playlist_songs::playlistId.eq(playlist_id))
        .order(playlist_songs::sortOrder.asc())
        .load(conn)
        .unwrap_or_default();

    let mut song_entries = Vec::new();
    for ps in &pl_songs {
        if let Ok(song) = songs::table
            .filter(songs::id.eq(ps.songId))
            .first::<Song>(conn)
        {
            song_entries.push(song_to_child(&song));
        }
    }

    let stats = playlist_stats(conn, pl.id);
    let entry = playlist_to_entry(&pl, &owner_name, stats.0, stats.1);

    ok(OpenSubSonicResponses::playlist_response(PlaylistBody {
        playlist: PlaylistContent {
            entry: entry,
            song: song_entries,
        },
    }))
}

async fn create_playlist(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<CreatePlaylistQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let user_id: i32 = match users::table
        .select(users::id)
        .filter(users::username.eq(&user.username))
        .first(conn)
    {
        Ok(id) => id,
        Err(_) => return not_found(),
    };

    if let Some(playlist_id) = query.playlistId {
        if let Some(ref song_id_str) = query.songId {
            if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(song_id_str) {
                let max_order: i32 = playlist_songs::table
                    .select(diesel::dsl::max(playlist_songs::sortOrder))
                    .filter(playlist_songs::playlistId.eq(playlist_id))
                    .first::<Option<i32>>(conn)
                    .unwrap_or(None)
                    .unwrap_or(0);

                diesel::insert_into(playlist_songs::table)
                    .values(NewPlaylistSong {
                        playlistId: playlist_id,
                        songId: sid,
                        sortOrder: max_order + 1,
                    })
                    .execute(conn)
                    .ok();
            }
        }
        if let Some(ref name) = query.name {
            diesel::update(playlists::table.filter(playlists::id.eq(playlist_id)))
                .set(playlists::name.eq(name))
                .execute(conn)
                .ok();
        }
    } else {
        let name = query.name.unwrap_or_else(|| "New Playlist".to_string());
        diesel::insert_into(playlists::table)
            .values(NewPlaylist {
                name,
                ownerId: user_id,
                comment: None,
                public: None,
            })
            .execute(conn)
            .ok();

        let new_id: i32 = playlists::table
            .select(playlists::id)
            .order(playlists::id.desc())
            .first(conn)
            .unwrap_or(0);

        if let Some(ref song_id_str) = query.songId {
            if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(song_id_str) {
                diesel::insert_into(playlist_songs::table)
                    .values(NewPlaylistSong {
                        playlistId: new_id,
                        songId: sid,
                        sortOrder: 0,
                    })
                    .execute(conn)
                    .ok();
            }
        }
    }

    ok_empty()
}

async fn update_playlist(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<UpdatePlaylistQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let pl: Playlist = match playlists::table
        .filter(playlists::id.eq(query.playlistId))
        .first(conn)
    {
        Ok(p) => p,
        Err(_) => return not_found(),
    };

    if let Some(ref name) = query.name {
        diesel::update(playlists::table.filter(playlists::id.eq(pl.id)))
            .set(playlists::name.eq(name))
            .execute(conn)
            .ok();
    }
    if let Some(ref comment) = query.comment {
        diesel::update(playlists::table.filter(playlists::id.eq(pl.id)))
            .set(playlists::comment.eq(comment))
            .execute(conn)
            .ok();
    }
    if let Some(ref public) = query.public {
        let is_public = public == "true";
        diesel::update(playlists::table.filter(playlists::id.eq(pl.id)))
            .set(playlists::public.eq(is_public))
            .execute(conn)
            .ok();
    }

    if let Some(ref song_id_str) = query.songIdToAdd {
        if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(song_id_str) {
            let max_order: i32 = playlist_songs::table
                .select(diesel::dsl::max(playlist_songs::sortOrder))
                .filter(playlist_songs::playlistId.eq(pl.id))
                .first::<Option<i32>>(conn)
                .unwrap_or(None)
                .unwrap_or(0);

            diesel::insert_into(playlist_songs::table)
                .values(NewPlaylistSong {
                    playlistId: pl.id,
                    songId: sid,
                    sortOrder: max_order + 1,
                })
                .execute(conn)
                .ok();
        }
    }

    if let Some(index) = query.songIndexToRemove {
        let pl_songs: Vec<PlaylistSong> = playlist_songs::table
            .filter(playlist_songs::playlistId.eq(pl.id))
            .order(playlist_songs::sortOrder.asc())
            .load(conn)
            .unwrap_or_default();

        if let Some(to_remove) = pl_songs.get(index as usize) {
            diesel::delete(playlist_songs::table.filter(playlist_songs::id.eq(to_remove.id)))
                .execute(conn)
                .ok();
        }
    }

    ok_empty()
}

async fn delete_playlist(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<DeletePlaylistQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    diesel::delete(playlist_songs::table.filter(playlist_songs::playlistId.eq(query.id)))
        .execute(conn)
        .ok();
    diesel::delete(playlists::table.filter(playlists::id.eq(query.id)))
        .execute(conn)
        .ok();

    ok_empty()
}

fn playlist_stats(conn: &mut SqliteConnection, playlist_id: i32) -> (i32, i32) {
    #[derive(QueryableByName)]
    struct Stats {
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        cnt: i64,
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        dur: i64,
    }

    let result: Option<Stats> = diesel::sql_query(
        "SELECT COUNT(*) AS cnt, COALESCE(SUM(s.duration), 0) AS dur \
         FROM playlist_songs ps JOIN songs s ON s.id = ps.songId \
         WHERE ps.playlistId = ?",
    )
    .bind::<diesel::sql_types::Integer, _>(playlist_id)
    .get_result(conn)
    .ok();

    match result {
        Some(s) => (s.cnt as i32, s.dur as i32),
        None => (0, 0),
    }
}
