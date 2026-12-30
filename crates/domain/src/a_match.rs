use std::{cmp::Reverse, collections::BTreeMap};

use crate::{MatchId, Name, Player, PlayerNumber, Refusal, Score, Settings, Total, Winner};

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

/// An Entry, and what it led to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryLine {
    /// Among [`Match::entries`].
    pub place: usize,
    pub entry: Entry,
    /// The Player's Total just after it.
    pub total: Total,
}

/// What a new Match is made of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewMatch {
    pub settings: Settings,
    /// The Players in table order, `None` for one without a name.
    pub players: Vec<Option<Name>>,
}

/// One played session, always within the rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    pub(crate) id: MatchId,
    pub(crate) settings: Settings,
    pub(crate) players: Vec<Player>,
    /// The number of the next Player to join: one more than the highest ever given.
    pub(crate) next_number: u32,
    pub(crate) entries: Vec<Entry>,
    pub(crate) created_at: Time,
    pub(crate) changed_at: Time,
}

impl Match {
    pub const MIN_PLAYERS: usize = 2;
    pub const MAX_PLAYERS: usize = 16;

    pub fn new(id: MatchId, new: NewMatch, now: Time) -> Result<Self, Refusal> {
        if new.players.len() < Self::MIN_PLAYERS {
            return Err(Refusal::TooFewPlayers);
        }
        if new.players.len() > Self::MAX_PLAYERS {
            return Err(Refusal::TooManyPlayers);
        }
        let next_number = new.players.len() as u32 + 1;
        let players = (1..)
            .zip(new.players)
            .map(|(number, name)| Player {
                number: PlayerNumber(number),
                name,
                starting_score: new.settings.starting_score,
            })
            .collect();
        Ok(Self {
            id,
            settings: new.settings,
            players,
            next_number,
            entries: vec![],
            created_at: now,
            changed_at: now,
        })
    }

    pub fn id(&self) -> MatchId {
        self.id
    }

    pub fn changed_at(&self) -> Time {
        self.changed_at
    }

    pub fn game(&self) -> Option<&Name> {
        self.settings.game.as_ref()
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// Puts Matches in the order of the Match list: the last changed first.
    pub fn sort_for_list(matches: &mut [Self]) {
        matches.sort_by_key(|listed| Reverse(listed.changed_at));
    }

    /// The Players in the order in which they were added.
    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// The Entries, oldest first.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Every Entry, newest first.
    pub fn history(&self) -> Vec<HistoryLine> {
        let mut totals: BTreeMap<_, _> = self
            .players
            .iter()
            .map(|player| (player.number, player.starting_score.hundredths()))
            .collect();
        let lines = self.entries.iter().enumerate().map(|(place, entry)| {
            let total = totals.entry(entry.player).or_default();
            *total += entry.score.hundredths();
            HistoryLine {
                place,
                entry: entry.clone(),
                total: Total(*total),
            }
        });
        let mut lines: Vec<_> = lines.collect();
        lines.reverse();
        lines
    }

    pub fn player(&self, number: PlayerNumber) -> Option<&Player> {
        self.players.iter().find(|player| player.number == number)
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
        let better = |other: &&Player| match self.settings.winner {
            Winner::Highest => self.total(other) > total,
            Winner::Lowest => self.total(other) < total,
        };
        1 + self.players.iter().filter(better).count()
    }
}
