# Translating

Each language has one [Fluent](https://projectfluent.org/fluent/guide/) file in `crates/app/locales/`. Numbers and dates are formatted by the app, so the files only receive finished text such as `{ $total }`.

## Add or change a text

1. Write it in `en.ftl`, in American English.
2. Translate it into every other language. If a machine translated it, put a `# Needs review` comment above it. Remove the comment once a native speaker has checked it.
3. Use it in the code with `text!("its-name")`, or `text!("its-name", total = number(total))` with arguments.

## Add a language

1. Copy `en.ftl` to a file named after the language, such as `de.ftl`, and translate all of it.
2. Add the language to `LANGUAGES` in `crates/app/src/i18n.rs`, with the locale whose dates look right.
3. Add it to `crates/app/android/res/xml/locales_config.xml`, which feeds the language setting of Android.
4. Run `cargo test -p app`. The tests fail on missing, obsolete or invalid texts, on arguments that differ from English, and if one of these steps was forgotten.
5. The first right-to-left language must be tried on a phone before it is accepted.

Translations arrive by pull request.

## French wording

Address the user as "vous".

| Glossary | French |
| --- | --- |
| Game | Jeu |
| Match | Partie |
| Round | Manche |
| Player | Joueur |
| Free scoring | Score libre |
| Round scoring | Score par manches |
| Starting score | Score initial |
| Backup | Sauvegarde |
