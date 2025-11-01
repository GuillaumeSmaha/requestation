.PHONY: help setup build run-backend run-frontend test clean

RUSTFLAGS=-Clink-arg=$(pkg-config --libs xmlsec1)

help:
	@echo "Requestation - Development Commands"
	@echo ""
	@echo "  make setup          - Install dependencies and setup database"
	@echo "  make build          - Build backend and frontend"
	@echo "  make run-backend    - Run backend server"
	@echo "  make run-frontend   - Run frontend dev server"
	@echo "  make test           - Run all tests"
	@echo "  make clean          - Clean build artifacts"
	@echo "  make db-create      - Create database"
	@echo "  make db-migrate     - Run database migrations"

setup:
	@echo "Installing Rust dependencies..."
	if [ ! command -v rustup >/dev/null 2>&1 ]; then \
		@echo "Rust is not installed. Install Rustup"; \
		curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh; \
	fi
	rustup target add wasm32-unknown-unknown
	brew install libxmlsec1 openssl
	cargo install trunk
	cargo install sqlx-cli --no-default-features --features postgres,sqlite
	@echo "Setup complete!"

db-create:
	@echo "Creating database..."
	createdb requestation || echo "Database may already exist"

db-migrate:
	@echo "Running migrations..."
	cd backend && sqlx migrate run

build-backend:
	@echo "Building backend..."
	cd backend && RUSTFLAGS=$(RUSTFLAGS) cargo build --release

build-frontend:
	@echo "Building frontend..."
	cd frontend && RUSTFLAGS=$(RUSTFLAGS) trunk build --release

build: build-backend build-frontend

run-backend:
	@echo "Starting backend..."
	cd backend && RUSTFLAGS=$(RUSTFLAGS) cargo run

run-frontend:
	@echo "Starting frontend..."
	cd frontend && RUSTFLAGS=$(RUSTFLAGS) trunk serve --open

test:
	@echo "Running backend tests..."
	cd backend && RUSTFLAGS=$(RUSTFLAGS) cargo test
	@echo "Running frontend tests..."
	cd frontend && RUSTFLAGS=$(RUSTFLAGS) cargo test

clean:
	@echo "Cleaning build artifacts..."
	cargo clean
	rm -rf frontend/dist
	rm -rf frontend/pkg
