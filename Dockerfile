FROM rust:1-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY assets ./assets
COPY main ./main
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

RUN cargo build --release -p main

FROM debian:bookworm-slim

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --uid 10001 etheris

COPY --from=builder /app/target/release/main /usr/local/bin/etheris-bot

USER etheris

ENTRYPOINT ["/usr/local/bin/etheris-bot"]
