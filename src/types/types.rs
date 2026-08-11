use axum::{
    Json,
    extract::{FromRequestParts, Query},
    http::{StatusCode, request::Parts},
};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use serde::{Deserialize, Serialize};

use crate::{
    schema::users,
    state::AppState,
    types::browsing::{
        AlbumInfo2Body, AlbumInfoBody, AlbumWithSongs, ArtistInfo2Body, ArtistInfoBody,
        ArtistWithAlbums, ArtistsBody, BookmarksBody, DirectoryBody, GenresBody, IndexesBody,
        MusicFoldersBody, NowPlayingBody, PlayQueueBody, PlayQueueByIndexBody, PlaylistBody,
        PlaylistsBody, RandomSongsBody, ScanStatusBody, SearchResult2Body, SearchResult3Body,
        SharesBody, SimilarSongs2Body, SimilarSongsBody, SongBody, SongsByGenreBody, Starred2Body,
        StarredBody, TopSongsBody, UserBody, UsersBody,
    },
    types::lyrics::{LyricsBody, LyricsListBody},
    types::system::{LicenseBody, LicenseResponse, OpenSubSonicExtension, OpenSubSonicExtensions},
};

#[derive(Debug, Clone, Copy)]
pub enum OpenSubsonicErrorCode {
    Generic = 0,
    MissingParameter = 10,
    ClientMustUpgrade = 20,
    ServerMustUpgrade = 30,
    WrongUsernameOrPassword = 40,
    TokenAuthNotSupportedForLdap = 41,
    AuthMechanismNotSupported = 42,
    ConflictingAuthMechanisms = 43,
    InvalidApiKey = 44,
    NotAuthorized = 50,
    TrialExpired = 60,
    NotFound = 70,
}

impl OpenSubsonicErrorCode {
    pub const fn description(self) -> &'static str {
        match self {
            Self::Generic => "A generic error.",
            Self::MissingParameter => "Required parameter is missing.",
            Self::ClientMustUpgrade => {
                "Incompatible Subsonic REST protocol version. Client must upgrade."
            }
            Self::ServerMustUpgrade => {
                "Incompatible Subsonic REST protocol version. Server must upgrade."
            }
            Self::WrongUsernameOrPassword => "Wrong username or password.",
            Self::TokenAuthNotSupportedForLdap => {
                "Token authentication not supported for LDAP users."
            }
            Self::AuthMechanismNotSupported => "Provided authentication mechanism not supported.",
            Self::ConflictingAuthMechanisms => {
                "Multiple conflicting authentication mechanisms provided."
            }
            Self::InvalidApiKey => "Invalid API key.",
            Self::NotAuthorized => "User is not authorized for the given operation.",
            Self::TrialExpired => {
                "The trial period for the Subsonic server is over. Please upgrade to Subsonic Premium."
            }
            Self::NotFound => "The requested data was not found.",
        }
    }
}

#[derive(Deserialize)]
pub struct OpenSubsonicBaseQuery {
    pub u: String,
    pub p: Option<String>,
    pub t: Option<String>,
    pub s: Option<String>,
    pub apiKey: Option<String>,
    pub v: String,
    pub c: String,
    pub f: String,
}

#[derive(Deserialize)]
pub struct OpenSubsonicAuth {
    pub username: String,
    pub client: String,
    pub version: String,
    pub format: String,
}

impl FromRequestParts<AppState> for OpenSubsonicAuth {
    type Rejection = (StatusCode, Json<OpenSubSonicResponses>);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let err = |code: OpenSubsonicErrorCode,
                   status: StatusCode|
         -> (StatusCode, Json<OpenSubSonicResponses>) {
            (
                status,
                Json(OpenSubSonicResponses::open_subsonic_response_error(code)),
            )
        };

