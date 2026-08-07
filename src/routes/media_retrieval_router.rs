use axum::{
    Json, Router,
    body::Body,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    routing::get,
};
use diesel::prelude::*;
use serde::Deserialize;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt, SeekFrom};
use tokio_util::io::ReaderStream;

use crate::db::models::Song;
use crate::lyrics::read_song_lyrics;
use crate::routes::OpenSubsonicRouterExt;
use crate::scanner::find_cover_art_path;
use crate::schema::songs;
use crate::state::AppState;
use crate::types::lyrics::{LyricsBody, LyricsListBody, StructuredLyrics};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn media_retrieval_routes() -> Router<AppState> {
    Router::new()
        .open_route("/stream", get(stream).post(stream).head(stream))
        .open_route("/download", get(download).post(download))
        .open_route("/getCoverArt", get(get_cover_art).post(get_cover_art))
        .open_route("/getLyrics", get(get_lyrics).post(get_lyrics))
        .open_route(
            "/getLyricsBySongId",
            get(get_lyrics_by_song_id).post(get_lyrics_by_song_id),
        )
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct StreamQuery {
    id: String,
    maxBitRate: Option<i32>,
    format: Option<String>,
    timeOffset: Option<i32>,
    estimateContentLength: Option<String>,
}

#[derive(Deserialize)]
struct IdQuery {
    id: String,
}

#[derive(Deserialize)]
struct CoverArtQuery {
    id: String,
    #[allow(dead_code)]
    size: Option<i32>,
}

fn error_json(code: OpenSubsonicErrorCode) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::NOT_FOUND,
        Json(OpenSubSonicResponses::open_subsonic_response_error(code)),
    )
}

/// Result of parsing a request `Range` header.
enum ByteRange {
    /// A single satisfiable byte range (inclusive start/end).
    Satisfiable(u64, u64),
    /// A well-formed range that cannot be satisfied (e.g. start beyond EOF).
    Unsatisfiable,
    /// No usable range (missing header, multi-range, or unparseable): serve the whole file.
    Full,
}

fn parse_byte_range(value: Option<&HeaderValue>, file_len: u64) -> ByteRange {
    if file_len == 0 {
        return ByteRange::Full;
    }
    let Some(value) = value else {
        return ByteRange::Full;
    };
    let Ok(spec) = value.to_str().map(|s| s.strip_prefix("bytes=")) else {
        return ByteRange::Full;
    };
    let Some(spec) = spec else {
        return ByteRange::Full;
    };
    let mut segments = spec.split(',');
    let Some(first) = segments.next() else {
        return ByteRange::Full;
    };
    if segments.next().is_some() {
        // Multiple ranges are not supported; serve the full file (RFC 7233 §4.1).
        return ByteRange::Full;
    }

    let last = file_len - 1;
    if let Some(n) = first.strip_prefix('-') {
        // Suffix range "bytes=-N": last N bytes.
        match n.trim().parse::<u64>() {
            Ok(0) => ByteRange::Unsatisfiable,
            Ok(n) => {
                if n >= file_len {
                    ByteRange::Satisfiable(0, last)
                } else {
                    ByteRange::Satisfiable(file_len - n, last)
                }
            }
            Err(_) => ByteRange::Full,
        }
    } else if let Some((start_str, end_str)) = first.split_once('-') {
        let Ok(start) = start_str.trim().parse::<u64>() else {
            return ByteRange::Full;
        };
        if start >= file_len {
            return ByteRange::Unsatisfiable;
        }
        let end = if end_str.trim().is_empty() {
            last
        } else {
            let Ok(end) = end_str.trim().parse::<u64>() else {
                return ByteRange::Full;
            };
            if end < start {
                return ByteRange::Unsatisfiable;
            }
            end.min(last)
        };
        ByteRange::Satisfiable(start, end)
    } else {
        ByteRange::Full
    }
}

async fn stream(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    headers: HeaderMap,
    Query(query): Query<StreamQuery>,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    serve_audio_file(&state, &query.id, false, query.timeOffset, &headers).await
}

async fn download(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    serve_audio_file(&state, &query.id, true, None, &HeaderMap::new()).await
}

