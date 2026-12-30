//! What the pages share: the open Match, whether it is saved, and the time. Only this module
//! uses the saver and the storage.

use std::sync::Arc;

use dioxus::prelude::*;
use domain::{Match, MatchStorage, NewMatch, OpenMatch, PlayerNumber, Refusal, Saver, Score};
use uuid::Uuid;

/// Where the app keeps its data, given to it at launch.
#[derive(Clone)]
pub struct Storage(pub Arc<dyn MatchStorage>);

/// Lives as long as the app.
#[derive(Clone, Copy)]
pub struct State {
    open_match: Signal<Option<OpenMatch>>,
    saver: CopyValue<Saver>,
    save_failed: Signal<bool>,
}

impl State {
    /// Makes the state available to every component below, and opens the last Match.
    pub fn provide() {
        let state = use_hook(|| {
            let Storage(storage) = consume_context();
            // If the folder cannot be read, saving fails too, which shows the warning
            let listing = storage.list().unwrap_or_default();
            let latest = listing.matches.into_iter().max_by_key(Match::changed_at);
            dioxus::core::provide_root_context(Self {
                open_match: Signal::new(latest.map(OpenMatch::new)),
                saver: CopyValue::new(Saver::start(storage)),
                save_failed: Signal::new(false),
            })
        });
        use_future(move || async move {
            let mut save_failed = state.save_failed;
            let saver = state.saver.read().clone();
            loop {
                let known = *save_failed.peek();
                save_failed.set(saver.failed_other_than(known).await);
            }
        });
    }

    pub fn get() -> Self {
        use_context()
    }

    pub fn open_match(&self) -> ReadSignal<Option<OpenMatch>> {
        self.open_match.into()
    }

    #[cfg(test)]
    pub fn saver(&self) -> Saver {
        self.saver.read().clone()
    }

    /// Whether the last changes are only in memory.
    pub fn save_failed(&self) -> ReadSignal<bool> {
        self.save_failed.into()
    }

    pub fn start(&mut self, new: NewMatch) -> Result<(), Refusal> {
        let id = Uuid::new_v4().as_u128().into();
        let new = Match::new(id, new, now())?;
        self.saver.read().save(new.clone());
        self.open_match.set(Some(OpenMatch::new(new)));
        Ok(())
    }

    pub fn tap(&mut self, player: PlayerNumber, by: Score) -> Result<(), Refusal> {
        self.change(|open| open.tap(player, by, now()))
    }

    /// Changes the open Match and saves it, unless the rules refuse.
    fn change(
        &mut self,
        action: impl FnOnce(&mut OpenMatch) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        if let Some(open) = self.open_match.write().as_mut() {
            action(open)?;
            self.saver.read().save(open.current().clone());
        }
        Ok(())
    }
}

#[cfg(not(test))]
pub fn now() -> domain::Time {
    let since_1970 = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    since_1970.as_millis() as domain::Time
}

#[cfg(test)]
pub use crate::test_app::now;

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn the_app_reopens_the_last_changed_match() {
        let mut app = TestApp::at("/new");
        app.type_into("Game", "Rummy");
        app.tap("Start");
        app.wait(1);
        app.press_back();
        app.tap("New Match");
        app.type_into("Game", "Carcassonne");
        app.tap("Start");
        app.tap("Player 1: plus 1");

        let mut app = app.restart();
        let html = app.html();
        assert!(html.contains("<h1>Carcassonne</h1>") && html.contains("<strong>1</strong>"));
        assert!(
            !html.contains("class=\"bubble "),
            "the next tap starts a new Entry"
        );

        app.press_back();
        assert!(app.html().contains("<h1>Matches</h1>"));
    }

    #[test]
    fn a_failed_save_shows_a_warning_on_every_page_until_a_save_succeeds() {
        let mut app = TestApp::at("/new");
        app.tap("Start");
        assert!(!app.html().contains("Not saved"));

        app.storage.fail(true);
        app.tap("Player 1: plus 1");
        insta::assert_snapshot!(app.html());
        app.press_back();
        assert!(app.html().contains("class=\"banner\""));
        app.tap("About");
        assert!(app.html().contains("class=\"banner\""));

        app.storage.fail(false);
        app.press_back();
        app.tap("Player 1, Player 2");
        assert!(
            app.html().contains("class=\"banner\""),
            "not tried again before a change"
        );
        app.tap("Player 1: plus 1");
        assert!(!app.html().contains("Not saved"));
        assert!(app.restart().html().contains("<strong>2</strong>"));
    }
}
