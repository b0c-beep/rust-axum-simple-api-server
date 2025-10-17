FROM rust:1-slim AS builder

WORKDIR /usr/src/app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src && echo "fn main() {}" > src/main.rs && cargo build --release

COPY src ./src

RUN cargo build --release



FROM debian:bookworm-slim

COPY --from=builder /usr/src/app/target/release/axum-demo /usr/local/bin/axum-demo

EXPOSE 3000

CMD ["axum-demo"]