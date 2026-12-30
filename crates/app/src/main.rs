use dioxus::prelude::*;

// Not used yet: only sets up the dependency.
use storage as _;

mod i18n;
mod navigation;
mod pages;
mod platform;
mod state;
#[cfg(test)]
mod test_app;
#[cfg(test)]
mod test_dom;
mod theme;
mod wording;

fn main() {
    dioxus::launch(App);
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
