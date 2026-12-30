//! The format of a Match in a file. Its types are separate from the Match's, so that one can
//! change without the other.

use domain::{Match, MatchId, Mode, SavedEntry, SavedMatch, SavedPlayer, UnreadableReason, Winner};
use serde::{Deserialize, Serialize};

use crate::envelope;

/// To increase with every change to the format, once a version of the app is released.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MatchContent {
    id: String,
    game: Option<String>,
    mode: ModeContent,
    winner: WinnerContent,
    /// Proposed to the Players who join later.
    starting_score: Decimal,
    /// In milliseconds since 1970, like every time.
    created_at: i64,
    changed_at: i64,
    next_player_number: u32,
    players: Vec<PlayerContent>,
    entries: Vec<EntryContent>,
    rounds: Vec<Vec<EntryContent>>,
    open_round: Vec<EntryContent>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerContent {
    number: u32,
    name: Option<String>,
    starting_score: Decimal,
}

/// A Player's score, in an Entry or in a Round.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryContent {
    player: u32,
    score: Decimal,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ModeContent {
    FreeScoring,
    RoundScoring,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum WinnerContent {
    HighestTotal,
    LowestTotal,
}

/// A number of hundredths, written as a decimal number such as `12.5`.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(into = "f64", try_from = "f64")]
struct Decimal(i64);

impl From<Decimal> for f64 {
    /// Exact, as the shortest text for the nearest `f64` is the decimal number itself.
    fn from(decimal: Decimal) -> Self {
        decimal.0 as f64 / 100.0
    }
}

impl TryFrom<f64> for Decimal {
    type Error = &'static str;

    fn try_from(number: f64) -> Result<Self, Self::Error> {
        let decimal = Self((number * 100.0).round() as i64);
        if f64::from(decimal) == number {
            Ok(decimal)
        } else {
            Err("more than 2 decimal places")
        }
    }
}

pub fn write(saved: &Match) -> serde_json::Result<Vec<u8>> {
    let saved = saved.to_saved();
    let players = saved.players.into_iter().map(|player| PlayerContent {
        number: player.number,
        name: player.name,
        starting_score: Decimal(player.starting_score),
    });
    let content = MatchContent {
        id: saved.id.to_string(),
        game: saved.game,
        mode: match saved.mode {
            Mode::Free => ModeContent::FreeScoring,
            Mode::Rounds => ModeContent::RoundScoring,
        },
        winner: match saved.winner {
            Winner::Highest => WinnerContent::HighestTotal,
            Winner::Lowest => WinnerContent::LowestTotal,
        },
        starting_score: Decimal(saved.starting_score),
        created_at: saved.created_at,
        changed_at: saved.changed_at,
        next_player_number: saved.next_number,
        players: players.collect(),
        entries: write_scores(saved.entries),
        rounds: saved.rounds.into_iter().map(write_scores).collect(),
        open_round: write_scores(saved.open_round),
    };
    envelope::write(VERSION, &content)
}

pub fn read(file: &[u8]) -> Result<Match, UnreadableReason> {
    let content: MatchContent = envelope::read(VERSION, file)?;
    let id: MatchId = content.id.parse().map_err(|()| UnreadableReason::Damaged)?;
    let players = content.players.into_iter().map(|player| SavedPlayer {
        number: player.number,
        name: player.name,
        starting_score: player.starting_score.0,
    });
    Match::restore(SavedMatch {
        id,
        game: content.game,
        mode: match content.mode {
            ModeContent::FreeScoring => Mode::Free,
            ModeContent::RoundScoring => Mode::Rounds,
        },
        winner: match content.winner {
            WinnerContent::HighestTotal => Winner::Highest,
            WinnerContent::LowestTotal => Winner::Lowest,
        },
        starting_score: content.starting_score.0,
        players: players.collect(),
        next_number: content.next_player_number,
        entries: read_scores(content.entries),
        rounds: content.rounds.into_iter().map(read_scores).collect(),
        open_round: read_scores(content.open_round),
        created_at: content.created_at,
        changed_at: content.changed_at,
    })
    .map_err(|_| UnreadableReason::Damaged)
}

fn write_scores(saved: Vec<SavedEntry>) -> Vec<EntryContent> {
    let scores = saved.into_iter().map(|entry| EntryContent {
        player: entry.player,
        score: Decimal(entry.score),
    });
    scores.collect()
}

fn read_scores(content: Vec<EntryContent>) -> Vec<SavedEntry> {
    let scores = content.into_iter().map(|entry| SavedEntry {
        player: entry.player,
        score: entry.score.0,
    });
    scores.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scores_keep_their_exact_value() {
        // A prime step reaches every ending without trying all 200 million values
        for hundredths in (-99_999_999..=99_999_999).step_by(1_009) {
            let text = serde_json::to_string(&Decimal(hundredths)).unwrap();
            let read: Decimal = serde_json::from_str(&text).unwrap();
            assert_eq!(read.0, hundredths, "{text}");
        }
    }

    #[test]
    fn a_third_decimal_place_is_refused() {
        assert!(serde_json::from_str::<Decimal>("0.125").is_err());
    }
}
