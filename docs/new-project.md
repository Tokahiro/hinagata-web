# New project

1. On GitHub, click **Use this template**, then **Create a new repository**. Leave **Include all
   branches** off. The new repository has no common history with this one, so you must copy later
   fixes by hand.
   Then rename `.github/dependabot.yml.example` to `dependabot.yml`, to get monthly pull requests
   with updates.
2. Delete the parts you do not need: [Removing parts](#removing-parts). If you keep all of them, run
   `cargo xtask remove` without a part. It deletes only itself and its CI job.
3. Replace the name of the example app in these files. The packages have neutral names.
   - `crates/domain`: `Cargo.toml` and `src/lib.rs` (the description)
   - `crates/cli`: `Cargo.toml`, `src/args.rs`, `tests/program.rs`
   - `crates/server`: `Cargo.toml`, `src/main.rs`, `src/health.rs`, `tests/program.rs`,
     `tests/support/mod.rs`
   - `crates/app`: `src/config.rs` and `tests/wiring.rs` (the data folder), `src/lib.rs`
     (`household.db`, the data file, also in `crates/cli/tests/program.rs`). Do not change these two
     names after the first release: the program would no longer find its data.
   - `crates/adapter-http/src/lib.rs` (the title). Then run `cargo xtask openapi`.
   - `web/app`: `index.html`, `vite.config.ts`, `src/app.tsx`; `web/e2e/server.ts`
   - `xtask/src/e2e.rs`, `Dockerfile`, `AGENTS.md` and the README
4. Replace the example, one feature at a time, from the domain outward. [AGENTS.md](../AGENTS.md)
   has the order.
5. Keep the license, GPL-3.0-only, when code from here is in the project and you give the app or its
   code to others. Only the owner of this code can choose another one. The license is named in
   `LICENSE`, `Cargo.toml`, `web/package.json` and the README.
6. Update SECURITY.md, [running.md](running.md) and the ADRs to what is true for the project.
7. Write a README of your own, and delete this file, `not-included.md` and `images/`.

## Removing parts

```
cargo xtask remove <part>...
```

The parts are `web` (the front end), `server` (includes `web`), `cli` and `postgres`. CI removes
each of them and runs `cargo xtask check` on the rest. The PostgreSQL tests, cargo-deny, the browser
test and the container run only with all parts.

1. Name all parts that you want to remove in one call, because the command also removes itself.
2. Run `cargo xtask check`. Cargo and cargo-deny warn about unused lines in `Cargo.toml` and
   `deny.toml`: delete those, and run `cargo update --workspace`.
3. Update the README, AGENTS.md, SECURITY.md and `docs/`. The command does not change text.
