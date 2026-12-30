use dioxus::prelude::*;

// Not used yet: only sets up the dependency.
use domain as _;
use storage as _;

mod navigation;
mod pages;
mod platform;
#[cfg(test)]
mod test_app;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<navigation::Route> {}
    }
}
