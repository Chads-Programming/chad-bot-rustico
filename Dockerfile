# syntax=docker/dockerfile:1

# Mantener la misma versión que rust-toolchain.toml
FROM rust:1.101.0-slim-trixie AS builder
WORKDIR /app

# Primero solo las dependencias: esta capa se reutiliza mientras no cambien los manifiestos ni `crates`.
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked --bin chad-discord-bot

COPY assets ./assets
COPY src ./src
# `touch` fuerza a cargo a recompilar el main real en lugar del temporal.
RUN touch src/main.rs && cargo build --release --locked --bin chad-discord-bot

FROM debian:trixie-slim AS runtime
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --no-create-home --uid 10001 chad

COPY --from=builder /app/target/release/chad-discord-bot /usr/local/bin/chad-discord-bot
COPY assets ./assets

USER chad

ENV PORT=8000
EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=30s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${PORT}/hello-chad" || exit 1

CMD ["chad-discord-bot"]
