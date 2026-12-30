//! One module per page.

mod about;
mod match_list;

pub use about::About;
pub use match_list::MatchList;

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::{
        history::{History, MemoryHistory},
        prelude::*,
        router::components::HistoryProvider,
    };

    use crate::App;

    /// The HTML of the whole app, opened at `path`.
    fn html_at(path: &'static str) -> String {
        #[component]
        fn AppAt(path: &'static str) -> Element {
            rsx! {
                HistoryProvider {
                    history: move |_| Rc::new(MemoryHistory::with_initial_path(path)) as Rc<dyn History>,
                    App {}
                }
            }
        }

        let mut dom = VirtualDom::new_with_props(AppAt, AppAtProps { path });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn match_list_links_to_about() {
        insta::assert_snapshot!(html_at("/"));
    }

    #[test]
    fn about_links_back_to_the_match_list() {
        insta::assert_snapshot!(html_at("/about"));
    }
}
