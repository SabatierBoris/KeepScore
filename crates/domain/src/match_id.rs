use std::{fmt, str::FromStr};

/// The hidden identity of a Match, written as 32 hexadecimal digits. The caller picks it at random.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MatchId(u128);

impl From<u128> for MatchId {
    fn from(id: u128) -> Self {
        Self(id)
    }
}

impl fmt::Display for MatchId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:032x}", self.0)
    }
}

impl FromStr for MatchId {
    type Err = ();

    /// Only accepts what [`Display`](fmt::Display) writes, so an ID has a single spelling.
    fn from_str(text: &str) -> Result<Self, ()> {
        let id = u128::from_str_radix(text, 16).map(Self).map_err(|_| ())?;
        if id.to_string() == text {
            Ok(id)
        } else {
            Err(())
        }
    }
}
