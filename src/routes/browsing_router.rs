use std::collections::BTreeMap;

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, OptionalExtension, QueryDsl, QueryableByName,
    RunQueryDsl, SqliteConnection,
};
use serde::Deserialize;

use crate::{
    db::models::{Album, Artist, Bookmark, Song},
    routes::OpenSubsonicRouterExt,
    schema::{albums, artists, bookmarks, media_folders, songs, users},
    state::AppState,
    types::{
        browsing::{
            AlbumDetailContent, AlbumID3, AlbumInfo2Body, AlbumInfoBody, AlbumInfoContent,
            AlbumWithSongs, ArtistDetailContent, ArtistID3, ArtistInfo2Body, ArtistInfoBody,
            ArtistInfoContent, ArtistWithAlbums, ArtistsBody, ArtistsContent, Child, DirectoryBody,
            DirectoryContent, GenreEntry, GenresBody, GenresContent, IndexArtist, IndexEntry,
            IndexID3, IndexesBody, IndexesContent, MusicFolderEntry, MusicFoldersBody,
            MusicFoldersContent, NowPlayingBody, NowPlayingContent, ShortcutEntry,
            SimilarSongs2Body, SimilarSongsBody, SimilarSongsContent, SongBody, TopSongsBody,
            TopSongsContent,
        },
        subsonic_id::SubsonicId,
        types::{OpenSubSonicResponses, OpenSubsonicAuth},
    },
};

pub fn browsing_routes() -> Router<AppState> {
    Router::new()
        .open_route(
            "/getMusicFolders",
            get(get_music_folders).post(get_music_folders),
        )
        .open_route("/getIndexes", get(get_indexes).post(get_indexes))
        .open_route(
            "/getMusicDirectory",
            get(get_music_directory).post(get_music_directory),
        )
        .open_route("/getArtists", get(get_artists).post(get_artists))
        .open_route("/getArtist", get(get_artist).post(get_artist))
        .open_route("/getArtistInfo", get(get_artist_info).post(get_artist_info))
        .open_route(
            "/getArtistInfo2",
            get(get_artist_info2).post(get_artist_info2),
        )
        .open_route("/getAlbum", get(get_album).post(get_album))
        .open_route("/getAlbumInfo", get(get_album_info).post(get_album_info))
        .open_route("/getAlbumInfo2", get(get_album_info2).post(get_album_info2))
        .open_route("/getGenres", get(get_genres).post(get_genres))
        .open_route("/getSong", get(get_song).post(get_song))
        .open_route("/getTopSongs", get(get_top_songs).post(get_top_songs))
        .open_route(
            "/getSimilarSongs",
            get(get_similar_songs).post(get_similar_songs),
        )
        .open_route(
            "/getSimilarSongs2",
            get(get_similar_songs2).post(get_similar_songs2),
        )
        .open_route("/getNowPlaying", get(get_now_playing).post(get_now_playing))
}

fn ok(response: OpenSubSonicResponses) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (StatusCode::OK, Json(response))
}

fn not_found() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::NOT_FOUND,
        Json(OpenSubSonicResponses::open_subsonic_response_error(
            crate::types::types::OpenSubsonicErrorCode::NotFound,
        )),
    )
}

/// Articles that are ignored when building the alphabetical artist index.
const IGNORED_ARTICLES: &[&str] = &["The", "A", "An", "El", "La", "Los", "Las", "Le", "Les"];

