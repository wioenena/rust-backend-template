# Architecture

The template is meant for **vertical slice architecture**: code is grouped by what the application does, not by technical layer. Everything one operation needs (request, validation, query, response) sits together.

> **Current state:** the template contains only the infrastructure around the slices. There is no `features` or `http` module in the code yet. The slice layout below is the convention to follow when you add them; [Extending the template](extending.md#http-server-and-first-slice) has a complete example.

## Slices

```text
crates/app/src/
  bootstrap/  cli/  config/      existing infrastructure
  http/                          to add: shared state and error responses
  features/                      to add
    mod.rs                       combines the feature routers
    users/
      mod.rs                     routes of this feature
      entity.rs                  database model, private to the feature
      create_user.rs             one operation: request, validation, query, response
      get_user.rs
```

Rules of thumb:

1. **One operation, one file.** To change how a user is created, you open `create_user.rs`.
2. **No horizontal layers.** Avoid global `controllers/`, `services/` and `repositories/` folders. A handler may query the database directly.
3. **Features do not reach into each other.** Keep `entity.rs` and the operations private, and expose only `router()`. When another feature needs something, expose a small function for it from `mod.rs`.
4. **Duplicate before you share.** Two similar requests can evolve separately. Extract code once several slices need exactly the same thing for the same reason.
5. **Shared code is technical, not business.** Logging, config and error responses are shared; business rules stay in their slice.

Where does new code go?

| Code | Place |
| --- | --- |
| A new operation or business rule | `crates/app/src/features/<feature>/` |
| Something several operations of one feature use | The same feature folder |
| HTTP state, error responses, middleware | `crates/app/src/http/` |
| Infrastructure that knows nothing about this application | `crates/platform` |
| Small types several crates need | `crates/shared` |
| Schema changes | `crates/migration` |

Migrations stay in one crate instead of in the slices, because they run in a single order against a single database.

## Crates

```mermaid
graph TD
    app --> migration[app-migration]
    app --> platform[app-platform]
    app --> shared[app-shared]
    platform --> shared
```

| Crate | Responsibility |
| --- | --- |
| `app` | CLI, config models, startup, and your features |
| `app-platform` | Config loader, environment variables, logging |
| `app-shared` | The `ConfigSection` trait and the `BoxedError` type |
| `app-migration` | The migration list and a standalone binary |

Dependencies point one way: `platform` and `shared` know nothing about `app`. For example, `app` decides which YAML files to load, and `platform` just loads the list it is given.

## Startup flow

`crates/app/src/main.rs` does the following, in order:

1. Loads `.env`, and continues silently if there is none.
2. Parses the command line. `--help` and `--version` end here and need no config.
3. Runs `App::init`, which:
   1. reads the environment variables and resolves `APP_ENV`
   2. loads the YAML files and validates the sections
   3. starts logging
4. Runs the chosen command with the `App`.

Startup does not connect to the database; a command that needs it calls `app.connect_database()`. A config or environment error stops the program before the command runs.

## Key types

- **`App`** (`crates/app/src/bootstrap/app.rs`): passed to every command. Offers `config()`, `env()` and `connect_database()`. It also holds the logging guards, so it must live as long as the program.
- **`ConfigSection`** (`crates/shared/src/config/section.rs`): ties a struct to a YAML path. Read with `serde`, validated with `garde`.
- **`ConfigLoader`** (`crates/platform/src/config/loader.rs`): `section()` fails if the section is missing; `optional_section()` returns `None`.
- **`Environment`** (`crates/platform/src/environment.rs`): parses variables into the type you ask for, with separate errors for missing, empty and invalid values.
- **`Observability`** (`crates/platform/src/observability/subscriber.rs`): installs the global `tracing` subscriber from a list of `BuiltLayer`s. Can be called once per process.

## Error handling

`platform` and the config code return typed errors built with `thiserror`; commands return `anyhow::Result`. An error that reaches `main` is printed with its chain of causes, and the program exits with a non-zero code.

## Code rules

The lints in the root `Cargo.toml` apply to every crate:

| Forbidden | Use instead |
| --- | --- |
| `unwrap()`, `expect()`, `panic!` | Return an error with `?` |
| `println!`, `eprintln!`, `dbg!` | `tracing::info!` and friends |
| `todo!` | Finished code |
| `unsafe` | A safe alternative (`forbid`, so it cannot be allowed locally) |

The compiler enforces the `unsafe` rule; `cargo clippy` enforces the others. `clippy::pedantic` is on as warnings. Every new crate needs this in its `Cargo.toml`:

```toml
[lints]
workspace = true
```

Folders under `crates/` join the workspace automatically. Dependency versions live in the root `[workspace.dependencies]`, and crates refer to them with `name.workspace = true`.
