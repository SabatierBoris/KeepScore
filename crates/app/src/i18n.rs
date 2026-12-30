//! Texts, numbers and dates in the language of the phone.
//!
//! docs/translating.md explains how to add a text or a language.

use dioxus::prelude::*;
use dioxus_i18n::{
    fluent::FluentArgs,
    prelude::{I18nConfig, Locale, i18n, use_init_i18n},
    unic_langid::LanguageIdentifier,
};
use icu_datetime::{DateTimeFormatter, fieldsets::YMD, input::Date};
use icu_decimal::{DecimalFormatter, input::Decimal};
use jiff::{Timestamp, tz::TimeZone};

struct Language {
    tag: &'static str,
    /// The locale whose date order suits this language.
    dates: &'static str,
    texts: &'static str,
}

/// The first one is used when the phone has none of them.
const LANGUAGES: &[Language] = &[
    Language {
        tag: "en",
        // "30 Dec 2026", where American English has "Dec 30, 2026"
        dates: "en-GB",
        texts: include_str!("../locales/en.ftl"),
    },
    Language {
        tag: "fr",
        dates: "fr",
        texts: include_str!("../locales/fr.ftl"),
    },
];

/// The first of the phone's languages that the app has, whatever the region, or English.
fn choose(phone: &[String]) -> &'static Language {
    phone
        .iter()
        .filter_map(|tag| tag.split(['-', '_']).next())
        .find_map(|wanted| LANGUAGES.iter().find(|language| language.tag == wanted))
        .unwrap_or(&LANGUAGES[0])
}

fn identifier(language: &Language) -> LanguageIdentifier {
    language.tag.parse().expect("LANGUAGES has valid tags")
}

/// Shows `children` in the first of the phone's `languages` that the app has.
#[component]
pub fn Translated(languages: Vec<String>, children: Element) -> Element {
    let chosen = choose(&languages);
    let mut i18n = use_init_i18n(|| {
        let config = I18nConfig::new(identifier(chosen)).with_fallback(identifier(&LANGUAGES[0]));
        LANGUAGES.iter().fold(config, |config, language| {
            config.with_locale(Locale::new_static(identifier(language), language.texts))
        })
    });
    use_effect(use_reactive!(|languages| {
        let chosen = choose(&languages);
        if i18n.language() != identifier(chosen) {
            i18n.set_language(identifier(chosen));
        }
        // Screen readers choose their voice from it
        document::eval(&format!(
            "document.documentElement.lang = '{}';",
            chosen.tag
        ));
    }));
    children
}

/// The text called `$id` in the current language: `text!("rank", rank = 2)`.
macro_rules! text {
    ($id:literal $(, $name:ident = $value:expr)* $(,)?) => {
        $crate::i18n::translate($id, &[$((stringify!($name), $value.to_string())),*])
    };
}
pub(crate) use text;

/// Used through [`text!`], so that tests can find every text the code needs.
pub fn translate(id: &str, arguments: &[(&str, String)]) -> String {
    let arguments: FluentArgs = arguments
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    match i18n().try_translate_with_args(id, Some(&arguments)) {
        // Fluent marks each argument for right-to-left texts, which the app does not have yet
        Ok(text) => text.replace(['\u{2068}', '\u{2069}'], ""),
        Err(error) => {
            error!("No text for {id}: {error}");
            id.to_string()
        }
    }
}

fn language() -> &'static Language {
    choose(&[i18n().language().to_string()])
}

/// A number of hundredths, such as "1,234.5" for 123450.
pub fn number(hundredths: i64) -> String {
    format_number(language(), hundredths)
}

/// What stands between the whole part and the decimals, such as "." or ",".
pub fn decimal_separator() -> String {
    let number = number(110);
    number.trim_matches('1').to_string()
}

/// The day of a time in milliseconds since 1970, such as "30 Dec 2026", where the phone is.
pub fn date(milliseconds: i64) -> String {
    format_date(language(), milliseconds, TimeZone::system())
}

