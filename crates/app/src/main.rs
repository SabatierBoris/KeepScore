use dioxus::prelude::*;

// Not used yet: only sets up the dependency.
use domain as _;
use storage as _;

mod navigation;
mod pages;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<navigation::Route> {}
    }
}
