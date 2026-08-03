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
