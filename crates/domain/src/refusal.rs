/// Why the rules refuse an action. The app turns it into a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooFewPlayers,
    TooManyPlayers,
    NameTooLong,
    ScoreBeyondLimit,
    /// A typed 0 would leave an Entry that changes nothing.
    NothingToAdd,
    /// A Round without a score cannot be closed.
    EmptyRound,
    /// The Match already has scores, so its mode cannot change.
    ModeLocked,
}
