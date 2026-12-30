use dioxus::prelude::*;
use domain::{HistoryLine, Match, Mode, Score};

use crate::{
    announcer::Announcer,
    components::{Header, UndoButton, use_open_match},
    i18n::{number, text},
    keypad::{Amount, Keypad},
    pages::round_table::RoundTable,
    platform::use_screen_awake,
    sheet::Sheet,
    state::State,
    wording::{self, player_name, signed},
};

/// Every score of the open Match, to correct or delete them.
#[component]
pub fn History() -> Element {
    use_screen_awake();
    let open_match = use_open_match();
    rsx! {
        Header { title: text!("history"),
            UndoButton {}
        }
        if let Some(open) = open_match {
            if open.current().settings().mode == Mode::Rounds {
                RoundTable { current: open.current().clone() }
            } else {
                Entries { current: open.current().clone() }
            }
        }
    }
}

#[component]
fn Entries(current: Match) -> Element {
    let mut correcting = use_signal(|| None::<HistoryLine>);
    let history = current.history();

    rsx! {
        if history.is_empty() {
            p { class: "empty", {text!("history-empty")} }
        }
        ul { class: "list",
            for line in history {
                li { key: "{line.place}",
                    button {
                        class: "item entry",
                        onclick: {
                            let line = line.clone();
                            move |_| correcting.set(Some(line.clone()))
                        },
                        span { class: "name", {name_of(&current, &line)} }
                        strong { {signed(line.entry.score())} }
                        span { class: "after", {number(line.total.hundredths())} }
                    }
                }
            }
        }
        if let Some(line) = correcting() {
            Correction { name: name_of(&current, &line), line, on_close: move |()| correcting.set(None) }
        }
    }
}

fn name_of(current: &Match, line: &HistoryLine) -> String {
    current
        .player(line.entry.player())
        .map(player_name)
        .unwrap_or_default()
}

#[component]
fn Correction(name: String, line: HistoryLine, on_close: EventHandler) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let before = line.entry.score();
    let amount = use_signal(|| Amount::starting_at(before));
    let mut refusal = use_signal(|| None);

    let save = move |()| {
        let score = Score::from_hundredths(amount.read().hundredths());
        match score.and_then(|score| state.correct(line.place, score)) {
            Ok(()) => {
                announcer.say(text!("corrected"));
                on_close.call(());
            }
            Err(reason) => refusal.set(Some(reason)),
        }
    };

    rsx! {
        Sheet { title: text!("entry-title", player = name, score = signed(before)), on_close,
            div { class: "popup",
                div {
                    output { aria_live: "polite", {amount.read().text()} }
                    if let Some(reason) = refusal() {
                        p { role: "alert", {wording::refusal(reason)} }
                    }
                    button {
                        class: "danger outlined",
                        onclick: move |_| {
                            state.delete_entry(line.place);
                            announcer.say(text!("entry-deleted"));
                            on_close.call(());
                        },
                        {text!("entry-delete")}
                    }
                }
                Keypad {
                    amount,
                    action: text!("ok"),
                    disabled: amount.read().hundredths() == 0,
                    on_done: save,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    /// Alice has +10 then -2.5, and the unnamed Player +5 in between.
    fn played() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Player 1", "Alice");
        app.tap("Start");
        for (total, keys) in [
            ("Alice: 0", vec!["+10"]),
            ("Player 2: 0", vec!["+5"]),
            (
                "Alice: 10",
                vec!["2", ".", "5", "Switch between adding and subtracting"],
            ),
        ] {
            app.tap(&format!("{total}, type an amount"));
            keys.iter().for_each(|key| app.tap(key));
            app.tap("OK");
        }
        app
    }

    #[test]
    fn the_history_is_newest_first_with_the_total_after_each_entry() {
        let mut app = played();
        app.tap("History");
        insta::assert_snapshot!(app.html());
        app.press_back();
        assert!(app.html().contains("class=\"cards\""));
    }

    #[test]
    fn the_latest_scores_of_a_card_open_the_history() {
        let mut app = played();
        app.tap("Latest scores of Alice: -2.5, +10. Open the History");
        assert!(app.html().contains("<h1>History</h1>"));
    }

    #[test]
    fn an_entry_is_corrected_then_undone() {
        let mut app = played();
        app.tap("History");
        app.tap("Alice +10 10");
        insta::assert_snapshot!(app.html_in_french());

        let mut app = played();
        app.tap("History");
        app.tap("Alice +10 10");
        app.tap("7");
        app.tap("OK");
        let html = app.html();
        assert!(html.contains("+7") && html.contains(">4.5<") && !html.contains("+10"));

        app.tap("Undo");
        assert!(app.html().contains("+10"));
        assert!(!app.html().contains(">Undo<"));
    }

    #[test]
    fn an_entry_is_deleted_without_a_question_then_undone_from_the_scores() {
        let mut app = played();
        app.tap("History");
        app.tap("Player 2 +5 5");
        app.tap("Delete the Entry");
        assert!(!app.html().contains("Player 2"));

        app.press_back();
        assert!(
            app.html()
                .contains("aria-label=\"Player 2: 0, type an amount\"")
        );
        app.tap("Undo");
        assert!(
            app.html()
                .contains("aria-label=\"Player 2: 5, type an amount\"")
        );
    }

    #[test]
    fn a_tap_hides_undo() {
        let mut app = played();
        assert!(app.html().contains(">Undo<"));
        app.tap("Alice: plus 1");
        assert!(!app.html().contains(">Undo<"));
    }

    #[test]
    fn a_match_without_scores_has_an_empty_history() {
        let mut app = TestApp::at("/new");
        app.tap("Start");
        app.tap("History");
        assert!(app.html().contains("No scores yet"));
        assert!(app.last_call("keepScreenAwake").ends_with("(true)"));
    }
}
