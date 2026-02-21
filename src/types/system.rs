use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OpenSubSonicExtension {
    pub name: String,
    pub versions: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct OpenSubSonicExtensions {
    pub openSubsonicExtensions: Vec<OpenSubSonicExtension>,
}

#[derive(Serialize, Deserialize)]
pub struct LicenseBody {
    pub valid: bool,
    pub email: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct LicenseResponse {
    pub license: LicenseBody,
}
