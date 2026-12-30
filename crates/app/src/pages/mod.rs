//! One module per page.

mod about;
mod match_list;
mod match_page;

pub use about::About;
pub use match_list::MatchList;
pub use match_page::Match;

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn match_list() {
        insta::assert_snapshot!(TestApp::at("/").html());
    }

    #[test]
    fn match_page() {
        insta::assert_snapshot!(TestApp::at("/match").html());
    }

    #[test]
    fn match_page_in_french() {
        insta::assert_snapshot!(TestApp::at("/match").html_in_french());
    }

    #[test]
    fn about() {
        insta::assert_snapshot!(TestApp::at("/about").html());
    }
}
