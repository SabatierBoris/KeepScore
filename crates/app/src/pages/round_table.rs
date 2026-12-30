use dioxus::prelude::*;
use domain::{Match, Player, Round};

use crate::{
    announcer::Announcer,
    i18n::{number, text},
    score_sheet::RoundScoreSheet,
    sheet::Sheet,
    state::State,
    wording::{player_name, spoken_round_score},
};

/// Every closed Round of a Match, newest first, to correct or delete them.
#[component]
pub fn RoundTable(current: Match) -> Element {
    let mut correcting = use_signal(|| None::<usize>);
    if current.rounds().is_empty() {
        return rsx! {
            p { class: "empty", {text!("history-empty")} }
        };
    }
    rsx! {
        div { class: "table",
            table {
                thead {
                    tr {
                        td {}
                        for player in current.players() {
                            th { key: "{player.number().get()}", scope: "col",
                                span { {player_name(player)} }
                            }
                        }
                    }
                }
                tbody {
                    for (place , round) in current.rounds().iter().enumerate().rev() {
                        // A finger can tap the whole line, and screen readers find the button
                        tr { key: "{place}", onclick: move |_| correcting.set(Some(place)),
                            th { scope: "row",
                                button {
                                    aria_label: text!("round", number = place + 1),
                                    onclick: move |_| correcting.set(Some(place)),
                                    "{place + 1}"
                                }
                            }
                            for player in current.players() {
                                Cell { key: "{player.number().get()}", round: round.clone(), player: player.clone() }
                            }
                        }
                    }
                }
            }
        }
        if let Some(place) = correcting() {
            Correction { current, place, on_close: move |()| correcting.set(None) }
        }
    }
}

#[component]
fn Cell(round: Round, player: Player) -> Element {
    match round.score(player.number()) {
        Some(score) => rsx! {
            td { {number(score.hundredths())} }
        },
        None => rsx! {
            td { aria_label: text!("no-score"), "–" }
        },
    }
}

