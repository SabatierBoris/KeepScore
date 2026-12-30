use dioxus::prelude::*;

use crate::{i18n::text, navigation::Route};

/// Placeholder for the home page.
#[component]
pub fn MatchList() -> Element {
    rsx! {
        h1 { {text!("match-list-title")} }
        Link { to: Route::Match {}, {text!("match-list-open")} }
        Link { to: Route::About {}, {text!("about-title")} }
    }
}
