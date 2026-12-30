use std::time::Duration;

use dioxus::prelude::*;
use domain::{Entry, MERGE_TIME, Mode, OpenMatch, Player, PlayerNumber, Refusal, Score};

use crate::{
    announcer::Announcer,
    components::{Header, MatchMenu, MenuButton, UndoButton, use_open_match},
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
    let open_match = use_open_match();
    rsx! {
        if let Some(open) = open_match {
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
    let refusal = use_signal(|| None);
    let mut in_round = use_signal(|| None::<Player>);
    let current = open.current();
    let mode = current.settings().mode;
    let merging = open.merging(state::now()).cloned();
    let title = match current.game() {
        Some(game) => game.as_str().to_string(),
        None => text!("match-title"),
    };

    rsx! {
        Header { title,
            UndoButton {}
            if mode == Mode::Free {
                Link { to: Route::History {}, {text!("history")} }
            }
            MenuButton { name: text!("menu"), onclick: move |()| menu.set(true) }
        }
        if let Some(reason) = refusal() {
            p { role: "alert", {wording::refusal(reason)} }
        }
        if mode == Mode::Rounds {
            h2 { class: "section", {text!("round", number = current.round_number())} }
        }
        div { class: "cards",
            for player in current.players() {
                Card {
                    key: "{player.number().get()}",
                    open: open.clone(),
                    player: player.clone(),
                    merging: merging.clone(),
                    refusal,
                    popup,
                    in_round,
                }
            }
        }
        if mode == Mode::Rounds {
            NextRound { open: open.clone() }
        }
        if let Some(player) = in_round() {
            RoundScore {
                score: current.open_round().score(player.number()),
                player,
                on_close: move |()| in_round.set(None),
            }
        }
        if let Some(Popup { player, subtract, opener }) = popup() {
            AmountPopup {
                player,
                subtract,
                opener,
                zero_counts: mode == Mode::Rounds,
                on_close: move |()| popup.set(None),
            }
        }
        if menu() {
            MatchMenu {
                id: current.id(),
                title: match_title(current),
                on_close: move |()| menu.set(false),
                Link { class: "item", to: Route::MatchSettings {}, {text!("match-settings")} }
            }
        }
    }
}

/// Closes the open Round.
#[component]
fn NextRound(open: OpenMatch) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let current = open.current();
    let number = current.round_number();
    let count = current.open_round().count();
    let players = current.players().len();
    rsx! {
        div { class: "actions bottom",
            button {
                class: "primary next-round",
                disabled: count == 0,
                aria_label: text!("next-round-spoken", count = count, players = players),
                onclick: move |_| {
                    if state.close_round().is_ok() {
                        announcer.say(text!("round-closed", number = number));
                    }
                },
                span { {text!("next-round")} }
                span { "{count}/{players}" }
            }
        }
    }
}

/// The sheet that sets a Player's score in the open Round, or clears it.
#[component]
fn RoundScore(player: Player, score: Option<Score>, on_close: EventHandler) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let amount = use_signal(|| Amount::starting_at(score.unwrap_or(Score::ZERO)));
    let mut refusal = use_signal(|| None);
    let number = player.number();
    let name = player_name(&player);
    let opener = format!("bubble-{}", number.get());

    let mut set = move |score| {
        state.set_in_round(number, score);
        announcer.say(spoken_change(state, &player));
        on_close.call(());
    };
    let mut clear = set.clone();

    rsx! {
        Sheet { title: text!("round-score-title", player = name), opener, on_close,
            div { class: "popup",
                div {
                    output { aria_live: "polite", {amount.read().text()} }
                    if let Some(reason) = refusal() {
                        p { role: "alert", {wording::refusal(reason)} }
                    }
                    button { class: "outlined", onclick: move |_| clear(None), {text!("no-score")} }
                }
                Keypad {
                    amount,
                    action: text!("ok"),
                    disabled: false,
                    on_done: move |()| match Score::from_hundredths(amount.read().hundredths()) {
                        Ok(score) => set(Some(score)),
                        Err(reason) => refusal.set(Some(reason)),
                    },
                }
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
    /// In a Round, 0 is a score.
    zero_counts: bool,
    on_close: EventHandler,
) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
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
                announcer.say(spoken_change(state, &player));
                on_close.call(());
            }
            Err(reason) => refusal.set(Some(reason)),
        }
    };

    rsx! {
        Sheet { title, opener, on_close,
            div { class: "popup",
                div {
                    output { aria_live: "polite", {amount.read().text()} }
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
                    disabled: !zero_counts && amount.read().hundredths() == 0,
                    on_done: done,
                }
            }
        }
    }
}

/// What a screen reader says after a change, such as "Alice, 15" or "Alice, 3 this Round".
fn spoken_change(state: State, player: &Player) -> String {
    let open_match = state.open_match();
    let open_match = open_match.peek();
    let Some(open) = open_match.as_ref() else {
        return String::new();
    };
    let current = open.current();
    if current.settings().mode == Mode::Rounds {
        return spoken_round_score(player, current.open_round().score(player.number()));
    }
    let total = current.total(player).hundredths();
    text!(
        "total-spoken",
        player = player_name(player),
        total = number(total)
    )
}

fn spoken_round_score(player: &Player, score: Option<Score>) -> String {
    let player = player_name(player);
    match score {
        Some(score) => text!(
            "round-score-spoken",
            player = player,
            score = number(score.hundredths())
        ),
        None => text!("round-no-score-spoken", player = player),
    }
}

