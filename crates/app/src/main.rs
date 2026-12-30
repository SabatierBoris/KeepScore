use dioxus::prelude::*;

// Not used yet: only sets up the dependency.
use domain as _;
use storage as _;

mod i18n;
mod navigation;
mod pages;
mod platform;
#[cfg(test)]
mod test_app;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let languages = platform::use_languages();

    rsx! {
        // Nothing to show until the phone has told its languages, a moment after the launch
        if let Some(languages) = languages() {
            i18n::Translated { languages,
                Router::<navigation::Route> {}
            }
        }
    }
}
