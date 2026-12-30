use dioxus::prelude::*;

use crate::{components::Header, i18n::text};

/// Placeholder for the About page.
#[component]
pub fn About() -> Element {
    rsx! {
        Header { title: text!("about-title") }
    }
}
