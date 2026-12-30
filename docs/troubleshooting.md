# Troubleshooting

| Message or symptom | Cause and fix |
| --- | --- |
| `missing environment variable` (`APP_ENV`) | `.env` is missing or was not found. Copy `.env.example` to `.env` |
| `environment variable ... is empty` (`APP_DATABASE_URL`) | `.env.example` leaves this value empty; fill it in |
| `invalid environment variable` (`APP_ENV`) | Only `dev` and `prod` are valid |
| `configuration file "config\default.yml" not found` | Copy `config/example.yml` to `config/default.yml`. Run the command from the project root or pass `--config-dir` |
| `configuration file "config\prod.yml" not found` | `prod.yml` is required when `APP_ENV=prod` |
| `invalid IP address syntax for key` (`http`) | `host` must be an IP address: `127.0.0.1`, not `localhost` |
| `server.port: lower than 1` | The port must be 1–65535 |
| `unknown field` | There is a typo in a section; the message lists the expected fields |
| `missing configuration field "console.format"` | `observability.console` needs both `level` and `format` |
| `invalid log level` | Use `off`, `error`, `warn`, `info`, `debug` or `trace` |
| `pool timed out while waiting for an open connection` | The database is unreachable. Check that it is running, and check the host and port. The error can take about 30 seconds to appear |
| `database "..." does not exist` | Create the database first; the application does not |
| `Environment variable 'DATABASE_URL' not set` | `app-migration` and `sea-orm-cli` need `DATABASE_URL`, not `APP_DATABASE_URL` |
| A command succeeds but prints nothing | `observability.console` is missing, or `level` is stricter than `info` |
| `No pending migrations` | There is nothing to apply. If you just added a migration, check that it is listed in `crates/migration/src/lib.rs` |
| A changed setting has no effect | A later file (`dev.yml`, `local.yml`, `prod.yml`) overrides it, or the top-level section name is misspelled |
