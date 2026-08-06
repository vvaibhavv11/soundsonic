use axum::{Json, Router, extract::State, http::StatusCode, routing::get};

use crate::routes::OpenSubsonicRouterExt;
use crate::scanner;
use crate::state::AppState;
use crate::types::browsing::ScanStatusBody;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth};

pub fn scanning_routes() -> Router<AppState> {
    Router::new()
        .open_route("/startScan", get(start_scan).post(start_scan))
        .open_route("/getScanStatus", get(get_scan_status).post(get_scan_status))
}

async fn start_scan(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    scanner::start_scan(state.clone());

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::scan_status_response(
            ScanStatusBody {
                scan_status: crate::types::browsing::ScanStatusContent {
                    scanning: true,
                    count: 0,
                },
            },
        )),
    )
}

async fn get_scan_status(
    State(state): State<AppState>,
    _user: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::scan_status_response(
            ScanStatusBody {
                scan_status: crate::types::browsing::ScanStatusContent {
                    scanning: state.is_scanning(),
                    count: state.scan_count() as i64,
                },
            },
        )),
    )
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use axum::http::StatusCode;

    use crate::testing::{self, status_of};

    #[tokio::test]
    async fn start_scan_returns_scanning() {
        let t = testing::setup(false).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("startScan", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");
        assert_eq!(json["subsonic-response"]["scanStatus"]["scanning"], true);
    }

    #[tokio::test]
    async fn scan_completes_on_empty_library() {
        let t = testing::setup(false).await;
        let _ = testing::get_json(&t.app, &testing::auth_uri("startScan", &t.user, "")).await;

        let uri = testing::auth_uri("getScanStatus", &t.user, "");
        let mut done = false;
        for _ in 0..50 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let (status, json) = testing::get_json(&t.app, &uri).await;
            assert_eq!(status, StatusCode::OK);
            if json["subsonic-response"]["scanStatus"]["scanning"] == false {
                done = true;
                break;
            }
        }
        assert!(done, "scan never completed");
        let (_, json) = testing::get_json(&t.app, &uri).await;
        assert_eq!(json["subsonic-response"]["scanStatus"]["count"], 0);
    }
}
