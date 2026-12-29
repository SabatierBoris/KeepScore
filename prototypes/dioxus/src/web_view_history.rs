// PROTOTYPE. Copied from a comment on DioxusLabs/dioxus#5155.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use dioxus::core::spawn_forever;
use dioxus::document::EvalError;
use dioxus::history::{History, MemoryHistory};
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;

/// The router's history, kept in step with the WebView's own history.
///
/// The system BACK button goes to the WebView, which leaves the app when it has no
/// history of its own. So every router push also pushes a WebView entry tagged with
/// the router's depth, and every `popstate` (BACK, or a back or forward this type
/// asked the WebView for) moves the router to the depth of the entry it lands on. On
/// the first route both depths are 0, and BACK leaves the app as on the start
/// destination of a navigation graph.
///
/// It assumes it is the only writer of the WebView's history. `go_back` and `go_forward`
/// only ask the WebView to move: the route changes later, when the `popstate` arrives.
pub struct WebViewHistory {
    memory_history: MemoryHistory,
    depth: Cell<usize>,
    updater: RefCell<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl WebViewHistory {
    fn new() -> Self {
        Self {
            memory_history: MemoryHistory::default(),
            depth: Cell::new(0),
            updater: RefCell::new(None),
        }
    }

    fn move_to_depth(&self, target_depth: usize) {
        while self.depth.get() > target_depth && self.memory_history.can_go_back() {
            self.memory_history.go_back();
            self.depth.set(self.depth.get() - 1);
        }
        while self.depth.get() < target_depth && self.memory_history.can_go_forward() {
            self.memory_history.go_forward();
            self.depth.set(self.depth.get() + 1);
        }
        if self.depth.get() != target_depth {
            warn!(
                "The router stopped at depth {} while the WebView is at depth {target_depth}",
                self.depth.get()
            );
        }
        match &*self.updater.borrow() {
            Some(updater) => updater(),
            None => warn!("A WebView history change arrived before the router listened"),
        }
    }
}

impl History for WebViewHistory {
    fn current_route(&self) -> String {
        self.memory_history.current_route()
    }

    fn current_prefix(&self) -> Option<String> {
        self.memory_history.current_prefix()
    }

    fn can_go_back(&self) -> bool {
        self.memory_history.can_go_back()
    }

    /// Asks the WebView to go back; the router follows on the resulting `popstate`.
    fn go_back(&self) {
        if self.can_go_back() {
            run_web_view_script("history.back();".to_string());
        } else {
            warn!("Ignored a back navigation on the first route");
        }
    }

    fn can_go_forward(&self) -> bool {
        self.memory_history.can_go_forward()
    }

    /// Asks the WebView to go forward; the router follows on the resulting `popstate`.
    fn go_forward(&self) {
        if self.can_go_forward() {
            run_web_view_script("history.forward();".to_string());
        } else {
            warn!("Ignored a forward navigation on the last route");
        }
    }

    fn push(&self, route: String) {
        if route == self.memory_history.current_route() {
            return;
        }
        self.memory_history.push(route);
        self.depth.set(self.depth.get() + 1);
        run_web_view_script(format!(
            r#"history.pushState({{ depth: {} }}, "");"#,
            self.depth.get()
        ));
    }

    fn replace(&self, path: String) {
        self.memory_history.replace(path);
        run_web_view_script(format!(
            r#"history.replaceState({{ depth: {} }}, "");"#,
            self.depth.get()
        ));
    }

    fn updater(&self, callback: Arc<dyn Fn() + Send + Sync>) {
        *self.updater.borrow_mut() = Some(callback);
    }
}

/// Runs `script` and logs its failure. If the WebView call that starts the script fails,
/// the eval never resolves, so that case is not logged here.
fn run_web_view_script(script: String) {
    spawn_forever(async move {
        if let Err(error) = document::eval(&script).await {
            warn!("The WebView history may no longer match the router; {script} failed: {error:?}");
        }
    });
}

/// Creates the [`WebViewHistory`] and follows the WebView's `popstate` events. Pass the
/// result to a `HistoryProvider` around the router.
pub fn use_web_view_history() -> Rc<WebViewHistory> {
    use_hook(|| {
        let web_view_history = Rc::new(WebViewHistory::new());
        let followed_history = web_view_history.clone();
        spawn(async move {
            // An entry without a depth is sent as null: a message without data is
            // dropped before it reaches `recv`.
            let mut popstate_listener = document::eval(
                r#"
                window.addEventListener("popstate", (event) =>
                    dioxus.send(event.state === null ? 0 : (event.state.depth ?? null)));
                await new Promise(() => {});
                "#,
            );
            // A script error does not close the message channel, so `recv` alone would
            // wait forever.
            spawn(async move {
                if let Err(error) = popstate_listener.await {
                    warn!("BACK may not reach the router; the popstate listener failed: {error:?}");
                }
            });
            loop {
                match popstate_listener.recv::<usize>().await {
                    Ok(depth) => followed_history.move_to_depth(depth),
                    Err(EvalError::Serialization(error)) => {
                        warn!("Ignored a popstate event without a valid depth: {error}");
                    }
                    Err(error) => {
                        warn!("BACK no longer reaches the router: {error:?}");
                        break;
                    }
                }
            }
        });
        web_view_history
    })
}
