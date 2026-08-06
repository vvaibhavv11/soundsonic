use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use diesel::prelude::*;
use serde::Deserialize;
use std::time::Instant;

use crate::db::models::{NewStarredItem, Song};
use crate::routes::OpenSubsonicRouterExt;
use crate::schema::{songs, starred_items, users};
use crate::state::{AppState, NowPlayingState};
use crate::types::subsonic_id::SubsonicId;
use crate::types::types::{OpenSubSonicResponses, OpenSubsonicAuth, OpenSubsonicErrorCode};

pub fn annotation_routes() -> Router<AppState> {
    Router::new()
        .open_route("/scrobble", get(scrobble).post(scrobble))
        .open_route("/star", get(star).post(star))
        .open_route("/unstar", get(unstar).post(unstar))
        .open_route("/setRating", get(set_rating).post(set_rating))
}

#[derive(Deserialize)]
struct ScrobbleQuery {
    id: String,
    submission: Option<String>,
}

#[derive(Deserialize)]
#[allow(non_snake_case)]
struct StarQuery {
    id: Option<String>,
    albumId: Option<String>,
    artistId: Option<String>,
}

#[derive(Deserialize)]
struct RatingQuery {
    id: String,
    rating: i32,
}

fn ok_empty() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::OK,
        Json(OpenSubSonicResponses::open_subsonic_response()),
    )
}

fn not_found() -> (StatusCode, Json<OpenSubSonicResponses>) {
    (
        StatusCode::NOT_FOUND,
        Json(OpenSubSonicResponses::open_subsonic_response_error(
            OpenSubsonicErrorCode::NotFound,
        )),
    )
}

async fn scrobble(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<ScrobbleQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let Some(SubsonicId::Song(song_id)) = SubsonicId::decode(&query.id) else {
        return not_found();
    };

    let is_submission = query
        .submission
        .as_deref()
        .map(|s| s == "true")
        .unwrap_or(true);

    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    if !songs::table
        .filter(songs::id.eq(song_id))
        .first::<Song>(conn)
        .optional()
        .ok()
        .flatten()
        .is_some()
    {
        return not_found();
    }

    if is_submission {
        diesel::update(songs::table.filter(songs::id.eq(song_id)))
            .set(songs::playCount.eq(songs::playCount + 1))
            .execute(conn)
            .ok();
    } else {
        let mut playing = state
            .now_playing
            .write()
            .expect("now_playing lock poisoned");
        playing.retain(|np| np.username != user.username);
        playing.push(NowPlayingState {
            song_id,
            username: user.username.clone(),
            started_at: Instant::now(),
            player_id: 0,
        });
    }

    ok_empty()
}

async fn star(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<StarQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let user_id: i32 = match users::table
        .select(users::id)
        .filter(users::username.eq(&user.username))
        .first(conn)
    {
        Ok(id) => id,
        Err(_) => return not_found(),
    };

    let mut items_to_star: Vec<(String, String)> = Vec::new();

    if let Some(ref id) = query.id {
        if let Some(sid) = SubsonicId::decode(id) {
            let (item_type, _) = match sid {
                SubsonicId::Song(_) => ("song", 0),
                SubsonicId::Album(_) => ("album", 0),
                SubsonicId::Artist(_) => ("artist", 0),
                _ => return not_found(),
            };
            items_to_star.push((id.clone(), item_type.to_string()));
        }
    }
    if let Some(ref id) = query.albumId {
        items_to_star.push((id.clone(), "album".to_string()));
    }
    if let Some(ref id) = query.artistId {
        items_to_star.push((id.clone(), "artist".to_string()));
    }

    for (item_id, item_type) in items_to_star {
        let _ = diesel::insert_or_ignore_into(starred_items::table)
            .values(NewStarredItem {
                userId: user_id,
                itemId: item_id,
                itemType: item_type,
            })
            .execute(conn);
    }

    ok_empty()
}

async fn unstar(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<StarQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let user_id: i32 = match users::table
        .select(users::id)
        .filter(users::username.eq(&user.username))
        .first(conn)
    {
        Ok(id) => id,
        Err(_) => return not_found(),
    };

    let mut ids_to_remove: Vec<String> = Vec::new();
    if let Some(ref id) = query.id {
        ids_to_remove.push(id.clone());
    }
    if let Some(ref id) = query.albumId {
        ids_to_remove.push(id.clone());
    }
    if let Some(ref id) = query.artistId {
        ids_to_remove.push(id.clone());
    }

    for item_id in ids_to_remove {
        diesel::delete(
            starred_items::table.filter(
                starred_items::userId
                    .eq(user_id)
                    .and(starred_items::itemId.eq(&item_id)),
            ),
        )
        .execute(conn)
        .ok();
    }

    ok_empty()
}

