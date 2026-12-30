use std::time::Duration;

use dioxus::prelude::*;
use domain::{Entry, MERGE_TIME, OpenMatch, Player, Refusal, Score};

use crate::{
    components::{Header, MatchMenu, MenuButton},
    i18n::{number, text},
    navigation::Route,
    platform::use_screen_awake,
    state::{self, State},
    wording::{self, match_title, player_name, signed},
};

/// How many of the latest scores a card shows, at most.
const LATEST_SCORES: usize = 6;

/// The scoring screen, or the Match list if no Match is open.
#[component]
pub fn Match() -> Element {
    let open_match = State::get().open_match();
    use_effect(move || {
        if open_match.read().is_none() {
            navigator().replace(Route::MatchList {});
        }
    });

    rsx! {
        if let Some(open) = open_match() {
            Scoring { open }
        }
    }
}

#[component]
fn Scoring(open: OpenMatch) -> Element {
    use_screen_awake();
    use_end_of_merge();
    let mut menu = use_signal(|| false);
    let announcement = use_signal(String::new);
    let refusal = use_signal(|| None);
    let current = open.current();
    let merging = open.merging(state::now()).cloned();
    let title = match current.game() {
        Some(game) => game.as_str().to_string(),
        None => text!("match-title"),
    };

    rsx! {
        Header { title,
            MenuButton { name: text!("menu"), onclick: move |()| menu.set(true) }
        }
        // Assertive, so that the latest of several quick taps interrupts the earlier ones
        p { class: "spoken-only", aria_live: "assertive", {announcement} }
        if let Some(reason) = refusal() {
            p { role: "alert", {wording::refusal(reason)} }
        }
        div { class: "cards",
            for player in current.players() {
                Card {
                    key: "{player.number().get()}",
                    open: open.clone(),
                    player: player.clone(),
                    merging: merging.clone(),
                    announcement,
                    refusal,
                }
            }
        }
        if menu() {
            MatchMenu {
                id: current.id(),
                title: match_title(current),
                on_close: move |()| menu.set(false),
            }
        }
    }
}

/// Draws the page again once taps no longer merge, which removes the bubble.
fn use_end_of_merge() {
    let open_match = State::get().open_match();
    let end = use_resource(move || {
        let merging = open_match
            .read()
            .as_ref()
            .is_some_and(|open| open.merging(state::now()).is_some());
        async move {
            if merging {
                tokio::time::sleep(Duration::from_millis(MERGE_TIME as u64)).await;
            }
        }
    });
    end.read();
}

