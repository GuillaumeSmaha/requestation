# Favicon Files

## Files

- `favicon.svg` - SVG version (works in modern browsers)
- `favicon.ico` - ICO version (for older browsers and Windows)
- `generate-favicon.sh` - Script to generate ICO from SVG

## Design

The favicon combines:
- **Rust colors**: Orange/rust gradient (#CE422B to #F74C00)
- **Request symbol**: Arrow representing HTTP requests
- **Letter "R"**: For "Requestation" and "Rust"
- **Gear accent**: Small gold circle representing Rust's gear logo

## Generating favicon.ico

### Option 1: Using ImageMagick (Recommended)

```bash
# Install ImageMagick
brew install imagemagick

# Generate ICO
cd frontend/public
./generate-favicon.sh
```

### Option 2: Online Converter

1. Go to https://convertio.co/svg-ico/ or https://cloudconvert.com/svg-to-ico
2. Upload `favicon.svg`
3. Convert to ICO (multiple sizes: 16x16, 32x32, 48x48)
4. Download and save as `favicon.ico`

### Option 3: Using GIMP

1. Open `favicon.svg` in GIMP
2. Export as ICO
3. Select multiple sizes (16, 32, 48)
4. Save as `favicon.ico`

## Browser Support

- **SVG favicon**: Chrome 80+, Firefox 41+, Safari 9+, Edge 79+
- **ICO favicon**: All browsers (fallback)

The HTML includes both formats for maximum compatibility:
```html
<link rel="icon" type="image/svg+xml" href="public/favicon.svg" />
<link rel="icon" type="image/x-icon" href="public/favicon.ico" />
```

## Customization

To modify the favicon, edit `favicon.svg`:
- Colors: Change the gradient stops in `<linearGradient>`
- Shape: Modify the SVG paths
- Size: The viewBox is 64x64, scale accordingly

After editing, regenerate the ICO file using one of the methods above.
