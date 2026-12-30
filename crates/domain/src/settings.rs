use crate::{Name, Score};

/// What the user chooses about a whole Match, and can change while it is in progress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub game: Option<Name>,
    /// It can only change while the Match has no scores.
    pub mode: Mode,
    pub winner: Winner,
    /// Every first Player's, and proposed to those who join later.
    pub starting_score: Score,
}

/// How scores are entered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    /// Entry by Entry, for any Player at any time.
    #[default]
    Free,
    /// Round by Round, for every Player.
    Rounds,
}

/// Which Total wins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Winner {
    #[default]
    Highest,
    Lowest,
}
