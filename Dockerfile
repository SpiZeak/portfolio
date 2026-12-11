# syntax=docker/dockerfile:1

FROM rust:slim AS build

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown

# Matches dioxus 0.8.0-alpha.4 in Cargo.lock. Kept in its own layer so app
# changes never recompile the CLI.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    cargo install dioxus-cli --version 0.8.0-alpha.4 --locked

WORKDIR /app
COPY . .

# dx lays a web-only release build out as
# target/dx/<crate-name>/release/web/public. The crate name comes from the
# Cargo.toml [package] name, not the Dioxus.toml title. The copy-out has to
# stay in the same RUN as the build: cache mounts only exist while the RUN
# executes and are not part of the image layer. target/dx is wiped first so a
# warm target cache cannot leak removed assets into the fresh public tree.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    rm -rf "target/dx" \
    && dx build --web --release \
    && CRATE=$(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.toml | head -1) \
    && test -n "$CRATE" \
    && mkdir -p /out \
    && cp -r "target/dx/$CRATE/release/web/public" /out/public

FROM caddy:2-alpine

COPY Caddyfile /etc/caddy/Caddyfile
COPY --from=build /out/public /srv

EXPOSE 7880
