use domain::{MERGE_TIME, Refusal, Score};
use proptest::prelude::*;

use crate::{NOW, entries, match_of, player, score, totals};

#[test]
fn successive_taps_merge_into_one_entry() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    for second in 0..3 {
        open.tap(alice, score(1), NOW + second * 1000).unwrap();
    }
    assert_eq!(entries(&open), [(0, 3.0)]);
    assert_eq!(totals(&open), [3.0, 0.0]);
}

#[test]
fn the_merge_ends_10_seconds_after_the_last_tap() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    let mut now = NOW;
    open.tap(alice, score(1), now).unwrap();
    now += MERGE_TIME - 1;
    open.tap(alice, score(1), now).unwrap();
    assert!(open.merging(now + MERGE_TIME - 1).is_some());
    assert!(open.merging(now + MERGE_TIME).is_none());
    open.tap(alice, score(1), now + MERGE_TIME).unwrap();
    assert_eq!(entries(&open), [(0, 2.0), (0, 1.0)]);
}

#[test]
fn the_merge_ends_when_another_player_scores() {
    let mut open = match_of(2);
    let (alice, bruno) = (player(&open, 0), player(&open, 1));
    open.tap(alice, score(1), NOW).unwrap();
    open.tap(bruno, score(1), NOW).unwrap();
    open.tap(alice, score(1), NOW).unwrap();
    assert_eq!(entries(&open), [(0, 1.0), (1, 1.0), (0, 1.0)]);
}

#[test]
fn taps_that_add_up_to_0_leave_no_entry() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    open.tap(alice, score(1), NOW).unwrap();
    open.tap(alice, score(-1), NOW).unwrap();
    assert_eq!(entries(&open), []);
    assert!(open.merging(NOW).is_none());
    assert_eq!(open.last_changed(), Some(alice));
}

#[test]
fn a_tap_beyond_the_limit_is_refused_and_changes_nothing() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    open.tap(alice, Score::from_hundredths(Score::LIMIT).unwrap(), NOW)
        .unwrap();
    let before = open.clone();
    assert_eq!(
        open.tap(alice, score(1), NOW),
        Err(Refusal::ScoreBeyondLimit)
    );
    assert_eq!(open, before);
}

#[test]
fn a_total_can_go_beyond_the_limit_of_one_score() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    let most = Score::from_hundredths(Score::LIMIT).unwrap();
    open.tap(alice, most, NOW).unwrap();
    open.tap(alice, most, NOW + MERGE_TIME).unwrap();
    assert_eq!(totals(&open), [1_999_999.98, 0.0]);
}

#[test]
fn a_score_is_limited_on_both_sides() {
    assert!(Score::from_hundredths(-99_999_999).is_ok());
    assert_eq!(
        Score::from_hundredths(-100_000_000),
        Err(Refusal::ScoreBeyondLimit)
    );
    assert_eq!(
        Score::from_hundredths(100_000_000),
        Err(Refusal::ScoreBeyondLimit)
    );
}

#[test]
fn a_typed_amount_never_merges() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    open.tap(alice, score(1), NOW).unwrap();
    open.add(alice, score(20), NOW).unwrap();
    assert!(open.merging(NOW).is_none());
    open.add(alice, score(20), NOW).unwrap();
    open.tap(alice, score(1), NOW).unwrap();
    assert_eq!(entries(&open), [(0, 1.0), (0, 20.0), (0, 20.0), (0, 1.0)]);
    assert_eq!(open.last_changed(), Some(alice));
}

#[test]
fn a_typed_0_is_refused() {
    let mut open = match_of(2);
    let before = open.clone();
    let alice = player(&open, 0);
    assert_eq!(
        open.add(alice, Score::ZERO, NOW),
        Err(Refusal::NothingToAdd)
    );
    assert_eq!(open, before);
}

proptest! {
    #[test]
    fn a_total_is_the_sum_of_the_scores(
        taps in prop::collection::vec((0..4usize, -Score::LIMIT..=Score::LIMIT, 0..15_000i64), 0..60),
    ) {
        let mut open = match_of(4);
        let mut expected = [0; 4];
        let mut now = NOW;
        for (place, hundredths, wait) in taps {
            now += wait;
            let number = player(&open, place);
            if open.tap(number, Score::from_hundredths(hundredths).unwrap(), now).is_ok() {
                expected[place] += hundredths;
            }
        }
        let current = open.current();
        for (player, expected) in current.players().iter().zip(expected) {
            prop_assert_eq!(current.total(player).hundredths(), expected);
        }
        prop_assert!(current.entries().iter().all(|entry| entry.score() != Score::ZERO));
    }
}
