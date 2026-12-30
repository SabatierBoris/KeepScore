//! What the app asks of the phone, and what the phone tells it.
//!
//! On Android, `MainActivity` puts a `phone` object in the web view and sends it events. The
//! desktop version has no such object, so requests do nothing there.

use dioxus::{document::Eval, prelude::*};

/// The folder that holds everything the app keeps.
#[cfg_attr(test, allow(dead_code, reason = "tests keep Matches in memory"))]
pub fn data_folder() -> std::path::PathBuf {
    // On Android, MainActivity sets the first one
    let folder = std::env::var_os("KEEPSCORE_DATA").map(Into::into);
    folder.unwrap_or_else(|| {
        std::env::home_dir()
            .unwrap_or_default()
            .join(".local/share/keepscore-dev")
    })
}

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

/// The phone's languages by preference, such as "fr-FR", kept up to date.
pub fn use_languages() -> ReadSignal<Option<Vec<String>>> {
    let mut languages = use_signal(|| None);
    use_future(move || async move {
        let mut changes = document::eval(
            r#"
            const send = () =>
                dioxus.send(window.phone ? window.phone.languages().split(",") : [...navigator.languages]);
            window.addEventListener("phone-languages", send);
            send();
            await new Promise(() => {});
            "#,
        );
        while let Ok(list) = changes.recv::<Vec<String>>().await {
            languages.set(Some(list));
        }
    });
    languages.into()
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
