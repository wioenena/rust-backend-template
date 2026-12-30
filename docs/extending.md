# Extending the template

- [HTTP server and first slice](#http-server-and-first-slice)
- [Adding an operation or feature](#adding-an-operation-or-feature)
- [Adding a config section](#adding-a-config-section)
- [Adding a CLI command](#adding-a-cli-command)
- [Adding a log layer](#adding-a-log-layer)

## HTTP server and first slice

The template does not impose a web framework. This example uses [axum](https://docs.rs/axum), reads the existing `http.server` settings and adds a `users` feature with two operations. See [Architecture](architecture.md#slices) for the reasoning behind the layout.

It needs the `users` table, so first add the [example migration](migrations.md#adding-a-migration) and run `cargo run -- migrate up`.

### 1. Dependencies

```toml
# Cargo.toml, under [workspace.dependencies]
axum = "0.8"

# crates/app/Cargo.toml, under [dependencies]
axum.workspace = true
uuid.workspace = true
```

### 2. Shared HTTP code

`crates/app/src/http/mod.rs`:

```rust
mod error;

use sea_orm::DatabaseConnection;

pub use error::ApiError;

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}
```

`crates/app/src/http/error.rs` turns errors into responses. Database details go to the log, not to the client:

```rust
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use sea_orm::DbErr;

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("{0}")]
    Invalid(String),
    #[error("not found")]
    NotFound,
    #[error("{0}")]
    Conflict(&'static str),
    #[error("internal server error")]
    Database(#[from] DbErr),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::Invalid(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Database(source) => {
                tracing::error!(error = %source, "database error");
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };

        (status, self.to_string()).into_response()
    }
}
```

### 3. The `users` feature

`crates/app/src/features/users/entity.rs`:

```rust
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(column_type = "Text", unique)]
    pub email: String,
    pub created_at: TimeDateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
```

`crates/app/src/features/users/create_user.rs`, a complete slice:

```rust
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use garde::Validate;
use sea_orm::{ActiveModelTrait, Set, SqlErr};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::http::{ApiError, AppState};

use super::entity;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[garde(contains("@"), length(max = 254))]
    email: String,
}

#[derive(Debug, Serialize)]
pub struct Response {
    id: Uuid,
}

pub async fn handle(
    State(state): State<AppState>,
    Json(request): Json<Request>,
) -> Result<(StatusCode, Json<Response>), ApiError> {
    request
        .validate()
        .map_err(|report| ApiError::Invalid(report.to_string()))?;

    let user = entity::ActiveModel {
        id: Set(Uuid::now_v7()),
        email: Set(request.email),
        ..Default::default()
    };

    let user = user
        .insert(&state.db)
        .await
        .map_err(|err| match err.sql_err() {
            Some(SqlErr::UniqueConstraintViolation(_)) => {
                ApiError::Conflict("email is already in use")
            }
            _ => ApiError::from(err),
        })?;

    Ok((StatusCode::CREATED, Json(Response { id: user.id })))
}
```

`crates/app/src/features/users/get_user.rs`:

```rust
use axum::Json;
use axum::extract::{Path, State};
use sea_orm::EntityTrait;
use serde::Serialize;
use uuid::Uuid;

use crate::http::{ApiError, AppState};

use super::entity;

#[derive(Debug, Serialize)]
pub struct Response {
    id: Uuid,
    email: String,
}

pub async fn handle(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Response>, ApiError> {
    let user = entity::Entity::find_by_id(id)
        .one(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;

    Ok(Json(Response {
        id: user.id,
        email: user.email,
    }))
}
```

`crates/app/src/features/users/mod.rs` exposes only the router:

```rust
mod create_user;
mod entity;
mod get_user;

use axum::Router;
use axum::routing::{get, post};

use crate::http::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(create_user::handle))
        .route("/{id}", get(get_user::handle))
}
```

`crates/app/src/features/mod.rs` combines the features:

```rust
mod users;

use axum::Router;

use crate::http::AppState;

pub fn router() -> Router<AppState> {
    Router::new().nest("/users", users::router())
}
```

Add both modules to `crates/app/src/lib.rs`:

```rust
pub mod features;
pub mod http;
```

### 4. The `serve` command

`crates/app/src/cli/commands/serve.rs`:

```rust
use anyhow::Context;
use axum::Router;
use axum::routing::get;
use tokio::net::TcpListener;

use crate::bootstrap::App;
use crate::features;
use crate::http::AppState;

pub async fn serve(app: &App) -> anyhow::Result<()> {
    let server = app
        .config()
        .http()
        .context("missing config section `http`")?
        .server();

    let state = AppState {
        db: app.connect_database().await?,
    };

    let router = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(features::router())
        .with_state(state);

    let listener = TcpListener::bind((server.host(), server.port())).await?;

    tracing::info!(address = %listener.local_addr()?, "http server started");

    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;

    Ok(())
}
```

Add it to `crates/app/src/cli/commands/mod.rs`:

```rust
mod serve;

pub use serve::serve;
```

Then update `crates/app/src/cli/args.rs`:

```rust
use super::commands::{MigrateCommands, serve};

// in enum Commands:
/// Start the HTTP server
Serve,

// in the match inside Commands::run:
Commands::Serve => serve(app).await,
```

### 5. Try it

```sh
cargo run -- serve
```

In a second terminal (in PowerShell, use `curl.exe`):

```sh
curl http://127.0.0.1:3000/health
curl -H "content-type: application/json" -d '{"email":"ada@example.com"}' http://127.0.0.1:3000/users
curl http://127.0.0.1:3000/users/<id from the previous response>
```

| Case | Status |
| --- | --- |
| User created | 201 |
| User found | 200 |
| Unknown ID | 404 |
| Email already in use | 409 |
| Invalid email | 422 |

Before production: the example has no authentication, its email check is minimal, and it only listens for Ctrl+C. Containers usually send SIGTERM, so handle that as well. To accept connections from outside a container, set `host` to `0.0.0.0`.

## Adding an operation or feature

**An operation in an existing feature:** create a file such as `features/users/delete_user.rs` with its own request, response and `handle` function, then add its route to `features/users/mod.rs`.

**A new feature:**

1. Add a migration if it needs a table.
2. Create `features/<feature>/` with a `mod.rs` that exposes `router()`, and one file per operation.
3. Register it in `features/mod.rs` with `.nest("/<feature>", <feature>::router())`.

## Adding a config section

Example: make the size of the database connection pool configurable.

**1.** Create `crates/app/src/config/database.rs`:

```rust
use app_shared::config::ConfigSection;
use garde::Validate;
use serde::Deserialize;

#[derive(Debug, Deserialize, Validate)]
#[serde(deny_unknown_fields)]
pub struct DatabaseConfig {
    #[garde(range(min = 1, max = 100))]
    max_connections: u32,
}

impl DatabaseConfig {
    #[must_use]
    pub fn max_connections(&self) -> u32 {
        self.max_connections
    }
}

impl ConfigSection for DatabaseConfig {
    const NAME: &str = "database";
}
```

`NAME` is the path in the YAML file and can be nested, like `http.server`. Every field needs a `garde` rule; use `#[garde(skip)]` when there is nothing to check.

**2.** Add it to `crates/app/src/config/mod.rs`:

```rust
mod database;

pub use database::DatabaseConfig;
```

**3.** Connect it to `AppConfig` in `crates/app/src/config/application.rs`:

```rust
use super::database::DatabaseConfig;

// in struct AppConfig:
database: Option<DatabaseConfig>,

// in the Self { ... } at the end of load():
database: loader.optional_section()?,

// in impl AppConfig:
#[must_use]
pub fn database(&self) -> Option<&DatabaseConfig> {
    self.database.as_ref()
}
```

If the section is mandatory, drop the `Option` and call `loader.section()?`.

**4.** Use it. In `connect_database` in `crates/app/src/bootstrap/app.rs`, after the `sqlx_logging` line:

```rust
if let Some(database) = self.config.database() {
    options.max_connections(database.max_connections());
}
```

**5.** Add it to `config/default.yml` and `config/example.yml`:

```yaml
database:
  max_connections: 5
```

## Adding a CLI command

1. Create a file for the command in `crates/app/src/cli/commands/` and export it from `commands/mod.rs`.
2. Add a variant to the `Commands` enum in `crates/app/src/cli/args.rs`. Its `///` comment becomes the `--help` text.
3. Handle it in the `match` inside `Commands::run`.

See `commands/migrate.rs` for a command with subcommands, and `serve` above for a simple one.

## Adding a log layer

Each log destination produces a `BuiltLayer`. To add one, such as a file:

1. Create a module in `crates/platform/src/observability/`, modelled on `console/`: `config.rs` holds the settings and `layer.rs` builds the layer. For file logging, the `file/config.rs` placeholder already exists.
2. Return the layer with `BuiltLayer::new(layer, guards)`. Put any guards from background writers in `guards`; `App` keeps them until the program ends so that the last logs are not lost.
3. If setup can fail, return `observability::Error::build("file", err)`.
4. Define the setting in `crates/app/src/config/observability.rs` (the `file` field already exists).
5. Push the layer to `layers` in `init_observability` in `crates/app/src/bootstrap/app.rs`.
