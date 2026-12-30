//! One example per rule of the spec, and properties that hold for every Match.
//! These tests only use what the app can use.

mod corrections;
mod free_scoring;
mod match_list;
mod new_match;
mod ranking;
mod restore;
mod round_scoring;
mod saver;
mod settings;

use domain::{Match, Mode, Name, NewMatch, OpenMatch, PlayerNumber, Score, Settings};

pub const NOW: i64 = 1_798_632_000_000;

/// The ID of every Match in these tests.
pub const ID: u128 = 0x3b;

pub fn name(text: &str) -> Option<Name> {
    Name::new(text).unwrap()
}

pub fn score(points: i64) -> Score {
    Score::from_hundredths(points * 100).unwrap()
}

/// A Match between unnamed Players.
pub fn match_of(players: usize) -> OpenMatch {
    let new = NewMatch {
        settings: Default::default(),
        players: vec![None; players],
    };
    OpenMatch::new(Match::new(ID.into(), new, NOW).unwrap())
}

/// The same in Round scoring.
pub fn match_in_rounds(players: usize) -> OpenMatch {
    let mut open = match_of(players);
    let settings = Settings {
        mode: Mode::Rounds,
        ..Settings::default()
    };
    open.change_settings(settings, NOW).unwrap();
    open
}

/// The number of a Player, counting from 0 in table order.
pub fn player(open: &OpenMatch, index: usize) -> PlayerNumber {
    open.current().players()[index].number()
}

/// Every Total in points, in table order.
pub fn totals(open: &OpenMatch) -> Vec<f64> {
    let current = open.current();
    let totals = current.players().iter().map(|player| current.total(player));
    totals
        .map(|total| total.hundredths() as f64 / 100.0)
        .collect()
}

/// Every Entry in points, oldest first, with its Player's place at the table.
pub fn entries(open: &OpenMatch) -> Vec<(usize, f64)> {
    let place = |number| {
        let players = open.current().players();
        players
            .iter()
            .position(|player| player.number() == number)
            .unwrap()
    };
    let entries = open.current().entries().iter();
    entries
        .map(|entry| {
            (
                place(entry.player()),
                entry.score().hundredths() as f64 / 100.0,
            )
        })
        .collect()
}
