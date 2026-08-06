use axum::{
    Json, Router,
    extract::{RawQuery, State},
    http::StatusCode,
    routing::get,
};
use chrono::Utc;
use diesel::prelude::*;

use crate::db::models::{NewPlaylist, NewPlaylistSong, Playlist, PlaylistSong, Song, User};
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

fn not_authorized() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::FORBIDDEN,
        Json(OpenSubSonicResponses::open_subsonic_response_error(
            OpenSubsonicErrorCode::NotAuthorized,
        )),
    )
}

fn parse_query_params(raw: Option<&str>) -> Vec<(String, String)> {
    let mut result = Vec::new();
    if let Some(query) = raw {
        for pair in query.split('&') {
            if pair.is_empty() {
                continue;
            }
            let mut parts = pair.splitn(2, '=');
            let key = parts.next().unwrap_or("");
            let val = parts.next().unwrap_or("");
            let key_dec = url_decode(key);
            let val_dec = url_decode(val);
            result.push((key_dec, val_dec));
        }
    }
    result
}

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

fn get_authenticated_user(conn: &mut SqliteConnection, username: &str) -> Option<User> {
    users::table
        .filter(users::username.eq(username))
        .first::<User>(conn)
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

fn build_playlist_body(conn: &mut SqliteConnection, playlist_id: i32) -> Option<PlaylistBody> {
    let pl: Playlist = playlists::table
        .filter(playlists::id.eq(playlist_id))
        .first(conn)
        .ok()?;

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

    Some(PlaylistBody {
        playlist: PlaylistContent {
            entry,
            song: song_entries,
        },
    })
}

async fn get_playlists(
    State(state): State<AppState>,
    auth: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let current_user = match get_authenticated_user(conn, &auth.username) {
        Some(u) => u,
        None => return not_authorized(),
    };

    let params = parse_query_params(raw_query.as_deref());
    let target_username = params
        .iter()
        .find(|(k, _)| k == "username")
        .map(|(_, v)| v.clone());

    let all_playlists: Vec<Playlist> = playlists::table
        .order(playlists::name.asc())
        .load(conn)
        .unwrap_or_default();

    let filtered_playlists: Vec<Playlist> = if let Some(ref target) = target_username {
        if !current_user.adminRole {
            return not_authorized();
        }
        let target_user_id: Option<i32> = users::table
            .select(users::id)
            .filter(users::username.eq(target))
            .first(conn)
            .ok();

        match target_user_id {
            Some(tid) => all_playlists
                .into_iter()
                .filter(|pl| pl.ownerId == tid)
                .collect(),
            None => Vec::new(),
        }
    } else {
        if current_user.adminRole {
            all_playlists
        } else {
            all_playlists
                .into_iter()
                .filter(|pl| pl.public || pl.ownerId == current_user.id)
                .collect()
        }
    };

    let entries: Vec<PlaylistEntry> = filtered_playlists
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
    auth: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let current_user = match get_authenticated_user(conn, &auth.username) {
        Some(u) => u,
        None => return not_authorized(),
    };

    let params = parse_query_params(raw_query.as_deref());
    let playlist_id = match params
        .iter()
        .find(|(k, _)| k == "id")
        .and_then(|(_, v)| v.parse::<i32>().ok())
    {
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

    if !pl.public && pl.ownerId != current_user.id && !current_user.adminRole {
        return not_authorized();
    }

    match build_playlist_body(conn, playlist_id) {
        Some(body) => ok(OpenSubSonicResponses::playlist_response(body)),
        None => not_found(),
    }
}

async fn create_playlist(
    State(state): State<AppState>,
    auth: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let current_user = match get_authenticated_user(conn, &auth.username) {
        Some(u) => u,
        None => return not_authorized(),
    };

    let params = parse_query_params(raw_query.as_deref());

    let mut playlist_id = None;
    let mut name = None;
    let mut song_ids = Vec::new();

    for (k, v) in params {
        match k.as_str() {
            "playlistId" => playlist_id = v.parse::<i32>().ok(),
            "name" => name = Some(v),
            "songId" => song_ids.push(v),
            _ => {}
        }
    }

    let target_id = if let Some(pid) = playlist_id {
        let pl: Playlist = match playlists::table.filter(playlists::id.eq(pid)).first(conn) {
            Ok(p) => p,
            Err(_) => return not_found(),
        };

        if pl.ownerId != current_user.id && !current_user.adminRole {
            return not_authorized();
        }

        if let Some(ref new_name) = name {
            diesel::update(playlists::table.filter(playlists::id.eq(pid)))
                .set((
                    playlists::name.eq(new_name),
                    playlists::changedAt.eq(Utc::now().to_rfc3339()),
                ))
                .execute(conn)
                .ok();
        }

        for song_id_str in song_ids {
            if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(&song_id_str) {
                let max_order: i32 = playlist_songs::table
                    .select(diesel::dsl::max(playlist_songs::sortOrder))
                    .filter(playlist_songs::playlistId.eq(pid))
                    .first::<Option<i32>>(conn)
                    .unwrap_or(None)
                    .unwrap_or(-1);

                diesel::insert_into(playlist_songs::table)
                    .values(NewPlaylistSong {
                        playlistId: pid,
                        songId: sid,
                        sortOrder: max_order + 1,
                    })
                    .execute(conn)
                    .ok();
            }
        }

        pid
    } else {
        let pl_name = name.unwrap_or_else(|| "New Playlist".to_string());
        diesel::insert_into(playlists::table)
            .values(NewPlaylist {
                name: pl_name,
                ownerId: current_user.id,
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

        for (idx, song_id_str) in song_ids.into_iter().enumerate() {
            if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(&song_id_str) {
                diesel::insert_into(playlist_songs::table)
                    .values(NewPlaylistSong {
                        playlistId: new_id,
                        songId: sid,
                        sortOrder: idx as i32,
                    })
                    .execute(conn)
                    .ok();
            }
        }

        new_id
    };

    match build_playlist_body(conn, target_id) {
        Some(body) => ok(OpenSubSonicResponses::playlist_response(body)),
        None => ok_empty(),
    }
}

async fn update_playlist(
    State(state): State<AppState>,
    auth: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let current_user = match get_authenticated_user(conn, &auth.username) {
        Some(u) => u,
        None => return not_authorized(),
    };

    let params = parse_query_params(raw_query.as_deref());

    let mut playlist_id = None;
    let mut name = None;
    let mut comment = None;
    let mut public = None;
    let mut song_ids_to_add = Vec::new();
    let mut song_indexes_to_remove = Vec::new();

    for (k, v) in params {
        match k.as_str() {
            "playlistId" => playlist_id = v.parse::<i32>().ok(),
            "name" => name = Some(v),
            "comment" => comment = Some(v),
            "public" => public = Some(v == "true"),
            "songIdToAdd" => song_ids_to_add.push(v),
            "songIndexToRemove" => {
                if let Ok(idx) = v.parse::<i32>() {
                    song_indexes_to_remove.push(idx);
                }
            }
            _ => {}
        }
    }

    let pid = match playlist_id {
        Some(id) => id,
        None => return not_found(),
    };

    let pl: Playlist = match playlists::table.filter(playlists::id.eq(pid)).first(conn) {
        Ok(p) => p,
        Err(_) => return not_found(),
    };

    if pl.ownerId != current_user.id && !current_user.adminRole {
        return not_authorized();
    }

    let now_str = Utc::now().to_rfc3339();

    if let Some(ref new_name) = name {
        diesel::update(playlists::table.filter(playlists::id.eq(pid)))
            .set(playlists::name.eq(new_name))
            .execute(conn)
            .ok();
    }
    if let Some(ref new_comment) = comment {
        diesel::update(playlists::table.filter(playlists::id.eq(pid)))
            .set(playlists::comment.eq(new_comment))
            .execute(conn)
            .ok();
    }
    if let Some(is_public) = public {
        diesel::update(playlists::table.filter(playlists::id.eq(pid)))
            .set(playlists::public.eq(is_public))
            .execute(conn)
            .ok();
    }

    diesel::update(playlists::table.filter(playlists::id.eq(pid)))
        .set(playlists::changedAt.eq(now_str))
        .execute(conn)
        .ok();

    for song_id_str in song_ids_to_add {
        if let Some(SubsonicId::Song(sid)) = SubsonicId::decode(&song_id_str) {
            let max_order: i32 = playlist_songs::table
                .select(diesel::dsl::max(playlist_songs::sortOrder))
                .filter(playlist_songs::playlistId.eq(pid))
                .first::<Option<i32>>(conn)
                .unwrap_or(None)
                .unwrap_or(-1);

            diesel::insert_into(playlist_songs::table)
                .values(NewPlaylistSong {
                    playlistId: pid,
                    songId: sid,
                    sortOrder: max_order + 1,
                })
                .execute(conn)
                .ok();
        }
    }

    if !song_indexes_to_remove.is_empty() {
        // Sort descending so removing indices from highest to lowest doesn't shift earlier positions
        song_indexes_to_remove.sort_by(|a, b| b.cmp(a));

        let pl_songs: Vec<PlaylistSong> = playlist_songs::table
            .filter(playlist_songs::playlistId.eq(pid))
            .order(playlist_songs::sortOrder.asc())
            .load(conn)
            .unwrap_or_default();

        for index in song_indexes_to_remove {
            if index >= 0 && (index as usize) < pl_songs.len() {
                let to_remove = &pl_songs[index as usize];
                diesel::delete(playlist_songs::table.filter(playlist_songs::id.eq(to_remove.id)))
                    .execute(conn)
                    .ok();
            }
        }
    }

    ok_empty()
}

async fn delete_playlist(
    State(state): State<AppState>,
    auth: OpenSubsonicAuth,
    RawQuery(raw_query): RawQuery,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let current_user = match get_authenticated_user(conn, &auth.username) {
        Some(u) => u,
        None => return not_authorized(),
    };

    let params = parse_query_params(raw_query.as_deref());
    let pid = match params
        .iter()
        .find(|(k, _)| k == "id")
        .and_then(|(_, v)| v.parse::<i32>().ok())
    {
        Some(id) => id,
        None => return not_found(),
    };

    let pl: Playlist = match playlists::table.filter(playlists::id.eq(pid)).first(conn) {
        Ok(p) => p,
        Err(_) => return not_found(),
    };

    if pl.ownerId != current_user.id && !current_user.adminRole {
        return not_authorized();
    }

    diesel::delete(playlist_songs::table.filter(playlist_songs::playlistId.eq(pid)))
        .execute(conn)
        .ok();
    diesel::delete(playlists::table.filter(playlists::id.eq(pid)))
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

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, song_id, status_of};

    #[tokio::test]
    async fn create_playlist_with_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createPlaylist",
                &t.user,
                &format!(
                    "&name=My%20Playlist&songId={}&songId={}",
                    song_id(1),
                    song_id(2)
                ),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        let playlist = &json["subsonic-response"]["playlist"];
        assert_eq!(playlist["id"], "1");
        assert_eq!(playlist["name"], "My Playlist");
        assert_eq!(playlist["songCount"], 2);
        assert_eq!(playlist["owner"], "bob");
        assert_eq!(playlist["song"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn get_playlists_lists_user_playlists() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createPlaylist",
                &t.user,
                &format!("&name=Mine&songId={}", song_id(1)),
            ),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlaylists", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let playlists = json["subsonic-response"]["playlists"]["playlist"]
            .as_array()
            .unwrap();
        assert_eq!(playlists.len(), 1);
        assert_eq!(playlists[0]["name"], "Mine");
    }

    #[tokio::test]
    async fn get_playlist_returns_songs() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createPlaylist",
                &t.user,
                &format!("&name=Test&songId={}&songId={}", song_id(1), song_id(2)),
            ),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlaylist", &t.user, "&id=1")).await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["playlist"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 2);
        assert_eq!(songs[0]["title"], "Song One");
    }

    #[tokio::test]
    async fn update_playlist_add_remove_rename() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "createPlaylist",
                &t.user,
                &format!("&name=Test&songId={}&songId={}", song_id(1), song_id(2)),
            ),
        )
        .await;

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "updatePlaylist",
                &t.user,
                &format!(
                    "&playlistId=1&name=Renamed&comment=hi&songIdToAdd={}&songIndexToRemove=0",
                    song_id(3)
                ),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlaylist", &t.user, "&id=1")).await;
        let playlist = &json["subsonic-response"]["playlist"];
        assert_eq!(playlist["name"], "Renamed");
        assert_eq!(playlist["comment"], "hi");
        let songs = playlist["song"].as_array().unwrap();
        assert_eq!(songs.len(), 2);
        let titles: Vec<&str> = songs.iter().filter_map(|s| s["title"].as_str()).collect();
        assert!(titles.contains(&"Song Two"));
        assert!(titles.contains(&"Song Three"));
    }

    #[tokio::test]
    async fn delete_playlist_removes_it() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("createPlaylist", &t.user, "&name=Temp"),
        )
        .await;

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("deletePlaylist", &t.user, "&id=1"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlaylist", &t.user, "&id=1")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn non_owner_cannot_access_private_playlist() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("createPlaylist", &t.user, "&name=Private"),
        )
        .await;

        let (status, _json) =
            testing::get_json(&t.app, &testing::auth_uri("getPlaylist", &t.admin, "&id=1")).await;
        assert_eq!(status, StatusCode::OK);

        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("deletePlaylist", &t.admin, "&id=1"),
        )
        .await;
    }
}
