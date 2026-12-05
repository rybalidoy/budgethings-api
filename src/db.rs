use diesel_async::{AsyncPgConnection, pooled_connection::deadpool::Pool};

pub type DbPool = Pool<AsyncPgConnection>;
