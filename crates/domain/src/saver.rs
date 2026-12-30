use std::{
    collections::BTreeMap,
    mem,
    sync::{Arc, Mutex},
};

use tokio::{
    sync::{Notify, watch},
    task::spawn_blocking,
};

use crate::{Match, MatchStorage};

/// Saves and deletes Matches in the background, so that the screen never waits.
///
/// It only writes the latest version of each Match. One that could not be saved is tried again
/// when anything else is saved.
#[derive(Clone)]
pub struct Saver(Arc<Shared>);

struct Shared {
    /// What is not done yet: the latest version of a Match, or `None` to delete it. The key is
    /// the name the storage gives it.
    waiting: Mutex<BTreeMap<String, Option<Match>>>,
    changed: Notify,
    status: watch::Sender<Status>,
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Status {
    working: bool,
    failed: bool,
}

impl Saver {
    /// Must be called inside a Tokio runtime.
    pub fn start(storage: Arc<dyn MatchStorage>) -> Self {
        let shared = Arc::new(Shared {
            waiting: Mutex::default(),
            changed: Notify::new(),
            status: watch::Sender::default(),
        });
        tokio::spawn(run(shared.clone(), storage));
        Self(shared)
    }

    pub fn save(&self, latest: Match) {
        self.add(latest.id().to_string(), Some(latest));
    }

    /// Deletes a Match, readable or not. `name` is the same as for [`MatchStorage::delete`].
    pub fn delete(&self, name: String) {
        self.add(name, None);
    }

    fn add(&self, name: String, version: Option<Match>) {
        self.0.waiting.lock().unwrap().insert(name, version);
        self.0.status.send_modify(|status| status.working = true);
        self.0.changed.notify_one();
    }

    /// Whether the last attempt left a Match unsaved.
    pub fn failed(&self) -> bool {
        self.0.status.borrow().failed
    }

    /// Waits until [`failed`](Self::failed) differs from `known`, and returns it.
    pub async fn failed_other_than(&self, known: bool) -> bool {
        let mut status = self.0.status.subscribe();
        let _ = status.wait_for(|status| status.failed != known).await;
        !known
    }

    /// Waits until everything was tried once.
    pub async fn finish(&self) {
        let mut status = self.0.status.subscribe();
        let _ = status.wait_for(|status| !status.working).await;
    }
}

async fn run(shared: Arc<Shared>, storage: Arc<dyn MatchStorage>) {
    loop {
        shared.changed.notified().await;
        let versions = mem::take(&mut *shared.waiting.lock().unwrap());
        let storage = storage.clone();
        let attempt = spawn_blocking(move || {
            let mut unsaved = versions;
            unsaved.retain(|name, version| {
                let done = match version {
                    Some(version) => storage.save(version),
                    None => storage.delete(name),
                };
                done.is_err()
            });
            unsaved
        });
        let unsaved = attempt.await.expect("a storage does not panic");

        let mut waiting = shared.waiting.lock().unwrap();
        let failed = !unsaved.is_empty();
        let newer = mem::take(&mut *waiting);
        let working = !newer.is_empty();
        *waiting = unsaved;
        waiting.extend(newer);
        // While the lock is held, so that a save asked meanwhile is not forgotten
        shared.status.send_replace(Status { working, failed });
    }
}
