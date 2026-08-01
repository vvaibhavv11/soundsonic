/// String ID scheme used by the browsing API.
///
/// All entity IDs exposed over `/rest/*` are prefixed strings so that a bare
/// integer can never be ambiguous between artists, albums, songs and folders:
/// `mf-` music folder, `ar-` artist, `al-` album, `so-` song.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubsonicId {
    MusicFolder(i32),
    Artist(i32),
    Album(i32),
    Song(i32),
}

impl SubsonicId {
    pub fn encode(&self) -> String {
        match self {
            Self::MusicFolder(id) => format!("mf-{id}"),
            Self::Artist(id) => format!("ar-{id}"),
            Self::Album(id) => format!("al-{id}"),
            Self::Song(id) => format!("so-{id}"),
        }
    }

    pub fn decode(value: &str) -> Option<Self> {
        let (prefix, id) = value.split_once('-')?;
        let id: i32 = id.parse().ok()?;
        match prefix {
            "mf" => Some(Self::MusicFolder(id)),
            "ar" => Some(Self::Artist(id)),
            "al" => Some(Self::Album(id)),
            "so" => Some(Self::Song(id)),
            _ => None,
        }
    }
}
