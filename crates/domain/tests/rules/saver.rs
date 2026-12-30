use std::{sync::Arc, time::Duration};

use domain::{MatchStorage, OpenMatch, Saver, in_memory::InMemoryStorage};

use crate::{NOW, match_of, player, score};

struct Playing {
    open: OpenMatch,
    storage: Arc<InMemoryStorage>,
    saver: Saver,
}

impl Playing {
    fn start() -> Self {
        let storage = Arc::new(InMemoryStorage::default());
        Self {
            open: match_of(2),
            saver: Saver::start(storage.clone()),
            storage,
        }
    }

    fn tap(&mut self) {
        let alice = player(&self.open, 0);
        self.open.tap(alice, score(1), NOW).unwrap();
        self.saver.save(self.open.current().clone());
    }

    fn is_saved(&self) -> bool {
        self.storage.list().unwrap().matches == [self.open.current().clone()]
    }
}

#[tokio::test]
async fn a_change_is_saved() {
    let mut playing = Playing::start();
    playing.tap();
    playing.saver.finish().await;
    assert!(playing.is_saved());
}

#[tokio::test]
async fn while_saving_is_slow_only_the_latest_version_waits() {
    let mut playing = Playing::start();
    playing.storage.pause(true);
    playing.tap();
    // Long enough for the first version to reach the storage
    tokio::time::sleep(Duration::from_millis(50)).await;
    for _ in 0..20 {
        playing.tap();
    }
    playing.storage.pause(false);
    playing.saver.finish().await;
    assert!(playing.is_saved());
    assert_eq!(playing.storage.log().len(), 2);
}

#[tokio::test]
async fn a_failed_save_is_reported_and_tried_again_at_the_next_change() {
    let mut playing = Playing::start();
    playing.storage.fail(true);
    playing.tap();
    assert!(playing.saver.failed_other_than(false).await);

    playing.storage.fail(false);
    playing.saver.finish().await;
    assert!(playing.saver.failed(), "not tried again before a change");

    playing.tap();
    assert!(!playing.saver.failed_other_than(true).await);
    assert!(playing.is_saved());
}

#[tokio::test]
async fn a_change_to_one_match_also_saves_another_that_failed() {
    let mut playing = Playing::start();
    playing.storage.fail(true);
    playing.tap();
    playing.saver.finish().await;
    playing.storage.fail(false);

    let two = domain::NewMatch {
        settings: Default::default(),
        players: vec![None, None],
    };
    playing
        .saver
        .save(domain::Match::new(7.into(), two, NOW).unwrap());
    playing.saver.finish().await;
    assert_eq!(playing.storage.list().unwrap().matches.len(), 2);
}

#[tokio::test]
async fn a_match_deleted_while_its_save_waits_stays_deleted() {
    let mut playing = Playing::start();
    playing.storage.pause(true);
    playing.tap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    playing.tap();
    playing
        .saver
        .delete(playing.open.current().id().to_string());
    playing.storage.pause(false);
    playing.saver.finish().await;
    assert_eq!(playing.storage.list().unwrap().matches, []);
}
