# Security

**There is no login.** Everyone who can reach the server can read and change all data. Run it in a
home network, or behind a VPN or a reverse proxy with a login.

## Behind a reverse proxy

- The proxy must forward the `Host` header unchanged. Otherwise the server rejects every write with
  403, because it takes the request for a cross-origin one.
- When a login expires, some proxies answer an API request with a redirect or with the login page
  and status 200. The front end treats both as an error, so a write never counts as saved by
  mistake. The user sees the login page after a reload.

## What the server does

- The domain validates every value: names, amounts, ids and the currency. The HTTP layer limits a
  request body to 64 KiB. The headers must arrive within 8 seconds. A request without a response
  after another 8 seconds fails with 503.
- It rejects cross-origin writes, by the `Origin` and `Sec-Fetch-Site` headers.
- It sends a strict Content-Security-Policy: the browser loads and runs only files of the front end.
- It writes the cause of an internal error to the log, not to the response.
- It connects to PostgreSQL with TLS and checks the certificate, unless the database is on the same
  machine or the URL contains `sslmode=disable`.
- The container in `compose.yml` runs without root, without capabilities and with a read-only file
  system.

CI checks the Rust dependencies for known vulnerabilities with cargo-deny. It does not check the npm
packages.

## Known limits

- **DNS rebinding.** The server does not check the `Host` header. A malicious website can point its
  own domain at the IP address of the server, and then counts as the same origin. To prevent this,
  let a proxy accept only the correct host name, and block direct access to the server.
- There is no rate limit. A client that reads its responses very slowly keeps its connection open. A
  proxy can limit both.
- There is no audit log. The log contains the method and path of a request, but not the client. Some
  requests are missing, for example health checks and rejected cross-origin writes.
- The server speaks plain HTTP. The SQLite file and the data that the browser stores for offline use
  are not encrypted.
