use crate::{Entry, Match, PlayerNumber, Refusal, Score, Time};

/// How long after a tap the next one still changes the same Entry.
pub const MERGE_TIME: Time = 10_000;

/// The Match being played: the Match itself, and what is forgotten when the app closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMatch {
    current: Match,
    /// When the last Entry was last tapped, while taps can still merge into it.
    merging_since: Option<Time>,
    last_changed: Option<PlayerNumber>,
}

impl OpenMatch {
    pub fn new(current: Match) -> Self {
        Self {
            current,
            merging_since: None,
            last_changed: None,
        }
    }

    pub fn current(&self) -> &Match {
        &self.current
    }

    /// The last Player whose score changed.
    pub fn last_changed(&self) -> Option<PlayerNumber> {
        self.last_changed
    }

    /// The Entry that a tap for the same Player would change.
    pub fn merging(&self, now: Time) -> Option<&Entry> {
        let since = self.merging_since?;
        if (since..since + MERGE_TIME).contains(&now) {
            self.current.entries.last()
        } else {
            None
        }
    }

    /// Adds `by` to a Player's Total. Taps in quick succession merge into one Entry.
    pub fn tap(&mut self, player: PlayerNumber, by: Score, now: Time) -> Result<(), Refusal> {
        if by == Score::ZERO {
            return Ok(());
        }
        let merging = self
            .merging(now)
            .filter(|entry| entry.player == player)
            .is_some();
        if merging {
            let entries = &mut self.current.entries;
            let entry = entries
                .last_mut()
                .expect("the merging Entry is the last one");
            entry.score = entry.score.plus(by)?;
            if entry.score == Score::ZERO {
                entries.pop();
                self.merging_since = None;
            } else {
                self.merging_since = Some(now);
            }
        } else {
            self.current.entries.push(Entry { player, score: by });
            self.merging_since = Some(now);
        }
        self.last_changed = Some(player);
        self.current.changed_at = now;
        Ok(())
    }

    /// Adds a typed amount to a Player's Total. It is always an Entry of its own.
    pub fn add(&mut self, player: PlayerNumber, score: Score, now: Time) -> Result<(), Refusal> {
        if score == Score::ZERO {
            return Err(Refusal::NothingToAdd);
        }
        self.current.entries.push(Entry { player, score });
        self.current.changed_at = now;
        self.merging_since = None;
        self.last_changed = Some(player);
        Ok(())
    }
}