/// Returns the index letter for a name, stripping leading ignored articles.
fn index_letter(name: &str) -> String {
    let trimmed = name.trim();
    let mut name = trimmed;
    for article in IGNORED_ARTICLES {
        if let Some(rest) = trimmed.strip_prefix(article) {
            if rest.starts_with(' ') || rest.is_empty() {
                name = rest.trim();
                break;
            }
        }
    }
    match name.chars().next() {
        Some(ch) => ch.to_uppercase().to_string(),
        None => "#".to_string(),
    }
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

fn artist_to_index_artist(artist: &Artist) -> IndexArtist {
    IndexArtist {
        id: SubsonicId::Artist(artist.id).encode(),
        name: artist.name.clone(),
    }
}

fn artist_to_artist_id3(artist: &Artist, album_count: i32) -> ArtistID3 {
    ArtistID3 {
        id: SubsonicId::Artist(artist.id).encode(),
        name: artist.name.clone(),
        cover_art: if artist.coverArt.is_empty() {
            None
        } else {
            Some(artist.coverArt.clone())
        },
        artist_image_url: if artist.artistImageUrl.is_empty() {
            None
        } else {
            Some(artist.artistImageUrl.clone())
        },
        album_count: Some(album_count),
    }
}

fn album_to_album_id3(album: &Album) -> AlbumID3 {
    AlbumID3 {
        id: SubsonicId::Album(album.id).encode(),
        name: album.name.clone(),
        artist: if album.artistName.is_empty() {
            None
        } else {
            Some(album.artistName.clone())
        },
        artist_id: Some(SubsonicId::Artist(album.artistId).encode()),
        cover_art: if album.coverArt.is_empty() {
            None
        } else {
            Some(album.coverArt.clone())
        },
        song_count: Some(album.songCount),
        duration: Some(album.duration),
        play_count: Some(album.playCount as i64),
        created: Some(album.createdAt.clone()),
        year: album.year,
        genre: if album.genre.is_empty() {
            None
        } else {
            Some(album.genre.clone())
        },
    }
}

fn folder_name(path: &str) -> String {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(path)
        .to_string()
}

fn artist_album_count(artist_id: i32, conn: &mut SqliteConnection) -> i64 {
    albums::table
        .filter(albums::artistId.eq(artist_id))
        .count()
        .get_result(conn)
        .unwrap_or(0)
}

// ---------- getMusicFolders ----------

async fn get_music_folders(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let rows = match media_folders::table
        .select((media_folders::id, media_folders::path))
        .load::<(i32, String)>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let entries: Vec<MusicFolderEntry> = rows
        .into_iter()
        .map(|(id, path)| MusicFolderEntry {
            id,
            name: folder_name(&path),
        })
        .collect();

    ok(OpenSubSonicResponses::music_folders_response(
        MusicFoldersBody {
            music_folders: MusicFoldersContent {
                music_folder: entries,
            },
        },
    ))
}

// ---------- getIndexes ----------

#[derive(Deserialize)]
struct MusicFolderQuery {
    musicFolderId: Option<i32>,
    ifModifiedSince: Option<i64>,
}

async fn get_indexes(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<MusicFolderQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let mut builder = artists::table.into_boxed();
    if let Some(folder_id) = query.musicFolderId {
        builder = builder.filter(artists::mediaFolderId.eq(folder_id));
    }
    let rows = match builder
        .select((artists::id, artists::name))
        .order(artists::name.asc())
        .load::<(i32, String)>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let mut groups: BTreeMap<String, Vec<IndexArtist>> = BTreeMap::new();
    for (id, name) in rows {
        groups
            .entry(index_letter(&name))
            .or_default()
            .push(IndexArtist {
                id: SubsonicId::Artist(id).encode(),
                name,
            });
    }

    let index: Vec<IndexEntry> = groups
        .into_iter()
        .map(|(name, artist)| IndexEntry { name, artist })
        .collect();

    let last_modified = query
        .ifModifiedSince
        .map(|since| since.to_string())
        .unwrap_or_else(|| "0".to_string());

    ok(OpenSubSonicResponses::indexes_response(IndexesBody {
        indexes: IndexesContent {
            last_modified,
            ignored_articles: IGNORED_ARTICLES.join(" "),
            shortcut: vec![ShortcutEntry {
                id: "mf-1".to_string(),
                name: "Music".to_string(),
            }],
            index,
            child: vec![],
        },
    }))
}

// ---------- getMusicDirectory ----------

#[derive(Deserialize)]
struct IdQuery {
    id: String,
}

async fn get_music_directory(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(entity) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    match entity {
        SubsonicId::MusicFolder(folder_id) => {
            let rows = match artists::table
                .filter(artists::mediaFolderId.eq(folder_id))
                .order(artists::name.asc())
                .load::<Artist>(conn)
            {
                Ok(rows) => rows,
                Err(_) => return not_found(),
            };
            let name = media_folders::table
                .select(media_folders::path)
                .filter(media_folders::id.eq(folder_id))
                .first::<String>(conn)
                .ok()
                .map(|p| folder_name(&p))
                .unwrap_or_default();

            let children: Vec<Child> = rows
                .iter()
                .map(|artist| {
                    let mut child = Child::new_dir(
                        SubsonicId::Artist(artist.id).encode(),
                        Some(query.id.clone()),
                        artist.name.clone(),
                    );
                    if !artist.coverArt.is_empty() {
                        child.cover_art = Some(artist.coverArt.clone());
                    }
                    child
                })
                .collect();

            ok(OpenSubSonicResponses::directory_response(DirectoryBody {
                directory: DirectoryContent {
                    id: query.id,
                    name,
                    child: children,
                },
            }))
        }
        SubsonicId::Artist(artist_id) => {
            let rows = match albums::table
                .filter(albums::artistId.eq(artist_id))
                .order(albums::name.asc())
                .load::<Album>(conn)
            {
                Ok(rows) => rows,
                Err(_) => return not_found(),
            };
            let name = artists::table
                .select(artists::name)
                .filter(artists::id.eq(artist_id))
                .first::<String>(conn)
                .ok()
                .unwrap_or_default();

            let children: Vec<Child> = rows
                .iter()
                .map(|album| {
                    let mut child = Child::new_dir(
                        SubsonicId::Album(album.id).encode(),
                        Some(query.id.clone()),
                        album.name.clone(),
                    );
                    if !album.coverArt.is_empty() {
                        child.cover_art = Some(album.coverArt.clone());
                    }
                    child.artist = if album.artistName.is_empty() {
                        None
                    } else {
                        Some(album.artistName.clone())
                    };
                    child
                })
                .collect();

            ok(OpenSubSonicResponses::directory_response(DirectoryBody {
                directory: DirectoryContent {
                    id: query.id,
                    name,
                    child: children,
                },
            }))
        }
        SubsonicId::Album(album_id) => {
            let rows = match songs::table
                .filter(songs::albumId.eq(album_id))
                .order(diesel::dsl::sql::<diesel::sql_types::Bool>("track IS NULL"))
                .order(songs::track.asc())
                .load::<Song>(conn)
            {
                Ok(rows) => rows,
                Err(_) => return not_found(),
            };
            let name = albums::table
                .select(albums::name)
                .filter(albums::id.eq(album_id))
                .first::<String>(conn)
                .ok()
                .unwrap_or_default();

            let children: Vec<Child> = rows.iter().map(song_to_child).collect();

            ok(OpenSubSonicResponses::directory_response(DirectoryBody {
                directory: DirectoryContent {
                    id: query.id,
                    name,
                    child: children,
                },
            }))
        }
        SubsonicId::Song(_) => not_found(),
    }
}

// ---------- getArtists ----------

async fn get_artists(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<MusicFolderQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let mut builder = artists::table.into_boxed();
    if let Some(folder_id) = query.musicFolderId {
        builder = builder.filter(artists::mediaFolderId.eq(folder_id));
    }
    let rows = match builder.order(artists::name.asc()).load::<Artist>(conn) {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let mut groups: BTreeMap<String, Vec<ArtistID3>> = BTreeMap::new();
    for artist in &rows {
        let album_count = artist_album_count(artist.id, conn) as i32;
        groups
            .entry(index_letter(&artist.name))
            .or_default()
            .push(artist_to_artist_id3(artist, album_count));
    }

    let index: Vec<IndexID3> = groups
        .into_iter()
        .map(|(name, artist)| IndexID3 { name, artist })
        .collect();

    ok(OpenSubSonicResponses::artists_response(ArtistsBody {
        artists: ArtistsContent {
            ignored_articles: IGNORED_ARTICLES.join(" "),
            index,
        },
    }))
}

// ---------- getArtist ----------

async fn get_artist(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Artist(artist_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let artist = match artists::table
        .filter(artists::id.eq(artist_id))
        .first::<Artist>(conn)
        .optional()
    {
        Ok(Some(artist)) => artist,
        _ => return not_found(),
    };

    let albums = match albums::table
        .filter(albums::artistId.eq(artist_id))
        .order(albums::name.asc())
        .load::<Album>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let album_list: Vec<AlbumID3> = albums.iter().map(album_to_album_id3).collect();
    let album_count = albums.len() as i32;

    ok(OpenSubSonicResponses::artist_response(ArtistWithAlbums {
        artist: ArtistDetailContent {
            artist: artist_to_artist_id3(&artist, album_count),
            album: album_list,
        },
    }))
}

// ---------- getArtistInfo / getArtistInfo2 ----------

#[derive(Deserialize)]
struct ArtistInfoQuery {
    id: String,
    count: Option<i32>,
    includeNotPresent: Option<bool>,
}

fn artist_info_body(state: &AppState, id: &str) -> Result<ArtistInfoBody, ()> {
    let Some(SubsonicId::Artist(artist_id)) = SubsonicId::decode(id) else {
        return Err(());
    };

    let conn = &mut state.pool.get().map_err(|_| ())?;

    let artist = artists::table
        .filter(artists::id.eq(artist_id))
        .first::<Artist>(conn)
        .optional()
        .map_err(|_| ())?
        .ok_or(())?;

    Ok(ArtistInfoBody {
        artist_info: ArtistInfoContent {
            biography: if artist.biography.is_empty() {
                None
            } else {
                Some(artist.biography.clone())
            },
            music_brainz_id: if artist.musicBrainzId.is_empty() {
                None
            } else {
                Some(artist.musicBrainzId.clone())
            },
            small_image_url: if artist.smallImageUrl.is_empty() {
                None
            } else {
                Some(artist.smallImageUrl.clone())
            },
            medium_image_url: if artist.mediumImageUrl.is_empty() {
                None
            } else {
                Some(artist.mediumImageUrl.clone())
            },
            large_image_url: if artist.largeImageUrl.is_empty() {
                None
            } else {
                Some(artist.largeImageUrl.clone())
            },
            similar_artist: vec![],
        },
    })
}

async fn get_artist_info(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<ArtistInfoQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    match artist_info_body(&state, &query.id) {
        Ok(body) => ok(OpenSubSonicResponses::artist_info_response(body)),
        Err(_) => not_found(),
    }
}

async fn get_artist_info2(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<ArtistInfoQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let body = match artist_info_body(&state, &query.id) {
        Ok(body) => body,
        Err(_) => return not_found(),
    };
    ok(OpenSubSonicResponses::artist_info2_response(
        ArtistInfo2Body {
            artist_info2: body.artist_info,
        },
    ))
}

// ---------- getAlbum ----------

async fn get_album(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Album(album_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let album = match albums::table
        .filter(albums::id.eq(album_id))
        .first::<Album>(conn)
        .optional()
    {
        Ok(Some(album)) => album,
        _ => return not_found(),
    };

    let rows = match songs::table
        .filter(songs::albumId.eq(album_id))
        .order(diesel::dsl::sql::<diesel::sql_types::Bool>("track IS NULL"))
        .order(songs::track.asc())
        .load::<Song>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let songs: Vec<Child> = rows.iter().map(song_to_child).collect();

    ok(OpenSubSonicResponses::album_response(AlbumWithSongs {
        album: AlbumDetailContent {
            album: album_to_album_id3(&album),
            song: songs,
        },
    }))
}

// ---------- getAlbumInfo / getAlbumInfo2 ----------

fn album_info_body(state: &AppState, id: &str) -> Result<AlbumInfoBody, ()> {
    let Some(SubsonicId::Album(album_id)) = SubsonicId::decode(id) else {
        return Err(());
    };

    let conn = &mut state.pool.get().map_err(|_| ())?;

    let album = albums::table
        .filter(albums::id.eq(album_id))
        .first::<Album>(conn)
        .optional()
        .map_err(|_| ())?
        .ok_or(())?;

    Ok(AlbumInfoBody {
        album_info: AlbumInfoContent {
            notes: if album.notes.is_empty() {
                None
            } else {
                Some(album.notes.clone())
            },
            music_brainz_id: if album.musicBrainzId.is_empty() {
                None
            } else {
                Some(album.musicBrainzId.clone())
            },
            small_image_url: if album.smallImageUrl.is_empty() {
                None
            } else {
                Some(album.smallImageUrl.clone())
            },
            medium_image_url: if album.mediumImageUrl.is_empty() {
                None
            } else {
                Some(album.mediumImageUrl.clone())
            },
            large_image_url: if album.largeImageUrl.is_empty() {
                None
            } else {
                Some(album.largeImageUrl.clone())
            },
        },
    })
}

async fn get_album_info(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    match album_info_body(&state, &query.id) {
        Ok(body) => ok(OpenSubSonicResponses::album_info_response(body)),
        Err(_) => not_found(),
    }
}

async fn get_album_info2(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let body = match album_info_body(&state, &query.id) {
        Ok(body) => body,
        Err(_) => return not_found(),
    };
    ok(OpenSubSonicResponses::album_info2_response(
        AlbumInfo2Body {
            album_info2: body.album_info,
        },
    ))
}

// ---------- getGenres ----------

#[derive(QueryableByName)]
struct GenreCountRow {
    #[diesel(sql_type = diesel::sql_types::Text)]
    value: String,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    song_count: i64,
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    album_count: i64,
}

async fn get_genres(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let rows = match diesel::sql_query(
        "SELECT genre AS value, COUNT(*) AS song_count, COUNT(DISTINCT albumId) AS album_count \
         FROM songs WHERE genre != '' GROUP BY genre ORDER BY value ASC",
    )
    .load::<GenreCountRow>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let genre_list: Vec<GenreEntry> = rows
        .into_iter()
        .map(|row| GenreEntry {
            song_count: row.song_count,
            album_count: row.album_count,
            value: row.value,
        })
        .collect();

    ok(OpenSubSonicResponses::genres_response(GenresBody {
        genres: GenresContent { genre: genre_list },
    }))
}

// ---------- getSong ----------

async fn get_song(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let song = match songs::table
        .filter(songs::id.eq(song_id))
        .first::<Song>(conn)
        .optional()
    {
        Ok(Some(song)) => song,
        _ => return not_found(),
    };

    let mut child = song_to_child(&song);
    if let Ok(user_id) = users::table
        .select(users::id)
        .filter(users::username.eq(&user.username))
        .first::<i32>(conn)
    {
        #[allow(clippy::collapsible_if)]
        if let Ok(bookmark) = bookmarks::table
            .filter(
                bookmarks::userId
                    .eq(user_id)
                    .and(bookmarks::songId.eq(song_id)),
            )
            .first::<Bookmark>(conn)
        {
            child.bookmark_position = Some(bookmark.position as i64);
        }
    }

    ok(OpenSubSonicResponses::song_response(SongBody {
        song: child,
    }))
}

// ---------- getTopSongs ----------

#[derive(Deserialize)]
struct TopSongsQuery {
    artist: String,
    count: Option<i32>,
}

async fn get_top_songs(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<TopSongsQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let limit = query.count.unwrap_or(50).max(0);

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let artist = match artists::table
        .filter(artists::name.eq(&query.artist))
        .first::<Artist>(conn)
        .optional()
    {
        Ok(Some(artist)) => artist,
        _ => return not_found(),
    };

    let rows = match songs::table
        .filter(songs::artistId.eq(artist.id))
        .order(songs::playCount.desc())
        .limit(limit as i64)
        .load::<Song>(conn)
    {
        Ok(rows) => rows,
        Err(_) => return not_found(),
    };

    let song_list: Vec<Child> = rows.iter().map(song_to_child).collect();

    ok(OpenSubSonicResponses::top_songs_response(TopSongsBody {
        top_songs: TopSongsContent { song: song_list },
    }))
}

// ---------- getSimilarSongs / getSimilarSongs2 ----------

#[derive(Deserialize)]
struct SimilarSongsQuery {
    id: String,
    count: Option<i32>,
}

/// Finds the genre of an artist, album, or song by ID.
fn genre_for_id(state: &AppState, id: &str) -> Result<Option<String>, ()> {
    let Some(entity) = SubsonicId::decode(id) else {
        return Err(());
    };
    let conn = &mut state.pool.get().map_err(|_| ())?;
    let genre = match entity {
        SubsonicId::Artist(artist_id) => songs::table
            .select(songs::genre)
            .filter(songs::artistId.eq(artist_id))
            .filter(songs::genre.ne(""))
            .order(songs::genre.asc())
            .first::<String>(conn)
            .optional()
            .map_err(|_| ())?,
        SubsonicId::Album(album_id) => songs::table
            .select(songs::genre)
            .filter(songs::albumId.eq(album_id))
            .filter(songs::genre.ne(""))
            .order(songs::genre.asc())
            .first::<String>(conn)
            .optional()
            .map_err(|_| ())?,
        SubsonicId::Song(song_id) => songs::table
            .select(songs::genre)
            .filter(songs::id.eq(song_id))
            .first::<String>(conn)
            .optional()
            .map_err(|_| ())?
            .filter(|g| !g.is_empty()),
        SubsonicId::MusicFolder(_) => None,
    };
    Ok(genre)
}

fn similar_songs_for_id(state: &AppState, id: &str, count: i32) -> Result<Vec<Child>, ()> {
    let genre = genre_for_id(state, id)?.unwrap_or_default();
    let conn = &mut state.pool.get().map_err(|_| ())?;

    let mut builder = songs::table.into_boxed();
    if !genre.is_empty() {
        builder = builder.filter(songs::genre.eq(&genre));
    }
    if let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(id) {
        builder = builder.filter(songs::id.ne(song_id));
    }

    let rows = builder
        .order(diesel::dsl::sql::<diesel::sql_types::Integer>("RANDOM()"))
        .limit(count as i64)
        .load::<Song>(conn)
        .map_err(|_| ())?;

    Ok(rows.iter().map(song_to_child).collect())
}

async fn get_similar_songs(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<SimilarSongsQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let count = query.count.unwrap_or(50).max(0);
    match similar_songs_for_id(&state, &query.id, count) {
        Ok(songs) => ok(OpenSubSonicResponses::similar_songs_response(
            SimilarSongsBody {
                similar_songs: SimilarSongsContent { song: songs },
            },
        )),
        Err(_) => not_found(),
    }
}

async fn get_similar_songs2(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<SimilarSongsQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let count = query.count.unwrap_or(50).max(0);
    match similar_songs_for_id(&state, &query.id, count) {
        Ok(songs) => ok(OpenSubSonicResponses::similar_songs2_response(
            SimilarSongs2Body {
                similar_songs2: SimilarSongsContent { song: songs },
            },
        )),
        Err(_) => not_found(),
    }
}

// ---------- getNowPlaying ----------

async fn get_now_playing(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let playing = state
        .now_playing
        .read()
        .expect("now playing lock poisoned")
        .clone();

    let mut entries = Vec::with_capacity(playing.len());
    for item in playing {
        let mut conn = match state.pool.get() {
            Ok(c) => c,
            Err(_) => continue,
        };
        let song = match songs::table
            .filter(songs::id.eq(item.song_id))
            .first::<Song>(&mut conn)
            .optional()
        {
            Ok(Some(song)) => song,
            _ => continue,
        };
        let minutes_ago = (item.started_at.elapsed().as_secs() / 60) as i32;
        entries.push(crate::types::browsing::NowPlayingEntry {
            child: song_to_child(&song),
            username: item.username,
            minutes_ago,
            player_id: item.player_id,
        });
    }

    ok(OpenSubSonicResponses::now_playing_response(
        NowPlayingBody {
            now_playing: NowPlayingContent { entry: entries },
        },
    ))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, album_id, artist_id, song_id, status_of};

    #[tokio::test]
    async fn music_folders_lists_seeded_folder() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getMusicFolders", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        let folders = json["subsonic-response"]["musicFolders"]["musicFolder"]
            .as_array()
            .unwrap();
        assert_eq!(folders.len(), 1);
        assert_eq!(folders[0]["id"], 1);
        assert!(!folders[0]["name"].as_str().unwrap().is_empty());
    }

    #[tokio::test]
    async fn indexes_group_artist_by_letter() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getIndexes", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let indexes = json["subsonic-response"]["indexes"]["index"]
            .as_array()
            .unwrap();
        let t_index = indexes
            .iter()
            .find(|i| i["name"] == "T")
            .expect("letter T index");
        assert_eq!(t_index["artist"][0]["name"], "Test Artist");
    }

    #[tokio::test]
    async fn music_directory_lists_album_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "getMusicDirectory",
                &t.user,
                &format!("&id={}", album_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let dir = &json["subsonic-response"]["directory"];
        assert_eq!(dir["name"], "Test Album");
        assert_eq!(dir["child"].as_array().unwrap().len(), 3);
    }

    #[tokio::test]
    async fn artists_lists_seeded_artist() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getArtists", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let artists = json["subsonic-response"]["artists"]["index"][0]["artist"]
            .as_array()
            .unwrap();
        assert_eq!(artists[0]["name"], "Test Artist");
        assert_eq!(artists[0]["albumCount"], 1);
    }

    #[tokio::test]
    async fn artist_returns_album_entries() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getArtist", &t.user, &format!("&id={}", artist_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["subsonic-response"]["artist"]["name"], "Test Artist");
        let albums = json["subsonic-response"]["artist"]["album"]
            .as_array()
            .unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0]["name"], "Test Album");
    }

    #[tokio::test]
    async fn artist_not_found() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getArtist", &t.user, &format!("&id={}", artist_id(999))),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn artist_info_and_artist_info2() {
        let t = testing::setup(true).await;
        let extra = &format!("&id={}", artist_id(1));
        for endpoint in ["getArtistInfo", "getArtistInfo2"] {
            let (status, json) =
                testing::get_json(&t.app, &testing::auth_uri(endpoint, &t.user, extra)).await;
            assert_eq!(status, StatusCode::OK, "{endpoint}");
            assert_eq!(status_of(&json), "ok", "{endpoint}");
        }
    }

    #[tokio::test]
    async fn album_returns_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getAlbum", &t.user, &format!("&id={}", album_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["subsonic-response"]["album"]["name"], "Test Album");
        let songs = json["subsonic-response"]["album"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 3);
        assert_eq!(songs[0]["title"], "Song One");
        assert_eq!(songs[0]["track"], 1);
    }

    #[tokio::test]
    async fn album_info_and_album_info2() {
        let t = testing::setup(true).await;
        let extra = &format!("&id={}", album_id(1));
        for endpoint in ["getAlbumInfo", "getAlbumInfo2"] {
            let (status, json) =
                testing::get_json(&t.app, &testing::auth_uri(endpoint, &t.user, extra)).await;
            assert_eq!(status, StatusCode::OK, "{endpoint}");
            assert_eq!(status_of(&json), "ok", "{endpoint}");
        }
    }

    #[tokio::test]
    async fn genres_aggregate_song_counts() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getGenres", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let genres = json["subsonic-response"]["genres"]["genre"]
            .as_array()
            .unwrap();
        let rock = genres.iter().find(|g| g["value"] == "Rock").unwrap();
        assert_eq!(rock["songCount"], 2);
        let jazz = genres.iter().find(|g| g["value"] == "Jazz").unwrap();
        assert_eq!(jazz["songCount"], 1);
    }

    #[tokio::test]
    async fn song_returns_child() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSong", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let song = &json["subsonic-response"]["song"];
        assert_eq!(song["title"], "Song One");
        assert_eq!(song["artist"], "Test Artist");
        assert_eq!(song["album"], "Test Album");
        assert_eq!(song["duration"], 180);
    }

    #[tokio::test]
    async fn top_songs_for_artist() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getTopSongs", &t.user, "&artist=Test%20Artist&count=10"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["topSongs"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 3);
    }

    #[tokio::test]
    async fn similar_songs_and_similar_songs2() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSimilarSongs", &t.user, &format!("&id={}", artist_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSimilarSongs2", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["similarSongs2"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0]["title"], "Song Two");
    }

    #[tokio::test]
    async fn now_playing_empty_then_populated() {
        let t = testing::setup(true).await;
        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getNowPlaying", &t.user, "")).await;
        assert_eq!(
            json["subsonic-response"]["nowPlaying"]["entry"]
                .as_array()
                .unwrap()
                .len(),
            0
        );

        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "scrobble",
                &t.user,
                &format!("&id={}&submission=false", song_id(1)),
            ),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getNowPlaying", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let entries = json["subsonic-response"]["nowPlaying"]["entry"]
            .as_array()
            .unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0]["username"], "bob");
        assert_eq!(entries[0]["title"], "Song One");
    }
}
