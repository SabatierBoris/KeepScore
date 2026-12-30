use crate::{Name, Player, PlayerNumber, Refusal, Score, Total};

/// A time in milliseconds since 1970. The caller passes it in, so that tests need not wait.
pub type Time = i64;

/// One change to one Player's Total in Free scoring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub(crate) player: PlayerNumber,
    pub(crate) score: Score,
}

impl Entry {
    pub fn player(&self) -> PlayerNumber {
        self.player
    }

    pub fn score(&self) -> Score {
        self.score
    }
}

/// What a new Match is made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewMatch {
    pub game: Option<Name>,
    /// The Players in table order, `None` for one without a name.
    pub players: Vec<Option<Name>>,
}

/// One played session, always within the rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub(crate) game: Option<Name>,
    pub(crate) players: Vec<Player>,
    pub(crate) entries: Vec<Entry>,
    pub(crate) changed_at: Time,
}

impl Match {
    pub const MIN_PLAYERS: usize = 2;
    pub const MAX_PLAYERS: usize = 16;

    pub fn new(new: NewMatch, now: Time) -> Result<Self, Refusal> {
        if new.players.len() < Self::MIN_PLAYERS {
            return Err(Refusal::TooFewPlayers);
        }
        if new.players.len() > Self::MAX_PLAYERS {
            return Err(Refusal::TooManyPlayers);
        }
        let players = (1..)
            .zip(new.players)
            .map(|(number, name)| Player {
                number: PlayerNumber(number),
                name,
                starting_score: Score::ZERO,
            })
            .collect();
        Ok(Self {
            game: new.game,
            players,
            entries: vec![],
            changed_at: now,
        })
    }

    pub fn game(&self) -> Option<&Name> {
        self.game.as_ref()
    }

    /// The Players in the order in which they were added.
    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// The Entries, oldest first.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The Starting score plus every counted score.
    pub fn total(&self, player: &Player) -> Total {
        let scores = self
            .entries
            .iter()
            .filter(|entry| entry.player == player.number);
        Total(
            player.starting_score.hundredths()
                + scores.map(|entry| entry.score.hundredths()).sum::<i64>(),
        )
    }

    /// 1 for the best Total. Equal Totals share a rank, as in 1, 1, 3.
    pub fn rank(&self, player: &Player) -> usize {
        let total = self.total(player);
        1 + self
            .players
            .iter()
            .filter(|other| self.total(other) > total)
            .count()
    }
}
