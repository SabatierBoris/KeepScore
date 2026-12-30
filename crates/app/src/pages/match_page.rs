use dioxus::prelude::*;

use crate::{
    i18n::{date, number, text},
    platform::use_screen_awake,
};

/// Placeholder for the scoring screen.
#[component]
pub fn Match() -> Element {
    use_screen_awake();

    rsx! {
        h1 { {text!("match-title")} }
        p { {text!("match-total", total = number(123_450))} }
        p { {text!("match-last-changed", date = date(1_798_632_000_000))} }
    }
}
