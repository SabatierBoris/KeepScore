use crate::{Entry, Match, Mode, PlayerNumber, Refusal, Round, Score, Settings, Time};

/// How long after a tap the next one still changes the same Entry.
pub const MERGE_TIME: Time = 10_000;

/// The Match being played: the Match itself, and what is forgotten when the app closes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenMatch {
    current: Match,
    /// When the last Entry was last tapped, while taps can still merge into it.
    merging_since: Option<Time>,
    last_changed: Option<PlayerNumber>,
    before_last: Option<Before>,
}

/// What undo goes back to.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Before {
    current: Match,
    last_changed: Option<PlayerNumber>,
}

impl OpenMatch {
    pub fn new(current: Match) -> Self {
        Self {
            current,
            merging_since: None,
            last_changed: None,
            before_last: None,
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

    /// Adds `by` to a Player's Total, or to their score in the open Round. In Free scoring, taps
    /// in quick succession merge into one Entry.
    pub fn tap(&mut self, player: PlayerNumber, by: Score, now: Time) -> Result<(), Refusal> {
        if by == Score::ZERO {
            return Ok(());
        }
        if self.current.settings.mode == Mode::Rounds {
            return self.add_to_round(player, by, now);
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
        // Taps are fixed with the opposite tap
        self.before_last = None;
        self.last_changed = Some(player);
        self.current.changed_at = now;
        Ok(())
    }

    /// Adds a typed amount to a Player's Total, always as an Entry of its own, or to their score
    /// in the open Round.
    pub fn add(&mut self, player: PlayerNumber, score: Score, now: Time) -> Result<(), Refusal> {
        if self.current.settings.mode == Mode::Rounds {
            return self.add_to_round(player, score, now);
        }
        if score == Score::ZERO {
            return Err(Refusal::NothingToAdd);
        }
        self.remember(now);
        self.current.entries.push(Entry { player, score });
        self.last_changed = Some(player);
        Ok(())
    }

    fn add_to_round(&mut self, player: PlayerNumber, by: Score, now: Time) -> Result<(), Refusal> {
        let before = self.current.open_round.score(player);
        let score = before.unwrap_or(Score::ZERO).plus(by)?;
        self.set_in_round(player, Some(score), now);
        Ok(())
    }

    /// Sets a Player's score in the open Round of a Match in Round scoring, or clears it.
    pub fn set_in_round(&mut self, player: PlayerNumber, score: Option<Score>, now: Time) {
        self.current.open_round.set(player, score);
        // Like taps, fixed by setting it again
        self.before_last = None;
        self.last_changed = Some(player);
        self.current.changed_at = now;
    }

    /// Makes the scores of the open Round count, and opens the next one.
    pub fn close_round(&mut self, now: Time) -> Result<(), Refusal> {
        if self.current.open_round.count() == 0 {
            return Err(Refusal::EmptyRound);
        }
        self.remember(now);
        let closed = std::mem::take(&mut self.current.open_round);
        self.current.rounds.push(closed);
        Ok(())
    }

    /// Replaces every score of a closed Round, given its place among [`Match::rounds`].
    pub fn correct_round(&mut self, place: usize, round: Round, now: Time) -> Result<(), Refusal> {
        if round.count() == 0 {
            return Err(Refusal::EmptyRound);
        }
        if self.current.rounds[place] != round {
            self.remember(now);
            self.current.rounds[place] = round;
        }
        Ok(())
    }

    /// Deletes a closed Round, given its place among [`Match::rounds`].
    pub fn delete_round(&mut self, place: usize, now: Time) {
        self.remember(now);
        self.current.rounds.remove(place);
    }

    /// Replaces the amount of an Entry, given its place among [`Match::entries`].
    pub fn correct(&mut self, place: usize, score: Score, now: Time) -> Result<(), Refusal> {
        if score == Score::ZERO {
            return Err(Refusal::NothingToAdd);
        }
        if self.current.entries[place].score != score {
            self.remember(now);
            let entry = &mut self.current.entries[place];
            entry.score = score;
            self.last_changed = Some(entry.player);
        }
        Ok(())
    }

    /// Deletes an Entry, given its place among [`Match::entries`].
    pub fn delete(&mut self, place: usize, now: Time) {
        self.remember(now);
        let deleted = self.current.entries.remove(place);
        self.last_changed = Some(deleted.player);
    }

    /// Changes what was chosen about the Match. The Starting score of its Players stays.
    pub fn change_settings(&mut self, settings: Settings, now: Time) -> Result<(), Refusal> {
        if self.current.settings.mode != settings.mode && self.current.has_scores() {
            return Err(Refusal::ModeLocked);
        }
        if self.current.settings != settings {
            self.current.settings = settings;
            self.current.changed_at = now;
            self.before_last = None;
        }
        Ok(())
    }

    pub fn can_undo(&self) -> bool {
        self.before_last.is_some()
    }

    /// Goes back to before the last action. There is no redo.
    pub fn undo(&mut self, now: Time) {
        if let Some(before) = self.before_last.take() {
            self.current = before.current;
            self.last_changed = before.last_changed;
            self.merging_since = None;
            // Undoing is a change too, or an older Backup could seem to be more recent
            self.current.changed_at = now;
        }
    }

    /// Starts an action that can be undone.
    fn remember(&mut self, now: Time) {
        self.before_last = Some(Before {
            current: self.current.clone(),
            last_changed: self.last_changed,
        });
        self.merging_since = None;
        self.current.changed_at = now;
    }
}
