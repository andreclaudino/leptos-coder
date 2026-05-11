#!/usr/bin/env bash
set -euo pipefail

echo "=== Running cargo test ==="
cargo test
echo "=== cargo test PASSED ==="

echo "=== Running cargo check ==="
cargo check
echo "=== cargo check PASSED ==="

echo "=== Running cargo clippy ==="
cargo clippy -- -D warnings
echo "=== cargo clippy PASSED ==="

echo "=== All validations passed ==="
