FROM node:24-slim AS web
WORKDIR /web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web/ ./
RUN npm run build

FROM rust:1-slim-trixie AS build
RUN apt-get update && apt-get install -y --no-install-recommends build-essential && rm -rf /var/lib/apt/lists/*
WORKDIR /app/backend
COPY backend/Cargo.toml backend/Cargo.lock backend/build.rs ./
# Compile dependencies in their own layer so code changes rebuild quickly.
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release --locked
COPY backend/migrations ./migrations
COPY backend/src ./src
COPY --from=web /web/dist ../web/dist
RUN touch src/main.rs && cargo build --release --locked

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ffmpeg ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=build /app/backend/target/release/alunacast /usr/local/bin/alunacast
RUN useradd --system --uid 10001 --no-create-home alunacast
COPY --chmod=755 docker-entrypoint.sh /usr/local/bin/
ENV DATA_DIR=/data BIND=0.0.0.0:8080
VOLUME /data
ENTRYPOINT ["docker-entrypoint.sh"]
CMD ["alunacast"]
