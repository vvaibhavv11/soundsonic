use axum::{Router, routing::MethodRouter};

use crate::state::AppState;

/// Extension helper: registers a handler on both the OpenSubsonic spec path
/// (`/foo`) and the legacy `.view` variant (`/foo.view`). The OpenSubsonic
/// server accepts both forms; clients such as Nocturne use the non-suffixed one.
pub trait OpenSubsonicRouterExt {
    fn open_route(self, path: &str, method_router: MethodRouter<AppState>) -> Self;
}

impl OpenSubsonicRouterExt for Router<AppState> {
    fn open_route(self, path: &str, method_router: MethodRouter<AppState>) -> Self {
        self.route(path, method_router.clone())
            .route(&format!("{path}.view"), method_router)
    }
}

pub mod annotation_router;
pub mod bookmark_router;
pub mod browsing_router;
pub mod lists_router;
pub mod media_retrieval_router;
pub mod playlist_router;
pub mod scanning_router;
pub mod search_router;
pub mod sharing_router;
pub mod system_router;
pub mod user_management_router;