fn format_number(language: &Language, hundredths: i64) -> String {
    let locale = icu_locale(language.tag);
    let formatter = DecimalFormatter::try_new((&locale).into(), Default::default())
        .expect("ICU4X falls back to its root locale");
    let mut number = Decimal::from(hundredths);
    number.multiply_pow10(-2);
    number.absolute.trim_end();
    formatter.format(&number).to_string()
}

fn format_date(language: &Language, milliseconds: i64, zone: TimeZone) -> String {
    let day = Timestamp::from_millisecond(milliseconds)
        .unwrap_or_default()
        .to_zoned(zone)
        .date();
    let day = Date::try_new_iso(day.year().into(), day.month() as u8, day.day() as u8)
        .expect("jiff only makes real days");
    let locale = icu_locale(language.dates);
    DateTimeFormatter::try_new((&locale).into(), YMD::medium())
        .expect("ICU4X falls back to its root locale")
        .format(&day)
        .to_string()
}

fn icu_locale(tag: &str) -> icu_locale_core::Locale {
    tag.parse().expect("LANGUAGES has valid tags")
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs,
        path::Path,
    };

    use fluent_syntax::{
        ast::{Entry, Expression, InlineExpression, Pattern, PatternElement},
        parser,
    };

    use super::*;
    use crate::test_app::TestApp;

    fn language(tag: &str) -> &'static Language {
        LANGUAGES
            .iter()
            .find(|language| language.tag == tag)
            .unwrap()
    }

    #[test]
    fn numbers_follow_the_language() {
        assert_eq!(format_number(language("en"), 123_450), "1,234.5");
        // A narrow space that does not break the line
        assert_eq!(format_number(language("fr"), 123_450), "1\u{202f}234,5");
    }

    #[test]
    fn whole_numbers_show_no_decimals() {
        assert_eq!(format_number(language("en"), 1_500), "15");
        assert_eq!(format_number(language("en"), 0), "0");
        assert_eq!(format_number(language("en"), -5), "-0.05");
    }

    #[test]
    fn dates_follow_the_language() {
        let noon = "2026-12-30T12:00:00Z".parse::<Timestamp>().unwrap();
        let day = |tag| format_date(language(tag), noon.as_millisecond(), TimeZone::UTC);
        assert_eq!(day("en"), "30 Dec 2026");
        assert_eq!(day("fr"), "30 déc. 2026");
    }

    #[test]
    fn the_first_available_language_of_the_phone_is_used() {
        let choice = |tags: &[&str]| choose(&tags.map_to_strings()).tag;
        assert_eq!(choice(&["de-DE", "fr-CA", "en-US"]), "fr");
        assert_eq!(choice(&["en-US", "fr-FR"]), "en");
        assert_eq!(choice(&["de-DE"]), "en");
        assert_eq!(choice(&[]), "en");
    }

    trait MapToStrings {
        fn map_to_strings(&self) -> Vec<String>;
    }

    impl MapToStrings for &[&str] {
        fn map_to_strings(&self) -> Vec<String> {
            self.iter().map(|tag| tag.to_string()).collect()
        }
    }

    #[test]
    fn changing_the_language_keeps_the_page() {
        let mut app = TestApp::at("/about");
        app.change_languages(&["fr-FR", "en-US"]);
        assert!(app.html().contains("<h1>À propos</h1>"));
        app.change_languages(&["en-US"]);
        assert!(app.html().contains("<h1>About</h1>"));
    }

    #[test]
    fn a_missing_text_shows_its_name() {
        #[component]
        fn Missing() -> Element {
            rsx! { {translate("no-such-text", &[])} }
        }
        let mut dom = VirtualDom::new(|| {
            rsx! {
                Translated { languages: vec![], Missing {} }
            }
        });
        dom.rebuild_in_place();
        assert_eq!(dioxus_ssr::render(&dom), "no-such-text");
    }

    // The next tests check the translation files, and block pull requests.

    /// Each text of a file with the names of its arguments.
    fn texts(language: &Language) -> BTreeMap<String, BTreeSet<String>> {
        let resource = parser::parse(language.texts)
            .unwrap_or_else(|(_, errors)| panic!("{}.ftl: {errors:?}", language.tag));
        let mut texts = BTreeMap::new();
        for entry in resource.body {
            let Entry::Message(message) = entry else {
                continue;
            };
            let mut arguments = BTreeSet::new();
            let patterns = message
                .value
                .iter()
                .chain(message.attributes.iter().map(|a| &a.value));
            patterns.for_each(|pattern| collect_arguments(pattern, &mut arguments));
            let id = message.id.name.to_string();
            let twice = texts.insert(id.clone(), arguments).is_some();
            assert!(!twice, "{}.ftl has {id} twice", language.tag);
        }
        texts
    }

    fn collect_arguments(pattern: &Pattern<&str>, arguments: &mut BTreeSet<String>) {
        for element in &pattern.elements {
            let PatternElement::Placeable { expression } = element else {
                continue;
            };
            collect_from_expression(expression, arguments);
        }
    }

    fn collect_from_expression(expression: &Expression<&str>, arguments: &mut BTreeSet<String>) {
        let inline = match expression {
            Expression::Inline(inline) => inline,
            Expression::Select { selector, variants } => {
                variants
                    .iter()
                    .for_each(|variant| collect_arguments(&variant.value, arguments));
                selector
            }
        };
        match inline {
            InlineExpression::VariableReference { id } => {
                arguments.insert(id.name.to_string());
            }
            InlineExpression::Placeable { expression } => {
                collect_from_expression(expression, arguments)
            }
            _ => {}
        }
    }

    #[test]
    fn every_language_has_the_same_texts_and_arguments_as_english() {
        let english = texts(&LANGUAGES[0]);
        for language in LANGUAGES {
            let translated = texts(language);
            for (id, arguments) in &english {
                let found = translated.get(id);
                assert_eq!(found, Some(arguments), "{id} in {}.ftl", language.tag);
            }
            let obsolete: Vec<_> = translated
                .keys()
                .filter(|id| !english.contains_key(*id))
                .collect();
            assert!(
                obsolete.is_empty(),
                "not in en.ftl, but in {}.ftl: {obsolete:?}",
                language.tag
            );
        }
    }

    #[test]
    fn the_code_uses_exactly_the_texts_of_english() {
        fn source(folder: &Path, all: &mut String) {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    source(&path, all);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    all.push_str(&fs::read_to_string(path).unwrap());
                }
            }
        }
        let mut all = String::new();
        source(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        let used: BTreeSet<String> = all
            .split("text!(")
            .skip(1)
            .filter_map(|call| call.trim_start().strip_prefix('"')?.split('"').next())
            // This very function also contains the name of the macro
            .filter(|id| {
                !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            })
            .map(String::from)
            .collect();
        let english: BTreeSet<String> = texts(&LANGUAGES[0]).into_keys().collect();
        let missing: Vec<_> = used.difference(&english).collect();
        let obsolete: Vec<_> = english.difference(&used).collect();
        assert!(
            missing.is_empty(),
            "used in the code, but not in en.ftl: {missing:?}"
        );
        assert!(
            obsolete.is_empty(),
            "in en.ftl, but not used in the code: {obsolete:?}"
        );
    }

    #[test]
    fn android_is_told_about_the_same_languages() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"));
        let known: BTreeSet<String> = LANGUAGES.iter().map(|l| l.tag.to_string()).collect();
        let files: BTreeSet<String> = fs::read_dir(folder.join("locales"))
            .unwrap()
            .map(|entry| {
                entry
                    .unwrap()
                    .path()
                    .file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .into()
            })
            .collect();
        let config = fs::read_to_string(folder.join("android/res/xml/locales_config.xml")).unwrap();
        let declared: BTreeSet<String> = config
            .split("<locale android:name=\"")
            .skip(1)
            .map(|rest| rest.split('"').next().unwrap().to_string())
            .collect();
        assert_eq!(files, known, "locales/ and LANGUAGES");
        assert_eq!(declared, known, "locales_config.xml and LANGUAGES");
    }
}
