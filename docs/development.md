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

## Updating Dioxus

Dioxus is pinned to an exact version in `Cargo.toml`. `dx` is pinned in `.dx-version` and has its own version numbers, which Dependabot does not follow: check it by hand in each Dioxus update.
