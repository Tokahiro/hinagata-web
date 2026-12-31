# ADR 1: Rust for the core, the server and the command line, TypeScript for the front end

Accepted, 2026-12-25.

## Context

New projects start from this repository. The domain rules must stay independent of the web and the
database, and a check must enforce that. At most two languages.

## Options

- **TypeScript on the server too.** One language, and types shared without a generated file. But a
  command line program needs an installed JavaScript runtime or an executable that contains one
  (about 160 MB with Bun 1.5.0 on Linux). The compiler removes the types, so input from outside
  needs its own check.
- **Go.** Fast builds, a small binary, and an HTTP server in the standard library. But the compiler
  does not report an unhandled case in a `switch`.
- **C#.** One project per ring protects the inner rings. For the same boundaries as crates,
  `DisableTransitiveProjectReferences` must be on. The web framework is mature. No technical reason
  rules C# out for this kind of app.
- **Rust.** A crate can use only what its manifest names, `match` must cover every case, and the
  result is one binary without a runtime. Builds are slow.

## Decision

Rust with axum, rusqlite and clap. Between Rust and C#, the owner prefers Rust.

TypeScript with Solid 2 for the front end ([ADR 2](0002-solid.md)). The server generates
`openapi.json`, and the front end generates its API types from that file.

For an app that is mostly accounts and forms, consider a framework with a login and an admin
interface, such as Django or Payload.
