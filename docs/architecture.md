# Architecture

The program follows the onion architecture. Dependencies point inward only: the domain rules do not
know the database, HTTP or the front end.

`cargo xtask arch-check` checks the manifests of all packages against the rules in
`xtask/src/arch.rs`. The tables below show the same rules, but no check compares them with the code.
`cargo xtask check` runs `arch-check` too.

Decisions: [the stack](adr/0001-stack.md), [Solid 2](adr/0002-solid.md),
[synchronous ports](adr/0003-sync-ports.md), [PostgreSQL](adr/0004-postgresql.md).

## Rings

```
Rust                                TypeScript (web/)
┌───────────────┬───────────────┐   ┌───────────────┐
│ cli           │ service       │   │ ui            │
├───────────────┴───────────────┤   │               │
│ root                          │   │               │
├───────────────────────────────┤   ├───────────────┤
│ adapter                       │◄──│ adapter       │
├───────────────────────────────┤   ├───────────────┤
│ application                   │   │ presentation  │
├───────────────────────────────┤   └───────────────┘
│ domain                        │
└───────────────────────────────┘

◄──  HTTP, described by openapi.json
```

The two languages share no code. `adapter-http` serves the API in `openapi.json`, and `adapter-api`
calls it.

### Rust

| Ring | Packages | Can depend on | External crates |
|---|---|---|---|
| `domain` | `domain` | nothing | none |
| `application` | `application` | `domain` | only `thiserror` |
| `adapter` | `adapter-sqlite`, `adapter-postgres`, `adapter-memory`, `adapter-http` | `domain`, `application` | any |
| `root` | `app` | `domain`, `application`, `adapter` | any |
| `cli` | `cli` | `domain`, `application`, `root` | any |
| `service` | `server` | `domain`, `application`, `adapter`, `root` | any |
| `tool` | `xtask` | nothing | any |

`deny.toml` limits which crates can use axum, tokio, rusqlite, tokio-postgres and clap.

### TypeScript

| Ring | Packages | Can depend on | External packages |
|---|---|---|---|
| `presentation` | `@app/presentation` | nothing | none |
| `adapter` | `@app/adapter-api`, `@app/adapter-browser` | `presentation` | none |
| `ui` | `@app/web` | `presentation`, `adapter` | any |

The rules apply to runtime dependencies. Tests and the build can use any external package. In
`presentation` and the adapters, a lint rule keeps those out of `src`.

Each package names its ring in its manifest: `[package.metadata.app] ring = "adapter"` in
Cargo.toml, `"app": { "ring": "adapter" }` in package.json.

## Responsibilities

**domain:** the rules. It validates names, amounts and expenses, splits an expense, and calculates
the balances and the settlement. All functions are pure.

**application:** one method on `UseCases` for each use case, and the ports `HouseholdStore` and
`Clock`. The caller supplies the ids. `Error` lists every way a use case can fail: `cli` maps it to
an exit code, `adapter-http` to an HTTP status. In `domain` and `application`, Clippy rejects the
clock and thread functions that `clippy.toml` lists.

**adapter:** implements a port, or calls the use cases.

- `adapter-sqlite` stores the data in one file, `adapter-postgres` in a PostgreSQL database.
- `adapter-memory` has the fakes for tests, and the contract test that every `HouseholdStore` must
  pass (`adapter_memory::contract`).
- `adapter-http` serves the API and the built front end. `cargo xtask openapi` writes
  `openapi.json`, and a test fails if that file does not match the code.
- `adapter-api` calls the API. `bun run generate` creates its types from `openapi.json`.
- `adapter-browser` has the clock, the random ids, the network state and the cache of the last
  loaded data.

**root:** `app` reads the configuration, opens the store and creates the use cases, for the command
line and the server.

**cli:** the command line program. It prints text or JSON. It needs no async runtime unless it is
built with the feature `postgres`. A build of the whole workspace turns that feature on, because the
server uses it.

**service:** the web server. At SIGTERM it finishes the open requests and exits.

**presentation:** the state of the front end, as plain data. An input goes in, a view and a list of
effects come out. It uses no browser API and no UI library.

**ui:** renders the view, sends the inputs, and runs the effects on the adapters.

**tool:** `xtask`, the checks of this repository.

## Other rules

- Unit tests are in files of their own: `tests.rs` or `tests/` in Rust, `*.test.ts` in TypeScript.
- Code of one feature (people, expenses, balances) is in a file or folder with the name of that
  feature. No check covers this.
- `web/.oxlintrc.json` has the rules for the front end: no relative import into another package, no
  clock and no random numbers in `presentation`, and `keyed` on each `<For>`.
