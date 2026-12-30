/// A Player colour. What each looks like is up to the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerColour {
    Red,
    Blue,
    Green,
    Yellow,
    Black,
    White,
    Orange,
    Purple,
    Pink,
    Brown,
    Grey,
    Turquoise,
}

impl PlayerColour {
    /// Every colour, in the order in which they are offered.
    pub const ALL: [Self; 12] = [
        Self::Red,
        Self::Blue,
        Self::Green,
        Self::Yellow,
        Self::Black,
        Self::White,
        Self::Orange,
        Self::Purple,
        Self::Pink,
        Self::Brown,
        Self::Grey,
        Self::Turquoise,
    ];
}
