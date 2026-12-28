#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
RUST_DIR="$ROOT_DIR/rust"
ANDROID_MAIN="$ROOT_DIR/android/app/src/main"
JNILIBS_DIR="$ANDROID_MAIN/jniLibs/arm64-v8a"

MODE="${1:-release}"
CARGO_FLAGS=()
if [[ "$MODE" == "release" ]]; then
  CARGO_FLAGS+=("--release")
fi

echo "==> Building notes-you-app (pure Rust native) for aarch64-linux-android ($MODE)"
cd "$RUST_DIR"
rm -rf "$JNILIBS_DIR"
cargo ndk -t arm64-v8a -o "$ANDROID_MAIN/jniLibs" build -p notes-you-app --lib "${CARGO_FLAGS[@]}"

echo "==> Done! Pure Rust ARM64 native library built."
ls -lh "$JNILIBS_DIR/libnotes_you_app.so"