#[component]
fn Card(
    open: OpenMatch,
    player: Player,
    merging: Option<Entry>,
    announcement: Signal<String>,
    refusal: Signal<Option<Refusal>>,
) -> Element {
    let mut state = State::get();
    let current = open.current();
    let number_in_match = player.number();
    let name = player_name(&player);
    let total = number(current.total(&player).hundredths());
    let total_width = width(&total);
    let rank = current.rank(&player);
    let entries = current.entries().iter().rev();
    let entries = entries.skip(merging.is_some() as usize);
    let latest: Vec<_> = entries
        .filter(|entry| entry.player() == number_in_match)
        .map(|entry| entry.score())
        .take(LATEST_SCORES)
        .collect();

    let mut tap = {
        let name = name.clone();
        let player = player.clone();
        move |by: Score| {
            let result = state.tap(number_in_match, by);
            refusal.set(result.err());
            if let Some(open) = &*state.open_match().read()
                && result.is_ok()
            {
                let total = open.current().total(&player);
                announcement.set(text!(
                    "total-spoken",
                    player = name,
                    total = number(total.hundredths())
                ));
            }
        }
    };
    let mut tap_minus = tap.clone();
    let one = Score::from_hundredths(100).expect("1 is within the limit");
    let minus_one = Score::from_hundredths(-100).expect("-1 is within the limit");

    rsx! {
        section { class: "card",
            div { class: "strip",
                span { class: "rank", role: "img", aria_label: text!("rank", rank = rank),
                    "{rank}"
                }
                h2 { {name.clone()} }
                if open.last_changed() == Some(number_in_match) {
                    span { class: "last-changed", role: "img", aria_label: text!("last-changed") }
                }
                span { class: "bubble-place",
                    if let Some(entry) = merging && entry.player() == number_in_match {
                        ScoreText { class: "bubble", score: entry.score() }
                    }
                }
            }
            div { class: "count", style: "--width: {total_width}",
                button {
                    aria_label: text!("minus-one", player = name.clone()),
                    onclick: move |_| tap_minus(minus_one),
                    "−"
                }
                strong { {total} }
                button {
                    aria_label: text!("plus-one", player = name.clone()),
                    onclick: move |_| tap(one),
                    "+"
                }
            }
            div { class: "latest",
                if !latest.is_empty() {
                    ul { aria_label: text!("latest-scores", player = name),
                        for score in latest {
                            li {
                                ScoreText { class: "", score }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ScoreText(class: &'static str, score: Score) -> Element {
    let sign = if score < Score::ZERO {
        "negative"
    } else {
        "positive"
    };
    rsx! {
        span { class: "{class} {sign}", {signed(score)} }
    }
}

/// How wide a bold number is, in em. The styles use it to choose where the Total goes.
fn width(number: &str) -> f64 {
    let widths = number.chars().map(|character| match character {
        '0'..='9' | '-' => 0.6,
        _ => 0.3,
    });
    (widths.sum::<f64>() * 10.0).round() / 10.0
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    fn free_scoring() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Player 1", "Alice");
        app.tap("Start");
        app
    }

    /// What the bubble shows, if there is one.
    fn bubble(app: &TestApp) -> Option<String> {
        let html = app.html();
        let (_, rest) = html.split_once("class=\"bubble ")?;
        Some(rest.split_once('>')?.1.split_once('<')?.0.to_string())
    }

    fn announced(app: &TestApp, text: &str) -> bool {
        app.html()
            .contains(&format!("aria-live=\"assertive\">{text}</p>"))
    }

    #[test]
    fn taps_merge_in_the_bubble_for_10_seconds() {
        let mut app = free_scoring();
        app.tap("Alice: plus 1");
        app.wait(9_999);
        app.tap("Alice: plus 1");
        assert_eq!(bubble(&app).as_deref(), Some("+2"));
        app.wait(9_999);
        assert_eq!(bubble(&app).as_deref(), Some("+2"));
        app.wait(1);
        assert_eq!(bubble(&app), None);
        assert!(app.html().contains("<strong>2</strong>"));
    }

    #[test]
    fn each_tap_announces_the_name_and_new_total() {
        let mut app = free_scoring();
        app.tap("Alice: plus 1");
        app.tap("Alice: plus 1");
        assert!(announced(&app, "Alice, 2"));
        app.tap("Player 2: minus 1");
        assert!(announced(&app, "Player 2, -1"));
    }

    #[test]
    fn the_match_is_still_there_after_leaving_the_page() {
        let mut app = free_scoring();
        app.tap("Alice: plus 1");
        app.press_back();
        assert!(app.last_call("keepScreenAwake").ends_with("(false)"));
        app.tap("Alice, Player 2 30 Dec 2026");
        assert!(app.html().contains("<strong>1</strong>"));
        assert!(app.last_call("keepScreenAwake").ends_with("(true)"));
    }

    #[test]
    fn without_an_open_match_the_list_is_shown() {
        assert!(TestApp::at("/match").html().contains("<h1>Matches</h1>"));
    }

    /// With a merging Entry, earlier scores, a shared rank and an unnamed Player.
    pub fn played() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Game", "Carcassonne");
        app.type_into("Player 1", "Alice");
        app.tap("Add a Player");
        app.tap("Start");
        app.tap("Alice: plus 1");
        app.tap("Player 2: minus 1");
        app.wait(10_000);
        app.tap("Player 2: plus 1");
        app.tap("Player 2: plus 1");
        app
    }

    #[test]
    fn scoring_screen() {
        insta::assert_snapshot!(played().html());
    }

    #[test]
    fn scoring_screen_in_french() {
        insta::assert_snapshot!(played().html_in_french());
    }

    #[test]
    fn new_match() {
        insta::assert_snapshot!(TestApp::at("/new").html());
    }
}
