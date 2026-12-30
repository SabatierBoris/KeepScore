use std::time::Duration;

use dioxus::prelude::*;
use domain::{Entry, MERGE_TIME, OpenMatch, Player, Refusal, Score};

use crate::{
    components::{Header, MatchMenu, MenuButton},
    i18n::{number, text},
    keypad::{Amount, Keypad},
    navigation::Route,
    platform::use_screen_awake,
    sheet::Sheet,
    state::{self, State},
    wording::{self, match_title, player_name, signed},
};

/// How long − or + is held to type an amount, in milliseconds. As long as Android's long press.
const HOLD_TIME: u64 = 500;

/// The amounts that one tap adds in the popup.
const PRESETS: [i64; 4] = [1, 5, 10, 20];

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
    let mut popup = use_signal(|| None::<Popup>);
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
                    popup,
                }
            }
        }
        if let Some(Popup { player, subtract, opener }) = popup() {
            AmountPopup {
                player,
                subtract,
                opener,
                announcement,
                on_close: move |()| popup.set(None),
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

/// The popup to type an amount for a Player.
#[derive(Clone, PartialEq)]
struct Popup {
    player: Player,
    subtract: bool,
    /// The ID of the button that opened it.
    opener: String,
}

#[component]
fn AmountPopup(
    player: Player,
    subtract: bool,
    opener: String,
    announcement: Signal<String>,
    on_close: EventHandler,
) -> Element {
    let mut state = State::get();
    let mut amount = use_signal(|| Amount::empty(subtract));
    let mut refusal = use_signal(|| None);
    let name = player_name(&player);
    let title = if amount.read().negative {
        text!("popup-subtract", player = name)
    } else {
        text!("popup-add", player = name)
    };

    let done = move |()| {
        let score = Score::from_hundredths(amount.read().hundredths());
        match score.and_then(|score| state.add(player.number(), score)) {
            Ok(()) => {
                announcement.set(spoken_total(state, &player));
                on_close.call(());
            }
            Err(reason) => refusal.set(Some(reason)),
        }
    };

    rsx! {
        Sheet { title, opener, on_close,
            div { class: "popup",
                div {
                    output { {amount.read().text()} }
                    if let Some(reason) = refusal() {
                        p { role: "alert", {wording::refusal(reason)} }
                    }
                    div { class: "presets",
                        for points in PRESETS {
                            button { key: "{points}", onclick: move |_| amount.write().increase(points), "+{points}" }
                        }
                    }
                }
                Keypad {
                    amount,
                    action: text!("ok"),
                    disabled: amount.read().hundredths() == 0,
                    on_done: done,
                }
            }
        }
    }
}

/// What a screen reader says after a change, such as "Alice, 15".
fn spoken_total(state: State, player: &Player) -> String {
    let open_match = state.open_match();
    let open_match = open_match.peek();
    let total = open_match
        .as_ref()
        .map_or(0, |open| open.current().total(player).hundredths());
    text!(
        "total-spoken",
        player = player_name(player),
        total = number(total)
    )
}

#[component]
fn Card(
    open: OpenMatch,
    player: Player,
    merging: Option<Entry>,
    announcement: Signal<String>,
    refusal: Signal<Option<Refusal>>,
    popup: Signal<Option<Popup>>,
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
        let player = player.clone();
        move |points: i64| {
            let score = Score::from_hundredths(points * 100);
            match score.and_then(|score| state.tap(number_in_match, score)) {
                Ok(()) => {
                    refusal.set(None);
                    announcement.set(spoken_total(state, &player));
                }
                Err(reason) => refusal.set(Some(reason)),
            }
        }
    };
    let mut tap_minus = tap.clone();
    let id = |button| format!("{button}-{}", number_in_match.get());
    let opens = |button, subtract| {
        let opened = Popup {
            player: player.clone(),
            subtract,
            opener: id(button),
        };
        move |()| popup.set(Some(opened.clone()))
    };
    let mut add = opens("total", false);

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
                StepButton {
                    id: id("minus"),
                    name: text!("minus-one", player = name.clone()),
                    sign: "−",
                    on_tap: move |()| tap_minus(-1),
                    on_hold: opens("minus", true),
                }
                button {
                    class: "total",
                    id: id("total"),
                    aria_label: text!("total-button", player = name.clone(), total = total),
                    onclick: move |_| add(()),
                    strong { {total.clone()} }
                }
                StepButton {
                    id: id("plus"),
                    name: text!("plus-one", player = name.clone()),
                    sign: "+",
                    on_tap: move |()| tap(1),
                    on_hold: opens("plus", false),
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

/// The − or + of a card, which can be tapped or held.
#[component]
fn StepButton(
    id: String,
    name: String,
    sign: &'static str,
    on_tap: EventHandler,
    on_hold: EventHandler,
) -> Element {
    let mut holding = use_signal(|| None::<dioxus::core::Task>);
    let mut held = use_signal(|| false);
    let mut stop = move || {
        if let Some(task) = holding.take() {
            task.cancel();
        }
    };

    rsx! {
        button {
            class: "step",
            id,
            aria_label: name,
            onpointerdown: move |_| {
                stop();
                held.set(false);
                holding.set(Some(spawn(async move {
                    tokio::time::sleep(Duration::from_millis(HOLD_TIME)).await;
                    held.set(true);
                    on_hold.call(());
                })));
            },
            onpointerup: move |_| stop(),
            // The page scrolls, or the finger slides away
            onpointercancel: move |_| stop(),
            onpointerleave: move |_| stop(),
            // Android's own menu for a long press
            oncontextmenu: |event| event.prevent_default(),
            onclick: move |_| {
                stop();
                // Letting go after holding is not a tap
                if !held.replace(false) {
                    on_tap.call(());
                }
            },
            {sign}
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

    #[test]
    fn holding_minus_or_plus_opens_the_popup_instead_of_scoring() {
        let mut app = free_scoring();
        app.hold("Alice: plus 1");
        assert!(app.html().contains("<h2>Add to Alice</h2>"));
        app.press_back();
        app.hold("Alice: minus 1");
        assert!(app.html().contains("<h2>Subtract from Alice</h2>"));
        app.press_back();
        assert!(app.html().contains("<strong>0</strong>"));

        app.tap("Alice: plus 1");
        assert!(app.html().contains("<strong>1</strong>"));
    }

    #[test]
    fn a_typed_amount_is_added_without_a_bubble() {
        let mut app = free_scoring();
        app.tap("Alice: 0, type an amount");
        for key in ["1", "2", ".", "5", "+10", "+20"] {
            app.tap(key);
        }
        insta::assert_snapshot!(app.html());
        app.tap("OK");
        assert!(app.html().contains("<strong>42.5</strong>"));
        assert!(announced(&app, "Alice, 42.5"));
        assert_eq!(bubble(&app), None);
    }

    #[test]
    fn a_key_switches_between_adding_and_subtracting() {
        let mut app = free_scoring();
        app.tap("Alice: 0, type an amount");
        app.tap("+5");
        app.tap("Switch between adding and subtracting");
        assert!(app.html().contains("<h2>Subtract from Alice</h2>"));
        app.tap("OK");
        assert!(app.html().contains("<strong>-5</strong>"));
    }

    #[test]
    #[should_panic = "\"OK\" is disabled"]
    fn a_typed_0_cannot_be_added() {
        let mut app = free_scoring();
        app.tap("Alice: 0, type an amount");
        app.tap("OK");
    }

    #[test]
    fn an_amount_beyond_the_limit_is_explained() {
        let mut app = free_scoring();
        app.tap("Alice: 0, type an amount");
        for _ in 0..7 {
            app.tap("9");
        }
        app.tap("OK");
        assert!(
            app.html()
                .contains("A score is between -999,999.99 and 999,999.99.")
        );
        assert!(app.html().contains("<strong>0</strong>"));
    }

    #[test]
    fn the_keypad_shows_the_separator_of_the_language() {
        let mut app = free_scoring();
        app.change_languages(&["fr-FR"]);
        app.tap("Alice : 0, saisir un montant");
        app.tap(",");
        app.tap("5");
        assert!(app.html().contains("<output>+0,5</output>"));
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
