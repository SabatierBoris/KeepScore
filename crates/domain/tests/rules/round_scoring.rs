use domain::{OpenMatch, Refusal, Round, Score};
use proptest::prelude::*;

use crate::{NOW, match_in_rounds, player, score, totals};

#[test]
fn scores_count_once_the_round_closes() {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    open.tap(alice, score(1), NOW).unwrap();
    open.add(alice, score(4), NOW).unwrap();
    assert_eq!(open.current().open_round().score(alice), Some(score(5)));
    assert_eq!(totals(&open), [0.0, 0.0]);

    open.close_round(NOW).unwrap();
    assert_eq!(totals(&open), [5.0, 0.0]);
    assert_eq!(open.current().round_number(), 2);
    assert_eq!(open.current().open_round().count(), 0);
}

#[test]
fn no_score_is_distinct_from_0() {
    let mut open = match_in_rounds(2);
    let (alice, bruno) = (player(&open, 0), player(&open, 1));
    open.set_in_round(alice, Some(Score::ZERO), NOW);
    let round = open.current().open_round();
    assert_eq!(
        (round.score(alice), round.score(bruno)),
        (Some(Score::ZERO), None)
    );
    assert_eq!(round.count(), 1);
    open.close_round(NOW).unwrap();
    assert_eq!(open.current().rounds()[0].score(alice), Some(Score::ZERO));
}

#[test]
fn opposite_taps_leave_a_score_of_0() {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    open.tap(alice, score(1), NOW).unwrap();
    open.tap(alice, score(-1), NOW).unwrap();
    assert_eq!(open.current().open_round().score(alice), Some(Score::ZERO));
}

#[test]
fn a_round_needs_a_score_to_close() {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    assert_eq!(open.close_round(NOW), Err(Refusal::EmptyRound));
    open.tap(alice, score(1), NOW).unwrap();
    open.set_in_round(alice, None, NOW);
    assert_eq!(open.close_round(NOW), Err(Refusal::EmptyRound));
}

#[test]
fn a_score_in_a_round_stays_within_the_limit() {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    let most = Score::from_hundredths(Score::LIMIT).unwrap();
    open.set_in_round(alice, Some(most), NOW);
    assert_eq!(
        open.tap(alice, score(1), NOW),
        Err(Refusal::ScoreBeyondLimit)
    );
    assert_eq!(open.current().open_round().score(alice), Some(most));
}

#[test]
fn undoing_a_close_reopens_the_round_until_the_next_change() {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    open.tap(alice, score(3), NOW).unwrap();
    assert!(!open.can_undo());
    open.close_round(NOW).unwrap();
    open.undo(NOW);
    assert_eq!(open.current().open_round().score(alice), Some(score(3)));
    assert_eq!(open.current().round_number(), 1);

    open.close_round(NOW).unwrap();
    open.tap(alice, score(1), NOW).unwrap();
    assert!(!open.can_undo());
}

/// Alice has 1, 2 then 3 in closed Rounds, and 4 in the open one.
fn three_rounds() -> OpenMatch {
    let mut open = match_in_rounds(2);
    let alice = player(&open, 0);
    for points in [1, 2, 3] {
        open.tap(alice, score(points), NOW).unwrap();
        open.close_round(NOW).unwrap();
    }
    open.tap(alice, score(4), NOW).unwrap();
    open
}

#[test]
fn a_closed_round_is_corrected_in_one_go_without_touching_the_open_one() {
    let mut open = three_rounds();
    let (alice, bruno) = (player(&open, 0), player(&open, 1));
    let before = open.current().clone();
    let mut round = before.rounds()[0].clone();
    round.set(alice, None);
    round.set(bruno, Some(score(-5)));
    open.correct_round(0, round, NOW).unwrap();
    assert_eq!(totals(&open), [5.0, -5.0]);
    assert_eq!(open.current().open_round(), before.open_round());
    assert_eq!(open.current().round_number(), 4);

    open.undo(NOW);
    assert_eq!(open.current(), &before);
}

#[test]
fn a_corrected_round_keeps_a_score() {
    let mut open = three_rounds();
    let refused = open.correct_round(0, Round::default(), NOW);
    assert_eq!(refused, Err(Refusal::EmptyRound));
    assert_eq!(totals(&open), [6.0, 0.0]);
}

#[test]
fn a_correction_that_changes_nothing_is_not_an_action() {
    let mut open = three_rounds();
    let same = open.current().rounds()[0].clone();
    open.correct_round(0, same, NOW).unwrap();
    assert!(!open.can_undo());
}

#[test]
fn deleting_a_round_renumbers_the_later_ones_and_can_be_undone() {
    let mut open = three_rounds();
    let before = open.current().clone();
    open.delete_round(0, NOW);
    assert_eq!(totals(&open), [5.0, 0.0]);
    assert_eq!(open.current().round_number(), 3);
    assert_eq!(open.current().open_round(), before.open_round());
    open.undo(NOW);
    assert_eq!(open.current(), &before);
}

proptest! {
    #[test]
    fn totals_count_closed_rounds_and_undo_restores_the_exact_previous_match(
        rounds in prop::collection::vec(
            prop::collection::btree_map(0..3usize, -Score::LIMIT..=Score::LIMIT, 1..=3), 1..10),
    ) {
        let mut open = match_in_rounds(3);
        let mut expected = [0; 3];
        for scores in rounds {
            for (place, hundredths) in scores {
                let score = Score::from_hundredths(hundredths).unwrap();
                open.set_in_round(player(&open, place), Some(score), NOW);
                expected[place] += hundredths;
            }
            let (before, last_changed) = (open.current().clone(), open.last_changed());
            open.close_round(NOW).unwrap();
            let mut undone = open.clone();
            undone.undo(NOW);
            prop_assert_eq!(undone.current(), &before);
            prop_assert_eq!(undone.last_changed(), last_changed);
        }
        let current = open.current();
        let totals = current.players().iter().map(|player| current.total(player).hundredths());
        prop_assert_eq!(totals.collect::<Vec<_>>(), expected);
    }
}
