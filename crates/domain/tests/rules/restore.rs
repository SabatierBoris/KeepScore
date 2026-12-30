use domain::{Match, Mode, NewMatch, OpenMatch, SavedEntry, SavedMatch, Score, Settings, Winner};
use proptest::prelude::*;

use crate::{ID, NOW, match_in_rounds, match_of, name, player, score};

/// A saved Match with 2 Players and an Entry.
fn saved() -> SavedMatch {
    let mut open = match_of(2);
    open.tap(player(&open, 0), score(1), NOW).unwrap();
    open.current().to_saved()
}

fn refuses(break_it: impl FnOnce(&mut SavedMatch)) {
    refuses_from(saved(), break_it);
}

/// A saved Match with a closed Round and an open one, where both Players have a score.
fn saved_in_rounds() -> SavedMatch {
    let mut open = match_in_rounds(2);
    for place in [0, 1, 0, 1] {
        open.tap(player(&open, place), score(1), NOW).unwrap();
        if open.current().open_round().count() == 2 && open.current().rounds().is_empty() {
            open.close_round(NOW).unwrap();
        }
    }
    open.current().to_saved()
}

fn refuses_from(mut broken: SavedMatch, break_it: impl FnOnce(&mut SavedMatch)) {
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
fn saved_rounds_follow_the_rules() {
    let refuses = |break_it: fn(&mut SavedMatch)| refuses_from(saved_in_rounds(), break_it);
    refuses(|saved| saved.rounds[0].clear());
    refuses(|saved| saved.rounds[0].reverse());
    refuses(|saved| saved.open_round[1].player = 1);
    refuses(|saved| saved.open_round[1].player = 3);
    refuses(|saved| saved.open_round[0].score = Score::LIMIT + 1);
}

#[test]
fn saved_scores_belong_to_the_mode() {
    refuses(|saved| saved.mode = Mode::Rounds);
    refuses_from(saved_in_rounds(), |saved| saved.mode = Mode::Free);
    refuses_from(saved_in_rounds(), |saved| {
        saved.entries = saved.open_round.clone()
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
        let new = NewMatch { settings: Settings { game: name(&game), winner, starting_score: Score::from_hundredths(starting_score).unwrap(), ..Settings::default() }, players };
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

    #[test]
    fn restore_changes_nothing_in_round_scoring(
        actions in prop::collection::vec((0..4usize, -Score::LIMIT..=Score::LIMIT), 0..40),
    ) {
        let mut open = match_in_rounds(3);
        for (place, hundredths) in actions {
            if place == 3 {
                let _ = open.close_round(NOW);
            } else {
                let score = Score::from_hundredths(hundredths).unwrap();
                open.set_in_round(player(&open, place), Some(score), NOW);
            }
        }
        let current = open.current();
        prop_assert_eq!(&Match::restore(current.to_saved()).unwrap(), current);
    }
}
