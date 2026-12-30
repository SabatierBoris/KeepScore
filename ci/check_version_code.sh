#!/usr/bin/env bash
# Checks that the Android version code follows its scheme and increases with each release.
# A release is a v* tag. The code is the release count times 10, plus 2 for 64-bit ARM.
set -euo pipefail

file=crates/app/android/version-code
code=$(cat $file)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)

fail() { echo "::error file=$file::$1"; exit 1; }

[[ $code =~ ^[1-9][0-9]*2$ ]] || fail "$code is not a release count followed by 2"

if released=$(git show "v$version:$file" 2>/dev/null); then
    [ "$code" = "$released" ] || fail "$version was released with version code $released, not $code"
else
    for tag in $(git tag --list 'v*'); do
        earlier=$(git show "$tag:$file")
        [ "$code" -gt "$earlier" ] || fail "$version needs a version code above $earlier, used by $tag"
    done
fi
echo "Version code $code suits version $version"
