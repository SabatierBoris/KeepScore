use dioxus::prelude::*;

mod announcer;
mod components;
mod i18n;
mod keypad;
mod navigation;
mod pages;
mod platform;
mod score_sheet;
mod settings_fields;
mod sheet;
mod state;
#[cfg(test)]
mod test_app;
#[cfg(test)]
mod test_dom;
mod theme;
mod wording;

#[allow(deprecated, reason = "only without a platform, which is for tests")]
fn main() {
    let matches = storage::MatchFolder::new(platform::data_folder().join("matches"));
    LaunchBuilder::new()
        .with_context(state::Storage(std::sync::Arc::new(matches)))
        .launch(App);
}

#[component]
fn App() -> Element {
    state::State::provide();
    let languages = platform::use_languages();

    rsx! {
        document::Style { {theme::STYLE} }
        // Nothing to show until the phone has told its languages, a moment after the launch
        if let Some(languages) = languages() {
            i18n::Translated { languages,
                Router::<navigation::Route> {}
            }
        }
    }
}
