use domain::{OpenMatch, Refusal, Score};
use proptest::prelude::*;

use crate::{NOW, entries, match_of, player, score, totals};

/// Alice has 10 then 5, Bruno has 7 in between.
fn played() -> OpenMatch {
    let mut open = match_of(2);
    let (alice, bruno) = (player(&open, 0), player(&open, 1));
    open.add(alice, score(10), NOW).unwrap();
    open.add(bruno, score(7), NOW).unwrap();
    open.add(alice, score(5), NOW).unwrap();
    open
}

#[test]
fn a_correction_replaces_the_amount_in_place() {
    let mut open = played();
    open.correct(0, score(-1), NOW).unwrap();
    assert_eq!(entries(&open), [(0, -1.0), (1, 7.0), (0, 5.0)]);
    assert_eq!(totals(&open), [4.0, 7.0]);
    let current = open.current();
    assert_eq!(current.rank(&current.players()[1]), 1);
}

#[test]
fn an_entry_cannot_be_corrected_to_0() {
    let mut open = played();
    assert_eq!(
        open.correct(0, Score::ZERO, NOW),
        Err(Refusal::NothingToAdd)
    );
}

#[test]
fn an_entry_can_be_deleted() {
    let mut open = played();
    open.delete(1, NOW);
    assert_eq!(entries(&open), [(0, 10.0), (0, 5.0)]);
}

#[test]
fn the_history_gives_the_total_after_each_entry_newest_first() {
    let open = played();
    let history = open.current().history();
    let points = |hundredths| hundredths / 100;
    let lines = history.iter().map(|line| {
        (
            line.place,
            points(line.entry.score().hundredths()),
            points(line.total.hundredths()),
        )
    });
    assert_eq!(
        lines.collect::<Vec<_>>(),
        [(2, 5, 15), (1, 7, 7), (0, 10, 10)]
    );
}

#[test]
fn only_the_last_action_can_be_undone() {
    let mut open = played();
    assert!(open.can_undo());
    open.undo(NOW);
    assert_eq!(entries(&open), [(0, 10.0), (1, 7.0)]);
    assert!(!open.can_undo());
}

#[test]
fn a_tap_ends_undo() {
    let mut open = played();
    open.tap(player(&open, 0), score(1), NOW).unwrap();
    assert!(!open.can_undo());
}

#[test]
fn undo_is_forgotten_when_the_app_closes() {
    let reopened = OpenMatch::new(played().current().clone());
    assert!(!reopened.can_undo());
}

#[test]
fn correcting_deleting_and_undoing_end_the_merge() {
    let actions: [fn(&mut OpenMatch); 3] = [
        |open| open.correct(0, score(3), NOW).unwrap(),
        |open| open.delete(0, NOW),
        |open| {
            open.delete(0, NOW);
            open.undo(NOW);
        },
    ];
    for action in actions {
        let mut open = played();
        open.tap(player(&open, 1), score(1), NOW).unwrap();
        action(&mut open);
        assert!(open.merging(NOW).is_none());
    }
}

#[test]
fn undoing_counts_as_a_change() {
    let mut open = played();
    open.undo(NOW + 5);
    assert_eq!(open.current().changed_at(), NOW + 5);
}

proptest! {
    /// Except for the time of the last change.
    #[test]
    fn undo_restores_the_exact_previous_match(
        amounts in prop::collection::vec((0..3usize, 1..=Score::LIMIT), 1..20),
        action in 0..3,
        place in any::<prop::sample::Index>(),
        amount in 1..=Score::LIMIT,
    ) {
        let mut open = match_of(3);
        for (place, hundredths) in &amounts {
            let number = player(&open, *place);
            open.add(number, Score::from_hundredths(*hundredths).unwrap(), NOW).unwrap();
        }
        open.correct(0, score(-1), NOW).unwrap();
        let (before, last_changed) = (open.current().clone(), open.last_changed());

        let place = place.index(amounts.len());
        let amount = Score::from_hundredths(amount).unwrap();
        match action {
            0 => open.add(player(&open, 0), amount, NOW).unwrap(),
            1 => open.correct(place, amount, NOW).unwrap(),
            _ => open.delete(place, NOW),
        }
        prop_assert_ne!(open.current(), &before);
        open.undo(NOW);
        prop_assert_eq!(open.current(), &before);
        prop_assert_eq!(open.last_changed(), last_changed);
    }
}
