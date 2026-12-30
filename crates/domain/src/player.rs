use crate::{Refusal, Score};

/// The name of a Game or a Player: trimmed, not empty, and short.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    pub const MAX_CHARACTERS: usize = 30;

    /// The name in `text`, or `None` if it is blank.
    pub fn new(text: &str) -> Result<Option<Self>, Refusal> {
        let text = text.trim();
        if text.chars().count() > Self::MAX_CHARACTERS {
            return Err(Refusal::NameTooLong);
        }
        Ok((!text.is_empty()).then(|| Self(text.to_string())))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A Player's number, given once in a Match and never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerNumber(pub(crate) u32);

impl PlayerNumber {
    pub fn get(self) -> u32 {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Player {
    pub(crate) number: PlayerNumber,
    pub(crate) name: Option<Name>,
    pub(crate) starting_score: Score,
}

impl Player {
    pub fn number(&self) -> PlayerNumber {
        self.number
    }

    /// `None` for an unnamed Player, whom the app shows by number.
    pub fn name(&self) -> Option<&Name> {
        self.name.as_ref()
    }
}
