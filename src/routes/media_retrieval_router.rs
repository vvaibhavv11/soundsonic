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
use tokio_util::io::ReaderStream;

use crate::db::models::Song;
use crate::routes::OpenSubsonicRouterExt;
use crate::scanner::find_cover_art_path;
use crate::schema::songs;
use crate::state::AppState;
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn media_retrieval_routes() -> Router<AppState> {
    Router::new()
        .open_route("/stream", get(stream).post(stream))
        .open_route("/download", get(download).post(download))
        .open_route("/getCoverArt", get(get_cover_art).post(get_cover_art))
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

async fn stream(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<StreamQuery>,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    serve_audio_file(&state, &query.id, false).await
}

async fn download(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
    Query(query): Query<IdQuery>,
) -> Result<(StatusCode, HeaderMap, Body), (StatusCode, Json<OpenSubSonicResponses>)> {
    serve_audio_file(&state, &query.id, true).await
}

async fn serve_audio_file(
    state: &AppState,
    id: &str,
    as_download: bool,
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

    let file = File::open(&song.path)
        .await
        .map_err(|_| error_json(OpenSubsonicErrorCode::NotFound))?;

    let stream = ReaderStream::new(file);
    let body = Body::from_stream(stream);

    let mut headers = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(&song.contentType) {
        headers.insert(header::CONTENT_TYPE, v);
    }
    if song.size > 0 {
        headers.insert(header::CONTENT_LENGTH, HeaderValue::from(song.size));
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

    Ok((StatusCode::OK, headers, body))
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
