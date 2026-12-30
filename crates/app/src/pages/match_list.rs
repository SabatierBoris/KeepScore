use dioxus::prelude::*;
use domain::{Match, MatchId, Mode, Unreadable, UnreadableReason};

use crate::{
    components::{Header, MatchMenu, MenuButton},
    i18n::{date, text},
    navigation::Route,
    sheet::Sheet,
    state::State,
    wording::{match_title, player_names},
};

/// What is open on top of the list.
#[derive(Clone, PartialEq)]
enum OnTop {
    Menu,
    MatchMenu(MatchId, String),
    Unreadable(Unreadable),
}

/// The home page: every Match, the last changed first.
#[component]
pub fn MatchList() -> Element {
    let state = State::get();
    let matches = state.matches();
    let unreadable = state.unreadable();
    let mut on_top = use_signal(|| None);
    let close = move |()| on_top.set(None);

    rsx! {
        Header { title: text!("match-list-title"), back: false,
            MenuButton { name: text!("menu"), onclick: move |()| on_top.set(Some(OnTop::Menu)) }
        }
        if matches.read().is_empty() && unreadable.read().is_empty() {
            div { class: "empty",
                h2 { {text!("match-list-empty")} }
                p { {text!("match-list-empty-explanation")} }
            }
        }
        if !matches.read().is_empty() {
            h2 { class: "section", {text!("match-list-in-progress")} }
            ul { class: "list",
                for listed in matches.read().iter() {
                    Item {
                        key: "{listed.id()}",
                        listed: listed.clone(),
                        on_menu: move |(id, title)| on_top.set(Some(OnTop::MatchMenu(id, title))),
                    }
                }
            }
        }
        if !unreadable.read().is_empty() {
            h2 { class: "section", {text!("match-list-unreadable")} }
            ul { class: "list",
                for listed in unreadable.read().iter().cloned() {
                    li { key: "{listed.name}",
                        button {
                            class: "item",
                            onclick: move |_| on_top.set(Some(OnTop::Unreadable(listed.clone()))),
                            {text!("unreadable-title")}
                        }
                    }
                }
            }
        }
        div { class: "actions bottom",
            Link { class: "primary", to: Route::NewMatch {}, {text!("new-match-title")} }
        }
        match on_top() {
            None => rsx! {},
            Some(OnTop::Menu) => rsx! {
                Sheet { title: text!("menu"), on_close: close,
                    Link { class: "item", to: Route::About {}, {text!("about-title")} }
                }
            },
            Some(OnTop::MatchMenu(id, title)) => rsx! {
                MatchMenu { id, title, on_close: close }
            },
            Some(OnTop::Unreadable(listed)) => rsx! {
                UnreadableMatch { listed, on_close: close }
            },
        }
    }
}

#[component]
fn Item(listed: Match, on_menu: EventHandler<(MatchId, String)>) -> Element {
    let mut state = State::get();
    let id = listed.id();
    let title = match_title(&listed);

    rsx! {
        li {
            button {
                class: "item",
                onclick: move |_| {
                    state.open(id);
                    navigator().push(Route::Match {});
                },
                strong { {title.clone()} }
                // Without a Game, they are the title
                if listed.game().is_some() {
                    span { {player_names(&listed)} }
                }
                if listed.settings().mode == Mode::Rounds {
                    span { {text!("round", number = listed.round_number())} }
                }
                span { {date(listed.changed_at())} }
            }
            MenuButton {
                name: text!("menu-of", title = title.clone()),
                onclick: move |()| on_menu.call((id, title.clone())),
            }
        }
    }
}

