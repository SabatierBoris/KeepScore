//! The rules of a Match: everything that decides something, without touching a file or a screen.

mod a_match;
mod colour;
#[cfg(feature = "in-memory")]
pub mod in_memory;
mod match_id;
mod match_storage;
mod number;
mod open_match;
mod player;
mod refusal;
mod restore;
mod round;
mod saver;
mod settings;

pub use a_match::{Entry, HistoryLine, Match, NewMatch, Time};
pub use colour::PlayerColour;
pub use match_id::MatchId;
pub use match_storage::{Listing, MatchStorage, StorageError, Unreadable, UnreadableReason};
pub use number::{Score, Total};
pub use open_match::{MERGE_TIME, OpenMatch};
pub use player::{Name, Player, PlayerNumber};
pub use refusal::Refusal;
pub use restore::{BrokenRule, SavedEntry, SavedMatch, SavedPlayer};
pub use round::Round;
pub use saver::Saver;
pub use settings::{Mode, Settings, Winner};
