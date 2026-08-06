use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsBody {
    pub artist: String,
    pub title: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsListBody {
    pub structuredLyrics: Vec<StructuredLyrics>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StructuredLyrics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub displayArtist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub displayTitle: Option<String>,
    pub lang: String,
    pub synced: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
    pub line: Vec<LyricLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricLine {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<i32>,
    pub value: String,
}