        // ---- 1. Parse query safely ----
        let Query(query) = Query::<OpenSubsonicBaseQuery>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                err(
                    OpenSubsonicErrorCode::MissingParameter,
                    StatusCode::BAD_REQUEST,
                )
            })?;

        // ---- 2. Determine auth method ----
        let has_token_salt = query.t.is_some() && query.s.is_some();
        let has_password = query.p.is_some();

        if has_token_salt && has_password {
            return Err(err(
                OpenSubsonicErrorCode::ConflictingAuthMechanisms,
                StatusCode::BAD_REQUEST,
            ));
        }

        if !has_token_salt && !has_password {
            return Err(err(
                OpenSubsonicErrorCode::MissingParameter,
                StatusCode::BAD_REQUEST,
            ));
        }

        // ---- 3. DB lookup (blocking -> spawn_blocking) ----
        let username = query.u.clone();
        let pool = state.pool.clone();

        let stored_password = tokio::task::spawn_blocking(
            move || -> Result<String, (StatusCode, Json<OpenSubSonicResponses>)> {
                let mut conn = pool.get().map_err(|_| {
                    err(
                        OpenSubsonicErrorCode::Generic,
                        StatusCode::INTERNAL_SERVER_ERROR,
                    )
                })?;

                users::table
                    .select(users::password)
                    .filter(users::username.eq(username))
                    .first::<String>(&mut conn)
                    .map_err(|_| {
                        err(
                            OpenSubsonicErrorCode::WrongUsernameOrPassword,
                            StatusCode::UNAUTHORIZED,
                        )
                    })
            },
        )
        .await
        .map_err(|_| {
            err(
                OpenSubsonicErrorCode::Generic,
                StatusCode::INTERNAL_SERVER_ERROR,
            )
        })??;

        // ---- 4. Verify credentials ----
        let authenticated = if has_token_salt {
            let token = query.t.as_ref().unwrap();
            let salt = query.s.as_ref().unwrap();
            let expected = format!("{:x}", md5::compute(format!("{}{}", stored_password, salt)));
            expected == *token
        } else {
            let supplied = query.p.as_ref().unwrap();
            if let Some(hex) = supplied.strip_prefix("enc:") {
                match decode_hex_password(hex) {
                    Some(decoded) => decoded == stored_password,
                    None => false,
                }
            } else {
                *supplied == stored_password
            }
        };

        if !authenticated {
            return Err(err(
                OpenSubsonicErrorCode::WrongUsernameOrPassword,
                StatusCode::UNAUTHORIZED,
            ));
        }

        Ok(OpenSubsonicAuth {
            username: query.u,
            client: query.c,
            version: query.v,
            format: query.f,
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseResponse<T> {
    status: String,
    version: String,
    #[serde(rename = "type")]
    type_name: String,
    server_version: String,
    open_subsonic: bool,
    #[serde(flatten)]
    data: Option<T>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ErrorResponseBody {
    code: u8,
    message: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    error: ErrorResponseBody,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum OpenSubSonicResponses {
    OpenSubSonicResponseError {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ErrorResponse>,
    },
    OpenSubSonicResponse {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<()>,
    },
    OpenSubSonicExtensions {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<OpenSubSonicExtensions>,
        // openSubSonicExtensions: Vec<OpenSubSonicExtension>,
    },
    License {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<LicenseResponse>,
    },
    MusicFolders {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<MusicFoldersBody>,
    },
    Indexes {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<IndexesBody>,
    },
    Directory {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<DirectoryBody>,
    },
    Artists {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ArtistsBody>,
    },
    ArtistDetail {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ArtistWithAlbums>,
    },
    ArtistInfo {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ArtistInfoBody>,
    },
    ArtistInfo2 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ArtistInfo2Body>,
    },
    AlbumDetail {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<AlbumWithSongs>,
    },
    AlbumInfo {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<AlbumInfoBody>,
    },
    AlbumInfo2 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<AlbumInfo2Body>,
    },
    GenresList {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<GenresBody>,
    },
    SongDetail {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SongBody>,
    },
    TopSongs {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<TopSongsBody>,
    },
    SimilarSongs {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SimilarSongsBody>,
    },
    SimilarSongs2 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SimilarSongs2Body>,
    },
    NowPlaying {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<NowPlayingBody>,
    },
    ScanStatus {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<ScanStatusBody>,
    },
    SearchResult2 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SearchResult2Body>,
    },
    SearchResult3 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SearchResult3Body>,
    },
    RandomSongs {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<RandomSongsBody>,
    },
    SongsByGenre {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SongsByGenreBody>,
    },
    Starred {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<StarredBody>,
    },
    Starred2 {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<Starred2Body>,
    },
    Playlists {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<PlaylistsBody>,
    },
    PlaylistDetail {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<PlaylistBody>,
    },
    UserDetail {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<UserBody>,
    },
    UsersList {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<UsersBody>,
    },
    Lyrics {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<LyricsBody>,
    },
    LyricsList {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<LyricsListBody>,
    },
    Bookmarks {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<BookmarksBody>,
    },
    PlayQueue {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<PlayQueueBody>,
    },
    PlayQueueByIndex {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<PlayQueueByIndexBody>,
    },
    Shares {
        #[serde(rename = "subsonic-response")]
        subsonic_response: BaseResponse<SharesBody>,
    },
}

impl OpenSubSonicResponses {
    fn base_response<T>(inner_response: Option<T>) -> BaseResponse<T> {
        BaseResponse {
            status: "ok".to_string(),
            version: "1.16.1".to_string(),
            type_name: "SoundSonic".to_string(),
            server_version: "1.16.1".to_string(),
            open_subsonic: true,
            data: inner_response,
        }
    }

    pub fn license_response(email: Option<String>) -> Self {
        match email {
            Some(_) => Self::License {
                subsonic_response: Self::base_response(Some(LicenseResponse {
                    license: LicenseBody {
                        valid: true,
                        email: email,
                    },
                })),
            },
            None => Self::License {
                subsonic_response: Self::base_response(Some(LicenseResponse {
                    license: LicenseBody {
                        valid: true,
                        email: None,
                    },
                })),
            },
        }
    }

