use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::Ordering;

use diesel::prelude::*;
use lofty::file::AudioFile;
use lofty::prelude::*;
use walkdir::WalkDir;

use crate::db::models::{NewAlbum, NewArtist, NewSong};
use crate::schema::{albums, artists, genres, media_folders, songs};
use crate::state::{AdminEventLevel, AppState};

const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "ogg", "opus", "m4a", "aac", "wav", "wma", "ape", "wv", "aiff", "dsf",
];

const COVER_FILENAMES: &[&str] = &[
    "cover.jpg",
    "cover.png",
    "folder.jpg",
    "folder.png",
    "front.jpg",
    "front.png",
    "album.jpg",
    "album.png",
    "artwork.jpg",
    "artwork.png",
];

fn content_type_for_suffix(suffix: &str) -> &'static str {
    match suffix {
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "ogg" => "audio/ogg",
        "opus" => "audio/opus",
        "m4a" | "aac" => "audio/mp4",
        "wav" => "audio/wav",
        "wma" => "audio/x-ms-wma",
        "ape" => "audio/x-ape",
        "wv" => "audio/x-wavpack",
        "aiff" => "audio/aiff",
        "dsf" => "audio/x-dsf",
        _ => "application/octet-stream",
    }
}

pub fn start_scan(state: AppState) {
    if state
        .scanning
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }

    state.scan_count.store(0, Ordering::Relaxed);
    state.record_event(AdminEventLevel::Info, "Library scan started.");

    tokio::task::spawn_blocking(move || {
        let result = run_scan(&state);
        state.scanning.store(false, Ordering::Relaxed);
        match result {
            Ok(count) => {
                state.record_event(
                    AdminEventLevel::Info,
                    format!("Library scan completed. {count} tracks indexed."),
                );
            }
            Err(e) => {
                state.record_event(AdminEventLevel::Error, format!("Library scan failed: {e}"));
            }
        }
    });
}

fn run_scan(state: &AppState) -> Result<usize, String> {
    let conn = &mut state.pool.get().map_err(|e| e.to_string())?;

    let folders: Vec<crate::db::models::MediaFolder> =
        media_folders::table.load(conn).map_err(|e| e.to_string())?;

    if folders.is_empty() {
        return Ok(0);
    }

    let mut total_count: usize = 0;
    let mut artist_cache: HashMap<(String, i32), i32> = HashMap::new();
    let mut album_cache: HashMap<(String, String, i32), i32> = HashMap::new();
    let mut genre_set: HashMap<String, i32> = HashMap::new();

    let existing_genres: Vec<crate::db::models::Genre> =
        genres::table.load(conn).unwrap_or_default();
    for g in existing_genres {
        genre_set.insert(g.name.clone(), g.id);
    }

    for folder in &folders {
        let folder_path = Path::new(&folder.path);
        if !folder_path.is_dir() {
            continue;
        }

        for entry in WalkDir::new(folder_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let ext = match path.extension().and_then(|e| e.to_str()) {
                Some(e) => e.to_lowercase(),
                None => continue,
            };

            if !AUDIO_EXTENSIONS.contains(&ext.as_str()) {
                continue;
            }

            if let Err(e) = process_audio_file(
                conn,
                path,
                &ext,
                folder.id,
                &mut artist_cache,
                &mut album_cache,
                &mut genre_set,
            ) {
                eprintln!("Skipping {}: {}", path.display(), e);
                continue;
            }

            total_count += 1;
            state.scan_count.store(total_count, Ordering::Relaxed);
        }
    }

    for folder in &folders {
        update_album_stats(conn, folder.id);
    }

    Ok(total_count)
}

