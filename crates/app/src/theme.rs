//! Colours, the same for a Player in light and dark mode.

use domain::PlayerColour;

use crate::i18n::text;

pub const STYLE: &str = include_str!("style.css");

/// The background of a Player colour, and the text that is readable on it.
fn shades(colour: PlayerColour) -> (&'static str, &'static str) {
    match colour {
        PlayerColour::Red => ("#c62828", "#ffffff"),
        PlayerColour::Blue => ("#1565c0", "#ffffff"),
        PlayerColour::Green => ("#2e7d32", "#ffffff"),
        PlayerColour::Yellow => ("#f9c80e", "#000000"),
        PlayerColour::Black => ("#1b1b1b", "#ffffff"),
        PlayerColour::White => ("#ffffff", "#000000"),
        PlayerColour::Orange => ("#ef6c00", "#000000"),
        PlayerColour::Purple => ("#6a3fa0", "#ffffff"),
        PlayerColour::Pink => ("#f48fb1", "#000000"),
        PlayerColour::Brown => ("#6d4c41", "#ffffff"),
        PlayerColour::Grey => ("#9e9e9e", "#000000"),
        PlayerColour::Turquoise => ("#26c6da", "#000000"),
    }
}

/// The inline style of anything filled with a Player colour.
#[allow(dead_code, reason = "first used when Players get colours")]
pub fn fill(colour: PlayerColour) -> String {
    let (background, text) = shades(colour);
    format!("background: {background}; color: {text}")
}

#[allow(dead_code, reason = "first used when Players get colours")]
pub fn colour_name(colour: PlayerColour) -> String {
    match colour {
        PlayerColour::Red => text!("colour-red"),
        PlayerColour::Blue => text!("colour-blue"),
        PlayerColour::Green => text!("colour-green"),
        PlayerColour::Yellow => text!("colour-yellow"),
        PlayerColour::Black => text!("colour-black"),
        PlayerColour::White => text!("colour-white"),
        PlayerColour::Orange => text!("colour-orange"),
        PlayerColour::Purple => text!("colour-purple"),
        PlayerColour::Pink => text!("colour-pink"),
        PlayerColour::Brown => text!("colour-brown"),
        PlayerColour::Grey => text!("colour-grey"),
        PlayerColour::Turquoise => text!("colour-turquoise"),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    /// The variables of style.css, in light then dark mode.
    fn themes() -> [HashMap<&'static str, &'static str>; 2] {
        let mut blocks = STYLE.split(":root {").skip(1).map(|block| {
            let block = block.split('}').next().unwrap();
            block
                .lines()
                .filter_map(|line| line.trim().strip_prefix("--")?.split_once(": "))
                .map(|(name, value)| (name, value.trim_end_matches(';')))
                .collect::<HashMap<_, _>>()
        });
        let light = blocks.next().unwrap();
        let mut dark = light.clone();
        dark.extend(blocks.next().unwrap());
        [light, dark]
    }

    /// WCAG 2 contrast ratio of two #rrggbb colours.
    fn contrast(one: &str, other: &str) -> f64 {
        let luminance = |colour: &str| {
            let channel = |index: usize| {
                let value = u8::from_str_radix(&colour[1 + 2 * index..3 + 2 * index], 16).unwrap();
                let value = f64::from(value) / 255.0;
                if value <= 0.04045 {
                    value / 12.92
                } else {
                    ((value + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2)
        };
        let (one, other) = (luminance(one), luminance(other));
        (one.max(other) + 0.05) / (one.min(other) + 0.05)
    }

    #[test]
    fn contrast_matches_known_ratios() {
        assert!((contrast("#000000", "#ffffff") - 21.0).abs() < 0.01);
        assert!((contrast("#777777", "#ffffff") - 4.48).abs() < 0.01);
    }

    #[test]
    fn text_has_a_contrast_of_at_least_4_5() {
        for theme in themes() {
            for (text, background) in [
                ("text", "background"),
                ("text", "soft"),
                ("text", "selected"),
                ("dim", "background"),
                ("dim", "soft"),
                ("accent", "background"),
                ("accent", "soft"),
                ("on-accent", "accent"),
                ("positive", "background"),
                ("negative", "background"),
                ("warning", "background"),
                ("on-warning", "warning"),
            ] {
                let ratio = contrast(theme[text], theme[background]);
                assert!(ratio >= 4.5, "--{text} on --{background}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn outlines_have_a_contrast_of_at_least_3() {
        for theme in themes() {
            for background in ["background", "soft"] {
                let ratio = contrast(theme["outline"], theme[background]);
                assert!(ratio >= 3.0, "--outline on --{background}: {ratio:.2}");
            }
        }
    }

    #[test]
    fn text_on_player_colours_has_a_contrast_of_at_least_4_5() {
        for colour in PlayerColour::ALL {
            let (background, text) = shades(colour);
            let ratio = contrast(text, background);
            assert!(ratio >= 4.5, "{colour:?}: {ratio:.2}");
        }
    }

    #[test]
    fn the_system_bars_have_the_same_background() {
        let activity = include_str!("../android/MainActivity.kt");
        for theme in themes() {
            let background = theme["background"].trim_start_matches('#');
            assert!(
                activity.contains(&format!("0xFF{background}")),
                "{background}"
            );
        }
    }

    #[test]
    fn nothing_moves() {
        assert!(!STYLE.contains("animation") && !STYLE.contains("transition"));
    }
}
