//! Types an amount, without the phone's keyboard.

use dioxus::prelude::*;
use domain::Score;

use crate::i18n::{decimal_separator, text};

/// More would only fit amounts beyond the limit, which the rules explain once it is typed.
const MOST_WHOLE_DIGITS: usize = 7;

/// An amount while it is typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Amount {
    pub negative: bool,
    /// Such as "12.5", always with a point.
    digits: String,
    /// The first key replaces what was there before typing.
    untouched: bool,
}

impl Amount {
    /// An amount to correct.
    pub fn starting_at(score: Score) -> Self {
        let mut amount = Self::empty(score < Score::ZERO);
        amount.set_size(score.hundredths().abs());
        amount.untouched = true;
        amount
    }

    pub fn empty(negative: bool) -> Self {
        Self {
            negative,
            ..Self::default()
        }
    }

    fn press(&mut self, digit: char) {
        self.start_typing();
        let room = match self.digits.split_once('.') {
            Some((_, decimals)) => decimals.len() < 2,
            None => self.digits.len() < MOST_WHOLE_DIGITS,
        };
        if room {
            if self.digits == "0" {
                self.digits.clear();
            }
            self.digits.push(digit);
        }
    }

    fn press_point(&mut self) {
        self.start_typing();
        if !self.digits.contains('.') {
            if self.digits.is_empty() {
                self.digits.push('0');
            }
            self.digits.push('.');
        }
    }

    fn delete(&mut self) {
        self.untouched = false;
        self.digits.pop();
    }

    fn start_typing(&mut self) {
        if std::mem::take(&mut self.untouched) {
            self.digits.clear();
        }
    }

    /// Adds whole points to what is typed.
    pub fn increase(&mut self, points: i64) {
        self.set_size(self.size() + points * 100);
    }

    fn set_size(&mut self, hundredths: i64) {
        let text = format!("{}.{:02}", hundredths / 100, hundredths % 100);
        self.digits = text.trim_end_matches('0').trim_end_matches('.').to_string();
    }

    /// In hundredths, without the sign.
    fn size(&self) -> i64 {
        let (whole, decimals) = self.digits.split_once('.').unwrap_or((&self.digits, ""));
        let digits = format!("{whole}{decimals:0<2}");
        digits.parse().expect("only digits, and few of them")
    }

    pub fn hundredths(&self) -> i64 {
        if self.negative {
            -self.size()
        } else {
            self.size()
        }
    }

    /// As typed, with the sign and the separator of the language.
    pub fn text(&self) -> String {
        let sign = if self.negative { "−" } else { "+" };
        let digits = if self.digits.is_empty() {
            "0"
        } else {
            &self.digits
        };
        format!("{sign}{}", digits.replace('.', &decimal_separator()))
    }
}

/// The keys. The key on the bottom right says `action` and calls `on_done`.
#[component]
pub fn Keypad(
    amount: Signal<Amount>,
    action: String,
    disabled: bool,
    on_done: EventHandler,
) -> Element {
    rsx! {
        div { class: "keypad",
            for digit in '1'..='9' {
                button { key: "{digit}", onclick: move |_| amount.write().press(digit), "{digit}" }
            }
            button { class: "point", onclick: move |_| amount.write().press_point(), {decimal_separator()} }
            button { class: "zero", onclick: move |_| amount.write().press('0'), "0" }
            button {
                class: "delete",
                aria_label: text!("keypad-delete"),
                onclick: move |_| amount.write().delete(),
                "⌫"
            }
            button {
                class: "sign",
                aria_label: text!("keypad-sign"),
                onclick: move |_| {
                    let mut amount = amount.write();
                    amount.negative = !amount.negative;
                },
                "±"
            }
            button { class: "done", disabled, onclick: move |_| on_done.call(()), {action} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(keys: &str) -> Amount {
        let mut amount = Amount::default();
        for key in keys.chars() {
            match key {
                '.' => amount.press_point(),
                '<' => amount.delete(),
                digit => amount.press(digit),
            }
        }
        amount
    }

    #[test]
    fn amounts_have_up_to_2_decimals() {
        assert_eq!(typed("").hundredths(), 0);
        assert_eq!(typed("12").hundredths(), 1_200);
        assert_eq!(typed("12.").hundredths(), 1_200);
        assert_eq!(typed("12.5").hundredths(), 1_250);
        assert_eq!(typed(".05").hundredths(), 5);
        assert_eq!(typed("1.234").hundredths(), 123);
        assert_eq!(typed("1..5").hundredths(), 150);
    }

    #[test]
    fn a_leading_0_is_replaced() {
        assert_eq!(typed("007").digits, "7");
        assert_eq!(typed("0.7").digits, "0.7");
    }

    #[test]
    fn the_last_key_can_be_deleted() {
        assert_eq!(typed("12.5<<").digits, "12");
        assert_eq!(typed("1<<").hundredths(), 0);
    }

    #[test]
    fn typing_replaces_the_amount_to_correct() {
        let score = Score::from_hundredths(-1_250).unwrap();
        let mut amount = Amount::starting_at(score);
        assert_eq!(amount.hundredths(), -1_250);
        amount.press('3');
        amount.press('4');
        assert_eq!(amount.hundredths(), -3_400);

        let mut amount = Amount::starting_at(score);
        amount.delete();
        assert_eq!(amount.digits, "12.");
    }

    #[test]
    fn typing_stops_before_the_number_grows_too_long() {
        assert_eq!(typed("123456789").digits, "1234567");
    }

    #[test]
    fn whole_points_add_up_with_what_is_typed() {
        let mut amount = typed("2.5");
        amount.increase(10);
        amount.increase(20);
        assert_eq!(amount.digits, "32.5");
        assert_eq!(amount.hundredths(), 3_250);
        let mut amount = Amount {
            negative: true,
            ..typed("")
        };
        amount.increase(10);
        assert_eq!(
            (amount.digits.as_str(), amount.hundredths()),
            ("10", -1_000)
        );
    }
}
