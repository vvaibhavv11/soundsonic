use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use diesel::prelude::*;
use serde::Deserialize;

use crate::db::models::{Album, Artist, Song, StarredItem};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{albums, artists, songs, starred_items, users};
use crate::state::AppState;
use crate::types::browsing::{
    AlbumID3, ArtistID3, Child, RandomSongsBody, RandomSongsContent, SongsByGenreBody,
    SongsByGenreContent, Starred2Body, Starred2Content, StarredBody, StarredContent,
};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn lists_routes() -> Router<AppState> {
    Router::new()
        .open_route(
            "/getRandomSongs",
            get(get_random_songs).post(get_random_songs),
        )
        .open_route(
            "/getSongsByGenre",
            get(get_songs_by_genre).post(get_songs_by_genre),
        )
        .open_route("/getStarred", get(get_starred).post(get_starred))
        .open_route("/getStarred2", get(get_starred2).post(get_starred2))
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct RandomSongsQuery {
    size: Option<i64>,
    genre: Option<String>,
    fromYear: Option<i32>,
    toYear: Option<i32>,
    musicFolderId: Option<String>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct SongsByGenreQuery {
    genre: String,
    count: Option<i64>,
    offset: Option<i64>,
    musicFolderId: Option<String>,
}

fn ok(response: OpenSubSonicResponses) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (StatusCode::OK, Json(response))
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
        bookmark_position: None,
    }
}

