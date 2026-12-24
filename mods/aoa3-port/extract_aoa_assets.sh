#!/bin/bash
# AoA3 Asset Extractor for Horizon Mod
# Usage: bash extract_aoa_assets.sh <path-to-aoa3.jar> <path-to-aoa3-mod-folder>
#
# This extracts textures, models, sounds and other assets from the AoA jar
# and places them in the mod's assets/ directory for Horizon to load.

set -e

JAR_PATH="$1"
MOD_DIR="$2"

if [ -z "$JAR_PATH" ] || [ -z "$MOD_DIR" ]; then
    echo "Usage: bash extract_aoa_assets.sh <path-to-aoa3.jar> <path-to-aoa3-mod-folder>"
    echo ""
    echo "Example:"
    echo "  bash extract_aoa_assets.sh ~/Downloads/AoA3-3.7.6.jar ~/horizon-mods/aoa3-port"
    exit 1
fi

if [ ! -f "$JAR_PATH" ]; then
    echo "ERROR: JAR file not found: $JAR_PATH"
    exit 1
fi

if [ ! -d "$MOD_DIR" ]; then
    echo "ERROR: Mod directory not found: $MOD_DIR"
    exit 1
fi

ASSETS_DIR="$MOD_DIR/assets/aoa3"
TEMP_DIR=$(mktemp -d)

echo "=== AoA3 Asset Extractor ==="
echo "JAR: $JAR_PATH"
echo "MOD: $MOD_DIR"
echo "TEMP: $TEMP_DIR"
echo ""

# Extract only assets from the jar (it's a zip file)
echo "[1/4] Extracting assets from JAR..."
cd "$TEMP_DIR"
unzip -q "$JAR_PATH" "assets/aoa3/*" 2>/dev/null || {
    echo "Trying alternate extraction..."
    unzip -q "$JAR_PATH" "assets/*" 2>/dev/null || {
        echo "ERROR: Could not extract assets from JAR"
        rm -rf "$TEMP_DIR"
        exit 1
    }
}

# Count extracted files
EXTRACTED=$(find "$TEMP_DIR/assets" -type f 2>/dev/null | wc -l)
echo "   Extracted $EXTRACTED files"

# Create target directories
echo "[2/4] Creating asset directories..."
mkdir -p "$ASSETS_DIR/textures"
mkdir -p "$ASSETS_DIR/models"
mkdir -p "$ASSETS_DIR/sounds"
mkdir -p "$ASSETS_DIR/blockstates"
mkdir -p "$ASSETS_DIR/lang"
mkdir -p "$ASSETS_DIR/particles"

# Copy assets
echo "[3/4] Copying assets to mod..."
if [ -d "$TEMP_DIR/assets/aoa3" ]; then
    cp -r "$TEMP_DIR/assets/aoa3/"* "$ASSETS_DIR/" 2>/dev/null || true
elif [ -d "$TEMP_DIR/assets" ]; then
    # Maybe the namespace is different
    for dir in "$TEMP_DIR/assets/"*/; do
        ns=$(basename "$dir")
        echo "   Found namespace: $ns"
        mkdir -p "$MOD_DIR/assets/$ns"
        cp -r "$dir"* "$MOD_DIR/assets/$ns/" 2>/dev/null || true
    done
fi

# Count final files
FINAL=$(find "$ASSETS_DIR" -type f 2>/dev/null | wc -l)

echo "[4/4] Cleanup..."
rm -rf "$TEMP_DIR"

echo ""
echo "=== Done ==="
echo "Assets installed: $FINAL files in $ASSETS_DIR"
echo ""
echo "Asset breakdown:"
find "$ASSETS_DIR" -type f | sed 's|.*/||' | sed 's|.*\.||' | sort | uniq -c | sort -rn | head -10
echo ""
echo "Next: rebuild the mod with 'cargo horizon-mod build --wasm'"
echo "Then copy the .hmod to your Horizon mods folder."
