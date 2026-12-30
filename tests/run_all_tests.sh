#!/usr/bin/env bash
# Everything CI checks, in the same order.
set -euo pipefail
cd "$(dirname "$0")/.."
npm run build
npm test
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