fn process_audio_file(
    conn: &mut SqliteConnection,
    path: &Path,
    suffix: &str,
    media_folder_id: i32,
    artist_cache: &mut HashMap<(String, i32), i32>,
    album_cache: &mut HashMap<(String, String, i32), i32>,
    genre_set: &mut HashMap<String, i32>,
) -> Result<(), String> {
    let abs_path = path
        .to_str()
        .ok_or_else(|| "non-UTF-8 path".to_string())?
        .to_string();

    let existing: Option<i32> = songs::table
        .select(songs::id)
        .filter(songs::path.eq(&abs_path))
        .first(conn)
        .optional()
        .map_err(|e| e.to_string())?;
    if existing.is_some() {
        return Ok(());
    }

    let tagged_file = lofty::read_from_path(path).map_err(|e| e.to_string())?;
    let properties = tagged_file.properties();
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag());

    let title = tag
        .and_then(|t| t.title().map(|s| s.to_string()))
        .unwrap_or_else(|| {
            path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Unknown")
                .to_string()
        });

    let artist_name = tag
        .and_then(|t| t.artist().map(|s| s.to_string()))
        .unwrap_or_else(|| "Unknown Artist".to_string());

    let album_name = tag
        .and_then(|t| t.album().map(|s| s.to_string()))
        .unwrap_or_else(|| "Unknown Album".to_string());

    let track = tag.and_then(|t| t.track().map(|n| n as i32));
    let disc = tag.and_then(|t| t.disk().map(|n| n as i32));
    let year = tag.and_then(|t| t.year().map(|n| n as i32));
    let genre_str = tag
        .and_then(|t| t.genre().map(|s| s.to_string()))
        .unwrap_or_default();

    let duration = properties.duration().as_secs() as i32;
    let bit_rate = properties.audio_bitrate().map(|b| b as i32);
    let sample_rate = properties.sample_rate().map(|s| s as i32);
    let channels = properties.channels().map(|c| c as i32);
    let bit_depth = properties.bit_depth().map(|b| b as i32);

    let file_size = std::fs::metadata(path).map(|m| m.len() as i32).unwrap_or(0);

    let content_type = content_type_for_suffix(suffix).to_string();

    let artist_key = (artist_name.clone(), media_folder_id);
    let artist_id = if let Some(&id) = artist_cache.get(&artist_key) {
        id
    } else {
        let id = find_or_create_artist(conn, &artist_name, media_folder_id)?;
        artist_cache.insert(artist_key, id);
        id
    };

    let album_key = (album_name.clone(), artist_name.clone(), media_folder_id);
    let album_id = if let Some(&id) = album_cache.get(&album_key) {
        id
    } else {
        let id = find_or_create_album(
            conn,
            &album_name,
            artist_id,
            &artist_name,
            media_folder_id,
            year,
            &genre_str,
            path,
        )?;
        album_cache.insert(album_key, id);
        id
    };

    if !genre_str.is_empty() && !genre_set.contains_key(&genre_str) {
        let _ = diesel::insert_or_ignore_into(genres::table)
            .values(genres::name.eq(&genre_str))
            .execute(conn);
        if let Ok(gid) = genres::table
            .select(genres::id)
            .filter(genres::name.eq(&genre_str))
            .first::<i32>(conn)
        {
            genre_set.insert(genre_str.clone(), gid);
        }
    }

    let cover_art = format!("al-{album_id}");

    let new_song = NewSong {
        title,
        albumId: album_id,
        artistId: artist_id,
        mediaFolderId: media_folder_id,
        path: abs_path,
        suffix: suffix.to_string(),
        contentType: content_type,
        artistName: Some(artist_name),
        albumName: Some(album_name),
        track,
        discNumber: disc,
        year,
        genre: Some(genre_str),
        duration: Some(duration),
        bitRate: bit_rate,
        bitDepth: bit_depth,
        samplingRate: sample_rate,
        channelCount: channels,
        size: Some(file_size),
    };

    diesel::insert_into(songs::table)
        .values(&new_song)
        .execute(conn)
        .map_err(|e| e.to_string())?;

    let song_id: i32 = songs::table
        .select(songs::id)
        .order(songs::id.desc())
        .first(conn)
        .map_err(|e| e.to_string())?;

    diesel::update(songs::table.filter(songs::id.eq(song_id)))
        .set(songs::coverArt.eq(&cover_art))
        .execute(conn)
        .ok();

    Ok(())
}

fn find_or_create_artist(
    conn: &mut SqliteConnection,
    name: &str,
    media_folder_id: i32,
) -> Result<i32, String> {
    if let Some(id) = artists::table
        .select(artists::id)
        .filter(
            artists::name
                .eq(name)
                .and(artists::mediaFolderId.eq(media_folder_id)),
        )
        .first::<i32>(conn)
        .optional()
        .map_err(|e| e.to_string())?
    {
        return Ok(id);
    }

    diesel::insert_into(artists::table)
        .values(NewArtist {
            name: name.to_string(),
            mediaFolderId: media_folder_id,
            sortName: Some(name.to_string()),
        })
        .execute(conn)
        .map_err(|e| e.to_string())?;

    artists::table
        .select(artists::id)
        .order(artists::id.desc())
        .first::<i32>(conn)
        .map_err(|e| e.to_string())
}

