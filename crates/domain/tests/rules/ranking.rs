use crate::{NOW, match_of, player, score};

#[test]
fn the_highest_total_is_first_and_equal_totals_share_a_rank() {
    let mut open = match_of(4);
    for (place, points) in [(0, 2), (1, 5), (2, 5), (3, -1)] {
        open.tap(player(&open, place), score(points), NOW).unwrap();
    }
    let current = open.current();
    let ranks: Vec<_> = current
        .players()
        .iter()
        .map(|player| current.rank(player))
        .collect();
    assert_eq!(ranks, [3, 1, 1, 4]);
}
