/// Why the rules refuse an action. The app turns it into a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    TooFewPlayers,
    TooManyPlayers,
    NameTooLong,
    ScoreBeyondLimit,
}
