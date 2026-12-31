# Running

You need [rustup](https://rustup.rs), a C compiler, and Bun in the version in `web/package.json`.
rustup installs the correct Rust version.

## Command line

```
cargo run -p cli -- person add Anna
cargo run -p cli -- person add Ben
cargo run -p cli -- add Groceries 12.50 --paid-by Anna
cargo run -p cli -- settle
```

Anna paid for both, so the last command prints `Ben pays Anna 6.25 EUR`.

## Server and front end

```
bun install --cwd web
bun run --cwd web build
WEB_DIR=web/app/dist cargo run -p server
```

The app is then at <http://127.0.0.1:3000>. To work on the front end, also run
`bun run --cwd web dev`, which reloads it after each change.

**There is no login.** Read [SECURITY.md](../SECURITY.md) before you make the server reachable for
others.

Offline use needs HTTPS or a local URL (`localhost`, `127.0.0.1`), because browsers allow service
workers only there.

## Settings

The settings are environment variables. `--help` lists them. In PowerShell, set a variable before
the command: `$env:WEB_DIR = "web/app/dist"`.

- `DATA_DIR` is the folder for the data. By default it is `expenses` in the user's data folder:
  `$XDG_DATA_HOME` or `~/.local/share`, and `%LOCALAPPDATA%` on Windows. The command line and the
  server use the same folder and can run at the same time. On Linux and macOS, a new folder is open
  to your user only. An existing folder keeps its permissions.
- `HOST=0.0.0.0` makes the server reachable from the network, for example from a phone.
- `RUST_LOG` sets what the server logs.

## Backup

The data is in the SQLite file `household.db` in the data folder. Do not copy it while a program
uses it: the copy can be damaged, and recent changes are in `household.db-wal`. Use the
[SQLite command line](https://sqlite.org/cli.html):

```
sqlite3 household.db ".backup copy.db"
```

## PostgreSQL

To use PostgreSQL instead of the SQLite file, set `DATABASE_URL`. The server creates the tables.

```
DATABASE_URL=postgres://user:password@localhost/expenses WEB_DIR=web/app/dist cargo run -p server
```

To use the command line with the same database, build it with `--features postgres`. A connection to
another machine needs TLS, unless the URL contains `sslmode=disable`.
[ADR 4](adr/0004-postgresql.md) has the reasons.

## Docker

`docker compose up --build` starts the server in a container, reachable from this machine only. With
a Docker Engine older than 28, other machines in the same network segment [can also reach
it](https://docs.docker.com/engine/network/port-publishing/).

Without `DATABASE_URL`, the data is in the volume `data`. In a `DATABASE_URL` for the container,
`localhost` is the container itself. For a database that you add to `compose.yml`, use the name of
its service and `sslmode=disable`, because the `postgres` image has TLS off by default.

## Tests

```
cargo xtask check    # everything except the browser test and the container
cargo xtask e2e      # the browser test
```

`check` also runs cargo-deny if it is installed (`cargo install cargo-deny --locked`). `e2e` needs a
browser: run `bun install` and `bunx playwright install chromium` in `web/` once, or set
`CHROMIUM_PATH`.

The PostgreSQL tests need a test database:

```
docker run --rm --detach --publish 127.0.0.1:5432:5432 --env POSTGRES_PASSWORD=postgres postgres:18-alpine
TEST_DATABASE_URL=postgres://postgres:postgres@127.0.0.1/postgres cargo xtask check
```
