use crate::Refusal;

/// One score or Starting score: an exact number of hundredths, within the limit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score(i64);

impl Score {
    /// 999,999.99, both above and below zero.
    pub const LIMIT: i64 = 99_999_999;
    pub const ZERO: Self = Self(0);

    pub fn from_hundredths(hundredths: i64) -> Result<Self, Refusal> {
        if (-Self::LIMIT..=Self::LIMIT).contains(&hundredths) {
            Ok(Self(hundredths))
        } else {
            Err(Refusal::ScoreBeyondLimit)
        }
    }

    pub fn hundredths(self) -> i64 {
        self.0
    }

    pub fn plus(self, other: Self) -> Result<Self, Refusal> {
        Self::from_hundredths(self.0 + other.0)
    }
}

/// A Total, in hundredths. It has no limit of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Total(pub(crate) i64);

impl Total {
    pub fn hundredths(self) -> i64 {
        self.0
    }
}
