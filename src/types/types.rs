use serde::{Deserialize, Serialize};

use crate::types::system::{OpenSubSonicExtension, OpenSubSonicExtensions};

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
pub struct ErrorResponse {
    code: u8,
    message: String,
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

    pub fn open_subsonic_response_error(error_code: OpenSubsonicErrorCode) -> Self {
        Self::OpenSubSonicResponseError {
            subsonic_response: BaseResponse {
                status: "failed".to_string(),
                version: "1.16.1".to_string(),
                type_name: "SoundSonic".to_string(),
                server_version: "1.16.1".to_string(),
                open_subsonic: true,
                data: Some(ErrorResponse {
                    code: error_code as u8,
                    message: error_code.description().to_string(),
                }),
            },
        }
    }

    pub fn open_subsonic_response() -> Self {
        Self::OpenSubSonicResponse {
            subsonic_response: Self::base_response(None::<()>),
        }
    }

    pub fn open_subsonic_extentions() -> Self {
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
