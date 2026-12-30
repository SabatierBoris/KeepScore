use domain::{Match, NewMatch};

use crate::NOW;

#[test]
fn the_last_changed_match_comes_first() {
    let changed_at = |id: u128, time| {
        let players = vec![None, None];
        Match::new(
            id.into(),
            NewMatch {
                settings: Default::default(),
                players,
            },
            time,
        )
        .unwrap()
    };
    let mut matches = [
        changed_at(1, NOW),
        changed_at(2, NOW + 2),
        changed_at(3, NOW + 1),
    ];
    Match::sort_for_list(&mut matches);
    assert_eq!(
        matches.map(|listed| listed.id()),
        [2.into(), 3.into(), 1.into()]
    );
}
