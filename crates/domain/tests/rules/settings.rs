use domain::{Match, Mode, NewMatch, OpenMatch, Refusal, Settings, Winner};

use crate::{ID, NOW, match_of, player, score, totals};

fn starting_at(points: i64) -> OpenMatch {
    let settings = Settings {
        starting_score: score(points),
        ..Settings::default()
    };
    let new = NewMatch {
        settings,
        players: vec![None; 3],
    };
    OpenMatch::new(Match::new(ID.into(), new, NOW).unwrap())
}

fn ranks(open: &OpenMatch) -> Vec<usize> {
    let current = open.current();
    current
        .players()
        .iter()
        .map(|player| current.rank(player))
        .collect()
}

#[test]
fn by_default_the_highest_total_wins_and_everyone_starts_at_0() {
    let open = match_of(2);
    let settings = open.current().settings();
    assert_eq!(settings.winner, Winner::Highest);
    assert_eq!(settings.starting_score, score(0));
}

#[test]
fn everyone_starts_at_the_starting_score() {
    let mut open = starting_at(-20);
    open.tap(player(&open, 0), score(1), NOW).unwrap();
    assert_eq!(totals(&open), [-19.0, -20.0, -20.0]);
}

#[test]
fn the_lowest_total_can_win_instead() {
    let mut open = match_of(3);
    for (place, points) in [(0, 5), (1, -1), (2, -1)] {
        open.add(player(&open, place), score(points), NOW).unwrap();
    }
    assert_eq!(ranks(&open), [1, 2, 2]);
    let settings = Settings {
        winner: Winner::Lowest,
        ..Settings::default()
    };
    open.change_settings(settings, NOW).unwrap();
    assert_eq!(ranks(&open), [3, 1, 1]);
}

#[test]
fn a_later_starting_score_leaves_the_players_alone() {
    let mut open = starting_at(100);
    open.change_settings(Settings::default(), NOW + 1).unwrap();
    assert_eq!(totals(&open), [100.0, 100.0, 100.0]);
    assert_eq!(open.current().changed_at(), NOW + 1);
}

#[test]
fn changing_the_settings_ends_undo_but_not_the_merge() {
    let mut open = match_of(2);
    let alice = player(&open, 0);
    open.add(alice, score(5), NOW).unwrap();
    let lowest = Settings {
        winner: Winner::Lowest,
        ..Settings::default()
    };
    open.change_settings(open.current().settings().clone(), NOW)
        .unwrap();
    assert!(open.can_undo(), "nothing changed");
    open.change_settings(lowest, NOW).unwrap();
    assert!(!open.can_undo());

    open.tap(alice, score(1), NOW).unwrap();
    open.change_settings(Settings::default(), NOW).unwrap();
    assert!(open.merging(NOW).is_some());
}

#[test]
fn the_mode_can_change_only_while_the_match_has_no_scores() {
    let rounds = Settings {
        mode: Mode::Rounds,
        ..Settings::default()
    };
    let mut open = match_of(2);
    let alice = player(&open, 0);
    open.tap(alice, score(1), NOW).unwrap();
    assert_eq!(
        open.change_settings(rounds.clone(), NOW),
        Err(Refusal::ModeLocked)
    );
    open.delete(0, NOW);
    open.change_settings(rounds, NOW).unwrap();

    open.tap(alice, score(1), NOW).unwrap();
    assert_eq!(open.current().open_round().count(), 1);
    assert_eq!(
        open.change_settings(Settings::default(), NOW),
        Err(Refusal::ModeLocked)
    );
    open.set_in_round(alice, None, NOW);
    open.change_settings(Settings::default(), NOW).unwrap();
}