async fn serve_audio_file(
    state: &AppState,
    id: &str,
    as_download: bool,
    time_offset: Option<i32>,
    request_headers: &HeaderMap,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(id) else {
        return Err(error_json(OpenSubsonicErrorCode::NotFound));
    };

    let pool = state.pool.clone();
    let song: Song = tokio::task::spawn_blocking(move || {
        let conn = &mut pool.get().ok()?;
        songs::table
            .filter(songs::id.eq(song_id))
            .first::<Song>(conn)
            .ok()
    })
    .await
    .map_err(|_| error_json(OpenSubsonicErrorCode::Generic))?
    .ok_or_else(|| error_json(OpenSubsonicErrorCode::NotFound))?;

    let mut file = File::open(&song.path)
        .await
        .map_err(|_| error_json(OpenSubsonicErrorCode::NotFound))?;
    let file_len = file
        .metadata()
        .await
        .map(|m| m.len())
        .unwrap_or_else(|_| song.size.max(0) as u64);

    let mut headers = HeaderMap::new();
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    if let Ok(v) = HeaderValue::from_str(&song.contentType) {
        headers.insert(header::CONTENT_TYPE, v);
    }
    if as_download {
        let filename = std::path::Path::new(&song.path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("download");
        if let Ok(v) = HeaderValue::from_str(&format!("attachment; filename=\"{filename}\"")) {
            headers.insert(header::CONTENT_DISPOSITION, v);
        }
    }

    let mut start = 0u64;
    let mut end = file_len.saturating_sub(1); // inclusive; file_len-1 when non-empty
    let mut status = StatusCode::OK;

    if !as_download {
        if let Some(offset) = time_offset.filter(|o| *o > 0) {
            // timeOffset (seconds -> bytes via bitrate in kbps) takes precedence over Range.
            // bitrate kbps * 1000 bits/s / 8 bits/byte = bitrate * 125 bytes/s.
            let offset_bytes = (offset as u64).saturating_mul((song.bitRate.max(0) as u64) * 125);
            start = offset_bytes.min(file_len);
        } else {
            match parse_byte_range(request_headers.get(header::RANGE), file_len) {
                ByteRange::Satisfiable(s, e) => {
                    start = s;
                    end = e;
                    status = StatusCode::PARTIAL_CONTENT;
                    if let Ok(v) = HeaderValue::from_str(&format!("bytes {start}-{end}/{file_len}"))
                    {
                        headers.insert(header::CONTENT_RANGE, v);
                    }
                }
                ByteRange::Unsatisfiable => {
                    if let Ok(v) = HeaderValue::from_str(&format!("bytes */{file_len}")) {
                        headers.insert(header::CONTENT_RANGE, v);
                    }
                    return Ok((StatusCode::RANGE_NOT_SATISFIABLE, headers, Body::empty()));
                }
                ByteRange::Full => {}
            }
        }
    }

    let body_len = if file_len == 0 { 0 } else { end - start + 1 };
    headers.insert(header::CONTENT_LENGTH, HeaderValue::from(body_len as i64));

    if start > 0 {
        file.seek(SeekFrom::Start(start))
            .await
            .map_err(|_| error_json(OpenSubsonicErrorCode::Generic))?;
    }

    let body = Body::from_stream(ReaderStream::new(file.take(body_len)));
    Ok((status, headers, body))
}

#[derive(Deserialize)]
#[allow(dead_code)]
struct LyricsQuery {
    artist: Option<String>,
    title: Option<String>,
}

async fn get_lyrics(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<LyricsQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let pool = state.pool.clone();
    let artist = query.artist.clone();
    let title = query.title.clone();

    let song: Option<Song> = tokio::task::spawn_blocking(move || {
        let conn = &mut match pool.get() {
            Ok(c) => c,
            Err(_) => return None,
        };
        let mut q = songs::table.into_boxed();
        if let Some(artist) = &artist {
            q = q.filter(songs::artistName.eq(artist));
        }
        if let Some(title) = &title {
            q = q.filter(songs::title.eq(title));
        }
        q.first::<Song>(conn).ok()
    })
    .await
    .unwrap_or(None);

    let empty = LyricsBody {
        artist: String::new(),
        title: String::new(),
        value: String::new(),
    };

    let Some(song) = song else {
        return (
            StatusCode::OK,
            Json(OpenSubSonicResponses::lyrics_response(empty)),
        );
    };

    let artist = song.artistName.clone();
    let title = song.title.clone();
    let path = song.path.clone();
    let extract_artist = artist.clone();
    let extract_title = title.clone();
    let structured: Vec<StructuredLyrics> = tokio::task::spawn_blocking(move || {
        read_song_lyrics(&path, &extract_artist, &extract_title)
    })
    .await
    .unwrap_or_default();

    let body = structured
        .iter()
        .find(|s| !s.synced)
        .or_else(|| structured.first())
        .map(|s| LyricsBody {
            artist: s.displayArtist.clone().unwrap_or(artist),
            title: s.displayTitle.clone().unwrap_or(title),
            value: s
                .line
                .iter()
                .map(|l| l.value.clone())
                .collect::<Vec<_>>()
                .join("\n"),
        })
        .unwrap_or(empty);

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::lyrics_response(body)),
    )
}

async fn get_lyrics_by_song_id(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(&query.id) else {
        return error_json(OpenSubsonicErrorCode::NotFound);
    };

    let pool = state.pool.clone();
    let song: Option<Song> = tokio::task::spawn_blocking(move || {
        let conn = &mut match pool.get() {
            Ok(c) => c,
            Err(_) => return None,
        };
        songs::table
            .filter(songs::id.eq(song_id))
            .first::<Song>(conn)
            .ok()
    })
    .await
    .unwrap_or(None);

    let Some(song) = song else {
        return error_json(OpenSubsonicErrorCode::NotFound);
    };

    let artist = song.artistName.clone();
    let title = song.title.clone();
    let path = song.path.clone();
    let structured: Vec<StructuredLyrics> =
        tokio::task::spawn_blocking(move || read_song_lyrics(&path, &artist, &title))
            .await
            .unwrap_or_default();

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::lyrics_list_response(
            LyricsListBody {
                structuredLyrics: structured,
            },
        )),
    )
}

