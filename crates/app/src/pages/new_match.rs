use dioxus::prelude::*;
use domain::{Match, Name, Refusal};

use crate::{
    components::Header,
    i18n::text,
    navigation::Route,
    state::State,
    wording::{self, default_player_name},
};

/// The form that creates a Match.
#[component]
pub fn NewMatch() -> Element {
    let mut state = State::get();
    let mut game = use_signal(String::new);
    // Each field keeps its key when an earlier one is removed
    let mut players = use_signal(|| vec![(0, String::new()), (1, String::new())]);
    let mut refusal = use_signal(|| None);

    let start =
        move |_| match new_match(&game.read(), &players.read()).and_then(|new| state.start(new)) {
            Ok(()) => {
                navigator().replace(Route::Match {});
            }
            Err(reason) => refusal.set(Some(reason)),
        };

    rsx! {
        Header { title: text!("new-match-title") }
        div { class: "form",
            input {
                aria_label: text!("game"),
                placeholder: text!("game"),
                maxlength: Name::MAX_CHARACTERS as i64,
                oninput: move |event| game.set(event.value()),
            }
            h2 { {text!("players")} }
            for (index , (key , _)) in players.read().iter().cloned().enumerate() {
                div { key: "{key}", class: "field",
                    input {
                        aria_label: default_player_name(index as u32 + 1),
                        placeholder: default_player_name(index as u32 + 1),
                        maxlength: Name::MAX_CHARACTERS as i64,
                        oninput: move |event| players.write()[index].1 = event.value(),
                    }
                    if players.read().len() > Match::MIN_PLAYERS {
                        button {
                            aria_label: text!("player-remove", player = default_player_name(index as u32 + 1)),
                            onclick: move |_| {
                                players.write().remove(index);
                            },
                            "✕"
                        }
                    }
                }
            }
            button {
                disabled: players.read().len() >= Match::MAX_PLAYERS,
                onclick: move |_| {
                    let mut players = players.write();
                    let key = players.last().map_or(0, |(key, _)| key + 1);
                    players.push((key, String::new()));
                },
                {text!("player-add")}
            }
            if let Some(reason) = refusal() {
                p { role: "alert", {wording::refusal(reason)} }
            }
            button { class: "primary", onclick: start, {text!("new-match-start")} }
        }
    }
}

fn new_match(game: &str, players: &[(usize, String)]) -> Result<domain::NewMatch, Refusal> {
    let players = players.iter().map(|(_, name)| Name::new(name));
    Ok(domain::NewMatch {
        game: Name::new(game)?,
        players: players.collect::<Result<_, _>>()?,
    })
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn a_match_starts_with_the_typed_names() {
        let mut app = TestApp::at("/new");
        app.type_into("Game", " Carcassonne ");
        app.type_into("Player 2", "Bruno");
        app.tap("Add a Player");
        app.type_into("Player 3", "Chloé");
        app.tap("Start");

        let html = app.html();
        assert!(html.contains("<h1>Carcassonne</h1>"));
        for name in ["Player 1", "Bruno", "Chloé"] {
            assert!(html.contains(&format!("<h2>{name}</h2>")), "{name}");
        }
    }

    #[test]
    fn removing_a_player_keeps_the_names_of_the_others() {
        let mut app = TestApp::at("/new");
        app.tap("Add a Player");
        app.type_into("Player 1", "Alice");
        app.type_into("Player 3", "Chloé");
        app.tap("Remove Player 2");
        app.tap("Start");

        let html = app.html();
        assert!(html.contains("<h2>Alice</h2>") && html.contains("<h2>Chloé</h2>"));
        assert!(!html.contains("<h2>Player"));
    }

    #[test]
    fn a_match_has_at_least_2_players() {
        assert!(!TestApp::at("/new").html().contains("Remove"));
    }

    #[test]
    #[should_panic = "\"Add a Player\" is disabled"]
    fn a_match_has_at_most_16_players() {
        let mut app = TestApp::at("/new");
        for _ in 0..15 {
            app.tap("Add a Player");
        }
    }
}
