# Working in this repository

A template for a web app: a Rust core with a command line and a web server, and a TypeScript front
end. The example app splits shared household expenses. [docs/running.md](docs/running.md) says how
to run it.

## Check

```
cargo xtask check    # everything except the browser test and the container
cargo xtask e2e      # the browser test, after a change to the front end or the server
```

`check` skips the PostgreSQL tests if `TEST_DATABASE_URL` is not set, and cargo-deny if it is not
installed. It lists what it skipped at the end. CI runs everything.

Bun must have the version in `web/package.json`. To use an installed browser for `e2e`, set
`CHROMIUM_PATH`.

## Architecture

Dependencies point inward only. [docs/architecture.md](docs/architecture.md) describes the rings.
`xtask/src/arch.rs` checks them: change it only together with a decision in [docs/adr](docs/adr).

| Rust | TypeScript |
|---|---|
| domain ← application ← adapter ← root ← cli, service | presentation ← adapter ← ui |

## Adding a use case

Work from the domain outward. Files are named after the feature (`people`, `expenses`, `balances`).

1. `crates/domain/src/<feature>.rs`: the rule. Tests: `<feature>/tests.rs`.
2. `crates/application/src/ports.rs`, only if the store needs a new method. Then also the contract
   test (`crates/adapter-memory/src/contract.rs`) and the stores in `adapter-memory`,
   `adapter-sqlite` and `adapter-postgres`.
3. `crates/application/src/<feature>.rs`: the use case. Tests: `tests/use_cases.rs`.
4. `crates/cli/src`: `args.rs`, `commands.rs` and `commands/<feature>.rs`.
5. `crates/adapter-http/src/<feature>.rs`, and its route in `lib.rs`. Then run
   `cargo xtask openapi`, and `bun run generate` in `web/`, and commit both results.
6. `web/packages/presentation/src`: the input, the effect and the view (`inputs.ts`, `effects.ts`,
   `screen.ts` and the folder of the feature), and exports in `index.ts`. Tests: `tests`.
7. `web/packages/adapter-api/src/api.ts`: the call, and its export in `index.ts`. Tests:
   `tests/api.test.ts`.
8. `web/app/src/program.ts` runs the effect, and a component in `web/app/src/<feature>` renders it.

Other changes:

- **Limits**, such as the length of a name: the constants in `domain` and in `presentation`, and the
  schema attributes in `adapter-http`. Tests compare all three.
- **Tables:** a new file in `crates/adapter-sqlite/migrations`, listed in `src/migrations.rs`, and
  the same in `adapter-postgres`. Never change a released migration.
- **Packages:** name the ring in the manifest, and add the package to the tables in
  docs/architecture.md. A web package also goes into `references` in `web/tsconfig.json`. Otherwise
  `bun check` skips it.

## Conventions

- Amounts are whole cents everywhere.
- The client creates the ids, so it can safely repeat a request with the same id.
- Components contain no domain rules, and no texts that depend on one. Both belong in
  `presentation`.
- Every effect with an answer must send it, also after an error. Otherwise the form stays in
  "saving".
- `<For>` over rows with an id has `keyed={(row) => row.id}`. The API of Solid 2 differs from
  Solid 1: read `web/app/node_modules/solid-js/CHEATSHEET.md` first.
- An error message tells the user what to do. The server writes the cause of a store error to the
  log only.
- No options, layers or packages for later. A choice between real options gets a short ADR.
- Use the standard technical term. Do not invent a name where one exists.
- Comments explain why, not what. Write plain English in short sentences.
- Commits: `type(scope): description`.
