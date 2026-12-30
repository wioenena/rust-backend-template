# Migrations

Migrations live in `crates/migration` and use [SeaORM Migration](https://www.sea-ql.org/SeaORM/docs/migration/setting-up-migration/). The template ships without any.

## Commands

| Command | What it does | Data loss |
| --- | --- | --- |
| `migrate status` | Shows the status of all migrations | No |
| `migrate up` | Applies all pending migrations | Depends on the migration |
| `migrate up --steps 1` | Applies the given number of pending migrations | Depends on the migration |
| `migrate down` | Rolls back the last migration | **Possible** |
| `migrate down --steps 3` | Rolls back the last three migrations | **Possible** |
| `migrate reset` | Rolls back everything | **Yes** |
| `migrate refresh` | Rolls back everything, then reapplies it | **Yes** |
| `migrate fresh` | **Drops all tables**, then applies everything | **Yes** |

Run them through `cargo run --`, for example `cargo run -- migrate up`. `-s` is short for `--steps`.

> [!WARNING]
> These commands do not ask for confirmation, and they also run with `APP_ENV=prod`. `fresh` drops tables that migrations did not create, too. Check `APP_DATABASE_URL` first.

If you see no output, your log level is stricter than `info`; see [Configuration](configuration.md#observabilityconsole).

## Adding a migration

### 1. Create the file

With `sea-orm-cli` (install it with `cargo install sea-orm-cli`):

```sh
sea-orm-cli migrate generate create_users -d crates/migration
```

This creates the file and registers it in `lib.rs`. Without the CLI, create a file named `m<YYYYMMDD>_<HHMMSS>_<name>.rs` yourself and follow step 3.

### 2. Write it

`crates/migration/src/m20260101_000001_create_users.rs`:

```rust
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Users::Table)
                    .col(ColumnDef::new(Users::Id).uuid().not_null().primary_key())
                    .col(ColumnDef::new(Users::Email).text().not_null().unique_key())
                    .col(
                        ColumnDef::new(Users::CreatedAt)
                            .timestamp_with_time_zone()
                            .not_null()
                            .default(Expr::current_timestamp()),
                    )
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Users::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Users {
    Table,
    Id,
    Email,
    CreatedAt,
}
```

### 3. Register it

`sea-orm-cli` has already done this for you. In `crates/migration/src/lib.rs`:

```rust
pub use sea_orm_migration::prelude::*;

mod m20260101_000001_create_users;

#[derive(Debug)]
pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(m20260101_000001_create_users::Migration)]
    }
}
```

Migrations run in list order, so add new ones at the end.

### 4. Apply it and test the rollback

```sh
cargo run -- migrate up
cargo run -- migrate down
cargo run -- migrate up
```

Never edit a migration that has been shared or applied in production; add a new one instead. Applied migrations are recorded in the `seaql_migrations` table.

## Running without the application

The `app-migration` crate has its own binary:

```sh
cargo run -p app-migration -- status
```

It ignores the YAML config and the `APP_` variables and takes the URL from `DATABASE_URL`. If the two variables point to different databases, so do the commands.
