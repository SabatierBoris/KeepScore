# Development

The code is a Cargo workspace of three crates: `domain` (Match rules), `storage` (JSON files) and `app` (Dioxus interface). `storage` depends on `domain`, `app` depends on both, and `domain` depends on neither.

## Desktop version

The app also runs in a desktop window. **This is for development only and is never released.**

1. Install Rust and [WebKitGTK and the other libraries Dioxus needs](https://dioxuslabs.com/learn/0.7/getting_started/#linux).
2. Install the pinned version of `dx`, the Dioxus build tool:

   ```sh
   cargo install dioxus-cli --locked --version "$(cat .dx-version)"
   ```

3. Start the app:

   ```sh
   dx serve --desktop --package app
   ```

Press Escape for Back.

## Android version

CI builds an APK for each pull request, `keepscore-dev-aarch64`, to install with `adb install`. It has its own ID, `info.sabatier.keepscore.dev`, and a throwaway key, so it can sit next to a released version.

To build one yourself, set `ANDROID_HOME`, `ANDROID_NDK_HOME` (r28 or later) and `JAVA_HOME` (17 or later), then run:

```sh
rustup target add aarch64-linux-android
crates/app/android/build.sh aarch64
```

`crates/app/android/` holds what replaces the defaults of `dx`: the manifest, the activity, extra resources and the version code. The version code is the release count times 10, plus 2: raise it by 10 in the pull request that changes the version for a release.

## Release builds

`release/Containerfile` builds the unsigned APK of a release with fixed tool versions. Two builds of the same commit must be identical, which the "Reproducible build" workflow checks on two machines when started from the Actions tab.

```sh
podman build --file release/Containerfile --output build .
```

When `.dx-version` changes, change that file too: the build stops if they differ.

## Checks

A pull request must pass these. Without the libraries above, drop `--all-features`: the tests are the same, but the desktop version is not checked.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo deny --locked check licenses advisories
```

CI checks advisories (known vulnerabilities) only when dependencies change, and every week.

Page tests compare HTML snapshots. After an intended change, review the new ones with [`cargo insta review`](https://insta.rs/docs/cli/) and commit them. CI never accepts changed snapshots.

## Emulator checks

`ci/device_checks.py` tries the app on a real Android system. A pull request that touches the app runs the short set on Android 16. The "Emulators" workflow, started by hand from the Actions tab, runs every check on the oldest and the latest Android versions. A failed check is retried once, and the report in the run's summary says so.

With an emulator or a phone connected:

```sh
python3 ci/device_checks.py path/to/app.apk --full
```

The top of that file explains how to add a check.

## Updating Dioxus

Dioxus is pinned to an exact version in `Cargo.toml`. `dx` is pinned in `.dx-version` and has its own version numbers, which Dependabot does not follow: check it by hand in each Dioxus update, then run the "Emulators" workflow.