    pub fn open_subsonic_response_error(error_code: OpenSubsonicErrorCode) -> Self {
        Self::OpenSubSonicResponseError {
            subsonic_response: BaseResponse {
                status: "failed".to_string(),
                version: "1.16.1".to_string(),
                type_name: "SoundSonic".to_string(),
                server_version: "1.16.1".to_string(),
                open_subsonic: true,
                data: Some(ErrorResponse {
                    error: ErrorResponseBody {
                        code: error_code as u8,
                        message: error_code.description().to_string(),
                    },
                }),
            },
        }
    }

    pub fn open_subsonic_response() -> Self {
        Self::OpenSubSonicResponse {
            subsonic_response: Self::base_response(None::<()>),
        }
    }

    pub fn open_subsonic_extensions() -> Self {
        let mut extension: Vec<OpenSubSonicExtension> = Vec::new();
        extension.push(OpenSubSonicExtension {
            name: "apiKeyAuthentication".to_string(),
            versions: vec![1],
        });
        extension.push(OpenSubSonicExtension {
            name: "formPost".to_string(),
            versions: vec![1],
        });
        extension.push(OpenSubSonicExtension {
            name: "indexBasedQueue".to_string(),
            versions: vec![1],
        });
        extension.push(OpenSubSonicExtension {
            name: "songLyrics".to_string(),
            versions: vec![1],
        });
        extension.push(OpenSubSonicExtension {
            name: "transcodeOffset".to_string(),
            versions: vec![1],
        });
        extension.push(OpenSubSonicExtension {
            name: "transcoding".to_string(),
            versions: vec![1],
        });

        Self::OpenSubSonicExtensions {
            subsonic_response: Self::base_response(Some(OpenSubSonicExtensions {
                openSubsonicExtensions: extension,
            })),
        }
    }

    pub fn music_folders_response(body: MusicFoldersBody) -> Self {
        Self::MusicFolders {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn indexes_response(body: IndexesBody) -> Self {
        Self::Indexes {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn directory_response(body: DirectoryBody) -> Self {
        Self::Directory {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn artists_response(body: ArtistsBody) -> Self {
        Self::Artists {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn artist_response(body: ArtistWithAlbums) -> Self {
        Self::ArtistDetail {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn artist_info_response(body: ArtistInfoBody) -> Self {
        Self::ArtistInfo {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn artist_info2_response(body: ArtistInfo2Body) -> Self {
        Self::ArtistInfo2 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn album_response(body: AlbumWithSongs) -> Self {
        Self::AlbumDetail {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn album_info_response(body: AlbumInfoBody) -> Self {
        Self::AlbumInfo {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn album_info2_response(body: AlbumInfo2Body) -> Self {
        Self::AlbumInfo2 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn genres_response(body: GenresBody) -> Self {
        Self::GenresList {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn song_response(body: SongBody) -> Self {
        Self::SongDetail {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn top_songs_response(body: TopSongsBody) -> Self {
        Self::TopSongs {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn similar_songs_response(body: SimilarSongsBody) -> Self {
        Self::SimilarSongs {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn similar_songs2_response(body: SimilarSongs2Body) -> Self {
        Self::SimilarSongs2 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn now_playing_response(body: NowPlayingBody) -> Self {
        Self::NowPlaying {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn scan_status_response(body: ScanStatusBody) -> Self {
        Self::ScanStatus {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn search_result2_response(body: SearchResult2Body) -> Self {
        Self::SearchResult2 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn search_result3_response(body: SearchResult3Body) -> Self {
        Self::SearchResult3 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn random_songs_response(body: RandomSongsBody) -> Self {
        Self::RandomSongs {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn songs_by_genre_response(body: SongsByGenreBody) -> Self {
        Self::SongsByGenre {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn starred_response(body: StarredBody) -> Self {
        Self::Starred {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn starred2_response(body: Starred2Body) -> Self {
        Self::Starred2 {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn playlists_response(body: PlaylistsBody) -> Self {
        Self::Playlists {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn playlist_response(body: PlaylistBody) -> Self {
        Self::PlaylistDetail {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn user_response(body: UserBody) -> Self {
        Self::UserDetail {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn users_response(body: UsersBody) -> Self {
        Self::UsersList {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn lyrics_response(body: LyricsBody) -> Self {
        Self::Lyrics {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn lyrics_list_response(body: LyricsListBody) -> Self {
        Self::LyricsList {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn bookmarks_response(body: BookmarksBody) -> Self {
        Self::Bookmarks {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn play_queue_response(body: PlayQueueBody) -> Self {
        Self::PlayQueue {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn play_queue_by_index_response(body: PlayQueueByIndexBody) -> Self {
        Self::PlayQueueByIndex {
            subsonic_response: Self::base_response(Some(body)),
        }
    }

    pub fn shares_response(body: SharesBody) -> Self {
        Self::Shares {
            subsonic_response: Self::base_response(Some(body)),
        }
    }
}

fn decode_hex_password(hex: &str) -> Option<String> {
    if hex.len() % 2 != 0 {
        return None;
    }
    let bytes: Option<Vec<u8>> = (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
        .collect();
    bytes.and_then(|b| String::from_utf8(b).ok())
}
