# Backend Template

A starting point for backend services in Rust, designed for **vertical slice architecture**. It provides the infrastructure every service needs and leaves the web framework and business features to you.

| Included | Not included yet |
| --- | --- |
| Layered YAML config with validation | HTTP server (`http` settings are read but unused) |
| Environment variables and `.env` support | Feature slices |
| PostgreSQL connection (SeaORM) | Migrations (the list is empty) |
| Migration commands | File logging (`observability.file` does nothing) |
| Console logging as `pretty` or `json` | Tests, CI and container files |

[Extending the template](docs/extending.md) shows how to add the HTTP server and your first slice.

## Quick start

You need **Rust 1.100+** and a **PostgreSQL** database you can reach.

**1. Create the settings files**

```sh
cp .env.example .env
cp config/example.yml config/default.yml
```

`config/example.yml` is only a sample; the application never reads it. `config/default.yml` is required.

**2. Fill in `.env`**

```dotenv
APP_ENV=dev
APP_DATABASE_URL="postgres://USER:PASSWORD@localhost:5432/DATABASE"
DATABASE_URL="postgres://USER:PASSWORD@localhost:5432/DATABASE"
```

The application uses `APP_DATABASE_URL`. `DATABASE_URL` is only for the `app-migration` binary and `sea-orm-cli`. The database must already exist.

**3. Run it**

```sh
cargo run -- migrate status
```

If the output contains `Checking migration status`, then config, logging and the database connection all work. If you get an error, see [Troubleshooting](docs/troubleshooting.md).

## Commands

```sh
cargo run -- --help             # all commands
cargo run -- migrate up         # apply pending migrations
cargo run -- migrate down       # roll back the last migration

cargo build --workspace
cargo clippy --workspace --all-targets
cargo fmt
cargo test --workspace
```

Only `crates/app` is a default workspace member, so pass `--workspace` to cover every crate.

## Project layout

```text
config/            YAML settings (everything except example.yml is git-ignored)
crates/
  app/             The executable: CLI, config models, startup, your features
  migration/       Database migrations
  platform/        Reusable infrastructure: config, environment, logging
  shared/          Common traits and types
```

## Making it yours

1. Change `name = "app"` in `crates/app/Cargo.toml`, then update the `app::` imports in `crates/app/src/main.rs` to match (use `_` instead of `-`).
2. To change the `APP` prefix of the environment variables, edit the `prefix!` macro in `crates/app/src/env_vars.rs`, then `.env` and `.env.example`.
3. Set `version` in the root `Cargo.toml`. `secrecy`, `serde_json`, `time` and `uuid` are declared there but no crate uses them yet; remove the ones you do not need.
4. Write your [first migration](docs/migrations.md#adding-a-migration), then add the [HTTP server and first slice](docs/extending.md#http-server-and-first-slice).

## Documentation

- [Architecture](docs/architecture.md): vertical slices, crates, startup flow, code rules
- [Extending the template](docs/extending.md): slices, config sections, commands, log layers
- [Configuration](docs/configuration.md): environment variables, YAML files, logging, production
- [Migrations](docs/migrations.md): commands and writing migrations
- [Troubleshooting](docs/troubleshooting.md): error messages and fixes
