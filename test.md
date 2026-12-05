# BudgetThings API — Diesel + Postgres

## Stack

- PostgreSQL
- Diesel ORM
- `diesel-async` with a `deadpool` connection pool
- Axum
- Argon2 password hashing

Diesel migrations are embedded and run automatically on startup.

## Dependencies

```toml
diesel = { version = "2.4", features = ["postgres", "chrono"] }
diesel-async = { version = "0.10", features = ["postgres", "deadpool", "migrations"] }
diesel_migrations = "2.4"
dotenvy = "0.15"
rand_core = { version = "0.6", features = ["getrandom"] }
```

## Database

`.env`:

```env
DATABASE_URL=postgres://postgres:ryan1234@127.0.0.1:5432/budgethings?sslmode=disable
```

The table uses a database-generated id:

```sql
id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY
```

Rust field:

```rust
pub id: i64,
```

`NewUser` does not include `id`, so Postgres assigns it. Inserts use Diesel's
`returning(User::as_select())` to read the generated row back.

## Migrations

Diesel migrations live in:

```text
migrations/
  2026-12-05-000000_create_users/
    up.sql
    down.sql
  2026-12-05-000001_create_profiles/
    up.sql
    down.sql
```

They are embedded with `embed_migrations!("migrations")` and applied at startup
through `AsyncMigrationHarness`.

## Schema and models

- `src/schema.rs` contains the `users` and `profiles` table definitions.
- `src/models/user.rs` contains `User` and `NewUser`.
- `src/models/profile.rs` contains `Profile`.
- `src/db.rs` defines `DbPool = Pool<AsyncPgConnection>`.

## Application flow

1. Load `.env`.
2. Build the Diesel async pool.
3. Run pending migrations.
4. Build the Axum router with the pool as state.
5. Handlers borrow a pooled connection and run Diesel queries.

## Endpoints

```text
POST /api/users
GET  /api/users/{id}
```

Example:

```bash
curl -X POST http://127.0.0.1:3000/api/users \
  -H 'content-type: application/json' \
  -d '{"username":"alice","email":"alice@example.com","password":"secret"}'
```

## Reset the development database

To drop and recreate everything managed by Diesel:

```bash
psql "$DATABASE_URL" -c 'DROP TABLE IF EXISTS users, profiles, __diesel_schema_migrations CASCADE;'
cargo run
```

To only reset data and restart ids:

```bash
psql "$DATABASE_URL" -c 'TRUNCATE TABLE users RESTART IDENTITY CASCADE;'
```
