#!/usr/bin/env bash
set -euo pipefail

echo "=== Newsclaw Setup ==="

# Check Rust toolchain
echo "[1/4] Checking Rust toolchain..."
if ! command -v cargo &> /dev/null; then
    echo "ERROR: cargo not found. Install Rust: https://rustup.rs"
    exit 1
fi
echo "  cargo $(cargo --version | cut -d' ' -f2)"

# Build project
echo "[2/4] Building project..."
cargo build --release 2>&1
echo "  Build successful"

# Run tests
echo "[3/4] Running tests..."
cargo test 2>&1
echo "  All tests passed"

# Check SearXNG connectivity
echo "[4/4] Checking SearXNG connectivity..."
SEARXNG_URL="${NEWSCLAW_SEARXNG_URL:-http://localhost:8888}"
if curl -sf "${SEARXNG_URL}/search?q=test&format=json" > /dev/null 2>&1; then
    echo "  SearXNG reachable at ${SEARXNG_URL}"
else
    echo "  WARNING: SearXNG not reachable at ${SEARXNG_URL}"
    echo "  Set NEWSCLAW_SEARXNG_URL or start your SearXNG instance"
fi

echo ""
echo "=== Setup Complete ==="
echo "Next steps:"
echo "  1. Copy .env.example to .env and fill in your API keys"
echo "  2. Install ZeroClaw: cargo install zeroclaw"
echo "  3. Run: zeroclaw agent --config zeroclaw.toml"