/// Explains why a Match cannot be opened.
#[component]
fn UnreadableMatch(listed: Unreadable, on_close: EventHandler) -> Element {
    let mut state = State::get();
    let mut deleting = use_signal(|| false);
    let title = if deleting() {
        text!("match-delete-question")
    } else {
        text!("unreadable-title")
    };

    rsx! {
        Sheet { title, on_close,
            p {
                if deleting() {
                    {text!("unreadable-delete-explanation")}
                } else {
                    match listed.reason {
                        UnreadableReason::Damaged => text!("unreadable-damaged"),
                        UnreadableReason::Newer => text!("unreadable-newer"),
                    }
                }
            }
            div { class: "actions",
                button { class: "secondary", onclick: move |_| on_close.call(()), {text!("keep")} }
                button {
                    class: "danger",
                    onclick: move |_| {
                        if deleting() {
                            on_close.call(());
                            state.delete_unreadable(&listed.name);
                        } else {
                            deleting.set(true);
                        }
                    },
                    {text!("delete")}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use domain::{MatchStorage, Unreadable, UnreadableReason, in_memory::InMemoryStorage};

    use crate::test_app::TestApp;

    /// The last changed Match has a Game, and the other one is unnamed.
    fn two_matches(storage: InMemoryStorage) -> TestApp {
        let mut app = TestApp::with_storage("/new", Arc::new(storage));
        app.tap("Start");
        app.press_back();
        app.wait(1);
        app.tap("New Match");
        app.type_into("Game", "Carcassonne");
        app.type_into("Player 1", "Alice");
        app.tap("Start");
        app.press_back();
        app
    }

    fn with_unreadable(reason: UnreadableReason) -> TestApp {
        let name = "broken".to_string();
        two_matches(InMemoryStorage::default().with_unreadable(Unreadable { name, reason }))
    }

    #[test]
    fn the_last_changed_comes_first_and_unreadable_ones_last() {
        let app = with_unreadable(UnreadableReason::Damaged);
        insta::assert_snapshot!(app.html());
        insta::assert_snapshot!(app.html_in_french());
    }

    #[test]
    fn a_change_moves_a_match_to_the_top() {
        let mut app = two_matches(InMemoryStorage::default());
        app.wait(1);
        app.tap("Player 1, Player 2 30 Dec 2026");
        app.tap("Player 1: plus 1");
        app.press_back();
        let html = app.html();
        assert!(html.find("Player 1, Player 2") < html.find("Carcassonne"));
    }

    #[test]
    fn a_match_is_deleted_from_the_list_after_a_question() {
        let mut app = two_matches(InMemoryStorage::default());
        app.tap("Menu of Carcassonne");
        app.tap("Delete Match");
        insta::assert_snapshot!(app.html());
        app.tap("Cancel");
        assert_eq!(app.storage.list().unwrap().matches.len(), 2);

        app.tap("Menu of Carcassonne");
        app.tap("Delete Match");
        app.tap("Delete");
        assert!(!app.html().contains("Carcassonne") && !app.html().contains("<dialog"));
        assert_eq!(app.storage.list().unwrap().matches.len(), 1);
    }

    #[test]
    fn an_open_match_is_deleted_from_its_menu() {
        let mut app = two_matches(InMemoryStorage::default());
        app.tap("Carcassonne Alice, Player 2 30 Dec 2026");
        app.tap("Menu");
        app.tap("Delete Match");
        app.tap("Delete");
        assert!(app.html().contains("<h1>Matches</h1>"));
        assert!(!app.html().contains("Carcassonne"));
    }

    #[test]
    fn an_unreadable_match_is_explained_and_deleted_after_a_question() {
        let mut app = with_unreadable(UnreadableReason::Newer);
        app.tap("Unreadable Match");
        assert!(app.html().contains("newer version"));
        app.tap("Delete");
        assert_eq!(
            app.storage.list().unwrap().unreadable.len(),
            1,
            "asks first"
        );
        app.tap("Delete");
        assert_eq!(app.storage.list().unwrap().unreadable, []);
        assert!(!app.html().contains("Unreadable"));
    }

    #[test]
    fn back_closes_a_sheet_before_leaving() {
        let mut app = two_matches(InMemoryStorage::default());
        assert!(app.last_call("handleBack").ends_with("(false)"));
        app.tap("Menu");
        assert!(app.last_call("handleBack").ends_with("(true)"));
        app.press_back();
        assert!(!app.html().contains("<dialog"));
        assert!(app.last_call("handleBack").ends_with("(false)"));

        app.tap("Carcassonne Alice, Player 2 30 Dec 2026");
        app.tap("Menu");
        app.press_back();
        assert!(app.html().contains("<h1>Carcassonne</h1>"));
        app.tap("Back");
        assert!(app.html().contains("<h1>Matches</h1>"));
    }
}