fn find_or_create_album(
    conn: &mut SqliteConnection,
    name: &str,
    artist_id: i32,
    artist_name: &str,
    media_folder_id: i32,
    year: Option<i32>,
    genre: &str,
    song_path: &Path,
) -> Result<i32, String> {
    if let Some(id) = albums::table
        .select(albums::id)
        .filter(
            albums::name
                .eq(name)
                .and(albums::artistId.eq(artist_id))
                .and(albums::mediaFolderId.eq(media_folder_id)),
        )
        .first::<i32>(conn)
        .optional()
        .map_err(|e| e.to_string())?
    {
        return Ok(id);
    }

    let cover_art_path = song_path
        .parent()
        .and_then(|dir| find_cover_art_file(dir))
        .unwrap_or_default();

    diesel::insert_into(albums::table)
        .values(NewAlbum {
            name: name.to_string(),
            artistId: artist_id,
            mediaFolderId: media_folder_id,
            artistName: Some(artist_name.to_string()),
            year,
            genre: if genre.is_empty() {
                None
            } else {
                Some(genre.to_string())
            },
        })
        .execute(conn)
        .map_err(|e| e.to_string())?;

    let album_id: i32 = albums::table
        .select(albums::id)
        .order(albums::id.desc())
        .first(conn)
        .map_err(|e| e.to_string())?;

    if !cover_art_path.is_empty() {
        diesel::update(albums::table.filter(albums::id.eq(album_id)))
            .set(albums::coverArt.eq(format!("al-{album_id}")))
            .execute(conn)
            .ok();
    }

    Ok(album_id)
}

fn find_cover_art_file(dir: &Path) -> Option<String> {
    for name in COVER_FILENAMES {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

pub fn find_cover_art_path(conn: &mut SqliteConnection, cover_art_id: &str) -> Option<String> {
    let (prefix, id_str) = cover_art_id.split_once('-')?;
    let id: i32 = id_str.parse().ok()?;

    match prefix {
        "al" => {
            let song: Option<String> = songs::table
                .select(songs::path)
                .filter(songs::albumId.eq(id))
                .first(conn)
                .optional()
                .ok()?;

            if let Some(song_path) = song {
                let dir = Path::new(&song_path).parent()?;
                if let Some(cover) = find_cover_art_file(dir) {
                    return Some(cover);
                }
                return extract_embedded_art(&song_path);
            }
            None
        }
        "so" => {
            let song_path: Option<String> = songs::table
                .select(songs::path)
                .filter(songs::id.eq(id))
                .first(conn)
                .optional()
                .ok()?;

            if let Some(sp) = song_path {
                let dir = Path::new(&sp).parent()?;
                if let Some(cover) = find_cover_art_file(dir) {
                    return Some(cover);
                }
                return extract_embedded_art(&sp);
            }
            None
        }
        "ar" => {
            let first_album_id: Option<i32> = albums::table
                .select(albums::id)
                .filter(albums::artistId.eq(id))
                .first(conn)
                .optional()
                .ok()?;
            if let Some(aid) = first_album_id {
                return find_cover_art_path(conn, &format!("al-{aid}"));
            }
            None
        }
        _ => None,
    }
}

fn extract_embedded_art(song_path: &str) -> Option<String> {
    let tagged_file = lofty::read_from_path(song_path).ok()?;
    let tag = tagged_file
        .primary_tag()
        .or_else(|| tagged_file.first_tag())?;
    let picture = tag.pictures().first()?;

    let cache_dir = dirs_cache_path();
    let _ = std::fs::create_dir_all(&cache_dir);

    let ext = match picture.mime_type() {
        Some(lofty::picture::MimeType::Png) => "png",
        _ => "jpg",
    };

    let hash = format!("{:x}", md5::compute(song_path.as_bytes()));
    let art_path = cache_dir.join(format!("{hash}.{ext}"));

    if !art_path.exists() {
        std::fs::write(&art_path, picture.data()).ok()?;
    }

    art_path.to_str().map(|s| s.to_string())
}

fn dirs_cache_path() -> std::path::PathBuf {
    let data_home = std::env::var("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
            Path::new(&home).join(".local").join("share")
        });
    data_home.join("soundsonic").join("covers")
}

fn update_album_stats(conn: &mut SqliteConnection, _media_folder_id: i32) {
    #[derive(QueryableByName)]
    struct AlbumStats {
        #[diesel(sql_type = diesel::sql_types::Integer)]
        album_id: i32,
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        cnt: i64,
        #[diesel(sql_type = diesel::sql_types::BigInt)]
        dur: i64,
    }

    let stats: Vec<AlbumStats> = diesel::sql_query(
        "SELECT albumId AS album_id, COUNT(*) AS cnt, COALESCE(SUM(duration),0) AS dur FROM songs GROUP BY albumId",
    )
    .load(conn)
    .unwrap_or_default();

    for s in stats {
        diesel::update(albums::table.filter(albums::id.eq(s.album_id)))
            .set((
                albums::songCount.eq(s.cnt as i32),
                albums::duration.eq(s.dur as i32),
            ))
            .execute(conn)
            .ok();
    }
}
