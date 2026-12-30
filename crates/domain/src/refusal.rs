/// Why the rules refuse an action. The app turns it into a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooFewPlayers,
    TooManyPlayers,
    NameTooLong,
    ScoreBeyondLimit,
    /// A typed 0 would leave an Entry that changes nothing.
    NothingToAdd,
}
