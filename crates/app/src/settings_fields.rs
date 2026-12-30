//! The fields for what the user chooses about a Match, in the form and in its settings.

use dioxus::prelude::*;
use domain::{Score, Settings, Winner};

use crate::{
    i18n::{number, text},
    keypad::{Amount, Keypad},
    sheet::Sheet,
    wording,
};

/// Which Total wins, and the Starting score.
#[component]
pub fn RulesFields(settings: Settings, on_change: EventHandler<Settings>) -> Element {
    let choose = |winner| {
        let changed = Settings {
            winner,
            ..settings.clone()
        };
        move |()| on_change.call(changed.clone())
    };
    rsx! {
        Choices { label: text!("winner"),
            Choice {
                text: text!("winner-highest"),
                chosen: settings.winner == Winner::Highest,
                on_choose: choose(Winner::Highest),
            }
            Choice {
                text: text!("winner-lowest"),
                chosen: settings.winner == Winner::Lowest,
                on_choose: choose(Winner::Lowest),
            }
        }
        ScoreField {
            label: text!("starting-score"),
            score: settings.starting_score,
            on_change: move |starting_score| {
                on_change.call(Settings { starting_score, ..settings.clone() })
            },
        }
    }
}

/// A few [`Choice`]s, of which one is chosen.
#[component]
pub fn Choices(label: String, children: Element) -> Element {
    rsx! {
        div { role: "radiogroup", aria_label: label.clone(),
            p { class: "label", {label.clone()} }
            div { class: "choices", {children} }
        }
    }
}

#[component]
pub fn Choice(text: String, chosen: bool, on_choose: EventHandler) -> Element {
    rsx! {
        button {
            role: "radio",
            aria_checked: if chosen { "true" } else { "false" },
            onclick: move |_| on_choose.call(()),
            {text}
        }
    }
}

/// A score to type with our own keypad, as the phone's keyboard may not have a minus sign.
#[component]
pub fn ScoreField(label: String, score: Score, on_change: EventHandler<Score>) -> Element {
    let mut typing = use_signal(|| false);
    rsx! {
        button { class: "score-field", onclick: move |_| typing.set(true),
            span { class: "label", {label.clone()} }
            strong { {number(score.hundredths())} }
        }
        if typing() {
            ScoreSheet {
                title: label,
                score,
                on_change,
                on_close: move |()| typing.set(false),
            }
        }
    }
}

#[component]
fn ScoreSheet(
    title: String,
    score: Score,
    on_change: EventHandler<Score>,
    on_close: EventHandler,
) -> Element {
    let amount = use_signal(|| Amount::starting_at(score));
    let mut refusal = use_signal(|| None);
    rsx! {
        Sheet { title, on_close,
            div { class: "popup",
                div {
                    output { aria_live: "polite", {amount.read().text()} }
                    if let Some(reason) = refusal() {
                        p { role: "alert", {wording::refusal(reason)} }
                    }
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
