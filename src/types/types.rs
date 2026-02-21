use axum::{
    Json, RequestPartsExt,
    extract::{FromRequestParts, Query, RawForm},
    http::{StatusCode, request::Parts},
    middleware::{from_extractor, from_extractor_with_state},
};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use serde::{Deserialize, Serialize};

use crate::{
    schema::users,
    state::AppState,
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
        // ---- 1. Parse query safely ----
        let Query(query) = Query::<OpenSubsonicBaseQuery>::from_request_parts(parts, state)
            .await
            .map_err(|_| {
                (
                    StatusCode::BAD_REQUEST,
                    Json(OpenSubSonicResponses::open_subsonic_response_error(
                        OpenSubsonicErrorCode::MissingParameter,
                    )),
                )
            })?;

        // ---- 2. Require token + salt ----
        let (token, salt) = match (query.t.as_ref(), query.s.as_ref()) {
            (Some(t), Some(s)) => (t, s),
            _ => {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(OpenSubSonicResponses::open_subsonic_response_error(
                        OpenSubsonicErrorCode::AuthMechanismNotSupported,
                    )),
                ));
            }
        };

        // ---- 3. DB lookup (blocking -> spawn_blocking) ----
        let username = query.u.clone();
        let pool = state.pool.clone();

        let password = tokio::task::spawn_blocking(
            move || -> Result<String, (StatusCode, Json<OpenSubSonicResponses>)> {
                let mut conn = pool.get().map_err(|_| {
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(OpenSubSonicResponses::open_subsonic_response_error(
                            OpenSubsonicErrorCode::Generic,
                        )),
                    )
                })?;

                users::table
                    .select(users::password)
                    .filter(users::username.eq(username))
                    .first::<String>(&mut conn)
                    .map_err(|_| {
                        (
                            StatusCode::UNAUTHORIZED,
                            Json(OpenSubSonicResponses::open_subsonic_response_error(
                                OpenSubsonicErrorCode::WrongUsernameOrPassword,
                            )),
                        )
                    })
            },
        )
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::Generic,
                )),
            )
        })??;

        // ---- 4. verify token ----
        let expected_token = format!("{:x}", md5::compute(format!("{}{}", password, salt)));

        if &expected_token != token {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::NotAuthorized,
                )),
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
}
