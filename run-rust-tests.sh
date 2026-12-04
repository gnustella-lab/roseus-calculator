#!/bin/sh
# Run the Rust test suite through cargo; meson test shells out to this.
#
# Usage: run-rust-tests.sh <manifest> <target-dir>
set -eu

manifest="$1"
target_dir="$2"

cargo test --workspace --release \
  --manifest-path "$manifest" \
  --target-dir "$target_dir"
