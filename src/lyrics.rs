use std::fs;
use std::path::Path;

use lofty::id3::v2::{
    Frame, Id3v2Tag, SyncTextContentType, SynchronizedTextFrame, TimestampFormat,
};
use lofty::prelude::*;
use lofty::tag::{ItemKey, Tag, TagType};

use crate::types::lyrics::{LyricLine, StructuredLyrics};

const UNKNOWN_LANG: &str = "und";

const EXTERNAL_EXTENSIONS: &[&str] = &["lrc", "txt"];

fn normalize_lang(lang: &[u8; 3]) -> String {
    let s: String = lang.iter().map(|b| *b as char).collect();
    let lower = s.to_lowercase();
    if lower == "xxx" || lower == "und" || lower.is_empty() {
        UNKNOWN_LANG.to_string()
    } else {
        lower
    }
}

fn lyrics(
    artist: &str,
    title: &str,
    lang: String,
    synced: bool,
    offset: Option<i32>,
    lines: Vec<LyricLine>,
) -> StructuredLyrics {
    StructuredLyrics {
        displayArtist: Some(artist.to_string()),
        displayTitle: Some(title.to_string()),
        lang,
        synced,
        offset,
        line: lines,
    }
}

pub fn read_song_lyrics(path: &str, artist: &str, title: &str) -> Vec<StructuredLyrics> {
    let mut results: Vec<StructuredLyrics> = Vec::new();

    if let Ok(tagged_file) = lofty::read_from_path(path) {
        if let Some(tag) = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag())
        {
            results.extend(embedded_unsynced(tag, artist, title));
            if tag.tag_type() == TagType::Id3v2 {
                results.extend(embedded_synced(tag.clone(), artist, title));
            }
        }
    }

    results.extend(external_lyrics(path, artist, title));

    results
}

fn embedded_unsynced(tag: &Tag, artist: &str, title: &str) -> Vec<StructuredLyrics> {
    tag.items()
        .filter(|item| item.key() == &ItemKey::Lyrics)
        .filter_map(|item| {
            let text = item.value().text()?.trim();
            if text.is_empty() {
                return None;
            }
            let lang = normalize_lang(item.lang());
            Some(lyrics(
                artist,
                title,
                lang,
                false,
                None,
                text.split('\n')
                    .map(|l| LyricLine {
                        start: None,
                        value: l.to_string(),
                    })
                    .collect(),
            ))
        })
        .collect()
}

fn embedded_synced(tag: Tag, artist: &str, title: &str) -> Vec<StructuredLyrics> {
    let id3v2: Id3v2Tag = tag.into();
    let mut results = Vec::new();

    for frame in &id3v2 {
        if frame.id().as_str() != "SYLT" {
            continue;
        }
        let Frame::Binary(binary) = frame else {
            continue;
        };
        let Ok(sync) = SynchronizedTextFrame::parse(&binary.data, frame.flags()) else {
            continue;
        };
        if sync.content_type != SyncTextContentType::Lyrics {
            continue;
        }

        let lines: Vec<LyricLine> = sync
            .content
            .into_iter()
            .map(|(ts, value)| LyricLine {
                start: Some(timestamp_ms(ts, sync.timestamp_format)),
                value,
            })
            .collect();

        if !lines.is_empty() {
            results.push(lyrics(
                artist,
                title,
                normalize_lang(&sync.language),
                true,
                None,
                lines,
            ));
        }
    }

    results
}

fn timestamp_ms(timestamp: u32, format: TimestampFormat) -> i32 {
    match format {
        TimestampFormat::MS => timestamp as i32,
        TimestampFormat::MPEG => (timestamp as f64 * 26.1224).round() as i32,
    }
}

fn external_lyrics(song_path: &str, artist: &str, title: &str) -> Vec<StructuredLyrics> {
    let Some(dir) = Path::new(song_path).parent() else {
        return Vec::new();
    };
    let Some(stem) = Path::new(song_path).file_stem().and_then(|s| s.to_str()) else {
        return Vec::new();
    };
    let mut results = Vec::new();

    for ext in EXTERNAL_EXTENSIONS {
        let candidate = dir.join(format!("{stem}.{ext}"));
        let Ok(content) = fs::read_to_string(&candidate) else {
            continue;
        };
        let (offset, parsed) = parse_sidecar(&content);
        if parsed.is_empty() {
            continue;
        }
        let synced = parsed[0].0.is_some();
        let lines = parsed
            .into_iter()
            .map(|(start, value)| LyricLine { start, value })
            .collect();
        results.push(lyrics(
            artist,
            title,
            UNKNOWN_LANG.to_string(),
            synced,
            offset,
            lines,
        ));
    }

    results
}

fn parse_sidecar(content: &str) -> (Option<i32>, Vec<(Option<i32>, String)>) {
    let mut offset: Option<i32> = None;
    let mut lines: Vec<(Option<i32>, String)> = Vec::new();

    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix("[offset:") {
            if let Some(v) = rest.strip_suffix(']') {
                offset = v.trim().parse::<i32>().ok();
            }
            continue;
        }

        let mut starts: Vec<i32> = Vec::new();
        let mut rest = line;
        while let Some((prefix, start)) = timestamp_prefix(rest) {
            starts.push(start);
            rest = rest[prefix.len()..].trim_start();
        }

        if !starts.is_empty() {
            let value = rest.to_string();
            for start in starts {
                lines.push((Some(start), value.clone()));
            }
        } else if !line.starts_with('[') {
            lines.push((None, line.to_string()));
        }
    }

    if let Some(off) = offset {
        for (start, _) in lines.iter_mut() {
            if let Some(s) = start.as_mut() {
                *s -= off;
            }
        }
    }

    (offset, lines)
}

fn timestamp_prefix(input: &str) -> Option<(&str, i32)> {
    if !input.starts_with('[') {
        return None;
    }
    let end = input.find(']')?;
    let inner = &input[1..end];
    let (mm_str, rest) = inner.split_once(':')?;
    let mm: i32 = mm_str.trim().parse().ok()?;

    let (ss, frac, frac_unit) = if let Some((s, f)) = rest.split_once('.') {
        (s, Some(f), 10i32.pow((3 - f.len().min(3)) as u32))
    } else if let Some((s, f)) = rest.split_once(':') {
        (s, Some(f), 10)
    } else {
        (rest, None, 1)
    };
    let ss: i32 = ss.trim().parse().ok()?;

    let mut ms = mm * 60_000 + ss * 1_000;
    if let (Some(f), unit) = (frac, frac_unit) {
        if let Ok(fv) = f.trim().parse::<i32>() {
            ms += fv * unit;
        }
    }

    Some((&input[..=end], ms))
}
