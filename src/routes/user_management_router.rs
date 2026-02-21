use crate::{
    db::models::NewUser,
    schema::users,
    state::AppState,
    types::types::{OpenSubSonicResponses, OpenSubsonicErrorCode},
};
use axum::{
    Json, Router,
    extract::{Form, State, rejection::FormRejection},
    http::StatusCode,
    routing::get,
};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl, insert_into};

pub fn user_management_routs() -> Router<AppState> {
    Router::new().route("/createUser.view", get(create_user).post(create_user))
}

fn check_if_user_exist(user_name: &String, db_con: &AppState) -> bool {
    let conn = &mut db_con.pool.get().unwrap();
    let result = users::table
        .select(users::id)
        .filter(users::username.eq(user_name))
        .first::<Option<i32>>(conn);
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
