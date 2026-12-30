//! What a screen reader says after an action, besides what it reads by itself.

use dioxus::prelude::*;

use crate::{i18n::text, state::State};

/// Says the text of the last action, on any page.
#[derive(Clone, Copy)]
pub struct Announcer(Signal<String>);

impl Announcer {
    pub fn provide() -> Self {
        use_context_provider(|| Self(Signal::new(String::new())))
    }

    pub fn get() -> Self {
        use_context()
    }

    pub fn say(&mut self, text: String) {
        self.0.set(text);
    }
}

/// The hidden texts that screen readers watch. They stay in place when the page changes, so that
/// nothing is said twice.
#[component]
pub fn SpokenTexts() -> Element {
    let Announcer(last) = Announcer::get();
    let save_failed = State::get().save_failed();
    rsx! {
        // Assertive, so that the latest of several quick taps interrupts the earlier ones
        p { class: "spoken-only", aria_live: "assertive", {last} }
        p { class: "spoken-only", aria_live: "polite",
            if save_failed() {
                {text!("save-failed")}
            }
        }
    }
}