fn album_to_album_id3(album: &Album) -> AlbumID3 {
    AlbumID3 {
        id: SubsonicId::Album(album.id).encode(),
        name: album.name.clone(),
        artist: Some(album.artistName.clone()),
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

fn artist_to_artist_id3(artist: &Artist, album_count: Option<i32>) -> ArtistID3 {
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
        album_count,
    }
}

async fn get_random_songs(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<RandomSongsQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let limit = query.size.unwrap_or(10).min(500);

    let mut builder = songs::table.into_boxed();
    if let Some(ref genre) = query.genre {
        builder = builder.filter(songs::genre.eq(genre));
    }
    if let Some(from) = query.fromYear {
        builder = builder.filter(songs::year.ge(from));
    }
    if let Some(to) = query.toYear {
        builder = builder.filter(songs::year.le(to));
    }

    let rows: Vec<Song> = builder
        .order(diesel::dsl::sql::<diesel::sql_types::Integer>("RANDOM()"))
        .limit(limit)
        .load(conn)
        .unwrap_or_default();

    let children: Vec<Child> = rows.iter().map(|s| song_to_child(s)).collect();

    ok(OpenSubSonicResponses::random_songs_response(
        RandomSongsBody {
            random_songs: RandomSongsContent { song: children },
        },
    ))
}

async fn get_songs_by_genre(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<SongsByGenreQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let count = query.count.unwrap_or(10).min(500);
    let offset = query.offset.unwrap_or(0);

    let rows: Vec<Song> = songs::table
        .filter(songs::genre.eq(&query.genre))
        .offset(offset)
        .limit(count)
        .load(conn)
        .unwrap_or_default();

    let children: Vec<Child> = rows.iter().map(|s| song_to_child(s)).collect();

    ok(OpenSubSonicResponses::songs_by_genre_response(
        SongsByGenreBody {
            songs_by_genre: SongsByGenreContent { song: children },
        },
    ))
}

async fn get_starred(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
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

    let starred: Vec<StarredItem> = starred_items::table
        .filter(starred_items::userId.eq(user_id))
        .load(conn)
        .unwrap_or_default();

    let mut artist_children = Vec::new();
    let mut album_children = Vec::new();
    let mut song_children = Vec::new();

    for item in &starred {
        match item.itemType.as_str() {
            "artist" => {
                if let Some(SubsonicId::Artist(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(a) = artists::table
                        .filter(artists::id.eq(id))
                        .first::<Artist>(conn)
                    {
                        artist_children.push(Child::new_dir(
                            SubsonicId::Artist(a.id).encode(),
                            None,
                            a.name.clone(),
                        ));
                    }
                }
            }
            "album" => {
                if let Some(SubsonicId::Album(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(a) = albums::table.filter(albums::id.eq(id)).first::<Album>(conn) {
                        let mut c =
                            Child::new_dir(SubsonicId::Album(a.id).encode(), None, a.name.clone());
                        c.artist = Some(a.artistName.clone());
                        c.cover_art = if a.coverArt.is_empty() {
                            None
                        } else {
                            Some(a.coverArt.clone())
                        };
                        album_children.push(c);
                    }
                }
            }
            "song" => {
                if let Some(SubsonicId::Song(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(s) = songs::table.filter(songs::id.eq(id)).first::<Song>(conn) {
                        song_children.push(song_to_child(&s));
                    }
                }
            }
            _ => {}
        }
    }

    ok(OpenSubSonicResponses::starred_response(StarredBody {
        starred: StarredContent {
            artist: artist_children,
            album: album_children,
            song: song_children,
        },
    }))
}

async fn get_starred2(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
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

    let starred: Vec<StarredItem> = starred_items::table
        .filter(starred_items::userId.eq(user_id))
        .load(conn)
        .unwrap_or_default();

    let mut artist_id3s = Vec::new();
    let mut album_id3s = Vec::new();
    let mut song_children = Vec::new();

    for item in &starred {
        match item.itemType.as_str() {
            "artist" => {
                if let Some(SubsonicId::Artist(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(a) = artists::table
                        .filter(artists::id.eq(id))
                        .first::<Artist>(conn)
                    {
                        let count = albums::table
                            .filter(albums::artistId.eq(a.id))
                            .count()
                            .get_result::<i64>(conn)
                            .unwrap_or(0) as i32;
                        artist_id3s.push(artist_to_artist_id3(&a, Some(count)));
                    }
                }
            }
            "album" => {
                if let Some(SubsonicId::Album(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(a) = albums::table.filter(albums::id.eq(id)).first::<Album>(conn) {
                        album_id3s.push(album_to_album_id3(&a));
                    }
                }
            }
            "song" => {
                if let Some(SubsonicId::Song(id)) = SubsonicId::decode(&item.itemId) {
                    if let Ok(s) = songs::table.filter(songs::id.eq(id)).first::<Song>(conn) {
                        song_children.push(song_to_child(&s));
                    }
                }
            }
            _ => {}
        }
    }

    ok(OpenSubSonicResponses::starred2_response(Starred2Body {
        starred2: Starred2Content {
            artist: artist_id3s,
            album: album_id3s,
            song: song_children,
        },
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, song_id};

    #[tokio::test]
    async fn random_songs_returns_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getRandomSongs", &t.user, "&size=10"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["randomSongs"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 3);
        let titles: Vec<&str> = songs.iter().filter_map(|s| s["title"].as_str()).collect();
        assert!(titles.contains(&"Song One"));
        assert!(titles.contains(&"Song Three"));
    }

    #[tokio::test]
    async fn songs_by_genre_filters() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSongsByGenre", &t.user, "&genre=Rock"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json["subsonic-response"]["songsByGenre"]["song"]
                .as_array()
                .unwrap()
                .len(),
            2
        );

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSongsByGenre", &t.user, "&genre=Jazz"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["songsByGenre"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0]["title"], "Song Three");

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSongsByGenre", &t.user, "&genre=NoSuchGenre"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json["subsonic-response"]["songsByGenre"]["song"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn starred_empty_then_populated() {
        let t = testing::setup(true).await;
        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred", &t.user, "")).await;
        assert_eq!(
            json["subsonic-response"]["starred"]["song"]
                .as_array()
                .unwrap()
                .len(),
            0
        );

        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("star", &t.user, &format!("&id={}", song_id(2))),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["starred"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0]["title"], "Song Two");
        assert_eq!(songs[0]["id"], song_id(2));
    }

    #[tokio::test]
    async fn starred2_groups_by_type() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "star",
                &t.user,
                &format!(
                    "&id={}&albumId={}&artistId={}",
                    song_id(1),
                    testing::album_id(1),
                    testing::artist_id(1)
                ),
            ),
        )
        .await;

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred2", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json["subsonic-response"]["starred2"]["song"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            json["subsonic-response"]["starred2"]["album"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            json["subsonic-response"]["starred2"]["artist"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            json["subsonic-response"]["starred2"]["artist"][0]["name"],
            "Test Artist"
        );
    }

    #[tokio::test]
    async fn starred_is_per_user() {
        let t = testing::setup(true).await;
        let _ = testing::get_json(
            &t.app,
            &testing::auth_uri("star", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred", &t.admin, "")).await;
        assert_eq!(
            json["subsonic-response"]["starred"]["song"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn random_songs_respects_year_range() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getRandomSongs", &t.user, "&fromYear=2021&toYear=2022"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["randomSongs"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 2);
    }
}
