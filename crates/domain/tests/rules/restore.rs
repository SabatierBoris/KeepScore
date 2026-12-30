use domain::{Match, NewMatch, OpenMatch, SavedEntry, SavedMatch, Score, Settings, Winner};
use proptest::prelude::*;

use crate::{ID, NOW, match_of, name, player, score};

/// A saved Match with 2 Players and an Entry.
fn saved() -> SavedMatch {
    let mut open = match_of(2);
    open.tap(player(&open, 0), score(1), NOW).unwrap();
    open.current().to_saved()
}

fn refuses(break_it: impl FnOnce(&mut SavedMatch)) {
    let mut broken = saved();
    assert!(Match::restore(broken.clone()).is_ok());
    break_it(&mut broken);
    assert!(Match::restore(broken.clone()).is_err(), "{broken:?}");
}

#[test]
fn a_saved_match_has_2_to_16_players() {
    refuses(|saved| {
        saved.players.pop();
    });
    refuses(|saved| {
        let one = saved.players[0].clone();
        saved.players = (1..=17)
            .map(|number| domain::SavedPlayer {
                number,
                ..one.clone()
            })
            .collect();
        saved.next_number = 18;
    });
}

#[test]
fn saved_numbers_go_up_and_are_never_reused() {
    refuses(|saved| saved.players[0].number = 0);
    refuses(|saved| saved.players[1].number = 1);
    refuses(|saved| saved.players.reverse());
    refuses(|saved| saved.next_number = 2);
}

#[test]
fn saved_names_follow_the_rules() {
    for wrong in [String::new(), " Alice".to_string(), "a".repeat(31)] {
        refuses(|saved| saved.game = Some(wrong.clone()));
        refuses(|saved| saved.players[0].name = Some(wrong.clone()));
    }
}

#[test]
fn saved_scores_follow_the_rules() {
    refuses(|saved| saved.starting_score = -Score::LIMIT - 1);
    refuses(|saved| saved.players[0].starting_score = Score::LIMIT + 1);
    refuses(|saved| saved.entries[0].score = i64::MIN);
    refuses(|saved| saved.entries[0].score = 0);
    refuses(|saved| {
        saved.entries.push(SavedEntry {
            player: 3,
            score: 100,
        })
    });
}

#[test]
fn after_a_restart_the_next_tap_starts_a_new_entry() {
    let mut open = OpenMatch::new(Match::restore(saved()).unwrap());
    open.tap(player(&open, 0), score(1), NOW).unwrap();
    assert_eq!(open.current().entries().len(), 2);
}

proptest! {
    #[test]
    fn restore_changes_nothing(
        game in ".{0,30}",
        winner in prop::sample::select(vec![Winner::Highest, Winner::Lowest]),
        starting_score in -Score::LIMIT..=Score::LIMIT,
        names in prop::collection::vec(".{0,30}", 2..=16),
        taps in prop::collection::vec((0..16usize, -Score::LIMIT..=Score::LIMIT, 0..15_000i64), 0..40),
    ) {
        let players = names.iter().map(|text| name(text)).collect();
        let new = NewMatch { settings: Settings { game: name(&game), winner, starting_score: Score::from_hundredths(starting_score).unwrap() }, players };
        let mut open = OpenMatch::new(Match::new(ID.into(), new, NOW).unwrap());
        let mut now = NOW;
        for (place, hundredths, wait) in taps {
            now += wait;
            let number = player(&open, place % names.len());
            let _ = open.tap(number, Score::from_hundredths(hundredths).unwrap(), now);
        }
        let current = open.current();
        prop_assert_eq!(&Match::restore(current.to_saved()).unwrap(), current);
    }
}
