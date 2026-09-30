#!/usr/bin/env sh
set -eu

cd "$(dirname "$0")/.."

node scripts/build_unsigned_macos_release.mjs

app_bundle='target/aarch64-apple-darwin/release/bundle/macos/Sponzey Cabinet.app'
app_binary="$app_bundle/Contents/MacOS/cabinet-desktop-shell"
release_binary='target/aarch64-apple-darwin/release/cabinet-desktop-shell'

if [ ! -x "$app_binary" ] || [ ! -x "$release_binary" ]; then
  echo 'packaged_local_rest_smoke=failed error_code=PACKAGE_ARTIFACT_MISSING'
  exit 1
fi

if ! cmp -s "$app_binary" "$release_binary"; then
  echo 'packaged_local_rest_smoke=failed error_code=PACKAGE_EXECUTABLE_STALE'
  exit 1
fi

smoke_profile=$(mktemp -d /tmp/sponzey-cabinet-rest-package-smoke.XXXXXX)
cleanup() {
  rm -rf "$smoke_profile"
}
trap cleanup EXIT INT TERM

"$app_binary" --packaged-local-rest-smoke "$smoke_profile"
echo 'packaged_local_rest_package_receipt package_target=aarch64-apple-darwin signed=false'
