# syntax=docker/dockerfile:1

FROM rust:slim AS build

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config libssl-dev webp python3 chromium \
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
#
# dx also re-encodes WebP through the image crate at quality 100, which can
# multiply the source size. Re-encode bundled screenshots at a normal quality
# before they are prerendered.
#
# scripts/prerender.py loads every route in headless Chromium and writes
# /out/public/en and /out/public/sv. Caddy serves the matching tree per host.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    rm -rf "target/dx" \
    && dx build --web --release \
    && CRATE=$(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.toml | head -1) \
    && test -n "$CRATE" \
    && find "target/dx/$CRATE/release/web/public/assets" -name '*.webp' -type f -print0 \
        | xargs -0 -r -n1 -P4 sh -c 'cwebp -quiet -q 82 -m 6 "$0" -o "$0.tmp" && mv "$0.tmp" "$0"' \
    && mkdir -p /out \
    && python3 scripts/prerender.py \
        --root "target/dx/$CRATE/release/web/public" \
        --out /out/public \
        --chrome chromium \
    && python3 scripts/verify_seo.py --out /out/public

FROM caddy:2-alpine

COPY Caddyfile /etc/caddy/Caddyfile
COPY --from=build /out/public /srv

EXPOSE 7880
