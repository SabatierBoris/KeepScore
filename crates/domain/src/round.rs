use std::collections::BTreeMap;

use crate::{PlayerNumber, Score};

/// At most one score per Player. A Player without one differs from a Player with 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Round {
    pub(crate) scores: BTreeMap<PlayerNumber, Score>,
}

impl Round {
    pub fn score(&self, player: PlayerNumber) -> Option<Score> {
        self.scores.get(&player).copied()
    }

    /// How many Players have a score.
    pub fn count(&self) -> usize {
        self.scores.len()
    }
}
