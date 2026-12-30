use crate::{
    Entry, Match, MatchId, Mode, Name, Player, PlayerNumber, Round, Score, Settings, Time, Winner,
};

/// Everything a storage keeps of a Match, in plain values that may break the rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedMatch {
    pub id: MatchId,
    pub game: Option<String>,
    pub mode: Mode,
    pub winner: Winner,
    /// In hundredths, like every score.
    pub starting_score: i64,
    pub players: Vec<SavedPlayer>,
    pub next_number: u32,
    pub entries: Vec<SavedEntry>,
    /// The closed Rounds. Each has its scores in the order of the Players.
    pub rounds: Vec<Vec<SavedEntry>>,
    pub open_round: Vec<SavedEntry>,
    pub created_at: Time,
    pub changed_at: Time,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPlayer {
    pub number: u32,
    pub name: Option<String>,
    pub starting_score: i64,
}

/// A Player's score, in an Entry or in a Round.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedEntry {
    pub player: u32,
    pub score: i64,
}

/// The rule that a saved Match breaks, for the developer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrokenRule(pub &'static str);

fn check(rule: bool, broken: &'static str) -> Result<(), BrokenRule> {
    if rule {
        Ok(())
    } else {
        Err(BrokenRule(broken))
    }
}

fn name(saved: Option<String>) -> Result<Option<Name>, BrokenRule> {
    let Some(text) = saved else { return Ok(None) };
    match Name::new(&text) {
        Ok(Some(name)) if name.as_str() == text => Ok(Some(name)),
        _ => Err(BrokenRule("a name is not blank, trimmed and not too long")),
    }
}

fn score(hundredths: i64) -> Result<Score, BrokenRule> {
    Score::from_hundredths(hundredths).map_err(|_| BrokenRule("a score is within the limit"))
}

impl Match {
    /// The only way to rebuild an existing Match. It checks every rule.
    pub fn restore(saved: SavedMatch) -> Result<Self, BrokenRule> {
        let count = saved.players.len();
        check(
            (Self::MIN_PLAYERS..=Self::MAX_PLAYERS).contains(&count),
            "a Match has 2 to 16 Players",
        )?;
        // Players are in the order in which they were added
        let numbers = [0]
            .into_iter()
            .chain(saved.players.iter().map(|player| player.number));
        let numbers: Vec<_> = numbers.chain([saved.next_number]).collect();
        check(
            numbers.is_sorted_by(|a, b| a < b),
            "numbers go up and are never reused",
        )?;

        let players = saved.players.into_iter().map(|player| {
            Ok(Player {
                number: PlayerNumber(player.number),
                name: name(player.name)?,
                starting_score: score(player.starting_score)?,
            })
        });
        let players = players.collect::<Result<Vec<_>, _>>()?;

        match saved.mode {
            Mode::Free => check(
                saved.rounds.is_empty() && saved.open_round.is_empty(),
                "Free scoring has no Rounds",
            )?,
            Mode::Rounds => check(saved.entries.is_empty(), "Round scoring has no Entries")?,
        }
        let of_a_player = |saved: &SavedEntry| {
            check(
                numbers[1..=count].contains(&saved.player),
                "a score is for a Player of the Match",
            )?;
            Ok((PlayerNumber(saved.player), score(saved.score)?))
        };
        let entries = saved.entries.iter().map(|entry| {
            check(entry.score != 0, "an Entry is not 0")?;
            let (player, score) = of_a_player(entry)?;
            Ok(Entry { player, score })
        });
        let round = |scores: &Vec<SavedEntry>| {
            check(
                scores.is_sorted_by(|a, b| a.player < b.player),
                "a Round has one score per Player, in order",
            )?;
            let scores = scores.iter().map(of_a_player);
            Ok(Round {
                scores: scores.collect::<Result<_, _>>()?,
            })
        };
        let rounds = saved.rounds.iter().map(|scores| {
            check(!scores.is_empty(), "a closed Round has a score")?;
            round(scores)
        });

        Ok(Self {
            id: saved.id,
            settings: Settings {
                game: name(saved.game)?,
                mode: saved.mode,
                winner: saved.winner,
                starting_score: score(saved.starting_score)?,
            },
            entries: entries.collect::<Result<_, _>>()?,
            rounds: rounds.collect::<Result<_, _>>()?,
            open_round: round(&saved.open_round)?,
            players,
            next_number: saved.next_number,
            created_at: saved.created_at,
            changed_at: saved.changed_at,
        })
    }

    /// What a storage must keep for [`restore`](Self::restore) to give the same Match.
    pub fn to_saved(&self) -> SavedMatch {
        let text = |name: &Option<Name>| name.as_ref().map(|name| name.as_str().to_string());
        let players = self.players.iter().map(|player| SavedPlayer {
            number: player.number.0,
            name: text(&player.name),
            starting_score: player.starting_score.hundredths(),
        });
        let entries = self.entries.iter().map(|entry| SavedEntry {
            player: entry.player.0,
            score: entry.score.hundredths(),
        });
        let round = |round: &Round| {
            let scores = round.scores.iter().map(|(player, score)| SavedEntry {
                player: player.0,
                score: score.hundredths(),
            });
            scores.collect()
        };
        SavedMatch {
            id: self.id,
            game: text(&self.settings.game),
            mode: self.settings.mode,
            winner: self.settings.winner,
            starting_score: self.settings.starting_score.hundredths(),
            players: players.collect(),
            next_number: self.next_number,
            entries: entries.collect(),
            rounds: self.rounds.iter().map(round).collect(),
            open_round: round(&self.open_round),
            created_at: self.created_at,
            changed_at: self.changed_at,
        }
    }
}
