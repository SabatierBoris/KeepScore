#!/usr/bin/env bash
# Builds an APK and prints its path.
# Usage: build.sh aarch64|x86_64 [--release]
#
# By default, a development build, signed with a throwaway key. With --release, the unsigned APK
# of a release: release/Containerfile runs this with fixed tool versions.
set -euo pipefail

arch=$1
kind=${2:-}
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

if [ "$kind" = --release ]; then
    # Panic messages contain paths, which must not depend on the computer
    export RUSTFLAGS="--remap-path-prefix=$PWD=/build --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo"
fi
dx build --android --release --package app --target "$arch-linux-android" --locked >&2

# dx always writes version code 1
sed -i "s/versionCode = 1$/versionCode = $version_code/" $project/app/build.gradle.kts

if [ "$kind" != --release ]; then
    (cd $project && ./gradlew --quiet assembleDebug >&2)
    echo $project/app/build/outputs/apk/debug/app-debug.apk
    exit
fi

# From the development app to the released one
main=$project/app/src/main
sed -i "s/info\.sabatier\.keepscore\.dev/info.sabatier.keepscore/" \
    $project/app/build.gradle.kts $main/kotlin/dev/dioxus/main/MainActivity.kt
sed -i 's/android:label="KeepScore dev"/android:label="KeepScore"/' $main/AndroidManifest.xml
# The Android plugin adds an encrypted list of dependencies and the state of Git, which F-Droid
# refuses and which differ between builds
cat >> $project/app/build.gradle.kts <<'KTS'

android {
    dependenciesInfo {
        includeInApk = false
        includeInBundle = false
    }
    buildTypes {
        getByName("release") {
            vcsInfo.include = false
        }
    }
}
KTS
(cd $project && ./gradlew --quiet assembleRelease >&2)
echo $project/app/build/outputs/apk/release/app-release-unsigned.apk
