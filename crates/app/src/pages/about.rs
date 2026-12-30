use dioxus::prelude::*;

use crate::navigation::Route;

/// Placeholder for the About page.
#[component]
pub fn About() -> Element {
    rsx! {
        h1 { "About" }
        Link { to: Route::MatchList {}, "Matches" }
    }
}
