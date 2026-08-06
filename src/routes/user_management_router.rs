use crate::{
    db::models::{NewUser, User},
    routes::OpenSubsonicRouterExt,
    schema::users,
    state::AppState,
    types::browsing::{UserBody, UserEntry, UsersBody, UsersContent},
    types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode},
};
use axum::{
    Json, Router,
    extract::{Form, Query, State, rejection::FormRejection},
    http::StatusCode,
    routing::get,
};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl, insert_into};
use serde::Deserialize;

pub fn user_management_routs() -> Router<AppState> {
    Router::new()
        .open_route("/createUser", get(create_user).post(create_user))
        .open_route("/getUser", get(get_user).post(get_user))
        .open_route("/getUsers", get(get_users).post(get_users))
}

#[derive(Deserialize)]
struct GetUserQuery {
    username: String,
}

fn user_to_user_entry(user: &User) -> UserEntry {
    UserEntry {
        username: user.username.clone(),
        email: user.email.clone(),
        scrobbling_enabled: true,
        admin_role: user.adminRole,
        settings_role: user.settingsRole,
        download_role: user.downloadRole,
        upload_role: user.uploadRole,
        playlist_role: user.playlistRole,
        cover_art_role: user.coverArtRole,
        comment_role: user.commentRole,
        podcast_role: user.podcastRole,
        stream_role: user.streamRole,
        jukebox_role: user.jukeboxRole,
        share_role: user.shareRole,
        folder: vec![],
    }
}

async fn get_user(
    State(state): State<AppState>,
    auth: OpenSubsonicAuth,
    Query(query): Query<GetUserQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::Generic,
                )),
            );
        }
    };

    let target_user: User = match users::table
        .filter(users::username.eq(&query.username))
        .first::<User>(conn)
    {
        Ok(u) => u,
        Err(_) => {
            return (
                StatusCode::NOT_FOUND,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::NotFound,
                )),
            );
        }
    };

    // Non-admin users can only view their own info
    if target_user.username != auth.username {
        let auth_user: Result<User, _> = users::table
            .filter(users::username.eq(&auth.username))
            .first::<User>(conn);
        match auth_user {
            Ok(u) if u.adminRole => {}
            _ => {
                return (
                    StatusCode::FORBIDDEN,
                    Json(OpenSubSonicResponses::open_subsonic_response_error(
                        OpenSubsonicErrorCode::NotAuthorized,
                    )),
                );
            }
        }
    }

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::user_response(UserBody {
            user: user_to_user_entry(&target_user),
        })),
    )
}

async fn get_users(
    State(state): State<AppState>,
    _auth: OpenSubsonicAuth,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::Generic,
                )),
            );
        }
    };

    let all_users: Vec<User> = match users::table.load::<User>(conn) {
        Ok(u) => u,
        Err(_) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(OpenSubSonicResponses::open_subsonic_response_error(
                    OpenSubsonicErrorCode::Generic,
                )),
            );
        }
    };

    let entries = all_users.iter().map(user_to_user_entry).collect();

    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::users_response(UsersBody {
            users: UsersContent { user: entries },
        })),
    )
}

fn check_if_user_exist(user_name: &String, db_con: &AppState) -> bool {
    let conn = &mut db_con.pool.get().unwrap();
    let result = users::table
        .select(users::id)
        .filter(users::username.eq(user_name))
        .first::<i32>(conn);
    match result {
        Ok(_) => true,
        Err(_) => false,
    }
}

async fn create_user(
    State(db_con): State<AppState>,
    form: Result<Form<NewUser>, FormRejection>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let params = if let Ok(Form(parsed)) = form {
        parsed
    } else {
        return (
            StatusCode::BAD_REQUEST,
            Json(OpenSubSonicResponses::open_subsonic_response_error(
                OpenSubsonicErrorCode::MissingParameter,
            )),
        );
    };
    if check_if_user_exist(&params.username, &db_con) {
        let response = OpenSubSonicResponses::open_subsonic_response_error(
            OpenSubsonicErrorCode::WrongUsernameOrPassword,
        );
        return (StatusCode::CONFLICT, Json(response));
    };
    let conn = &mut db_con.pool.get().unwrap();
    let _ = insert_into(users::table).values(params).execute(conn);
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_response()),
    )
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use crate::testing::{self, status_of};

    fn create_carol() -> String {
        "username=carol&password=carolpass&email=carol%40example.com".to_string()
    }

    #[tokio::test]
    async fn create_user_and_get_user() {
        let t = testing::setup(true).await;
        let (status, json) = testing::post_form(
            &t.app,
            &testing::auth_uri("createUser", &t.admin, ""),
            &create_carol(),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getUser", &t.admin, "&username=carol"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            json["subsonic-response"]["user"]["email"],
            "carol@example.com"
        );
        assert_eq!(json["subsonic-response"]["user"]["username"], "carol");
    }

    #[tokio::test]
    async fn create_duplicate_user_conflicts() {
        let t = testing::setup(true).await;
        let uri = testing::auth_uri("createUser", &t.admin, "");
        let (status, _) = testing::post_form(&t.app, &uri, &create_carol()).await;
        assert_eq!(status, StatusCode::OK);
        let (status, json) = testing::post_form(&t.app, &uri, &create_carol()).await;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(testing::error_code(&json), 40);
    }

    #[tokio::test]
    async fn non_admin_can_only_view_self() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getUser", &t.user, "&username=admin"),
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(testing::error_code(&json), 50);

        let (status, _) = testing::get_json(
            &t.app,
            &testing::auth_uri("getUser", &t.user, "&username=bob"),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
    }

    #[tokio::test]
    async fn get_users_lists_everyone() {
        let t = testing::setup(true).await;
        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getUsers", &t.admin, "")).await;
        assert_eq!(status, StatusCode::OK);
        let names: Vec<&str> = json["subsonic-response"]["users"]["user"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|u| u["username"].as_str())
            .collect();
        assert!(names.contains(&"admin"));
        assert!(names.contains(&"bob"));
    }
}
