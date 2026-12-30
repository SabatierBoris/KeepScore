#!/usr/bin/env bash
# Checks the settings that end up in an APK.
# Usage: check_apk.sh APK APPLICATION_ID VERSION_CODE
set -euo pipefail

apk=$1 id=$2 code=$3
tools=$(find "$ANDROID_HOME/build-tools" -maxdepth 1 -name '3[6-9]*' | sort -V | tail -1)
badging=$("$tools/aapt2" dump badging "$apk")
manifest=$("$tools/aapt2" dump xmltree --file AndroidManifest.xml "$apk")

expect() {
    grep -q "$2" <<< "$1" || { echo "::error::$apk: expected $2"; echo "$badging"; exit 1; }
}
expect "$badging" "^package: name='$id' versionCode='$code'"
expect "$badging" "^\(minSdkVersion\|sdkVersion\):'28'"
expect "$badging" "^targetSdkVersion:'36'"
expect "$manifest" "enableOnBackInvokedCallback(0x[0-9a-f]*)=true"
expect "$manifest" "dataExtractionRules"

# 16 KB pages: every library segment is aligned to at least 0x4000
libraries=$(mktemp -d)
unzip -q "$apk" 'lib/*' -d "$libraries"
readelf=$(find "$ANDROID_NDK_HOME/toolchains" -name llvm-readelf | head -1)
find "$libraries" -name '*.so' | while read -r library; do
    "$readelf" -lW "$library" | awk '$1 == "LOAD" { print $NF }' | while read -r alignment; do
        if [ $((alignment)) -lt $((0x4000)) ]; then
            echo "::error::$library is aligned to $alignment, less than 16 KB"
            exit 1
        fi
    done
done
"$tools/zipalign" -c -P 16 4 "$apk"
echo "$apk is as expected"
