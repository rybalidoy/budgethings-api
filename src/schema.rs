// @generated automatically by Diesel CLI.

diesel::table! {
    profiles (id) {
        id -> Int8,
        first_name -> Nullable<Text>,
        last_name -> Nullable<Text>,
        prefix -> Nullable<Varchar>,
        suffix -> Nullable<Varchar>,
    }
}

diesel::table! {
    users (id) {
        id -> Int8,
        username -> Varchar,
        email -> Text,
        password_hash -> Text,
        disabled_at -> Nullable<Timestamptz>,
        deleted_at -> Nullable<Timestamptz>,
    }
}

diesel::allow_tables_to_appear_in_same_query!(profiles, users);
