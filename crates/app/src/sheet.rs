//! What opens on top of a page: menus, questions and small forms.

use dioxus::prelude::*;

use crate::i18n::text;

/// The sheets that are open, the last one on top. Back closes them before leaving the page.
#[derive(Clone, Copy)]
pub struct Sheets(Signal<Vec<(ScopeId, EventHandler)>>);

impl Sheets {
    pub fn provide() -> Self {
        use_context_provider(|| Self(Signal::new(vec![])))
    }

    pub fn any(&self) -> bool {
        !self.0.read().is_empty()
    }

    /// Returns `false` if none is open.
    pub fn close_top(&self) -> bool {
        let top = self.0.peek().last().map(|(_, close)| *close);
        top.inspect(|close| close.call(())).is_some()
    }
}

/// A sheet at the bottom of the screen. The page behind cannot be used while it is open.
///
/// The parent shows and hides it. When its title changes, screen readers read it again.
#[component]
pub fn Sheet(
    title: String,
    on_close: EventHandler,
    /// The ID of the element that opened it, which gets the focus back. By default, it is the
    /// one that has the focus.
    opener: Option<String>,
    children: Element,
) -> Element {
    let Sheets(mut sheets) = use_context();
    let scope = dioxus::core::current_scope_id();
    use_hook(|| sheets.write().push((scope, on_close)));
    use_drop(move || {
        sheets.write().retain(|(open, _)| *open != scope);
        // The browser only gives the focus back when a dialog closes, not when it is
        // removed. By the next frame, it is removed.
        document::eval(
            "const opener = window.sheetOpeners.pop(); requestAnimationFrame(() => opener?.focus());",
        );
    });

    // The page changes before this runs, so the last dialog is this one
    use_hook(|| {
        let opener = match opener {
            Some(id) => format!("document.getElementById({id:?})"),
            None => "document.activeElement".to_string(),
        };
        document::eval(&format!("(window.sheetOpeners ??= []).push({opener})"));
    });
    use_effect(use_reactive!(|title| {
        let _ = title;
        document::eval(
            r#"
            const dialog = [...document.querySelectorAll("dialog")].at(-1);
            if (!dialog.open) {
                // Back closes it, through the app
                dialog.addEventListener("cancel", (event) => event.preventDefault());
                dialog.showModal();
            }
            dialog.focus();
            "#,
        );
    }));

    rsx! {
        dialog {
            aria_label: title.clone(),
            tabindex: "-1",
            // Around the sheet
            onclick: move |_| on_close.call(()),
            div { class: "sheet", onclick: |event| event.stop_propagation(),
                div { class: "sheet-top",
                    h2 { {title.clone()} }
                    button { class: "icon", aria_label: text!("close"), onclick: move |_| on_close.call(()), "✕" }
                }
                {children}
            }
        }
    }
}
