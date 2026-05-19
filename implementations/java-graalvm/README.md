# Java GraalVM Order Service

Optimized order management microservice built with Java 25 and Helidon SE on GraalVM CE.

## Tech Stack
- **Language**: Java 25.0.2
- **Runtime**: GraalVM CE 25.0.2 (JIT mode, Graal compiler)
- **Framework**: Helidon SE 4.2.0
- **Serialization**: JSON-B (via Helidon)
- **Concurrency**: ConcurrentHashMap + AtomicLong + LongAdder

## Build

```bash
mvn clean package
```

## Run

```bash
# Using GraalVM
export JAVA_HOME=/opt/homebrew/opt/graalvm
export PATH="$JAVA_HOME/bin:$PATH"

java -XX:+UseG1GC \
     -XX:MaxGCPauseMillis=50 \
     -XX:InitiatingHeapOccupancyPercent=35 \
     -XX:G1NewSizePercent=20 \
     -XX:G1MaxNewSizePercent=40 \
     -cp "target/order-service-1.0.0.jar:target/lib/*" \
     com.example.orders.Main
```

## Test

```bash
mvn test
```

## Docker

```bash
podman build -t order-service-java .
podman run --rm -p 3000:3000 order-service-java
```

## JVM Optimizations
- G1GC with tuned pause targets (50ms)
- Aggressive heap occupancy threshold for early collection
- Graal compiler replaces C2 for better optimization
- Tiered compilation enabled by default

## Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | /health | Health check |
| POST | /api/orders | Create order |
| GET | /api/orders | List orders |
| GET | /api/orders/:id | Get order |
| POST | /api/orders/:id/cancel | Cancel order |
| GET | /api/stats | Runtime stats |
