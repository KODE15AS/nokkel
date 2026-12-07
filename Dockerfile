# --- UI-bygg ---
FROM node:20-alpine AS ui
WORKDIR /ui
COPY ui/package.json ./
RUN npm install --no-audit --no-fund
COPY ui/ ./
RUN npm run build

# --- Rust-bygg (dummy-main først for avhengighets-cache) ---
FROM rust:1-slim AS build
WORKDIR /app
COPY server/Cargo.toml ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src
COPY server/src ./src
RUN touch src/main.rs && cargo build --release && cargo test --release

# --- Kjøretid ---
FROM debian:trixie-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd -m -u 1000 app
COPY --from=build /app/target/release/nokkel /usr/local/bin/nokkel
COPY --from=ui /ui/dist /srv/ui
ENV UI_DIR=/srv/ui DB_STI=/data/nokkel.db PORT=8110
USER app
EXPOSE 8110
ENTRYPOINT ["/usr/local/bin/nokkel"]
