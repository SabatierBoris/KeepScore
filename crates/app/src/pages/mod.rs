//! One module per page.

mod about;
mod history;
mod match_list;
mod match_page;
mod match_settings;
mod new_match;
mod round_table;

pub use about::About;
pub use history::History;
pub use match_list::MatchList;
pub use match_page::Match;
pub use match_settings::MatchSettings;
pub use new_match::NewMatch;

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn match_list() {
        insta::assert_snapshot!(TestApp::at("/").html());
    }

    #[test]
    fn about() {
        insta::assert_snapshot!(TestApp::at("/about").html());
    }
}
