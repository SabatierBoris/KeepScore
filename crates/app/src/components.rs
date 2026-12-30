//! Pieces that several pages share.

use dioxus::prelude::*;

use crate::{i18n::text, state::State};

/// The top of every page. A warning stays below it while changes are not saved.
#[component]
pub fn Header(title: String) -> Element {
    let save_failed = State::get().save_failed();
    rsx! {
        h1 { {title} }
        if save_failed() {
            p { class: "banner", {text!("save-failed")} }
        }
    }
}

/// Says once that saving failed, whichever pages are shown afterwards.
#[component]
pub fn SpokenWarning() -> Element {
    let save_failed = State::get().save_failed();
    rsx! {
        p { class: "spoken-only", aria_live: "polite",
            if save_failed() {
                {text!("save-failed")}
            }
        }
    }
}
