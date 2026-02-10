use crate::{db::models::NewUser, schema::users, state::AppState};
use axum::{Json, Router, extract::{Form, Query, State}, http::StatusCode, response::IntoResponse, routing::{Route, get}};
use diesel::{RunQueryDsl, insert_into};
use serde_json::json;

fn user_management_routs() -> Router<AppState> {
    let userm_routs = Router::new()
        .route("/createUser.view",  get())create_user))
}

async fn create_user(
    query: Option<Query<NewUser>>,
    form: Option<Form<NewUser>>,
    State(db_con): State<AppState>
) ->  {
    let params = match (query, form) {
        (Some(q), _) => q.0,
        (_, Some(f)) => f.0,
        _ => {
            return ( StatusCode::BAD_REQUEST, Json(json!({ "error": "missing parameters" })))
        }
    };
    insert_into(users::table).values(params).execute(db_con);



            )),
        )}
