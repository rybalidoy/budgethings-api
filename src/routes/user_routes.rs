use axum::{
    Router,
    routing::{get, post},
};

use crate::{controllers::user_controller, db::DbPool};

pub fn router() -> Router<DbPool> {
    Router::new()
        .route("/", post(user_controller::create_user))
        .route("/{id}", get(user_controller::show_user))
}
