//! Pieces that several pages share.

use dioxus::prelude::*;
use domain::MatchId;

use crate::{i18n::text, navigation::go_back, sheet::Sheet, state::State};

/// The top of every page: Back, the title, then the actions of the page as children. A warning
/// stays below it while changes are not saved.
#[component]
pub fn Header(
    title: String,
    /// The first page has nowhere to go back to.
    #[props(default = true)]
    back: bool,
    children: Element,
) -> Element {
    let save_failed = State::get().save_failed();
    rsx! {
        header {
            if back {
                button { class: "icon", aria_label: text!("back"), onclick: |_| go_back(), "‹" }
            }
            h1 { {title} }
            {children}
        }
        if save_failed() {
            p { class: "banner", {text!("save-failed")} }
        }
    }
}

/// The ⋮ button.
#[component]
pub fn MenuButton(name: String, onclick: EventHandler) -> Element {
    rsx! {
        button { class: "icon", aria_label: name, onclick: move |_| onclick.call(()), "⋮" }
    }
}

/// What can be done with a Match, from the Match list or while it is open.
#[component]
pub fn MatchMenu(id: MatchId, title: String, on_close: EventHandler) -> Element {
    let mut state = State::get();
    let mut deleting = use_signal(|| false);

    rsx! {
        Sheet {
            title: if deleting() { text!("match-delete-question") } else { title.clone() },
            on_close,
            if deleting() {
                p { {text!("match-delete-explanation", title = title)} }
                div { class: "actions",
                    button { class: "secondary", onclick: move |_| on_close.call(()), {text!("cancel")} }
                    button {
                        class: "danger",
                        onclick: move |_| {
                            on_close.call(());
                            state.delete(id);
                        },
                        {text!("delete")}
                    }
                }
            } else {
                button { class: "item danger", onclick: move |_| deleting.set(true), {text!("match-delete")} }
            }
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
