# F-Droid and Google Play constraints on a Rust app

Research for [issue 5](https://github.com/SabatierBoris/KeepScore/issues/5). Sources read on 2026-12-28.
Versions inspected: Dioxus 0.7.12, Slint 1.19.1, tauri-cli 2.13.1, `fdroiddata` at commit `37af139a`.
**[Inferred]** marks our conclusions; everything else is stated by the linked source. Nothing was built or submitted to test it.

## Short answer

**Stack choice.** Neither store rules out Dioxus, Slint or Tauri. All three have apps on F-Droid. They differ in the work needed:

| | F-Droid precedent | Extra work |
|---|---|---|
| Dioxus | One recipe found: [Counted][counted], reproducible | Patch the Gradle project `dx` generates (version code at least); raise the target SDK from its default |
| Slint | One recipe found: [Slint Viewer][slintviewer], reproducible, by Slint's own team | Compile Skia from source; you own the Gradle project; accept Slint's licence terms |
| Tauri | Most precedent: 17 recipes, 7 of them pinning a developer signing key | Any JavaScript build tools must also satisfy F-Droid |

**Release setup: decide before the first public APK.**

1. The application ID. It is permanent.
2. One signing key, used for GitHub, F-Droid and Google Play. Do not accept Google's generated key by default.
3. Reproducible builds from the first F-Droid release. Switching later forces users to reinstall.
4. Public development history: F-Droid now wants 6 months of it.

**Can wait.** The Play account, its 12-tester closed test, the store listing and the app bundle. Start the closed test at least 14 days before the planned Play release.

## F-Droid

### Building from source

- F-Droid compiles apps from public source with a fully FLOSS toolchain. Rust/Rustup prebuilt binaries "can be acceptable", with Debian packages preferred. Libraries must be built from source or come from a trusted Maven repository. ([Inclusion Policy][incl])
- Rust is therefore not an obstacle. Current recipes install `rustup` with `apt-get`, pin a toolchain, set an `ndk:` version and run the framework's CLI ([Counted][counted], [Slint Viewer][slintviewer]).
- There is no Rust template in [`fdroiddata/templates`][templates], so the recipe is written by hand from a similar app.
- The scanner flags committed `.so`, `.a`, `.aar`, `.jar` and `.wasm` files, among others ([scanner source][scanner]). `scanignore` exists but needs "a very good reason" ([Build Metadata Reference][meta]).
- Builds time out after 7200 seconds unless the recipe sets `timeout` ([Build Metadata Reference][meta]).
- Splitting APKs by ABI is encouraged when it saves much size. Each ABI needs its own version code, with the ABI digit last ([Inclusion How-To][howto]).
- Automatic updates read the version with a regex from a tagged commit, so it must be a literal in a file ([Inclusion How-To][howto]).

### Policy points that affect planning

- **Six months of public development.** New apps "should have been actively developed for at least 6 months in public", unless the app has proven users, the author already maintains F-Droid apps, or it is for an event ([Inclusion Policy][incl]). The rule arrived as 3 months on [2026-10-16][pol1] and became 6 months on [2026-12-10][pol2].
- **Unique ID and identity.** The application ID must be distinct, ideally from a domain the developer owns. A fork must change its ID, name and icon ([Inclusion Policy][incl]). **[Inferred]** KeepScore is a new app, not a fork, but it must not reuse the original's ID.
- **Licence.** Apps must be under a recognised FLOSS licence; the FSF is one of the accepted references ([Inclusion Policy][incl]). The FSF lists [WTFPL as free and GPL-compatible][wtfpl], and 16 current `fdroiddata` recipes declare it.

### Reproducible builds and signing

- Without reproducibility, F-Droid signs with its own key. With it, F-Droid rebuilds the app and publishes the developer's own APK if both match ([Reproducible Builds][repro]).
- It is optional, but "one can't easily switch to them later" because Android refuses updates signed with another key ([Inclusion How-To][howto]).
- If a release does not match, F-Droid skips that version ([Reproducible Builds][repro]). A reproducibility regression therefore blocks updates.
- Native code is the sensitive part: NDK version, build paths and parallelism all matter. The docs suggest `codegen-units = 1` for Rust and a fixed build directory. They also warn that `apksigner` from build-tools 35+ can produce signatures F-Droid cannot copy ([Reproducible Builds][repro]).
- It is achievable with each framework: [Counted][counted] (Dioxus), [Slint Viewer][slintviewer] and [read_later][readlater] (Tauri) are published under developer keys. Slint's [build script][slintbuild] is the best worked example: it remaps paths, relocates the cargo home and pins every tool.
- Slint's [Gradle file][slintgradle] also turns off two Android plugin defaults that break F-Droid builds: the encrypted dependency listing and the VCS record.

## Google Play

| Topic | Requirement | Applies |
|---|---|---|
| Target API | New apps and updates must target API 36 ([source][target]) | Since 2026-08-31 |
| Staying visible | Existing apps must target API 35+ to reach new users on newer Android versions ([source][target]) | Since 2026-08-31 |
| 16 KB pages | Apps targeting API 35+ must support them on 64-bit devices; non-compliant updates are blocked from the date shown ([source][pages]) | 2027-02-01 |
| Format | New apps must be uploaded as an Android App Bundle ([source][aab]) | Since August 2021 |
| Account | One-time US$25, age 18+, identity verification ([source][account]) | Now |
| Device check | New personal accounts must verify a physical, non-rooted device on Android 10+ ([source][device]) | Since early 2024 |
| Closed test | Personal accounts need 12 testers opted in for 14 continuous days before requesting production access ([source][testing]) | Accounts created after 2023-11-13 |
| Data safety | Form and privacy policy link required even when no data is collected ([source][datasafety]) | Since 2022-07-20 |

- **[Inferred]** The target API rises about once a year, so expect API 37 around August 2027. An abandoned app slowly loses visibility.
- **Public identity.** Google Play shows a personal account's legal name, country and developer email ([source][personal]).
- **Organisation accounts** need a D-U-N-S number ([source][personal]). The closed-test rule is written for personal accounts only ([source][testing]).

### 16 KB pages

NDK r28+ aligns to 16 KB by default; older versions need linker flags. All prebuilt libraries must be aligned too ([source][pages]).

- **Dioxus** passes the flags itself on Android ([source][dx16]).
- **Tauri** relies on the NDK: a contributor reports that r28 fixed the Play warning with no other change ([source][tauri16]).
- **Slint** apps depend on the build tool. `cargo-ndk` 4.1.2, which Slint Viewer uses, adds the flag for NDK r27 and older ([source][cargondk]).

**[Inferred]** Use NDK r28+ whichever framework wins, and check the final APK.

### Signing and application ID

- For a new app, uploading a bundle enrols it in Play App Signing with Google-generated keys by default. You can supply your own key instead, but only before a release reaches open testing or production ([source][playsign]).
- To use one key across stores, Google says to provide your own key at setup, or to distribute the universal APK Google signs ([source][playsign]).
- **[Inferred]** Providing our own key is the better fit. GitHub and F-Droid releases come before Play, so users will already have APKs signed with it. With a Google key they could not update across stores. Android also ties updates to the [same ID and certificate][appid].
- If the key is self-managed and lost, updates become impossible. Google recommends 25+ years of validity and requires expiry after 2033-10-22 ([source][appsign]). Back it up.
- Package names on Play are "unique and permanent" and cannot be deleted or reused ([source][createapp]). Changing the ID creates a different app ([source][appid]).

**[Inferred]** An ID that fits every rule and the map's goal is one derived from a domain or GitHub account the maintainer controls, with a last segment that does not contain the product name. `io.github.<account>.<neutral-word>` has precedent on F-Droid ([read_later][readlater]).

## Android developer verification (affects GitHub and F-Droid too)

This was not in the question, but it touches every release channel.

- Since 2026-09-30, apps installed from participating stores in Brazil, Indonesia, Singapore and Thailand must come from verified developers. Google plans to extend this to all apps on certified devices worldwide in 2027 ([source][verif]).
- F-Droid is not among the participating stores listed, and direct sideloading is not affected yet ([guide][verifguide], [FAQ][veriffaq]).
- Later, unregistered apps will need a one-time "advanced flow" on the user's device ([source][verifguide]).
- A Play Console account can also register apps distributed elsewhere ([source][verifguide]). If F-Droid ships the developer-signed APK, no extra key needs registering ([source][verifoss]). This is another reason to use one key and reproducible builds.

## What this means per framework

### Dioxus

- `dx` 0.7.12 defaults to target SDK 34, below Play's minimum. `target_sdk` and `compile_sdk` can be set in the config ([defaults][dxsdk], [options][dxmanifest]).
- Its [Gradle template][dxgradle] hardcodes `versionCode = 1`. Both stores need increasing codes, so the generated file must be patched. Counted does this with `sed` in its [build file][countedmk], along with many patches for features KeepScore may not need.
- Counted sets `NO_DOWNLOADS=1` so that `dx` does not fetch tools during the F-Droid build ([build file][countedmk]).
- Counted disables predictive back, because at target SDK 36 a back press would otherwise close the app instead of navigating ([build file][countedmk]). Worth checking in the prototype.
- The [manifest template][dxmanifestxml] always requests `INTERNET`. The renderer talks to the web view over a [local WebSocket][dxws], so **[Inferred]** the permission probably cannot be removed. That looks odd for an offline app and may need explaining in the listing.

### Slint

- Slint's Android backend [depends on Skia][slintandroid], and FemtoVG is [disabled on Android][slintfemto]. `rust-skia` downloads a prebuilt Skia by default, which F-Droid forbids, so Slint Viewer sets `FORCE_SKIA_BUILD=1` and installs clang, Python and Ninja ([build script][slintbuild]). Its recipe sets no longer timeout, so **[Inferred]** one ABI fits in two hours.
- Slint Viewer keeps its own [Gradle project][slintgradle], targeting API 36. **[Inferred]** That is more setup than Dioxus or Tauri, but nothing generated has to be patched.
- Slint is offered under GPLv3, a royalty-free licence with attribution, or a paid licence ([licence][slintlicence]). **[Inferred]** KeepScore's own files can stay WTFPL, which is GPL-compatible, but F-Droid needs the GPLv3 option, since the royalty-free one restricts use, which makes the distributed app as a whole GPLv3.

### Tauri

- tauri-cli 2.13.1 [targets API 37][taurigradle] and takes its version code from the Tauri config, so it meets Play's rules by default.
- Several recipes need extra steps for JavaScript tools. [Open Biking][openbiking], for example, rebuilds `esbuild` from source instead of using the npm binary. **[Inferred]** A frontend in plain HTML or Rust avoids most of this.
- Its [manifest template][taurimanifest] also requests `INTERNET`. Whether an offline Tauri app works without it was not verified.

## Not verified

- No build was run, so build times, APK sizes and reproducibility of a KeepScore build are unknown.
- Recipe counts come from a text search of `fdroiddata` and may miss apps that hide the framework in a script.
- F-Droid's reviewers use discretion. How strictly they apply the new 6-month rule is unknown.

[incl]: https://f-droid.org/docs/Inclusion_Policy/
[pol1]: https://gitlab.com/fdroid/fdroid-website/-/commit/a9c6e1c591bfa4a36d4da0ce9ad15d1b7463c244
[pol2]: https://gitlab.com/fdroid/fdroid-website/-/commit/22d6cc9324066af9f9b31261c534b284eb5a472f
[howto]: https://f-droid.org/docs/Inclusion_How-To/
[meta]: https://f-droid.org/docs/Build_Metadata_Reference/
[repro]: https://f-droid.org/docs/Reproducible_Builds/
[scanner]: https://gitlab.com/fdroid/fdroidserver/-/blob/master/fdroidserver/scanner.py
[templates]: https://gitlab.com/fdroid/fdroiddata/-/tree/37af139afdd459f713e8134add64691b065bc8d3/templates
[counted]: https://gitlab.com/fdroid/fdroiddata/-/blob/37af139afdd459f713e8134add64691b065bc8d3/metadata/fr.counted.app.yml
[slintviewer]: https://gitlab.com/fdroid/fdroiddata/-/blob/37af139afdd459f713e8134add64691b065bc8d3/metadata/dev.slint.viewer.yml
[readlater]: https://gitlab.com/fdroid/fdroiddata/-/blob/37af139afdd459f713e8134add64691b065bc8d3/metadata/io.github.sak.read.it.later.yml
[openbiking]: https://gitlab.com/fdroid/fdroiddata/-/blob/37af139afdd459f713e8134add64691b065bc8d3/metadata/io.open_biking.yml
[wtfpl]: https://www.gnu.org/licenses/license-list.en.html#WTFPL
[target]: https://support.google.com/googleplay/android-developer/answer/11926878?hl=en
[pages]: https://developer.android.com/guide/practices/page-sizes
[aab]: https://developer.android.com/guide/app-bundle
[account]: https://support.google.com/googleplay/android-developer/answer/6112435?hl=en
[device]: https://support.google.com/googleplay/android-developer/answer/14316361?hl=en
[testing]: https://support.google.com/googleplay/android-developer/answer/14151465?hl=en
[datasafety]: https://support.google.com/googleplay/android-developer/answer/10787469?hl=en
[personal]: https://support.google.com/googleplay/android-developer/answer/13628312?hl=en
[playsign]: https://support.google.com/googleplay/android-developer/answer/9842756?hl=en
[appsign]: https://developer.android.com/studio/publish/app-signing
[appid]: https://developer.android.com/build/configure-app-module
[createapp]: https://support.google.com/googleplay/android-developer/answer/9859152?hl=en
[verif]: https://developer.android.com/developer-verification
[verifguide]: https://developer.android.com/developer-verification/guides
[veriffaq]: https://developer.android.com/developer-verification/guides/faq
[verifoss]: https://developer.android.com/developer-verification/guides/open-source-app-registration
[dx16]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/src/build/request.rs#L776-L779
[dxsdk]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/src/build/android.rs#L185-L186
[dxmanifest]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/src/config/manifest.rs#L597-L603
[dxgradle]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/assets/android/gen/app/build.gradle.kts.hbs
[dxmanifestxml]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/cli/assets/android/gen/app/src/main/AndroidManifest.xml.hbs
[dxws]: https://github.com/DioxusLabs/dioxus/blob/v0.7.12/packages/desktop/src/edits.rs
[countedmk]: https://github.com/counted-labs/counted/blob/84ca4e049c0d57ddbe0330ac6a8ab250dc001a50/packages/mobile/android.mk
[tauri16]: https://github.com/tauri-apps/tauri/issues/14895
[taurigradle]: https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-cli/templates/mobile/android/app/build.gradle.kts
[taurimanifest]: https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-cli/templates/mobile/android/app/src/main/AndroidManifest.xml
[cargondk]: https://github.com/bbqsrc/cargo-ndk/blob/v4.1.2/src/cargo.rs#L181-L186
[slintbuild]: https://github.com/slint-ui/slint/blob/v1.19.1/tools/viewer/android/build-native.sh
[slintgradle]: https://github.com/slint-ui/slint/blob/v1.19.1/tools/viewer/android/app/build.gradle.kts
[slintandroid]: https://github.com/slint-ui/slint/blob/v1.19.1/internal/backends/android-activity/Cargo.toml
[slintfemto]: https://github.com/slint-ui/slint/blob/v1.19.1/api/rs/slint/Cargo.toml#L342-L345
[slintlicence]: https://github.com/slint-ui/slint/blob/v1.19.1/LICENSE.md
