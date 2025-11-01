#!/bin/bash
# Generate favicon.ico from SVG
# Requires: imagemagick (brew install imagemagick)

set -e

if ! command -v magick &> /dev/null; then
    echo "ImageMagick not found. Install with: brew install imagemagick"
    exit 1
fi

cd "$(dirname "$0")"

echo "Generating favicon.ico from logo.svg..."

# Convert SVG to multiple sizes and create ICO
magick -background none -density 256 logo.svg \
    \( -clone 0 -resize 16x16 \) \
    \( -clone 0 -resize 32x32 \) \
    \( -clone 0 -resize 48x48 \) \
    \( -clone 0 -resize 64x64 \) \
    -delete 0 favicon.ico

echo "✅ favicon.ico generated successfully!"
