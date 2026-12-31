# ADR 3: Synchronous ports

Accepted, 2026-12-25.

## Context

The command line and the web server share the use cases. The server is async, because axum is. The
default store is an SQLite file, and the SQLite API is blocking.

## Options

- **Async ports with sqlx.** One library for SQLite and PostgreSQL. But the command line would need
  an async runtime, and a trait with `async fn` does not work with `dyn`: the ports would need boxed
  futures or generics in every ring except the domain.
- **Synchronous ports with rusqlite.** The use cases are ordinary functions, and their tests need no
  async runtime. But each request occupies a thread while it waits for the store.

## Decision

Synchronous ports. `adapter-http` runs each use case with `spawn_blocking`. `adapter-postgres` has a
tokio runtime of its own behind the synchronous port ([ADR 4](0004-postgresql.md)).

## When to change it

Consider async ports when many requests wait for a slow database at the same time. The change
affects every use case, store and program, but not the domain.
