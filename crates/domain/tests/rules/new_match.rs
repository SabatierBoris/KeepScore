use domain::{Match, Name, NewMatch, Refusal};

use crate::{ID, NOW, match_of, name, player, totals};

fn with_players(count: usize) -> Result<Match, Refusal> {
    let players = vec![None; count];
    Match::new(
        ID.into(),
        NewMatch {
            settings: Default::default(),
            players,
        },
        NOW,
    )
}

#[test]
fn a_match_has_2_to_16_players() {
    assert_eq!(with_players(1), Err(Refusal::TooFewPlayers));
    assert!(with_players(2).is_ok());
    assert!(with_players(16).is_ok());
    assert_eq!(with_players(17), Err(Refusal::TooManyPlayers));
}

#[test]
fn everyone_starts_at_0() {
    assert_eq!(totals(&match_of(3)), [0.0, 0.0, 0.0]);
}

#[test]
fn players_are_numbered_in_table_order() {
    let open = match_of(3);
    let numbers = [0, 1, 2].map(|place| player(&open, place).get());
    assert_eq!(numbers, [1, 2, 3]);
}

#[test]
fn names_are_trimmed_and_blank_ones_are_no_name() {
    assert_eq!(name("  Alice ").unwrap().as_str(), "Alice");
    assert_eq!(name("   "), None);
}

#[test]
fn a_name_has_up_to_30_characters() {
    assert!(Name::new(&"é".repeat(30)).is_ok());
    assert_eq!(Name::new(&"é".repeat(31)), Err(Refusal::NameTooLong));
}
