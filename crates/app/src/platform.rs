//! What the app asks of the phone, and what the phone tells it.
//!
//! On Android, `MainActivity` puts a `phone` object in the web view and sends it events. The
//! desktop version has no such object, so requests do nothing there.

use dioxus::{document::Eval, prelude::*};

/// Calls one method of `MainActivity`'s `Phone`.
fn call(method_and_arguments: &str) {
    document::eval(&format!("window.phone?.{method_and_arguments}"));
}

/// Chooses who handles Back: the app, through [`back_presses`], or the phone, which leaves the app.
pub fn handle_back(by_the_app: bool) {
    call(&format!("handleBack({by_the_app})"));
}

/// Keeps the screen awake for as long as the calling component is shown.
pub fn use_screen_awake() {
    use_effect(|| call("keepScreenAwake(true)"));
    use_drop(|| call("keepScreenAwake(false)"));
}

/// Back presses: the phone's button or gesture, or Escape on a keyboard.
pub fn back_presses() -> BackPresses {
    BackPresses(document::eval(
        r#"
        window.addEventListener("phone-back", () => dioxus.send(true));
        window.addEventListener("keydown", (event) => {
            if (event.key === "Escape") dioxus.send(true);
        });
        await new Promise(() => {});
        "#,
    ))
}

pub struct BackPresses(Eval);

impl BackPresses {
    /// Waits for the next press. Returns `false` if the web view stopped sending them.
    pub async fn next(&mut self) -> bool {
        self.0.recv::<bool>().await.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use crate::test_app::TestApp;

    #[test]
    fn the_screen_stays_awake_only_while_a_match_is_open() {
        let mut app = TestApp::at("/match");
        assert!(app.last_call("keepScreenAwake").ends_with("(true)"));

        app.press_back();

        assert!(app.last_call("keepScreenAwake").ends_with("(false)"));
    }
}
