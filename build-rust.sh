#!/bin/sh
# Build the Rust workspace into the directory meson installs from.
#
# Usage: build-rust.sh <manifest> <target-dir> <stamp>
set -eu

manifest="$1"
target_dir="$2"
stamp="$3"

cargo build --release \
  --manifest-path "$manifest" \
  --target-dir "$target_dir"

for binary in roseus-calculator gcalccmd roseus-calculator-search-provider; do
  if [ ! -x "$target_dir/release/$binary" ]; then
    echo "expected binary not produced: $target_dir/release/$binary" >&2
    exit 1
  fi
done

: > "$stamp"
