# PROTOTYPE: Dioxus on a real phone (throwaway)

Answers one question: [Which UI framework survives a real phone?](https://github.com/SabatierBoris/KeepScore/issues/6)
Never merge this branch. Nothing here is production code.

`./variant.sh stock|patched|nonet` writes `Dioxus.toml` and the generated Android files, then
`dx build --android --release --target aarch64-linux-android` builds the APK. CI does both
(`.github/workflows/prototype.yml`) and runs `ci/device_checks.py` on an Android 16 emulator.

- **stock**: Dioxus as it ships, only with target API 36.
- **patched**: custom manifest and `MainActivity`, back navigation bridge, fix for DioxusLabs/dioxus#6067.
- **nonet**: patched, without the `INTERNET` permission.