async fn set_rating(
    State(state): State<AppState>,
    user: OpenSubsonicAuth,
    Query(query): Query<RatingQuery>,
) -> (StatusCode, Json<OpenSubSonicResponses>) {
    let conn = &mut match state.pool.get() {
        Ok(c) => c,
        Err(_) => return not_found(),
    };

    let user_id: i32 = match users::table
        .select(users::id)
        .filter(users::username.eq(&user.username))
        .first(conn)
    {
        Ok(id) => id,
        Err(_) => return not_found(),
    };

    use crate::schema::user_ratings;

    if query.rating == 0 {
        diesel::delete(
            user_ratings::table.filter(
                user_ratings::userId
                    .eq(user_id)
                    .and(user_ratings::itemId.eq(&query.id)),
            ),
        )
        .execute(conn)
        .ok();
    } else {
        let existing: Option<i32> = user_ratings::table
            .select(user_ratings::id)
            .filter(
                user_ratings::userId
                    .eq(user_id)
                    .and(user_ratings::itemId.eq(&query.id)),
            )
            .first(conn)
            .optional()
            .unwrap_or(None);

        if let Some(rating_id) = existing {
            diesel::update(user_ratings::table.filter(user_ratings::id.eq(rating_id)))
                .set(user_ratings::rating.eq(query.rating))
                .execute(conn)
                .ok();
        } else {
            diesel::insert_into(user_ratings::table)
                .values(crate::db::models::NewUserRating {
                    userId: user_id,
                    itemId: query.id.clone(),
                    rating: query.rating,
                })
                .execute(conn)
                .ok();
        }
    }

    ok_empty()
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use diesel::prelude::*;

    use crate::schema::user_ratings;
    use crate::testing::{self, song_id, status_of};

    #[tokio::test]
    async fn scrobble_increments_play_count() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "scrobble",
                &t.user,
                &format!("&id={}&submission=true", song_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri("getSong", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(json["subsonic-response"]["song"]["playCount"], 1);
    }

    #[tokio::test]
    async fn scrobble_unknown_song_returns_404() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "scrobble",
                &t.user,
                &format!("&id={}&submission=true", song_id(999)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(testing::error_code(&json), 70);
    }

    #[tokio::test]
    async fn star_unstar_round_trip() {
        let t = testing::setup(true).await;
        let uri = testing::auth_uri(
            "star",
            &t.user,
            &format!(
                "&id={}&albumId={}&artistId={}",
                song_id(1),
                testing::album_id(1),
                testing::artist_id(1)
            ),
        );
        let (status, json) = testing::get_json(&t.app, &uri).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let (status, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred", &t.user, "")).await;
        assert_eq!(status, StatusCode::OK);
        let songs = json["subsonic-response"]["starred"]["song"]
            .as_array()
            .unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0]["title"], "Song One");

        let (status, _) = testing::get_json(
            &t.app,
            &testing::auth_uri("unstar", &t.user, &format!("&id={}", song_id(1))),
        )
        .await;
        assert_eq!(status, StatusCode::OK);

        let (_, json) =
            testing::get_json(&t.app, &testing::auth_uri("getStarred", &t.user, "")).await;
        assert_eq!(
            json["subsonic-response"]["starred"]["song"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
    }

    #[tokio::test]
    async fn set_rating_persists() {
        let t = testing::setup(true).await;
        let (status, json) = testing::get_json(
            &t.app,
            &testing::auth_uri(
                "setRating",
                &t.user,
                &format!("&id={}&rating=5", song_id(1)),
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(status_of(&json), "ok");

        let mut conn = t.state.pool.get().unwrap();
        let rows: Vec<(i32, String, i32)> = user_ratings::table
            .select((
                user_ratings::userId,
                user_ratings::itemId,
                user_ratings::rating,
            ))
            .load(&mut conn)
            .unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1, song_id(1));
        assert_eq!(rows[0].2, 5);
    }
}
