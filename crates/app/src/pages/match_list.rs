use dioxus::prelude::*;

use crate::{
    components::Header, i18n::text, navigation::Route, state::State, wording::match_title,
};

/// The home page. It only knows the open Match.
#[component]
pub fn MatchList() -> Element {
    let open_match = State::get().open_match();

    rsx! {
        Header { title: text!("match-list-title") }
        div { class: "form",
            if let Some(open) = &*open_match.read() {
                Link { to: Route::Match {}, {match_title(open.current())} }
            }
            Link { class: "primary", to: Route::NewMatch {}, {text!("new-match-title")} }
            Link { to: Route::About {}, {text!("about-title")} }
        }
    }
}
