use dioxus::prelude::*;
use domain::{Name, OpenMatch, Settings};

use crate::{
    components::{Header, use_open_match},
    i18n::text,
    platform::use_screen_awake,
    settings_fields::RulesFields,
    state::State,
};

/// What the user chose about the open Match. Every change applies at once.
#[component]
pub fn MatchSettings() -> Element {
    let open_match = use_open_match();
    rsx! {
        if let Some(open) = open_match {
            Fields { open }
        }
    }
}

#[component]
fn Fields(open: OpenMatch) -> Element {
    use_screen_awake();
    let mut state = State::get();
    // The mode is the only refusal, and its choice is disabled then
    let mut change = move |settings| {
        let _ = state.change_settings(settings);
    };
    let settings = open.current().settings().clone();
    let game = settings.game.as_ref().map_or("", Name::as_str).to_string();

    rsx! {
        Header { title: text!("match-settings") }
        div { class: "form",
            input {
                aria_label: text!("game"),
                placeholder: text!("game"),
                maxlength: Name::MAX_CHARACTERS as i64,
                initial_value: game,
                oninput: {
                    let settings = settings.clone();
                    move |event: FormEvent| {
                        // The field does not accept more characters than a name can have
                        if let Ok(game) = Name::new(&event.value()) {
                            change(Settings { game, ..settings.clone() });
                        }
                    }
                },
            }
            RulesFields {
                settings: settings.clone(),
                mode_locked: open.current().has_scores(),
                on_change: change,
            }
            p { class: "note", {text!("starting-score-note")} }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    fn settings() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Game", "Rummy");
        app.tap("Start");
        app.tap("Player 1: plus 1");
        app.tap("Menu");
        app.tap("Match settings");
        app
    }

    #[test]
    fn the_settings_show_what_was_chosen() {
        let app = settings();
        insta::assert_snapshot!(app.html());
        insta::assert_snapshot!(app.html_in_french());
    }

    #[test]
    fn changes_apply_at_once_and_are_saved() {
        let mut app = settings();
        app.type_into("Game", "Golf");
        app.tap("Lowest Total");
        app.press_back();
        let mut app = app.restart();
        let html = app.html();
        assert!(html.contains("<h1>Golf</h1>"));
        // Player 1 has 1 and Player 2 has 0
        assert!(html.find("Rank 2") < html.find("Rank 1"));

        app.tap("Menu");
        app.tap("Match settings");
        app.type_into("Game", " ");
        app.press_back();
        assert!(app.html().contains("<h1>Match</h1>"));
    }

    #[test]
    fn the_mode_can_change_while_the_match_has_no_scores() {
        let mut app = TestApp::at("/new");
        app.tap("Start");
        app.tap("Menu");
        app.tap("Match settings");
        assert!(!app.html().contains("only change"));
        app.tap("Round scoring");
        app.press_back();
        assert!(app.html().contains("Round 1"));
    }

    #[test]
    #[should_panic = "\"Round scoring\" is disabled"]
    fn the_mode_is_locked_by_a_score() {
        settings().tap("Round scoring");
    }

    #[test]
    fn the_starting_score_can_be_negative_and_leaves_totals_alone() {
        let mut app = settings();
        app.tap("Starting score 0");
        for key in ["2", ".", "5", "Switch between adding and subtracting", "OK"] {
            app.tap(key);
        }
        assert!(app.html().contains("<strong>-2.5</strong>"));
        app.press_back();
        assert!(app.html().contains("<strong>1</strong>") && !app.html().contains("-2.5"));
    }

    #[test]
    fn a_starting_score_beyond_the_limit_is_explained() {
        let mut app = settings();
        app.tap("Starting score 0");
        for _ in 0..7 {
            app.tap("9");
        }
        app.tap("OK");
        assert!(app.html().contains("A score is between"));
    }
}
