#!/usr/bin/env bash
# AoA3 Horizon Port — local setup script
# Run this on your machine after extracting. Requires:
#   - Rust toolchain (rustup)
#   - Horizon project checkout (for the mod SDK)
#   - AoA3 JAR file (from CurseForge/Modrinth)
set -euo pipefail

HORIZON_DIR="${HORIZON_DIR:-}"

echo "=== AoA3 Horizon Port Setup ==="

# 1. SDK symlinks
if [ -n "$HORIZON_DIR" ] && [ -d "$HORIZON_DIR/crates/horizon-mod-api" ]; then
    echo "[1/5] Creating SDK symlinks from $HORIZON_DIR..."
    mkdir -p .horizon/sdk/api/crates
    for crate in horizon-mod-api horizon-mod-vocab horizon-mod-runtime horizon-core \
                 horizon-mod-api-macros horizon-mod-api-gen horizon-simd \
                 horizon-game-discovery horizon-mod-surface horizon-mod-source; do
        if [ -d "$HORIZON_DIR/crates/$crate" ]; then
            ln -sfn "$HORIZON_DIR/crates/$crate" ".horizon/sdk/api/crates/$crate"
        fi
    done
    echo "  SDK symlinks created."
else
    echo "[1/5] Set HORIZON_DIR to your Horizon checkout to create SDK symlinks."
    echo "  Example: HORIZON_DIR=/path/to/horizon ./setup.sh"
fi

# 2. Verify compilation
echo "[2/5] Checking compilation..."
if cargo check 2>/dev/null; then
    echo "  Compilation OK"
else
    echo "  Compilation failed — check SDK symlinks"
fi

# 3. Run tests
echo "[3/5] Running tests..."
cargo test 2>&1 | tail -3

# 4. Restore jar-dependent assets if jar provided
if [ -n "${1:-}" ] && [ -f "$1" ]; then
    echo "[4/5] Registering AoA3 JAR: $1"
    # Move jar-dependent models back
    if [ -d "jar-assets/models" ]; then
        cp -r jar-assets/models assets/aoa3/
        cp -r jar-assets/blockstates assets/aoa3/
    fi
    PATH="$HORIZON_DIR/target/release:$PATH" cargo horizon-mod use-jar "$1" --take assets/aoa3
else
    echo "[4/5] No JAR provided."
    echo "  To add textures: ./setup.sh /path/to/aoa3.jar"
    echo "  The mod loads without textures but blocks/items render as missing-texture."
fi

# 5. Build .hmod
echo "[5/5] Building mod package..."
if PATH="$HORIZON_DIR/target/release:$PATH" cargo horizon-mod build 2>/dev/null; then
    echo "  Build OK: target/horizon-mod/aoa3.hmod"
else
    echo "  Build requires 'cargo horizon-mod'. Install or build from Horizon repo."
fi

echo ""
echo "=== Done ==="
echo "To install: copy target/horizon-mod/aoa3.hmod to your Horizon mods folder"
echo "To run:     horizon-launcher run --mods target/horizon-mod/aoa3.hmod"
