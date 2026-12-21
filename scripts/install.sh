#!/usr/bin/env sh
# Build Kestrel locally. No network calls beyond Cargo's own dependency fetch.
# Pass --offline to build from an already-populated Cargo cache.
set -eu
cd "$(dirname "$0")/.."
command -v cargo >/dev/null 2>&1 || { echo "cargo not found: install Rust from https://rustup.rs" >&2; exit 1; }
cargo build --release --locked "$@"
echo "Built ./target/release/kestrel"
echo "Run:   ./target/release/kestrel serve --upstream http://127.0.0.1:8080"
