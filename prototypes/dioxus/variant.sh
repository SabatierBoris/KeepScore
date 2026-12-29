#!/usr/bin/env bash
# PROTOTYPE. Prepares one variant: stock, patched or nonet.
set -euo pipefail
cd "$(dirname "$0")"
variant=$1
app_id="dev.keepscore.prototype.$variant"
git checkout -q -- Cargo.toml
rm -rf vendor android/gen
mkdir -p android/gen

{
  echo '[application]'
  if [ "$variant" != stock ]; then
    echo 'android_manifest = "android/gen/AndroidManifest.xml"'
    echo 'android_main_activity = "android/gen/MainActivity.kt"'
  fi
  cat <<TOML
[bundle]
identifier = "$app_id"
publisher = "KeepScore prototype"
[android]
identifier = "$app_id"
min_sdk = 28
target_sdk = 36
compile_sdk = 36
TOML
} > Dioxus.toml

[ "$variant" = stock ] && exit 0

sed "s/@APP_ID@/$app_id/" android/MainActivity.kt > android/gen/MainActivity.kt
sed "s/@LABEL@/KS $variant/" android/AndroidManifest.xml > android/gen/AndroidManifest.xml
if [ "$variant" = nonet ]; then
  sed -i '/android.permission.INTERNET/d' android/gen/AndroidManifest.xml
fi

mkdir vendor
curl -sSfL https://static.crates.io/crates/dioxus-desktop/dioxus-desktop-0.7.10.crate | tar xz -C vendor
patch -d vendor/dioxus-desktop-0.7.10 -p1 < patches/dioxus-6067.patch
cat >> Cargo.toml <<'TOML'

[patch.crates-io]
dioxus-desktop = { path = "vendor/dioxus-desktop-0.7.10" }
TOML
