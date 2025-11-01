# Build Backend
FROM rust:1.91-slim AS backend-builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml ./
COPY common ./common
COPY backend ./backend

WORKDIR /app/backend
RUN cargo build --release

# Build Frontend
FROM rust:1.91-slim AS frontend-builder

RUN apt-get update && apt-get install -y \
    pkg-config \
    libssl-dev \
    curl \
    && rm -rf /var/lib/apt/lists/*

RUN rustup target add wasm32-unknown-unknown
RUN cargo install trunk

WORKDIR /app
COPY Cargo.toml ./
COPY common ./common
COPY frontend ./frontend

WORKDIR /app/frontend
RUN trunk build --release

# Runner with nginx and backend
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y \
    ca-certificates \
    libssl3 \
    nginx \
    supervisor \
    && rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 1000 app

COPY --from=backend-builder /app/target/release/backend /app/backend
COPY --from=frontend-builder /app/frontend/dist /usr/share/nginx/html

COPY config.toml /app/config.toml
COPY frontend/nginx.conf /etc/nginx/conf.d/default.conf

RUN rm -f /etc/nginx/sites-enabled/default
COPY docker/supervisord.conf /etc/supervisor/conf.d/supervisord.conf

RUN chown -R app:app /app

EXPOSE 80

ENV APP_CONFIG_PATH=/app/config.toml
CMD ["/usr/bin/supervisord", "-c", "/etc/supervisor/conf.d/supervisord.conf"]
