use crate::{Entry, Match, MatchId, Name, Player, PlayerNumber, Score, Settings, Time, Winner};

/// Everything a storage keeps of a Match, in plain values that may break the rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedMatch {
    pub id: MatchId,
    pub game: Option<String>,
    pub winner: Winner,
    /// In hundredths, like every score.
    pub starting_score: i64,
    pub players: Vec<SavedPlayer>,
    pub next_number: u32,
    pub entries: Vec<SavedEntry>,
    pub created_at: Time,
    pub changed_at: Time,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SavedPlayer {
    pub number: u32,
    pub name: Option<String>,
    pub starting_score: i64,
}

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

        let entries = saved.entries.into_iter().map(|entry| {
            check(
                numbers[1..=count].contains(&entry.player),
                "an Entry is for a Player of the Match",
            )?;
            check(entry.score != 0, "an Entry is not 0")?;
            Ok(Entry {
                player: PlayerNumber(entry.player),
                score: score(entry.score)?,
            })
        });

        Ok(Self {
            id: saved.id,
            settings: Settings {
                game: name(saved.game)?,
                winner: saved.winner,
                starting_score: score(saved.starting_score)?,
            },
            entries: entries.collect::<Result<_, _>>()?,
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
        SavedMatch {
            id: self.id,
            game: text(&self.settings.game),
            winner: self.settings.winner,
            starting_score: self.settings.starting_score.hundredths(),
            players: players.collect(),
            next_number: self.next_number,
            entries: entries.collect(),
            created_at: self.created_at,
            changed_at: self.changed_at,
        }
    }
}
