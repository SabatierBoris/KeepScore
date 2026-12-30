#!/usr/bin/env bash
# Builds a development APK and prints its path.
# Usage: build.sh aarch64|x86_64 [more arguments for dx]
set -euo pipefail

arch=$1
shift
cd "$(dirname "$0")/../../.."
android=crates/app/android

ndk=${ANDROID_NDK_HOME:?must point to NDK r28 or later}
revision=$(sed -n 's/^Pkg.Revision = \([0-9]*\).*/\1/p' "$ndk/source.properties")
if [ "$revision" -lt 28 ]; then
    echo "NDK r$revision is too old: 16 KB pages need r28 or later" >&2
    exit 1
fi

# The file holds the code of the 64-bit ARM APK, which ends in 2; x86_64 ends in 3
version_code=$(cat $android/version-code)
[ "$arch" = x86_64 ] && version_code=$((version_code + 1))

# dx has no setting for extra resources, but keeps the files it finds in its Gradle project
project=target/dx/app/release/android/app
mkdir -p $project/app/src/main/res
cp -r $android/res/. $project/app/src/main/res/

dx build --android --release --package app --target "$arch-linux-android" --locked "$@" >&2

# dx always writes version code 1
sed -i "s/versionCode = 1$/versionCode = $version_code/" $project/app/build.gradle.kts
(cd $project && ./gradlew --quiet assembleDebug >&2)

echo $project/app/build/outputs/apk/debug/app-debug.apk
