//! A Match storage for tests, which can be slow or fail.

use std::{
    collections::BTreeMap,
    sync::{
        Condvar, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

use crate::{Listing, Match, MatchId, MatchStorage, StorageError, Unreadable};

#[derive(Default)]
pub struct InMemoryStorage {
    matches: Mutex<BTreeMap<MatchId, Match>>,
    unreadable: Mutex<Vec<Unreadable>>,
    fails: AtomicBool,
    /// Every version ever saved, oldest first.
    log: Mutex<Vec<Match>>,
    paused: Mutex<bool>,
    resumed: Condvar,
}

impl InMemoryStorage {
    pub fn with_unreadable(self, unreadable: Unreadable) -> Self {
        self.unreadable.lock().unwrap().push(unreadable);
        self
    }

    /// Makes every save fail, or work again.
    pub fn fail(&self, fails: bool) {
        self.fails.store(fails, Ordering::SeqCst);
    }

    /// Makes every save wait until this is called again with `false`.
    pub fn pause(&self, paused: bool) {
        *self.paused.lock().unwrap() = paused;
        self.resumed.notify_all();
    }

    pub fn log(&self) -> Vec<Match> {
        self.log.lock().unwrap().clone()
    }
}

impl MatchStorage for InMemoryStorage {
    fn list(&self) -> Result<Listing, StorageError> {
        Ok(Listing {
            matches: self.matches.lock().unwrap().values().cloned().collect(),
            unreadable: self.unreadable.lock().unwrap().clone(),
        })
    }

    fn save(&self, saved: &Match) -> Result<(), StorageError> {
        let paused = self.paused.lock().unwrap();
        drop(self.resumed.wait_while(paused, |paused| *paused).unwrap());
        if self.fails.load(Ordering::SeqCst) {
            return Err(StorageError("told to fail".to_string()));
        }
        self.log.lock().unwrap().push(saved.clone());
        self.matches
            .lock()
            .unwrap()
            .insert(saved.id(), saved.clone());
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<(), StorageError> {
        if self.fails.load(Ordering::SeqCst) {
            return Err(StorageError("told to fail".to_string()));
        }
        let mut matches = self.matches.lock().unwrap();
        matches.retain(|id, _| id.to_string() != name);
        let mut unreadable = self.unreadable.lock().unwrap();
        unreadable.retain(|unreadable| unreadable.name != name);
        Ok(())
    }
}
