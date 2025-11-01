#!/bin/bash
set -e

# Tailwind CSS Standalone CLI Builder
# This script uses system tailwindcss if available, otherwise downloads it

TAILWIND_VERSION="v3.4.1"

# Check if tailwindcss is available in PATH
if command -v tailwindcss &> /dev/null; then
    TAILWIND_BIN="tailwindcss"
    echo "Using system Tailwind CSS CLI"
else
    # Download standalone binary
    OS=$(uname -s | tr '[:upper:]' '[:lower:]')
    ARCH=$(uname -m)

    # Map architecture names
    case "$ARCH" in
        x86_64)
            ARCH="x64"
            ;;
        aarch64|arm64)
            ARCH="arm64"
            ;;
    esac

    # Map OS names
    case "$OS" in
        darwin)
            OS="macos"
            ;;
        linux)
            OS="linux"
            ;;
    esac

    TAILWIND_BIN="./tailwindcss-${OS}-${ARCH}"
    DOWNLOAD_URL="https://github.com/tailwindlabs/tailwindcss/releases/download/${TAILWIND_VERSION}/tailwindcss-${OS}-${ARCH}"

    # Download Tailwind CLI if not exists
    if [ ! -f "$TAILWIND_BIN" ]; then
        echo "Downloading Tailwind CSS CLI..."
        curl -sLO "$DOWNLOAD_URL"
        chmod +x "$TAILWIND_BIN"
        echo "Downloaded Tailwind CSS CLI"
    fi
fi

# Build CSS
echo "Building Tailwind CSS..."
$TAILWIND_BIN -i ./styles/input.css -o ./styles/output.css --minify

echo "✅ Tailwind CSS built successfully!"
