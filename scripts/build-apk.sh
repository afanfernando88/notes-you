#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_MAIN="$ROOT_DIR/android/app/src/main"
OUT_DIR="$ROOT_DIR/dist"
BUILD_DIR="$OUT_DIR/apk-build"
APK_NAME="${1:-notes-you-arm64-debug.apk}"
OUT_APK="$OUT_DIR/$APK_NAME"

ANDROID_SDK="${ANDROID_HOME:-/opt/android-sdk}"
BUILD_TOOLS="$ANDROID_SDK/build-tools/35.0.0"
PLATFORM_JAR="$ANDROID_SDK/platforms/android-36/android.jar"

AAPT2="$BUILD_TOOLS/aapt2"
ZIPALIGN="$BUILD_TOOLS/zipalign"
APKSIGNER="$BUILD_TOOLS/apksigner"

SO_FILE="$ANDROID_MAIN/jniLibs/arm64-v8a/libnotes_you_app.so"
if [[ ! -f "$SO_FILE" ]]; then
  echo "ERROR: $SO_FILE not found. Run scripts/build-rust-android.sh release first."
  exit 1
fi

rm -rf "$BUILD_DIR"
mkdir -p "$BUILD_DIR/compiled" "$BUILD_DIR/stage/lib/arm64-v8a" "$OUT_DIR"

echo "==> Compiling Android resources with aapt2"
"$AAPT2" compile --dir "$ANDROID_MAIN/res" -o "$BUILD_DIR/compiled/res.zip"

echo "==> Linking AndroidManifest.xml and resources"
"$AAPT2" link \
  -I "$PLATFORM_JAR" \
  --manifest "$ANDROID_MAIN/AndroidManifest.xml" \
  -o "$BUILD_DIR/base.apk" \
  "$BUILD_DIR/compiled/res.zip" \
  --auto-add-overlay

echo "==> Bundling pure Rust ARM64 native library"
cp "$SO_FILE" "$BUILD_DIR/stage/lib/arm64-v8a/libnotes_you_app.so"
(
  cd "$BUILD_DIR/stage"
  zip -u -r -0 "$BUILD_DIR/base.apk" lib/arm64-v8a/libnotes_you_app.so
)

echo "==> Aligning APK with zipalign"
"$ZIPALIGN" -f -p 4 "$BUILD_DIR/base.apk" "$BUILD_DIR/aligned.apk"

KEYSTORE="${KEYSTORE_FILE:-$BUILD_DIR/debug.keystore}"
if [[ -n "${KEYSTORE_FILE:-}" && -f "$KEYSTORE_FILE" ]]; then
  echo "==> Signing APK with provided release keystore"
  "$APKSIGNER" sign \
    --ks "$KEYSTORE_FILE" \
    --ks-key-alias "$KEY_ALIAS" \
    --ks-pass "env:KEYSTORE_PASSWORD" \
    --key-pass "env:KEY_PASSWORD" \
    --out "$OUT_APK" \
    "$BUILD_DIR/aligned.apk"
else
  echo "==> Generating local debug keystore and signing APK"
  keytool -genkeypair \
    -v \
    -keystore "$KEYSTORE" \
    -storepass android \
    -alias androiddebugkey \
    -keypass android \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=Notes You Debug,O=NotesYou,C=ID" >/dev/null 2>&1
  "$APKSIGNER" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias androiddebugkey \
    --ks-pass pass:android \
    --key-pass pass:android \
    --out "$OUT_APK" \
    "$BUILD_DIR/aligned.apk"
fi

echo "==> Verifying APK signature"
"$APKSIGNER" verify --print-certs "$OUT_APK"
ls -lh "$OUT_APK"
