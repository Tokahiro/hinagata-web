# hinagata-web

[![CI](../../actions/workflows/ci.yml/badge.svg)](../../actions/workflows/ci.yml)

GitHub template for a web app with a Rust core and a TypeScript front end (Solid 2).

It comes with a working example app that you replace with your own. Hinagata (雛形) is Japanese for
"template".

![Rings: the domain in the middle, use cases around it, adapters outside. The command line uses the use cases, the web server uses the adapters, and the phone uses the server.](docs/images/hero.png)

## Features

- Onion architecture: the domain does not depend on the database, HTTP or the front end.
  `cargo xtask check` enforces this in Rust and in TypeScript
- Command line and web server (axum, OpenAPI) on the same core
- Front end for phone and desktop that opens offline with the last data it loaded (over HTTPS or
  from the same machine)
- SQLite or PostgreSQL, tested against the same contract
- `cargo xtask remove` deletes the parts you do not need: front end, server, command line,
  PostgreSQL

About 4,000 lines of code, plus tests and the checks in `xtask`. CI (Linux, and Windows after a push
to `main`), a Dockerfile and a compose file are included.

There is no login. For an app that is mostly accounts and forms, look at a framework with a built-in
login first. [Not included](docs/not-included.md) lists other parts that are missing, and where to
add them. If you give others an app built from this code, it needs the same license, GPL-3.0-only.

## Getting started

1. Click **Use this template**, then **Create a new repository**.
2. Remove the parts you do not need with `cargo xtask remove`.
3. Replace the example app, one feature at a time.

[New project](docs/new-project.md) has the details of each step.

## Example app

The example splits shared expenses: people enter what they paid, and the app works out who owes
whom.

![Terminal and phone with the same balances: Clara pays Anna 50.25 EUR and Ben 3.00 EUR.](docs/images/example.png)

It needs [rustup](https://rustup.rs), a C compiler, and [Bun](https://bun.sh) in the version that
`web/package.json` names.

```sh
bun install --cwd web
bun run --cwd web build
WEB_DIR=web/app/dist cargo run -p server
```

The app is then at <http://127.0.0.1:3000>. For PowerShell, the command line, PostgreSQL and Docker,
see [Running](docs/running.md).

> [!WARNING]
> Everyone who reaches the server can read and change all data. Read [SECURITY.md](SECURITY.md)
> before you open it to a network.

## Documentation

- [New project](docs/new-project.md)
- [Running](docs/running.md)
- [Architecture](docs/architecture.md)
- [Decisions (ADRs)](docs/adr)
- [Not included](docs/not-included.md)
- [Code guide](AGENTS.md)

## License

[GPL-3.0-only](LICENSE)
