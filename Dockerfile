# The front end
FROM oven/bun:1.5.0-slim@sha256:87bb0c95059d336a4f0eeb75385e4035a6027e7323ac0d91587c2fa83e44123d AS web
WORKDIR /build
COPY web ./
RUN --mount=type=cache,target=/root/.bun/install/cache \
    bun install --frozen-lockfile && bun run build

# The server. Use the Debian version of the final image, because both must have the same C library.
# rust-toolchain.toml is not copied, because it would install clippy and rustfmt.
FROM rust:1.100.1-slim-trixie@sha256:ad7ede69a91f2774ba938f9beeb7971568f056854f269b7be7b27cfb4d72062e AS server
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY xtask xtask
# The caches keep the dependencies compiled when only the code changes.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/build/target \
    cargo build --release --locked --package server \
    && cp target/release/expenses-server /expenses-server \
    && mkdir /data

# This image has no shell and no package manager.
FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY LICENSE /LICENSE
COPY --from=web /build/app/dist /web
COPY --from=server /expenses-server /usr/local/bin/expenses-server
# Docker gives a new volume the owner of this folder.
COPY --from=server --chown=65532:65532 /data /data
ENV HOST=0.0.0.0 PORT=3000 DATA_DIR=/data WEB_DIR=/web
USER 65532:65532
EXPOSE 3000
HEALTHCHECK --interval=30s --timeout=7s --start-period=10s --start-interval=1s \
    CMD ["/usr/local/bin/expenses-server", "health"]
ENTRYPOINT ["/usr/local/bin/expenses-server"]
