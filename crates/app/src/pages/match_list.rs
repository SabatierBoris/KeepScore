use dioxus::prelude::*;

use crate::navigation::Route;

/// Placeholder for the home page.
#[component]
pub fn MatchList() -> Element {
    rsx! {
        h1 { "Matches" }
        Link { to: Route::About {}, "About" }
    }
}
