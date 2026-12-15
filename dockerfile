
FROM rust:1-slim AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY index.html ./

RUN cargo build --release

FROM debian:bookworm-slim

WORKDIR /app

COPY --from=builder /app/target/release/axum_calc ./app
COPY --from=builder /app/index.html ./index.html

ENV PORT=3000

EXPOSE 3000

CMD ["./app"]
