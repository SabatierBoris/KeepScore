use dioxus::prelude::*;

use crate::i18n::text;

/// Placeholder for the About page.
#[component]
pub fn About() -> Element {
    rsx! {
        h1 { {text!("about-title")} }
    }
}
