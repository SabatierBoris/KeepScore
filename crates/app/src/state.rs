//! What the pages share: the open Match, and the time.

use dioxus::prelude::*;
use domain::{Match, NewMatch, OpenMatch, PlayerNumber, Refusal, Score};

/// Lives as long as the app. The Match is only kept in memory.
#[derive(Clone, Copy)]
pub struct State {
    open_match: Signal<Option<OpenMatch>>,
}

impl State {
    /// Makes the state available to every component below.
    pub fn provide() {
        use_context_provider(|| Self {
            open_match: Signal::new(None),
        });
    }

    pub fn get() -> Self {
        use_context()
    }

    pub fn open_match(&self) -> ReadSignal<Option<OpenMatch>> {
        self.open_match.into()
    }

    pub fn start(&mut self, new: NewMatch) -> Result<(), Refusal> {
        let new = Match::new(new, now())?;
        self.open_match.set(Some(OpenMatch::new(new)));
        Ok(())
    }

    pub fn tap(&mut self, player: PlayerNumber, by: Score) -> Result<(), Refusal> {
        match self.open_match.write().as_mut() {
            Some(open) => open.tap(player, by, now()),
            None => Ok(()),
        }
    }
}

#[cfg(not(test))]
pub fn now() -> domain::Time {
    let since_1970 = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    since_1970.as_millis() as domain::Time
}

#[cfg(test)]
pub use crate::test_app::now;
