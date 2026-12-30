use std::fmt;

use crate::Match;

/// Where Matches are kept. Calls may be slow: only [`Saver`](crate::Saver) saves, in the background.
pub trait MatchStorage: Send + Sync {
    fn list(&self) -> Result<Listing, StorageError>;

    /// Adds or replaces a Match. If it is interrupted, the old version stays.
    fn save(&self, saved: &Match) -> Result<(), StorageError>;

    /// Deletes a Match, readable or not. `name` is its ID, or [`Unreadable::name`].
    fn delete(&self, name: &str) -> Result<(), StorageError>;
}

/// Every stored Match, in no particular order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    pub matches: Vec<Match>,
    pub unreadable: Vec<Unreadable>,
}

/// A stored Match that cannot be opened. The app never deletes or overwrites it by itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// What the storage calls it. It may not be a valid ID.
    pub name: String,
    pub reason: UnreadableReason,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnreadableReason {
    /// Damaged, or against a rule.
    Damaged,
    /// Written by a newer version of the app.
    Newer,
}

/// What went wrong, for the developer. The app only tells the user that it failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageError(pub String);

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::error::Error for StorageError {}
