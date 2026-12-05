# Stage 1: Build do frontend React/TypeScript (apps/web)
FROM node:22-slim AS web-builder
WORKDIR /app
COPY package.json package-lock.json ./
COPY packages/chess-ui/package.json packages/chess-ui/package.json
COPY apps/web/package.json apps/web/package.json
COPY apps/desktop/package.json apps/desktop/package.json
RUN npm ci
COPY packages/chess-ui packages/chess-ui
COPY apps/web apps/web
RUN npm --workspace @capivara/web run build

# Stage 2: Build do servidor Rust (bot-server)
FROM rust:1-bookworm AS rust-builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY apps/desktop/src-tauri/Cargo.toml apps/desktop/src-tauri/Cargo.toml
COPY apps/desktop/src-tauri/build.rs apps/desktop/src-tauri/build.rs
RUN mkdir -p apps/desktop/src-tauri/src && touch apps/desktop/src-tauri/src/lib.rs apps/desktop/src-tauri/src/main.rs
RUN cargo build --release -p bot-server

# Stage 3: Imagem final enxuta
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates rclone && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=rust-builder /app/target/release/bot-server /app/bot-server
COPY --from=web-builder /app/apps/web/dist /app/apps/web/dist
COPY docker-entrypoint.sh /app/docker-entrypoint.sh
RUN sed -i 's/\r$//' /app/docker-entrypoint.sh && chmod +x /app/docker-entrypoint.sh && mkdir -p /data/snapshots && chmod -R 777 /data

ENV CAPIVARA_PORT=7860
ENV CAPIVARA_DB=/data/capivara_public.db
ENV CAPIVARA_SNAPSHOTS=/data/snapshots
ENV CAPIVARA_SNAPSHOT_INTERVAL_SECS=1800
ENV CAPIVARA_WEB_DIST=/app/apps/web/dist

EXPOSE 7860
CMD ["/app/docker-entrypoint.sh"]
