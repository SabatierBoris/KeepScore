# What do the framework and original licences allow?

Research for [issue #4](https://github.com/SabatierBoris/KeepScore/issues/4), checked on 2026-12-28.
This is not legal advice.

Unmarked claims are stated by the linked source. **[Observed]** marks something read directly from files or dependency metadata. **[Inferred]** marks our own conclusion.

## Short answers

1. **Original KeepScore.** Its README licenses it under the WTFPL, "although attribution would be nice": anything is allowed, nothing is required. But the repository also contains Apache-2.0 files, and icons whose origin is not documented. Text and translations look safe to reuse; draw new icons.
2. **Slint.** Yes, a WTFPL app can use it either way.
   - **GPLv3:** our files stay WTFPL, but the APK as a whole is GPLv3 and its complete source must be offered. Accepted on F-Droid.
   - **Royalty-free:** no copyleft, but Slint must be credited in the app or on a web page. It is not a free software licence, so do not rely on it alone for F-Droid **[Inferred]**.
3. **Dioxus and Tauri.** No copyleft on our code. Ship their licence notices, and those of their dependencies, with the APK. Both pull in a few MPL-2.0 crates, whose source must stay available.

**For the framework choice [Inferred]:** licences rule out none of the three. Dioxus and Tauri let the APK stay permissive with one set of terms on every store. Slint is workable but needs a decision per store, and its GPLv3 option is a risk for a later iOS release.

## 1. The original KeepScore

### Licence

- The README says "[WTFPL][ks-readme], although attribution would be nice". There is no separate licence file **[Observed]**.
- The [WTFPL v2][wtfpl] has one term: "You just DO WHAT THE FUCK YOU WANT TO". Its author says it can also cover artwork and documentation, allows relicensing, and [has no warranty clause][wtfpl-faq].
- So crediting the original is a courtesy, not an obligation **[Inferred]**.

### What is under other terms

| Item | Terms | Source |
| --- | --- | --- |
| `DragSortListView.java` | Apache-2.0, Carl Bauer | [file header][ks-dslv] |
| Two layouts and several drawable XML files | Apache-2.0, Android Open Source Project | headers, e.g. [`btn_check_holo_light.xml`][ks-aosp] |
| `exp4j-0.3.11.jar` | Apache-2.0, per the POM inside the jar **[Observed]** | [jar][ks-exp4j] |
| Holo-style button and checkbox images | Credited to Android-Holo-Colors, whose repository is Apache-2.0. The images carry no notice; the match is **[Inferred]** | [credits][ks-credits], [generator][holo] |
| ActionBarSherlock and AmbilWarna (colour picker), used as [dependencies][ks-pom] but not in the repository | Apache-2.0 | [ActionBarSherlock][abs], [AmbilWarna][ambil] |
| `action_*` and `ic_*` icons | Origin not documented; some look like stock Android icons **[Inferred]** | [drawables][ks-draw] |

### Reuse in the new app [Inferred]

- **Code:** a fresh Rust app needs none of it. If a file is ported, check its header first.
- **Text and translations:** covered by the README's WTFPL. Several people contributed them ([credits][ks-trans]) and no separate agreement is recorded, so there is a small residual doubt.
- **Icons:** do not reuse the generic ones. The launcher icon is probably the author's own work, but its origin is not stated. A new icon avoids the question, and F-Droid [requires forks][fd-policy] to change name and icon anyway.

### Is WTFPL a good choice for the new app?

- The FSF lists it as [free and GPL-compatible, but does not recommend it][gnu-wtfpl], preferring X11 or Apache-2.0.
- The OSI board [rejected it in 2009][osi] as redundant with the Fair License.
- F-Droid accepts licences recognised by [any of several bodies, including the FSF][fd-policy]. Its catalogue has 16 WTFPL recipes, including the [original KeepScore][fd-ks] **[Observed]**.
- It has no warranty disclaimer. The WTFPL FAQ [suggests wording][wtfpl-faq] to add one.

## 2. Slint

Slint is offered under [three licences, at our choice][slint-lic]: Royalty-free 2.0, GPLv3 only, or commercial.

### Option A: GPLv3

- **Our source** can keep its own licence if that is GPL-compatible, but "[the work as a whole must be licensed under the GPL][slint-faq]". The [GNU FAQ][gpl-faq] says the same, and WTFPL [is compatible][gnu-wtfpl].
- **The APK** is therefore GPLv3. Whoever distributes it must [offer the Corresponding Source][gpl3] (section 6). A public tag matching each release, linked next to the APK, should satisfy this **[Inferred]**.
- **Forks:** our WTFPL files can be reused freely, but a closed-source fork needs another Slint licence or [must remove Slint][slint-faq].
- **F-Droid:** fine. [Slint Viewer][fd-slint] is already published there as GPL-3.0-only. We would probably declare the app as GPL-3.0-only too **[Inferred]**.

### Option B: Royalty-free 2.0

The [licence text][slint-rf] allows use in mobile apps on these conditions:

- Either show the `AboutSlint` widget in an About screen reachable from the top-level menu, or put the Slint badge on a public web page.
- Do not distribute Slint on its own, use it in embedded systems, or expose its APIs.

It puts no condition on our source or on the APK's licence. Our code can be WTFPL, and [forks choose their own Slint licence][slint-faq].

**F-Droid [Inferred]:** the ban on embedded use is a field-of-use restriction, so this is not a free software licence, and F-Droid requires [all apps to be FLOSS][fd-policy]. Because the same Slint code is also available under GPLv3, the F-Droid build can simply use that option. We found no F-Droid ruling on this.

### Slint details that matter on Android

- **The credit widget contains a non-free image.** `AboutSlint` embeds the "MadeWithSlint" logo **[Observed]**, which is [CC-BY-ND-4.0][slint-reuse]. F-Droid flags No-Derivatives artwork as [Non-Free Assets][fd-anti]. Leave the widget out of the F-Droid build, or use the web badge **[Inferred]**.
- **Skia must be compiled from source for F-Droid.** Slint's Android backend depends on Skia, and `skia-bindings` [downloads prebuilt binaries][skia] by default. Slint Viewer's [build script][slint-build] sets `FORCE_SKIA_BUILD=1` because "F-Droid forbids the prebuilt Skia". This is a build cost, not a licence problem.
- **Avoid the `cosmic` widget style** if permissive assets matter: its icons are [CC-BY-SA-4.0][slint-reuse].

### Stores

- **Mixing options [Inferred]:** the choice is ours for each distribution, so F-Droid could use GPLv3 while Google Play uses Royalty-free. Using GPLv3 everywhere on Android is simpler.
- **iOS, later:** in 2010 the FSF held that Apple's App Store terms [conflicted with the GPL][fsf-apple] (GPLv2, section 6). We did not check Apple's current terms. Royalty-free would avoid the question **[Inferred]**.

## 3. Dioxus and Tauri

| | Dioxus 0.7.10 | Tauri 2.13.1 |
| --- | --- | --- |
| Licence | [MIT or Apache-2.0][dx-lic] | [Apache-2.0 or MIT][tauri-cargo] |
| Window library `tao` | [Apache-2.0 only][tao] | [Apache-2.0 only][tao] |
| MPL-2.0 crates | `cssparser`, `selectors`, `dtoa-short` | the same, plus `option-ext` |
| GPL-only crates | none found | none found |
| F-Droid precedent | one app, [Counted][fd-dx] | 15 recipes that run Tauri build commands |

Versions, crates and F-Droid counts are **[Observed]**; see [Method](#method).

### Obligations

- **MIT:** include the [copyright and permission notice][tauri-mit] in copies.
- **Apache-2.0:** give recipients [a copy of the licence][apache] and keep any `NOTICE` text. This applies whatever we choose for the framework, because of `tao`.
- **MPL-2.0:** tell recipients [how to get the source of those crates][mpl] (section 3.2). Our own code may keep any terms (section 3.3). Links to the unmodified crates should be enough **[Inferred]**.
- **In practice [Inferred]:** add a "Third-party licences" screen generated from `Cargo.lock`. Slint needs one too, for its own dependencies.

### Artwork

The Tauri logo is [CC-BY-NC-ND][tauri-readme]. Replace the template's default icons before release: if they show that logo, F-Droid could flag them as [Non-Free Assets][fd-anti] **[Inferred]**.

## Method

- The repositories were read at these commits: KeepScore `8c0c9a2`, Slint `a74ca67`, Dioxus `6fb42d6`, Tauri `0154e17`.
- Dependency licences come from `cargo metadata` for `aarch64-linux-android` on three empty projects: `slint` 1.19.1 (Android backend), `dioxus` 0.7.10 (`mobile`) and `tauri` 2.13.1. Build-only and procedural macro crates were left out. This reads declared licences only, and covers neither Gradle dependencies nor extra plugins. Repeat it on the real `Cargo.lock`.
- F-Droid counts come from searching the recipes in [fdroiddata][fdd].
- Google Play's terms were not analysed.

[ks-readme]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/README.md
[ks-dslv]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/src/com/nolanlawson/keepscore/widget/dragndrop/DragSortListView.java
[ks-aosp]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/res/drawable/btn_check_holo_light.xml
[ks-exp4j]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/libs/exp4j-0.3.11.jar
[ks-credits]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/res/raw/third_party_credits.htm
[ks-trans]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/res/raw/translations.htm
[ks-pom]: https://github.com/nolanlawson/KeepScore/blob/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/pom.xml
[ks-draw]: https://github.com/nolanlawson/KeepScore/tree/8c0c9a2a0ec10a231c9c3a03e79eb05e97013c11/KeepScore/res/drawable
[abs]: https://github.com/JakeWharton/ActionBarSherlock/blob/master/LICENSE.txt
[ambil]: https://github.com/yukuku/ambilwarna/blob/master/LICENSE
[holo]: https://github.com/jeromevdl/android-holo-colors
[wtfpl]: http://www.wtfpl.net/txt/copying/
[wtfpl-faq]: http://www.wtfpl.net/faq/
[gnu-wtfpl]: https://www.gnu.org/licenses/license-list.html#WTFPL
[osi]: https://opensource.org/meeting-minutes/minutes20090304
[gpl-faq]: https://www.gnu.org/licenses/gpl-faq.html#IfLibraryIsGPL
[gpl3]: https://www.gnu.org/licenses/gpl-3.0.html#section6
[fsf-apple]: https://www.fsf.org/news/2010-05-app-store-compliance
[mpl]: https://www.mozilla.org/en-US/MPL/2.0/
[apache]: https://www.apache.org/licenses/LICENSE-2.0
[slint-lic]: https://github.com/slint-ui/slint/blob/a74ca677d3a52e28f0978d161c6b1abf8643997a/LICENSE.md
[slint-faq]: https://github.com/slint-ui/slint/blob/a74ca677d3a52e28f0978d161c6b1abf8643997a/FAQ.md#licensing
[slint-rf]: https://github.com/slint-ui/slint/blob/a74ca677d3a52e28f0978d161c6b1abf8643997a/LICENSES/LicenseRef-Slint-Royalty-free-2.0.md
[slint-reuse]: https://github.com/slint-ui/slint/blob/a74ca677d3a52e28f0978d161c6b1abf8643997a/REUSE.toml
[slint-build]: https://github.com/slint-ui/slint/blob/v1.19.1/tools/viewer/android/build-native.sh
[skia]: https://docs.rs/crate/skia-bindings/0.157.0/source/README.md
[dx-lic]: https://github.com/DioxusLabs/dioxus/blob/6fb42d6b6444db1606b198111ce5cc4eb26fb058/README.md#license
[tauri-cargo]: https://github.com/tauri-apps/tauri/blob/0154e1701672d244a21d1e04a8a46a7bb95ca25b/Cargo.toml
[tauri-mit]: https://github.com/tauri-apps/tauri/blob/0154e1701672d244a21d1e04a8a46a7bb95ca25b/LICENSE-MIT
[tauri-readme]: https://github.com/tauri-apps/tauri/blob/0154e1701672d244a21d1e04a8a46a7bb95ca25b/README.md#licenses
[tao]: https://github.com/tauri-apps/tao/blob/dev/Cargo.toml
[fd-policy]: https://f-droid.org/docs/Inclusion_Policy/
[fd-anti]: https://f-droid.org/docs/Anti-Features/
[fd-ks]: https://gitlab.com/fdroid/fdroiddata/-/blob/master/metadata/com.nolanlawson.keepscore.yml
[fd-slint]: https://gitlab.com/fdroid/fdroiddata/-/blob/master/metadata/dev.slint.viewer.yml
[fd-dx]: https://gitlab.com/fdroid/fdroiddata/-/blob/master/metadata/fr.counted.app.yml
[fdd]: https://gitlab.com/fdroid/fdroiddata
