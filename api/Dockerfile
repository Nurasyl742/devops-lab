# 1-кезең: Кодты компиляциялау
FROM rust:1-slim-bookworm AS builder
WORKDIR /app

COPY Cargo.toml .
RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release && rm -rf src

COPY src ./src
RUN touch src/main.rs && cargo build --release

# 2-кезең: Тек дайын файлды таза жүйеге көшіру
FROM debian:bookworm-slim
COPY --from=builder /app/target/release/dori-api /usr/local/bin/dori-api

EXPOSE 80
CMD ["dori-api"]
