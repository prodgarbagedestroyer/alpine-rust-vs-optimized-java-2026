FROM rust:1.93-alpine3.21 AS builder

RUN apk add --no-cache musl-dev

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src

RUN cargo build --release
RUN strip target/release/order-service

FROM alpine:3.21

RUN apk add --no-cache libgcc

COPY --from=builder /app/target/release/order-service /usr/local/bin/order-service

ENV PORT=3000
EXPOSE 3000

CMD ["order-service"]
