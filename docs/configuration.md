# Configuration

Settings come from two places:

- **Environment variables:** the runtime environment and secrets such as the database URL
- **YAML files:** everything else

Environment variables do not override YAML values. You cannot change the port with one, for example.

## Environment variables

| Variable | Required | Description |
| --- | --- | --- |
| `APP_ENV` | Yes | `dev` or `prod`, case-insensitive |
| `APP_DATABASE_URL` | For commands that use the database | PostgreSQL URL |
| `APP_CONFIG_DIR` | No | Config directory, `config` by default. The `--config-dir` option takes precedence |
| `DATABASE_URL` | No | Not read by the application; used by the `app-migration` binary and `sea-orm-cli` |

At startup the application loads `.env` from the current directory or the nearest parent that has one. Variables already set in the system take precedence over `.env`.

Characters such as `@`, `:` and `/` in a password must be percent-encoded in the URL (`@` becomes `%40`).

## YAML files

Files load from top to bottom, and later files override earlier ones:

| Order | `APP_ENV=dev` | `APP_ENV=prod` |
| --- | --- | --- |
| 1 | `default.yml` (required) | `default.yml` (required) |
| 2 | `dev.yml` (optional) | `prod.yml` (required) |
| 3 | `local.yml` (optional) | |

Files are merged field by field, so a later file only needs the values that change:

```yaml
# config/local.yml: changes only the port
http:
  server:
    port: 4000
```

`.gitignore` excludes everything in `config/` except `example.yml`. To commit `default.yml` or `prod.yml`, add an exception to `.gitignore` and keep secrets out of those files.

## Settings reference

### `http`

This section is optional. If present, both fields are required.

| Field | Type | Rule |
| --- | --- | --- |
| `http.server.host` | IP address | Such as `127.0.0.1`, `0.0.0.0` or `::1`. `localhost` is not valid |
| `http.server.port` | Number | 1–65535 |

> These values are read and validated, but they have no effect until you add an HTTP server.

### `observability.console`

Without this section the application prints **no logs at all**.

| Field | Required | Values |
| --- | --- | --- |
| `level` | Yes | `off`, `error`, `warn`, `info`, `debug`, `trace` |
| `format` | Yes | `pretty` (for people) or `json` (for log collectors) |
| `directives` | No | List of per-module levels |

```yaml
observability:
  console:
    level: "info"
    format: "pretty"
    directives:
      - "sqlx::postgres::notice=warn"
      - "app=debug"
```

`directives` gives a module a different level from the general `level`. The first line above hides the repeated `relation "seaql_migrations" already exists` notices from migration commands.

- The `trace` level in `example.yml` is very noisy; `info` is more comfortable for daily work.
- Logs go to stdout. File names and line numbers appear only in debug builds.
- `RUST_LOG` is not used.
- Migration commands report their results as `info` logs. With `level` at `warn` or stricter, `migrate status` **prints nothing**.

### `observability.file`

A placeholder. `file: {}` is accepted, but nothing is written to a file.

### Unknown fields

An unknown field inside a section is an error. An unknown top-level section is **silently ignored**: if you write `htpp` instead of `http`, you get no warning.

## Production

```sh
cargo build --release
```

Ship the resulting `target/release/app` with:

- a config directory containing `default.yml` and `prod.yml`
- the `APP_ENV=prod` and `APP_DATABASE_URL` environment variables

The default `config` path is relative to the directory the command runs in. For a service, an absolute path is safer:

```sh
app --config-dir /etc/app migrate up
```

Example `prod.yml`:

```yaml
observability:
  console:
    level: "info"
    format: "json"
```
