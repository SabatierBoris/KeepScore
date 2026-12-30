use dioxus::prelude::*;

use crate::platform::use_screen_awake;

/// Placeholder for the scoring screen.
#[component]
pub fn Match() -> Element {
    use_screen_awake();

    rsx! {
        h1 { "Match" }
    }
}
