use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::models::user::User;

#[derive(Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub username: String,
    pub email: String,
    pub disabled_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            username: user.username,
            email: user.email,
            disabled_at: user.disabled_at,
            deleted_at: user.deleted_at,
        }
    }
}
