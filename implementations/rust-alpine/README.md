# Rust Alpine Order Service

High-performance order management microservice built with Rust and Axum.

## Tech Stack
- **Language**: Rust 1.93.1
- **Framework**: Axum 0.8
- **Async Runtime**: Tokio 1.x
- **Serialization**: serde_json 1.x
- **Concurrency**: parking_lot RwLock + AtomicU64

## Build

```bash
cargo build --release
```

Release profile enables:
- LTO (Link-Time Optimization)
- Single codegen unit
- Symbol stripping
- Panic = abort

## Run

```bash
cargo run --release
# or
PORT=3000 ./target/release/order-service
```

## Test

```bash
cargo test
```

## Docker

```bash
podman build -t order-service-rust .
podman run --rm -p 3000:3000 order-service-rust
```

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | /health | Health check |
| POST | /api/orders | Create order |
| GET | /api/orders | List orders |
| GET | /api/orders/:id | Get order |
| POST | /api/orders/:id/cancel | Cancel order |
| GET | /api/stats | Runtime stats |

## Binary Size

Release binary is stripped and statically linked against musl libc, typically < 5MB.
