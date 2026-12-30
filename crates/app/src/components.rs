//! Pieces that several pages share.

use dioxus::prelude::*;
use domain::{MatchId, OpenMatch};

use crate::{
    announcer::Announcer,
    i18n::text,
    navigation::{Route, go_back},
    sheet::Sheet,
    state::State,
};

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
pub fn MatchMenu(
    id: MatchId,
    title: String,
    on_close: EventHandler,
    /// What only this page offers.
    children: Element,
) -> Element {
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
                {children}
                button { class: "item danger", onclick: move |_| deleting.set(true), {text!("match-delete")} }
            }
        }
    }
}

/// Goes back to before the last action. Hidden when there is nothing to undo.
#[component]
pub fn UndoButton() -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let open_match = state.open_match();
    let can_undo = open_match
        .read()
        .as_ref()
        .is_some_and(|open| open.can_undo());

    rsx! {
        if can_undo {
            button {
                onclick: move |_| {
                    state.undo();
                    announcer.say(text!("undone"));
                },
                {text!("undo")}
            }
        }
    }
}

/// The open Match, for the pages that show it. Without one, the Match list is shown instead.
pub fn use_open_match() -> Option<OpenMatch> {
    let open_match = State::get().open_match();
    use_effect(move || {
        if open_match.read().is_none() {
            navigator().replace(Route::MatchList {});
        }
    });
    open_match()
}
