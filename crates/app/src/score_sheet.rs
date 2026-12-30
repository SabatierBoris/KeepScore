//! The sheets that set a score, unlike the popup that adds an amount.

use dioxus::prelude::*;
use domain::Score;

use crate::{
    i18n::text,
    keypad::{Amount, Keypad},
    sheet::Sheet,
    wording,
};

/// Replaces a score.
#[component]
pub fn ScoreSheet(
    title: String,
    score: Score,
    /// See [`Sheet`].
    opener: Option<String>,
    on_change: EventHandler<Score>,
    on_close: EventHandler,
    children: Element,
) -> Element {
    let amount = use_signal(|| Amount::starting_at(score));
    let mut refusal = use_signal(|| None);
    rsx! {
        Sheet { title, opener, on_close,
            div { class: "popup",
                div {
                    output { aria_live: "polite", {amount.read().text()} }
                    if let Some(reason) = refusal() {
                        p { role: "alert", {wording::refusal(reason)} }
                    }
                    {children}
                }
                Keypad {
                    amount,
                    action: text!("ok"),
                    disabled: false,
                    on_done: move |()| match Score::from_hundredths(amount.read().hundredths()) {
                        Ok(score) => {
                            on_change.call(score);
                            on_close.call(());
                        }
                        Err(reason) => refusal.set(Some(reason)),
                    },
                }
            }
        }
    }
}

/// Replaces a Player's score in a Round, or clears it.
#[component]
pub fn RoundScoreSheet(
    title: String,
    score: Option<Score>,
    opener: Option<String>,
    on_change: EventHandler<Option<Score>>,
    on_close: EventHandler,
) -> Element {
    rsx! {
        ScoreSheet {
            title,
            score: score.unwrap_or(Score::ZERO),
            opener,
            on_change: move |score| on_change.call(Some(score)),
            on_close,
            button {
                class: "outlined",
                onclick: move |_| {
                    on_change.call(None);
                    on_close.call(());
                },
                {text!("no-score")}
            }
        }
    }
}
