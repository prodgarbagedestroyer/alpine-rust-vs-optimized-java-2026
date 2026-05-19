# Fairness Policy: Alpine Rust vs Optimized Java

## Experiment ID
`alpine-rust-vs-optimized-java-2026-main`

## 1. Same Functionality
Both implementations serve the **identical API spec**:
- Same 6 endpoints with identical request/response shapes
- Same validation rules (customer_id min length, item quantity bounds, price constraints)
- Same in-memory data model (orders with UUID, status, timestamps)
- Same background job simulation (50ms async processing counter)
- Same error codes (400, 404, 409, 422)

No implementation gets extra endpoints, weaker validation, or simplified logic.

## 2. Same External Dependencies
- **No external database**: Both use in-memory stores to isolate HTTP/serialization performance
- **No message queue**: Background jobs are simulated in-process
- **Same network**: Both run on localhost, same port assignment pattern
- **Same JSON protocol**: All request/response bodies are JSON

## 3. Same Workload
- **Identical request mix**: 40% POST create, 30% GET by ID, 15% GET list, 10% POST cancel, 5% GET stats
- **Same concurrency levels**: 10, 50, 100, 200, 500
- **Same duration**: 30 seconds per measurement run, 60 seconds for stress test
- **Same warmup**: 500 mixed requests over 10 seconds before measurement begins
- **Same benchmark tool**: wrk 4.2.0 with identical Lua scripts for both targets

## 4. Same Hardware Constraints
- Both run on the same machine (Apple Silicon M-series, ARM64)
- Both run in containers with **identical resource limits**:
  - CPU: 4 cores
  - Memory: 512MB
  - No swap
- Container runtime: Podman 5.8.2
- Host OS: macOS 26.5 (Tahoe)

## 5. Same Warmup Rules
- Both services are started fresh for each benchmark run
- Both receive the same 500-request warmup sequence
- No data is collected during warmup
- Warmup requests use the same mix as measurement

## 6. Same Retry Policy
- If a benchmark run fails (service crash, timeout), it is retried **once**
- The retry is recorded with attempt count and reason
- Failed runs are preserved in the report, not hidden
- Maximum 2 attempts per run

## 7. Optimization Policy

### Allowed Optimizations (Applied Symmetrically)
- **Rust**: Release profile with LTO, strip symbols, musl static linking (this is the standard production build for Alpine Rust)
- **Java**: GraalVM CE compiler (replaces C2), tiered compilation enabled, G1GC with tuned parameters (this is the standard production config for GraalVM)
- **Both**: Connection reuse, thread pool sizing appropriate to container CPU limit, JSON serialization optimizations native to each ecosystem

### Declared Asymmetries
1. **Cold start**: Rust has near-zero cold start (native binary). Java has JVM startup + JIT warmup. This is an **inherent architectural difference**, not a fairness violation. It is measured explicitly and reported as a separate metric.
2. **GC pauses**: Java has garbage collection pauses; Rust does not. This is measured and reported. Rust's memory management overhead (drop glue, reference counting if used) is not directly comparable but memory usage is measured for both.
3. **Binary size**: Rust produces a single static binary. Java produces JAR files + JVM. Both deployable artifact sizes are measured.

### NOT Allowed
- Hand-tuned assembly or intrinsics in Rust
- GraalVM Native Image (AOT) for Java — this experiment tests JIT mode, not AOT
- Disabling safety checks (Rust unsafe blocks for performance, Java -Xverify:none)
- Pre-warming Java beyond the defined warmup phase
- Using different JSON libraries that give one side an unfair serialization advantage (both use their ecosystem's standard high-performance JSON library: `serde_json` for Rust, `Jackson` or `JSON-B` for Java)

## 8. Measurement Integrity
- All metrics come from actual runs, never fabricated
- If a metric cannot be collected (e.g., GC pauses for Rust), it is set to `null` with explanation
- Standard deviation and percentiles are reported alongside means
- Raw per-run values are preserved in `benchmark-report.json.raw_runs`

## 9. Verdict Conditions
- Verdict is written **only after** all artifacts are collected
- If the comparison cannot be run fairly, `verdict_valid` is set to `false`
- Category winners are segmented by use case, not declared as absolute winners
- Confidence level is stated with supporting evidence
