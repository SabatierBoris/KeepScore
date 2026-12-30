//! The rules of a Match: everything that decides something, without touching a file or a screen.

mod a_match;
mod colour;
mod number;
mod open_match;
mod player;
mod refusal;

pub use a_match::{Entry, Match, NewMatch, Time};
pub use colour::PlayerColour;
pub use number::{Score, Total};
pub use open_match::{MERGE_TIME, OpenMatch};
pub use player::{Name, Player, PlayerNumber};
pub use refusal::Refusal;
