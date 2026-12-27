#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
ANDROID_MAIN="$ROOT_DIR/android/app/src/main"
JNILIBS_DIR="$ANDROID_MAIN/jniLibs/arm64-v8a"
BINDINGS_DIR="$ANDROID_MAIN/java"

MODE="${1:-release}"
CARGO_FLAGS=()
TARGET_SUBDIR="debug"
if [[ "$MODE" == "release" ]]; then
  CARGO_FLAGS+=("--release")
  TARGET_SUBDIR="release"
fi

echo "==> Building notes-you-core for aarch64-linux-android ($MODE)"
cd "$RUST_DIR"
cargo ndk -t arm64-v8a -o "$ANDROID_MAIN/jniLibs" build -p notes-you-core "${CARGO_FLAGS[@]}"

SO_PATH="$RUST_DIR/target/aarch64-linux-android/$TARGET_SUBDIR/libnotes_you_core.so"
if [[ ! -f "$SO_PATH" ]]; then
  SO_PATH="$JNILIBS_DIR/libnotes_you_core.so"
fi

echo "==> Generating UniFFI Kotlin bindings from $SO_PATH"
rm -rf "$BINDINGS_DIR/uniffi"
mkdir -p "$BINDINGS_DIR"
cargo run --features cli -p notes-you-core --bin uniffi-bindgen -- \
  generate --library "$SO_PATH" \
  --language kotlin \
  --no-format \
  --out-dir "$BINDINGS_DIR"

echo "==> Done! Native lib & Kotlin bindings synced."
ls -lh "$JNILIBS_DIR/libnotes_you_core.so"