/// Every score of a closed Round. Nothing changes before "Save".
#[component]
fn Correction(current: Match, place: usize, on_close: EventHandler) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let mut draft = use_signal(|| current.rounds()[place].clone());
    let mut setting = use_signal(|| None::<Player>);
    let mut deleting = use_signal(|| false);

    if deleting() {
        return rsx! {
            Sheet { title: text!("round-delete-question", number = place + 1), on_close,
                p { {text!("round-delete-explanation")} }
                div { class: "actions",
                    button { class: "secondary", onclick: move |_| deleting.set(false), {text!("cancel")} }
                    button {
                        class: "danger",
                        onclick: move |_| {
                            on_close.call(());
                            state.delete_round(place);
                            announcer.say(text!("round-deleted", number = place + 1));
                        },
                        {text!("delete")}
                    }
                }
            }
        };
    }
    rsx! {
        Sheet { title: text!("round", number = place + 1), on_close,
            div { class: "form",
            for player in current.players().iter().cloned() {
                button {
                    key: "{player.number().get()}",
                    class: "score-field",
                    aria_label: text!(
                        "round-score-button",
                        spoken = spoken_round_score(&player, draft.read().score(player.number()))
                    ),
                    onclick: {
                        let player = player.clone();
                        move |_| setting.set(Some(player.clone()))
                    },
                    span { {player_name(&player)} }
                    strong {
                        {
                            let score = draft.read().score(player.number());
                            score.map_or("–".to_string(), |score| number(score.hundredths()))
                        }
                    }
                }
            }
            }
            if draft.read().count() == 0 {
                p { role: "alert", {text!("refused-empty-round")} }
            }
            div { class: "actions bottom",
                button { class: "danger-text", onclick: move |_| deleting.set(true), {text!("round-delete")} }
                button {
                    class: "primary",
                    disabled: draft.read().count() == 0,
                    onclick: move |_| {
                        if state.correct_round(place, draft()).is_ok() {
                            announcer.say(text!("corrected"));
                            on_close.call(());
                        }
                    },
                    {text!("save")}
                }
            }
            if let Some(player) = setting() {
                RoundScoreSheet {
                    title: text!("round-of-player", player = player_name(&player), number = place + 1),
                    score: draft.read().score(player.number()),
                    on_change: move |score| draft.write().set(player.number(), score),
                    on_close: move |()| setting.set(None),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    /// Three closed Rounds: Alice has 1 in each, and Player 2 has -1 in the second. Alice has 1 in
    /// the open Round.
    fn history() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Player 1", "Alice");
        app.tap("Start");
        app.tap("Menu");
        app.tap("Match settings");
        app.tap("Round scoring");
        app.press_back();
        for both in [false, true, false] {
            app.tap("Alice: plus 1");
            if both {
                app.tap("Player 2: minus 1");
            }
            let count = 1 + both as usize;
            app.tap(&format!("Next round, {count} of 2 Players have a score"));
        }
        app.tap("Alice: plus 1");
        app.tap("History");
        app
    }

    #[test]
    fn the_table_has_a_line_per_round_and_a_column_per_player() {
        let app = history();
        insta::assert_snapshot!(app.html());
        assert!(
            !app.html().contains("Round 4"),
            "the open Round does not count yet"
        );
    }

    #[test]
    fn a_round_is_corrected_in_one_go_then_undone() {
        let mut app = history();
        app.tap("Round 2");
        app.tap("Alice, 1 this Round. Change it");
        app.tap("7");
        app.tap("OK");
        app.tap("Player 2, -1 this Round. Change it");
        app.tap("No score");
        insta::assert_snapshot!(app.html());
        insta::assert_snapshot!(app.html_in_french());

        let mut app = history();
        app.tap("Round 2");
        app.tap("Alice, 1 this Round. Change it");
        app.tap("7");
        app.tap("OK");
        assert!(
            app.html().contains("<td>1</td><td>-1</td>"),
            "nothing changes before Save"
        );
        app.tap("Save");
        assert!(app.html().contains("<td>7</td><td>-1</td>"));

        app.press_back();
        assert!(app.html().contains("Alice: 9, type an amount"));
        assert!(
            app.html().contains("Alice, 1 this Round. Change it"),
            "the open Round"
        );
        app.tap("Undo");
        assert!(app.html().contains("Alice: 3, type an amount"));
    }

    #[test]
    fn the_table_holds_16_players() {
        let mut app = TestApp::at("/new");
        app.tap("Free scoring, highest Total wins, starts at 0 Change");
        app.tap("Round scoring");
        app.tap("OK");
        for _ in 2..16 {
            app.tap("Add a Player");
        }
        app.type_into("Player 1", "Maximilienne-Alexandrine Dupon");
        app.tap("Start");
        for _ in 0..12 {
            app.tap("Player 16: minus 1");
            app.tap("Next round, 1 of 16 Players have a score");
        }
        app.tap("History");
        insta::assert_snapshot!(app.html());
    }

    #[test]
    fn closing_the_sheet_changes_nothing() {
        let mut app = history();
        app.tap("Round 1");
        app.tap("Alice, 1 this Round. Change it");
        app.tap("9");
        app.tap("OK");
        app.press_back();
        assert!(!app.html().contains("<td>9</td>") && !app.html().contains(">Undo<"));
    }

    #[test]
    #[should_panic = "\"Save\" is disabled"]
    fn a_round_keeps_at_least_one_score() {
        let mut app = history();
        app.tap("Round 1");
        app.tap("Alice, 1 this Round. Change it");
        app.tap("No score");
        assert!(app.html().contains("Enter at least one score first."));
        app.tap("Save");
    }

    #[test]
    fn a_round_is_deleted_after_a_question_and_later_ones_are_renumbered() {
        let mut app = history();
        app.tap("Round 1");
        app.tap("Delete Round");
        insta::assert_snapshot!(app.html());
        app.tap("Cancel");
        app.tap("Delete Round");
        app.tap("Delete");
        assert!(!app.html().contains("aria-label=\"Round 3\""));
        assert!(app.html().contains("Round 1 deleted"));
        app.tap("Undo");
        assert!(app.html().contains("aria-label=\"Round 3\""));
    }
}
