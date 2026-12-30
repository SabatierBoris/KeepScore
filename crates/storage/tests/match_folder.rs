//! Real files, in a new temporary folder per test.

use std::{fs, path::PathBuf};

use domain::{
    Listing, Match, MatchStorage, Mode, Name, NewMatch, OpenMatch, Score, Settings,
    UnreadableReason, Winner,
};
use storage::MatchFolder;
use tempfile::TempDir;

const NOW: i64 = 1_798_632_000_000;

struct Folder {
    temporary: TempDir,
    storage: MatchFolder,
}

impl Folder {
    fn new() -> Self {
        let temporary = TempDir::new().unwrap();
        let storage = MatchFolder::new(temporary.path().join("matches"));
        Self { temporary, storage }
    }

    fn file(&self, saved: &Match) -> PathBuf {
        self.temporary
            .path()
            .join(format!("matches/{}.json", saved.id()))
    }

    fn list(&self) -> Listing {
        self.storage.list().unwrap()
    }

    /// Saves a Match, changes the text of its file, and returns why it is now unreadable.
    fn reason_after(&self, change: impl FnOnce(String) -> String) -> UnreadableReason {
        let saved = played();
        self.storage.save(&saved).unwrap();
        let changed = change(fs::read_to_string(self.file(&saved)).unwrap());
        fs::write(self.file(&saved), &changed).unwrap();

        let listing = self.list();
        assert_eq!(listing.matches, []);
        assert_eq!(listing.unreadable[0].name, saved.id().to_string());
        assert_eq!(
            fs::read_to_string(self.file(&saved)).unwrap(),
            changed,
            "left alone"
        );
        listing.unreadable[0].reason
    }
}

fn played() -> Match {
    let new = NewMatch {
        settings: Settings {
            game: Name::new("Carcassonne").unwrap(),
            winner: Winner::Lowest,
            starting_score: Score::from_hundredths(-50).unwrap(),
            ..Settings::default()
        },
        players: vec![Name::new("Chloé \"C\"").unwrap(), None],
    };
    let mut open = OpenMatch::new(Match::new(0xabc.into(), new, NOW).unwrap());
    let players: Vec<_> = open
        .current()
        .players()
        .iter()
        .map(|player| player.number())
        .collect();
    for (player, hundredths) in [(0, 1), (1, -1_250), (0, Score::LIMIT), (1, -Score::LIMIT)] {
        let score = Score::from_hundredths(hundredths).unwrap();
        open.tap(players[player], score, NOW + 1).unwrap();
    }
    open.current().clone()
}

#[test]
fn a_new_folder_is_empty() {
    assert_eq!(Folder::new().list(), Listing::default());
}

#[test]
fn a_saved_match_is_read_back_unchanged() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    assert_eq!(folder.list().matches, [played()]);
    assert_eq!(folder.list().unreadable, []);
}

/// A closed Round with a missing score, then an open one with a 0.
fn played_in_rounds() -> Match {
    let settings = Settings {
        mode: Mode::Rounds,
        ..Settings::default()
    };
    let new = NewMatch {
        settings,
        players: vec![None, None],
    };
    let mut open = OpenMatch::new(Match::new(0xdef.into(), new, NOW).unwrap());
    let first = open.current().players()[0].number();
    let second = open.current().players()[1].number();
    let half = Score::from_hundredths(50).unwrap();
    open.set_in_round(first, Some(half), NOW);
    open.close_round(NOW).unwrap();
    open.set_in_round(second, Some(Score::ZERO), NOW);
    open.current().clone()
}

#[test]
fn a_match_in_round_scoring_is_read_back_unchanged() {
    let folder = Folder::new();
    folder.storage.save(&played_in_rounds()).unwrap();
    assert_eq!(folder.list().matches, [played_in_rounds()]);
    insta::assert_snapshot!(fs::read_to_string(folder.file(&played_in_rounds())).unwrap());
}

#[test]
fn the_file_is_plain_json() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    insta::assert_snapshot!(fs::read_to_string(folder.file(&played())).unwrap());
}

#[test]
fn an_interrupted_write_leaves_the_old_version() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    let half = folder.file(&played()).with_extension("tmp");
    fs::write(&half, "{\"version\":1,\"sha").unwrap();
    assert_eq!(folder.list().matches, [played()]);
    assert_eq!(folder.list().unreadable, []);

    folder.storage.save(&played()).unwrap();
    assert_eq!(folder.list().matches, [played()]);
}

#[test]
fn a_damaged_file_is_unreadable_and_left_alone() {
    let folder = Folder::new();
    let changes: [fn(String) -> String; 4] = [
        |text| text[..text.len() / 2].to_string(),
        |_| String::new(),
        |text| text.replace("Carcassonne", "Carcassonna"),
        |text| text.replace("\"version\":1", "\"version\":0"),
    ];
    for change in changes {
        assert_eq!(folder.reason_after(change), UnreadableReason::Damaged);
    }
}

#[test]
fn a_file_from_a_newer_version_is_unreadable_and_left_alone() {
    let reason = Folder::new().reason_after(|_| r#"{"version":2,"anything":[]}"#.to_string());
    assert_eq!(reason, UnreadableReason::Newer);
}

#[test]
fn an_unreadable_match_does_not_hide_the_others() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    fs::write(folder.temporary.path().join("matches/other.json"), "?").unwrap();
    assert_eq!(folder.list().matches.len(), 1);
    assert_eq!(folder.list().unreadable.len(), 1);
}

#[test]
fn a_copied_file_is_unreadable() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    fs::copy(
        folder.file(&played()),
        folder.temporary.path().join("matches/copy.json"),
    )
    .unwrap();
    assert_eq!(folder.list().matches.len(), 1);
    assert_eq!(folder.list().unreadable[0].name, "copy");
}

#[test]
fn a_save_that_cannot_be_written_is_an_error() {
    let folder = Folder::new();
    fs::write(folder.temporary.path().join("matches"), "in the way").unwrap();
    assert!(folder.storage.save(&played()).is_err());
}

#[test]
fn a_match_can_be_deleted_even_if_it_is_unreadable() {
    let folder = Folder::new();
    folder.storage.save(&played()).unwrap();
    fs::write(folder.temporary.path().join("matches/other.json"), "?").unwrap();

    folder.storage.delete(&played().id().to_string()).unwrap();
    assert_eq!(folder.list().matches, []);
    assert_eq!(folder.list().unreadable.len(), 1);
    folder.storage.delete("other").unwrap();
    assert_eq!(folder.list(), Listing::default());

    folder
        .storage
        .delete("other")
        .expect("already deleted is fine");
}
