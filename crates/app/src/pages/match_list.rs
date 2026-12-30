use dioxus::prelude::*;

use crate::{i18n::text, navigation::Route, state::State, wording::match_title};

/// The home page. It only knows the open Match, until Matches are saved.
#[component]
pub fn MatchList() -> Element {
    let open_match = State::get().open_match();

    rsx! {
        h1 { {text!("match-list-title")} }
        div { class: "form",
            if let Some(open) = &*open_match.read() {
                Link { to: Route::Match {}, {match_title(open.current())} }
            }
            Link { class: "primary", to: Route::NewMatch {}, {text!("new-match-title")} }
            Link { to: Route::About {}, {text!("about-title")} }
        }
    }
}
