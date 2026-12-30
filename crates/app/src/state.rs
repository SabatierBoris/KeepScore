//! What the pages share: the open Match, whether it is saved, and the time. Only this module
//! uses the saver and the storage.

use std::sync::Arc;

use dioxus::prelude::*;
use domain::{
    Match, MatchId, MatchStorage, NewMatch, OpenMatch, PlayerNumber, Refusal, Round, Saver, Score,
    Settings, Unreadable,
};
use uuid::Uuid;

/// Where the app keeps its data, given to it at launch.
#[derive(Clone)]
pub struct Storage(pub Arc<dyn MatchStorage>);

/// Lives as long as the app.
#[derive(Clone, Copy)]
pub struct State {
    /// Every readable Match, including the open one, in the order of the Match list.
    matches: Signal<Vec<Match>>,
    unreadable: Signal<Vec<Unreadable>>,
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
            let mut listing = storage.list().unwrap_or_default();
            Match::sort_for_list(&mut listing.matches);
            let latest = listing.matches.first().cloned();
            dioxus::core::provide_root_context(Self {
                matches: Signal::new(listing.matches),
                unreadable: Signal::new(listing.unreadable),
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

    pub fn matches(&self) -> ReadSignal<Vec<Match>> {
        self.matches.into()
    }

    pub fn unreadable(&self) -> ReadSignal<Vec<Unreadable>> {
        self.unreadable.into()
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
        self.save(&new);
        self.open_match.set(Some(OpenMatch::new(new)));
        Ok(())
    }

    /// Opens a Match of the list.
    pub fn open(&mut self, id: MatchId) {
        let current = self
            .open_match
            .peek()
            .as_ref()
            .map(|open| open.current().id());
        // Opening the same one again keeps its merging taps
        if current != Some(id) {
            let found = self
                .matches
                .peek()
                .iter()
                .find(|listed| listed.id() == id)
                .cloned();
            self.open_match.set(found.map(OpenMatch::new));
        }
    }

    pub fn delete(&mut self, id: MatchId) {
        if self
            .open_match
            .peek()
            .as_ref()
            .is_some_and(|open| open.current().id() == id)
        {
            self.open_match.set(None);
        }
        self.matches.write().retain(|listed| listed.id() != id);
        self.saver.read().delete(id.to_string());
    }

    pub fn delete_unreadable(&mut self, name: &str) {
        self.unreadable.write().retain(|listed| listed.name != name);
        self.saver.read().delete(name.to_string());
    }

    pub fn tap(&mut self, player: PlayerNumber, by: Score) -> Result<(), Refusal> {
        self.change(|open| open.tap(player, by, now()))
    }

    pub fn add(&mut self, player: PlayerNumber, score: Score) -> Result<(), Refusal> {
        self.change(|open| open.add(player, score, now()))
    }

    pub fn set_in_round(&mut self, player: PlayerNumber, score: Option<Score>) {
        let _ = self.change(|open| {
            open.set_in_round(player, score, now());
            Ok(())
        });
    }

    pub fn close_round(&mut self) -> Result<(), Refusal> {
        self.change(|open| open.close_round(now()))
    }

    /// Corrects a closed Round, given its place in the Match.
    pub fn correct_round(&mut self, place: usize, round: Round) -> Result<(), Refusal> {
        self.change(|open| open.correct_round(place, round, now()))
    }

    pub fn delete_round(&mut self, place: usize) {
        let _ = self.change(|open| {
            open.delete_round(place, now());
            Ok(())
        });
    }

    /// Corrects an Entry, given its place in the Match.
    pub fn correct(&mut self, place: usize, score: Score) -> Result<(), Refusal> {
        self.change(|open| open.correct(place, score, now()))
    }

    pub fn delete_entry(&mut self, place: usize) {
        let _ = self.change(|open| {
            open.delete(place, now());
            Ok(())
        });
    }

    pub fn change_settings(&mut self, settings: Settings) -> Result<(), Refusal> {
        self.change(|open| open.change_settings(settings, now()))
    }

    pub fn undo(&mut self) {
        let _ = self.change(|open| {
            open.undo(now());
            Ok(())
        });
    }

    /// Changes the open Match and saves it, unless the rules refuse.
    fn change(
        &mut self,
        action: impl FnOnce(&mut OpenMatch) -> Result<(), Refusal>,
    ) -> Result<(), Refusal> {
        let mut open_match = self.open_match;
        if let Some(open) = open_match.write().as_mut() {
            action(open)?;
            self.save(open.current());
        }
        Ok(())
    }

    fn save(&mut self, latest: &Match) {
        self.saver.read().save(latest.clone());
        let mut matches = self.matches.write();
        matches.retain(|listed| listed.id() != latest.id());
        matches.push(latest.clone());
        Match::sort_for_list(&mut matches);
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
        app.tap("Menu");
        app.tap("About");
        assert!(app.html().contains("class=\"banner\""));

        app.storage.fail(false);
        app.press_back();
        app.tap("Player 1, Player 2 30 Dec 2026");
        assert!(
            app.html().contains("class=\"banner\""),
            "not tried again before a change"
        );
        app.tap("Player 1: plus 1");
        assert!(!app.html().contains("Not saved"));
        assert!(app.restart().html().contains("<strong>2</strong>"));
    }
}
