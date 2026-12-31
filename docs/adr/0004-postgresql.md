# ADR 4: PostgreSQL as an option beside SQLite

Accepted, 2026-12-25.

## Context

SQLite needs no database server and is enough for one machine. Servers on several machines, or other
programs that read the data over the network, need a database server. The choice must not affect the
inner rings.

## Options

- **`tokio-postgres` with `deadpool-postgres`.** The pool creates, checks and replaces connections,
  and has a timeout for each step. The store needs a tokio runtime behind its synchronous port.
- **`postgres` with `r2d2`.** Both are synchronous. `postgres` hides a tokio runtime of its own. But
  the client has no timeout for a query. If the database stops responding, each call blocks its
  thread.
- **sqlx for both databases.** It needs async ports (see [ADR 3](0003-sync-ports.md)). The SQL of
  the two databases differs in any case.

## Decision

`adapter-postgres` with `tokio-postgres`, `deadpool-postgres` and `rustls`. `DATABASE_URL` selects
it; otherwise the data is in the SQLite file. Both stores pass the same contract test.

The cargo feature `postgres` of the crate `app` includes the driver. The server turns it on. The
command line does not, so it needs no async runtime.

## Consequences

- All connections run on one shared runtime with one thread. The store blocks the calling thread, so
  async code must call it with `spawn_blocking`.
- **TLS.** By default, the driver continues without TLS if the server does not offer it. The store
  requires TLS for every database that is not on the same machine. `sslmode=disable` in the URL
  turns this off.
- **Timeouts.** Each call has a limit of 10 seconds on the client and 8 seconds per statement on the
  server. If the commit times out, the client does not know the result. It can safely repeat the
  request, because it chose the id.
- **Collation.** The column with the normalized name uses the collation `"C"`, so both stores return
  the same order.
- **Several servers.** A unique index stops two servers from adding the same name. The store inserts
  with `ON CONFLICT DO NOTHING`, so the second server reports that the name is taken, and not a
  database error. An advisory lock lets only one server at a time run the migrations.
