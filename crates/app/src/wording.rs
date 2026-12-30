//! Texts about a Match that several pages show.

use domain::{Match, Mode, Player, Refusal, Score, Settings, Winner};

use crate::i18n::{number, text};

/// The name of a Player, or "Player 2" without one.
pub fn player_name(player: &Player) -> String {
    match player.name() {
        Some(name) => name.as_str().to_string(),
        None => default_player_name(player.number().get()),
    }
}

pub fn default_player_name(number: u32) -> String {
    text!("player-default-name", number = number)
}

/// The Game, or the Player names without one.
pub fn match_title(current: &Match) -> String {
    match current.game() {
        Some(game) => game.as_str().to_string(),
        None => player_names(current),
    }
}

pub fn player_names(current: &Match) -> String {
    let names: Vec<_> = current.players().iter().map(player_name).collect();
    names.join(", ")
}

/// A score with its sign, such as "+3".
pub fn signed(score: Score) -> String {
    let plus = if score > Score::ZERO { "+" } else { "" };
    format!("{plus}{}", number(score.hundredths()))
}

/// Such as "Alice, 3 this Round".
pub fn spoken_round_score(player: &Player, score: Option<Score>) -> String {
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

/// The rules in one line.
pub fn rules(settings: &Settings) -> String {
    let start = number(settings.starting_score.hundredths());
    let mode = match settings.mode {
        Mode::Free => text!("mode-free"),
        Mode::Rounds => text!("mode-rounds"),
    };
    match settings.winner {
        Winner::Highest => text!("rules-highest", mode = mode, start = start),
        Winner::Lowest => text!("rules-lowest", mode = mode, start = start),
    }
}

pub fn refusal(refusal: Refusal) -> String {
    match refusal {
        Refusal::TooFewPlayers | Refusal::TooManyPlayers => text!(
            "refused-player-count",
            least = Match::MIN_PLAYERS,
            most = Match::MAX_PLAYERS
        ),
        Refusal::NameTooLong => {
            text!("refused-name-length", most = domain::Name::MAX_CHARACTERS)
        }
        Refusal::EmptyRound => text!("refused-empty-round"),
        Refusal::ModeLocked => text!("refused-mode"),
        Refusal::NothingToAdd => text!("refused-zero"),
        Refusal::ScoreBeyondLimit => text!(
            "refused-score",
            least = number(-Score::LIMIT),
            most = number(Score::LIMIT)
        ),
    }
}