async fn get_cover_art(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<CoverArtQuery>,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    let cover_id = query.id.clone();
    let pool = state.pool.clone();

    let art_path: String = tokio::task::spawn_blocking(move || {
        let conn = &mut pool.get().ok()?;
        find_cover_art_path(conn, &cover_id)
    })
    .await
    .map_err(|_| error_json(OpenSubsonicErrorCode::Generic))?
    .ok_or_else(|| error_json(OpenSubsonicErrorCode::NotFound))?;

    let file = File::open(&art_path)
        .await
        .map_err(|_| error_json(OpenSubsonicErrorCode::NotFound))?;

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut headers = HeaderMap::new();
    let content_type = if art_path.ends_with(".png") {
        "image/png"
    } else {
        "image/jpeg"
    };
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(content_type));

    Ok((StatusCode::OK, headers, body))
}

#[cfg(test)]
mod tests {
    use axum::http::{StatusCode, header};
    use tower::ServiceExt;

    use crate::testing::{self, LYRICS_VALUE, song_id, status_of};

    #[tokio::test]
    async fn stream_serves_audio_bytes() {
        let t = testing::setup(true).await;
        let (status, headers, bytes) = testing::get_bytes(
            &t.app,
            &testing::auth_uri("stream", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "audio/wav");
        assert!(bytes.len() > 1000);

        let expected = std::fs::metadata(t.fixture_dir.join("song_1.wav"))
            .unwrap()
            .len() as usize;
        assert_eq!(bytes.len(), expected);
    }

    #[tokio::test]
    async fn stream_supports_byte_range() {
        let t = testing::setup(true).await;
        let request = axum::http::Request::builder()
            .uri(testing::auth_uri(
                "stream",
                &t.user,
                &format!("&id={}", song_id(1)),
            ))
            .header(header::RANGE, "bytes=0-9")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = t.app.clone().oneshot(request).await.expect("oneshot");
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
            .await
            .unwrap()
            .to_vec();
        assert_eq!(status, StatusCode::PARTIAL_CONTENT);
        assert_eq!(bytes.len(), 10);
        let file_len = std::fs::metadata(t.fixture_dir.join("song_1.wav"))
            .unwrap()
            .len();
        assert_eq!(
            headers
                .get(header::CONTENT_RANGE)
                .unwrap()
                .to_str()
                .unwrap(),
            format!("bytes 0-9/{file_len}")
        );
    }

    #[tokio::test]
    async fn stream_unknown_song_returns_404() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("stream", &t.user, &format!("&id={}", song_id(999))),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn download_attaches_disposition() {
        let t = testing::setup(true).await;
        let (status, headers, bytes) = testing::get_bytes(
            &t.app,
            &testing::auth_uri("download", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            headers.get(header::CONTENT_DISPOSITION).unwrap(),
            "attachment; filename=\"song_1.wav\""
        );
        assert!(bytes.len() > 1000);
    }

    #[tokio::test]
    async fn cover_art_serves_png() {
        let t = testing::setup(true).await;
        let (status, headers, bytes) = testing::get_bytes(
            &t.app,
            &testing::auth_uri(
                "getCoverArt",
                &t.user,
                &format!("&id={}", testing::album_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers.get(header::CONTENT_TYPE).unwrap(), "image/png");
        assert_eq!(bytes.len(), 69);

        let (status, _, _) = testing::get_bytes(
            &t.app,
            &testing::auth_uri("getCoverArt", &t.user, "&id=al-999"),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn lyrics_from_sidecar_by_artist_title() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "getLyrics",
                &t.user,
                "&artist=Test%20Artist&title=Song%20One",
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        assert_eq!(json["subsonic-response"]["value"], LYRICS_VALUE);
    }

    #[tokio::test]
    async fn lyrics_by_song_id() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getLyricsBySongId", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let structured = json["subsonic-response"]["structuredLyrics"]
            .as_array()
            .unwrap();
        assert_eq!(structured.len(), 1);
        assert_eq!(structured[0]["lang"], "und");
        assert_eq!(structured[0]["synced"], true);
        let lines: Vec<&str> = structured[0]["line"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|l| l["value"].as_str())
            .collect();
        assert_eq!(lines, vec!["First line of lyrics", "Second line of lyrics"]);
    }

    #[tokio::test]
    async fn lyrics_empty_when_no_sidecar() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "getLyrics",
                &t.user,
                "&artist=Test%20Artist&title=Song%20Two",
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["subsonic-response"]["value"], "");
    }
}
