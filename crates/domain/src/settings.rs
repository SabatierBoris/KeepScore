use crate::{Name, Score};

/// What the user chooses about a whole Match, and can change while it is in progress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub game: Option<Name>,
    pub winner: Winner,
    /// Every first Player's, and proposed to those who join later.
    pub starting_score: Score,
}

/// Which Total wins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Winner {
    #[default]
    Highest,
    Lowest,
}
