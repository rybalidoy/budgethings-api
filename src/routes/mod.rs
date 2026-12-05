use axum::Router;

use crate::db::DbPool;

pub mod user_routes;

pub fn create_router(pool: DbPool) -> Router {
    Router::new()
        .nest("/api/users", user_routes::router())
        .with_state(pool)
}
