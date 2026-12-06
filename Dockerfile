FROM rust:1-bookworm AS rust-builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY assets ./assets
COPY main ./main
COPY etheris_api ./etheris_api
COPY etheris_core ./etheris_core
COPY etheris_common ./etheris_common
COPY etheris_macros ./etheris_macros
COPY etheris_discord ./etheris_discord
COPY etheris_framework ./etheris_framework
COPY etheris_commands ./etheris_commands
COPY etheris_database ./etheris_database
COPY etheris_data ./etheris_data
COPY etheris_rpg ./etheris_rpg
COPY etheris_util ./etheris_util

RUN cargo build --release -p main -p etheris_api

FROM node:22-slim AS web-builder

WORKDIR /app/web
ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0
RUN corepack enable

COPY web/package.json web/pnpm-lock.yaml web/pnpm-workspace.yaml ./
RUN pnpm install --frozen-lockfile

COPY web ./
RUN pnpm run build

FROM debian:bookworm-slim AS bot

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 etheris

COPY --from=rust-builder /app/target/release/main /usr/local/bin/etheris-bot

USER etheris

ENTRYPOINT ["/usr/local/bin/etheris-bot"]

FROM debian:bookworm-slim AS api

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 etheris

WORKDIR /app
COPY --from=rust-builder /app/target/release/etheris_api /usr/local/bin/etheris-api
COPY --from=web-builder /app/web/dist /app/web/dist

ENV WEB_DIST_DIR=/app/web/dist
EXPOSE 8080

USER etheris

ENTRYPOINT ["/usr/local/bin/etheris-api"]
