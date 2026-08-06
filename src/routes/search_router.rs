use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use diesel::prelude::*;
use serde::Deserialize;

use crate::db::models::{Album, Artist, Song};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{albums, artists, songs};
use crate::state::AppState;
use crate::types::browsing::{
    AlbumID3, ArtistID3, Child, SearchResult2Body, SearchResult2Content, SearchResult3Body,
    SearchResult3Content,
};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn search_routes() -> Router<AppState> {
    Router::new()
        .open_route("/search2", get(search2).post(search2))
        .open_route("/search3", get(search3).post(search3))
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct SearchQuery {
    query: String,
    artistCount: Option<i64>,
    artistOffset: Option<i64>,
    albumCount: Option<i64>,
    albumOffset: Option<i64>,
    songCount: Option<i64>,
    songOffset: Option<i64>,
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

async fn search2(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<SearchQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let pattern = format!("%{}%", query.query);
    let artist_limit = query.artistCount.unwrap_or(20);
    let artist_offset = query.artistOffset.unwrap_or(0);
    let album_limit = query.albumCount.unwrap_or(20);
    let album_offset = query.albumOffset.unwrap_or(0);
    let song_limit = query.songCount.unwrap_or(20);
    let song_offset = query.songOffset.unwrap_or(0);

    let found_artists: Vec<Artist> = artists::table
        .filter(artists::name.like(&pattern))
        .offset(artist_offset)
        .limit(artist_limit)
        .load(conn)
        .unwrap_or_default();

    let found_albums: Vec<Album> = albums::table
        .filter(albums::name.like(&pattern))
        .offset(album_offset)
        .limit(album_limit)
        .load(conn)
        .unwrap_or_default();

    let found_songs: Vec<Song> = songs::table
        .filter(songs::title.like(&pattern))
        .offset(song_offset)
        .limit(song_limit)
        .load(conn)
        .unwrap_or_default();

    let artist_children: Vec<Child> = found_artists
        .iter()
        .map(|a| Child::new_dir(SubsonicId::Artist(a.id).encode(), None, a.name.clone()))
        .collect();

    let album_children: Vec<Child> = found_albums
        .iter()
        .map(|a| {
            let mut c = Child::new_dir(SubsonicId::Album(a.id).encode(), None, a.name.clone());
            c.artist = Some(a.artistName.clone());
            c.cover_art = if a.coverArt.is_empty() {
                None
            } else {
                Some(a.coverArt.clone())
            };
            c.year = a.year;
            c
        })
        .collect();

    let song_children: Vec<Child> = found_songs.iter().map(|s| song_to_child(s)).collect();

    ok(OpenSubSonicResponses::search_result2_response(
        SearchResult2Body {
            search_result2: SearchResult2Content {
                artist: artist_children,
                album: album_children,
                song: song_children,
            },
        },
    ))
}

async fn search3(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<SearchQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let pattern = format!("%{}%", query.query);
    let artist_limit = query.artistCount.unwrap_or(20);
    let artist_offset = query.artistOffset.unwrap_or(0);
    let album_limit = query.albumCount.unwrap_or(20);
    let album_offset = query.albumOffset.unwrap_or(0);
    let song_limit = query.songCount.unwrap_or(20);
    let song_offset = query.songOffset.unwrap_or(0);

    let found_artists: Vec<Artist> = artists::table
        .filter(artists::name.like(&pattern))
        .offset(artist_offset)
        .limit(artist_limit)
        .load(conn)
        .unwrap_or_default();

    let found_albums: Vec<Album> = albums::table
        .filter(albums::name.like(&pattern))
        .offset(album_offset)
        .limit(album_limit)
        .load(conn)
        .unwrap_or_default();

    let found_songs: Vec<Song> = songs::table
        .filter(songs::title.like(&pattern))
        .offset(song_offset)
        .limit(song_limit)
        .load(conn)
        .unwrap_or_default();

    let artist_id3s: Vec<ArtistID3> = found_artists
        .iter()
        .map(|a| {
            let count: i32 = albums::table
                .filter(albums::artistId.eq(a.id))
                .count()
                .get_result::<i64>(conn)
                .unwrap_or(0) as i32;
            artist_to_artist_id3(a, Some(count))
        })
        .collect();

    let album_id3s: Vec<AlbumID3> = found_albums.iter().map(|a| album_to_album_id3(a)).collect();

    let song_children: Vec<Child> = found_songs.iter().map(|s| song_to_child(s)).collect();

    ok(OpenSubSonicResponses::search_result3_response(
        SearchResult3Body {
            search_result3: SearchResult3Content {
                artist: artist_id3s,
                album: album_id3s,
                song: song_children,
            },
        },
    ))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, status_of};

    #[tokio::test]
    async fn search2_finds_songs_and_artists() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "search2",
                &t.user,
                "&query=Song&songCount=10&albumCount=10&artistCount=10",
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        let songs = json["subsonic-response"]["searchResult2"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 3);

        let (_, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("search2", &t.user, "&query=Test%20Artist"),
        )
        .await;
        let artists = json["subsonic-response"]["searchResult2"]["artist"]
            .as_array()
            .unwrap();
        assert!(!artists.is_empty());
        assert_eq!(artists[0]["title"], "Test Artist");
    }

    #[tokio::test]
    async fn search2_no_match_returns_empty() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("search2", &t.user, "&query=zzzznothing"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json["subsonic-response"]["searchResult2"]["song"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn search3_finds_songs() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("search3", &t.user, "&query=Song%20Two"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        let songs = json["subsonic-response"]["searchResult3"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0]["title"], "Song Two");
    }

    #[tokio::test]
    async fn search3_finds_album() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("search3", &t.user, "&query=Test%20Album"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let albums = json["subsonic-response"]["searchResult3"]["album"]
            .as_array()
            .unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0]["name"], "Test Album");
    }
}
