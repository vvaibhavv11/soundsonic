use serde::{Deserialize, Serialize};

use crate::types::system::OpenSubSonicExtension;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BaseResponse {
    status: String,
    version: String,
    #[serde(rename = "type")]
    type_name: String,
    server_version: String,
    open_subsonic: bool,
}

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
pub enum SubSonicResponses {
    SubSonicResponse {
        #[serde(rename = "subsonic-response")]
        subsonic_reponse: BaseResponse,
    },
    OpenSubSonicExtensions {
        #[serde(rename = "subsonic-response")]
        subsonic_reponse: BaseResponse,
        openSubSonicExtensions: Vec<OpenSubSonicExtension>,
    },
}

impl SubSonicResponses {
    fn base_response() -> BaseResponse {
        BaseResponse {
            status: "ok".to_string(),
            version: "1.16.1".to_string(),
            type_name: "SoundSonic".to_string(),
            server_version: "1.".to_string(),
            open_subsonic: true,
        }
    }

    pub fn subsonic_response() -> Self {
        Self::SubSonicResponse {
            subsonic_reponse: Self::base_response(),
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
            subsonic_reponse: Self::base_response(),
            openSubSonicExtensions: extension,
        }
    }
}
