//! Which page each route opens, and where Back leads.

use dioxus::prelude::*;

use crate::{
    announcer::{Announcer, SpokenTexts},
    pages::{About, History, Match, MatchList, MatchSettings, NewMatch},
    platform,
    sheet::Sheets,
    state::State,
};

#[derive(Clone, Debug, PartialEq, Routable)]
#[rustfmt::skip]
pub enum Route {
    #[layout(Frame)]
        #[route("/")]
        MatchList {},
        #[route("/new")]
        NewMatch {},
        #[route("/match")]
        Match {},
        #[route("/match/history")]
        History {},
        #[route("/match/settings")]
        MatchSettings {},
        #[route("/about")]
        About {},
}

impl Route {
    /// The page Back leads to, or `None` if Back leaves the app.
    pub fn parent(&self) -> Option<Route> {
        match self {
            Route::MatchList {} => None,
            Route::History {} | Route::MatchSettings {} => Some(Route::Match {}),
            Route::NewMatch {} | Route::Match {} | Route::About {} => Some(Route::MatchList {}),
        }
    }
}

/// Goes up one page, whatever was shown before.
pub fn go_back() {
    if let Some(parent) = router().current::<Route>().parent() {
        navigator().replace(parent);
    }
}

/// Around every page: connects the phone's Back to the router.
#[component]
fn Frame() -> Element {
    let state = State::get();
    // The app opens on the last Match, if there is one
    use_hook(|| {
        let first = router().current::<Route>() == Route::MatchList {};
        if first && state.open_match().peek().is_some() {
            navigator().replace(Route::Match {});
        }
    });
    let sheets = Sheets::provide();
    Announcer::provide();
    let route = use_route::<Route>();
    // The phone handles Back itself on the first page, with its own animation for leaving.
    use_effect(use_reactive!(|route| {
        platform::handle_back(route.parent().is_some() || sheets.any())
    }));

    use_future(move || async move {
        let mut presses = platform::back_presses();
        while presses.next().await {
            if !sheets.close_top() {
                go_back();
            }
        }
    });

    rsx! {
        SpokenTexts {}
        main {
            Outlet::<Route> {}
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn back_goes_up_one_page() {
        let mut app = TestApp::at("/about");
        assert!(app.last_call("handleBack").ends_with("(true)"));

        app.press_back();

        assert!(app.html().contains("<h1>Matches</h1>"));
        assert!(app.last_call("handleBack").ends_with("(false)"));
    }

    #[test]
    fn a_late_back_on_the_first_page_changes_nothing() {
        let mut app = TestApp::at("/");
        app.press_back();
        assert!(app.html().contains("<h1>Matches</h1>"));
    }
}