#[component]
fn Card(
    open: OpenMatch,
    player: Player,
    merging: Option<Entry>,
    refusal: Signal<Option<Refusal>>,
    popup: Signal<Option<Popup>>,
    /// The Player whose score in the open Round is being set.
    in_round: Signal<Option<Player>>,
) -> Element {
    let mut state = State::get();
    let mut announcer = Announcer::get();
    let current = open.current();
    let number_in_match = player.number();
    let mode = current.settings().mode;
    let round_score = current.open_round().score(number_in_match);
    let name = player_name(&player);
    let total = number(current.total(&player).hundredths());
    let total_width = width(&total);
    let rank = current.rank(&player);
    let latest = latest_scores(current, number_in_match, merging.is_some());
    let latest_label = if latest.is_empty() {
        text!("latest-scores-none", player = name)
    } else {
        let scores: Vec<_> = latest.iter().map(|score| or_dash(*score)).collect();
        text!("latest-scores", player = name, scores = scores.join(", "))
    };

    let mut tap = {
        let player = player.clone();
        move |points: i64| {
            let score = Score::from_hundredths(points * 100);
            match score.and_then(|score| state.tap(number_in_match, score)) {
                Ok(()) => {
                    refusal.set(None);
                    announcer.say(spoken_change(state, &player));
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
                    if mode == Mode::Rounds {
                        button {
                            class: "round-score",
                            id: id("bubble"),
                            aria_label: text!("round-score-button", spoken = spoken_round_score(&player, round_score)),
                            onclick: {
                                let player = player.clone();
                                move |_| in_round.set(Some(player.clone()))
                            },
                            ScoreText { class: "bubble", score: round_score }
                        }
                    }
                    if let Some(entry) = merging && entry.player() == number_in_match {
                        ScoreText { class: "bubble", score: Some(entry.score()) }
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
            if mode == Mode::Free {
                Link { class: "latest", to: Route::History {}, aria_label: latest_label,
                    LatestScores { latest }
                }
            } else {
                div { class: "latest",
                    LatestScores { latest }
                }
            }
        }
    }
}

/// A Player's counted scores, newest first. In Round scoring, `None` for a Round without one.
fn latest_scores(
    current: &domain::Match,
    player: PlayerNumber,
    merging: bool,
) -> Vec<Option<Score>> {
    let entries = current.entries().iter().rev().skip(merging as usize);
    let entries = entries
        .filter(|entry| entry.player() == player)
        .map(|entry| Some(entry.score()));
    let rounds = current.rounds().iter().rev();
    let rounds = rounds.map(|round| round.score(player));
    entries.chain(rounds).take(LATEST_SCORES).collect()
}

fn or_dash(score: Option<Score>) -> String {
    score.map_or("–".to_string(), signed)
}

#[component]
fn LatestScores(latest: Vec<Option<Score>>) -> Element {
    rsx! {
        for score in latest {
            ScoreText { class: "", score }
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
fn ScoreText(class: &'static str, score: Option<Score>) -> Element {
    let sign = match score {
        None => "none",
        Some(score) if score < Score::ZERO => "negative",
        Some(_) => "positive",
    };
    rsx! {
        span { class: "{class} {sign}", {or_dash(score)} }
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
        assert!(
            app.html()
                .contains("<output aria-live=\"polite\">+0,5</output>")
        );
    }

    /// Alice has 5 in a closed Round, then 3 in the open one.
    fn round_scoring() -> TestApp {
        let mut app = TestApp::at("/new");
        app.type_into("Player 1", "Alice");
        app.tap("Free scoring, highest Total wins, starts at 0 Change");
        app.tap("Round scoring");
        app.tap("OK");
        app.tap("Start");
        app.tap("Alice: 0, type an amount");
        app.tap("+5");
        app.tap("OK");
        assert!(
            app.html().contains("<strong>0</strong>"),
            "it does not count yet"
        );
        app.tap(NEXT_ROUND);
        assert!(app.html().contains("<strong>5</strong>"));
        app.tap("Alice: plus 1");
        app.hold("Alice: plus 1");
        app.tap("2");
        app.tap("OK");
        app
    }

    #[test]
    fn a_round_counts_once_closed() {
        let app = round_scoring();
        assert!(announced(&app, "Alice, 3 this Round"));
        insta::assert_snapshot!(app.html());
        insta::assert_snapshot!(app.html_in_french());
    }

    const NEXT_ROUND: &str = "Next round, 1 of 2 Players have a score";

    #[test]
    fn closing_a_round_is_announced_and_can_be_undone() {
        let mut app = round_scoring();
        app.tap(NEXT_ROUND);
        assert!(announced(&app, "Round 2 closed"));
        assert!(app.html().contains("Round 3"));
        app.tap("Undo");
        assert!(app.html().contains("Alice, 3 this Round. Change it"));
    }

    #[test]
    fn a_score_in_the_open_round_is_set_to_0_then_cleared() {
        let mut app = round_scoring();
        app.tap("Alice, 3 this Round. Change it");
        insta::assert_snapshot!(app.html());
        app.tap("0");
        app.tap("OK");
        assert!(announced(&app, "Alice, 0 this Round"));

        app.tap("Alice, 0 this Round. Change it");
        app.tap("No score");
        assert!(announced(&app, "Alice, no score this Round"));
        assert!(app.html().contains("0/2"));
    }

    #[test]
    #[should_panic = "is disabled"]
    fn a_round_without_a_score_cannot_be_closed() {
        let mut app = round_scoring();
        app.tap(NEXT_ROUND);
        app.tap("Next round, 0 of 2 Players have a score");
    }

    #[test]
    fn the_open_round_is_saved_and_the_list_shows_its_number() {
        let mut app = round_scoring().restart();
        assert!(app.html().contains("Alice, 3 this Round. Change it"));
        app.press_back();
        app.tap("Alice, Player 2 Round 2 30 Dec 2026");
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
