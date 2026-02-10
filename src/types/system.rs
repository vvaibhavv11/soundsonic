use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct OpenSubSonicExtension {
    pub name: String,
    pub versions: Vec<i8>,
}
