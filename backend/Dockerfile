FROM rust:1.91-slim AS builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    libxmlsec1-dev \
    libclang-dev \
    clang \
    cmake \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY Cargo.toml ./
COPY common ./common
COPY backend ./backend
COPY frontend/Cargo.toml ./frontend/Cargo.toml

RUN mkdir -p frontend/src && echo "// Dummy file for Docker build" > frontend/src/lib.rs

WORKDIR /app/backend
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && \
    cp /app/target/release/backend /app/backend-binary

# Runner
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    libxmlsec1 \
    libxmlsec1-openssl \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 app

WORKDIR /app

COPY --from=builder /app/backend-binary /app/backend

RUN chown -R app:app /app

USER app

EXPOSE 3000

ENV RUST_LOG=info
CMD ["/app/backend"]
