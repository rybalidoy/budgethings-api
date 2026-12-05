use argon2::{
    Argon2,
    password_hash::{PasswordHasher, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use diesel::prelude::*;
use diesel_async::RunQueryDsl;
use serde::Deserialize;

use crate::{
    db::DbPool,
    models::user::{NewUser, User},
    schema::users,
    views::user_view::UserResponse,
};

#[derive(Deserialize)]
pub struct CreateUserPayload {
    pub username: String,
    pub email: String,
    pub password: String,
}

pub async fn show_user(
    State(pool): State<DbPool>,
    Path(id): Path<i64>,
) -> Result<Json<UserResponse>, StatusCode> {
    let mut conn = pool.get().await.map_err(internal_error)?;

    let user = users::table
        .find(id)
        .select(User::as_select())
        .first::<User>(&mut conn)
        .await
        .optional()
        .map_err(map_diesel_error)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(user.into()))
}

pub async fn create_user(
    State(pool): State<DbPool>,
    Json(payload): Json<CreateUserPayload>,
) -> Result<(StatusCode, Json<UserResponse>), StatusCode> {
    let password_hash = hash_password(payload.password).await?;

    let new_user = NewUser {
        username: &payload.username,
        email: &payload.email,
        password_hash: &password_hash,
    };

    let mut conn = pool.get().await.map_err(internal_error)?;

    let user = diesel::insert_into(users::table)
        .values(&new_user)
        .returning(User::as_select())
        .get_result::<User>(&mut conn)
        .await
        .map_err(map_diesel_error)?;

    Ok((StatusCode::CREATED, Json(user.into())))
}

async fn hash_password(password: String) -> Result<String, StatusCode> {
    tokio::task::spawn_blocking(move || {
        let salt = SaltString::generate(&mut OsRng);

        Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map(|hash| hash.to_string())
            .map_err(internal_error)
    })
    .await
    .map_err(internal_error)?
}

fn internal_error<E>(_error: E) -> StatusCode {
    StatusCode::INTERNAL_SERVER_ERROR
}

fn map_diesel_error(error: diesel::result::Error) -> StatusCode {
    match error {
        diesel::result::Error::DatabaseError(
            diesel::result::DatabaseErrorKind::UniqueViolation,
            _,
        ) => StatusCode::CONFLICT,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
