# Multi-stage Dockerfile for Architectural Vectors (Phase 1 — multi-arch build pipeline)
# Build: docker buildx bake            (emits linux/amd64 + linux/arm64, sbom + provenance attestations)
# Run (rust-av, gateway only): docker run --rm -e PRIME_GATEWAY_ONLY=1 architectural-vectors-av
# Run (node-av, mail server):  docker run --rm architectural-vectors-node

# ── Stage 1: Builder ──────────────────────────────────────────────────────
FROM rust:1.89-bookworm AS builder

ARG TARGETPLATFORM
ARG BUILDPLATFORM

# Install build dependencies
RUN apt-get update && apt-get install -y --no-install-recommends \
    clang \
    lld \
    mold \
    pkg-config \
    libssl-dev \
    protobuf-compiler \
    cmake \
    && rm -rf /var/lib/apt/lists/*

# prime-server is its own Cargo workspace (01_apps/prime-server/), excluded
# from the root workspace. Build it here.
WORKDIR /app/prime-server

# Copy prime-server manifests and source
COPY 01_apps/prime-server/Cargo.toml 01_apps/prime-server/Cargo.lock ./
COPY 01_apps/prime-server/src ./src
COPY 01_apps/prime-server/ ./

# Build the gateway binary with plain cargo build (cargo-chef requires rustc
# >= 1.86 and is incompatible with rust:1.85-bookworm; not needed for closure)
RUN cargo build --release --locked --bin prime-server

# ── Stage 2: Runtime ──────────────────────────────────────────────────────
# gcr.io/distroless/cc-debian12:nonroot — glibc required for
# __builtin_cpu_supports / getauxval ISA detection (AVX2/AVX-512/SVE).
# Shell-less distroless: no bash, no curl — audit.sh and startup scripts
# run outside the container (ADR-DOCKER-0000 §7, ADR-DOCKER-0001).
FROM gcr.io/distroless/cc-debian12:nonroot

# Copy the prime-server gateway binary from the builder
COPY --from=builder /app/prime-server/target/release/prime-server /usr/local/bin/prime-server

# distroless/cc:nonroot already runs as the nonroot user (uid 65532).

ENV RUST_LOG=info \
    RUST_BACKTRACE=1 \
    # Gateway-only mode: cc image boots the Rust axum gateway without spawning
    # the Node mail server (which lives in the separate node image; two-image
    # production topology per ADR-DOCKER-0001).
    PRIME_GATEWAY_ONLY=1 \
    # ADR-DOCKER-0002 rollback: set to 1 to disable vector dispatch and fall
    # back to the scalar reference path at startup.
    PRIME_VECTOR_FORCE_SCALAR=0

EXPOSE 8080 9090

ENTRYPOINT ["/usr/local/bin/prime-server"]
CMD []

# ── Metadata ──────────────────────────────────────────────────────────────
LABEL org.opencontainers.image.title="Architectural Vectors — prime-server (Rust gateway)" \
      org.opencontainers.image.description="Polyglot AV gateway; health/metrics on :8080/:9090, Node mail served by separate image" \
      org.opencontainers.image.vendor="Architectural Vectors Contributors" \
      org.opencontainers.image.licenses="Apache-2.0 OR MIT" \
      org.opencontainers.image.source="https://github.com/architectural-vectors/archi-vectors"
