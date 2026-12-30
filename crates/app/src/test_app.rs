//! Runs the whole app in tests, with a stand-in for the web view and the phone.

use std::{
    any::Any,
    cell::{Cell, RefCell},
    collections::VecDeque,
    rc::Rc,
    sync::Arc,
    task::{Context, Poll, Waker},
    time::Duration,
};

use dioxus::{
    document::{Document, Eval, EvalError, Evaluator},
    history::{History, MemoryHistory},
    prelude::*,
    router::components::HistoryProvider,
};
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    SerializedPointerData, set_event_converter,
};
use domain::{Time, in_memory::InMemoryStorage};
use futures_util::FutureExt;
use serde_json::Value;
use tokio::runtime::{Builder, Runtime};

use crate::{
    App,
    state::{State, Storage},
    test_dom::TestDom,
};

thread_local! {
    static NOW: Cell<Time> = const { Cell::new(1_798_632_000_000) };
}

/// The time in the test, which only [`TestApp::wait`] changes.
pub fn now() -> Time {
    NOW.get()
}

/// Its elements are found by the name a screen reader gives them.
pub struct TestApp {
    dom: VirtualDom,
    page: TestDom,
    /// Makes the app's timers follow the time of the test.
    timers: Runtime,
    web_view: WebView,
    pub storage: Arc<InMemoryStorage>,
}

impl TestApp {
    /// The app, opened at `path`.
    pub fn at(path: &'static str) -> Self {
        Self::with_storage(path, Arc::default())
    }

    /// Closes the app and opens it again, with what it saved.
    pub fn restart(self) -> Self {
        Self::with_storage("/", self.storage)
    }

    pub fn with_storage(path: &'static str, storage: Arc<InMemoryStorage>) -> Self {
        #[component]
        fn AppAt(path: &'static str) -> Element {
            rsx! {
                HistoryProvider {
                    history: move |_| Rc::new(MemoryHistory::with_initial_path(path)) as Rc<dyn History>,
                    App {}
                }
            }
        }

        let web_view = WebView::default();
        let dom = VirtualDom::new_with_props(AppAt, AppAtProps { path })
            .with_root_context(Rc::new(web_view.clone()) as Rc<dyn Document>)
            .with_root_context(Storage(storage.clone()));
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let mut timers = Builder::new_current_thread();
        timers.enable_time().start_paused(true);
        let mut app = Self {
            dom,
            page: TestDom::default(),
            timers: timers.build().unwrap(),
            web_view,
            storage,
        };
        {
            let _runtime = app.timers.enter();
            app.dom.rebuild(&mut app.page);
        }
        app.settle();
        app.change_languages(&["en-US"]);
        app
    }

    /// Changes the languages of the phone.
    pub fn change_languages(&mut self, tags: &[&str]) {
        self.web_view.send("phone-languages", tags.into());
        self.settle();
    }

    pub fn html(&self) -> String {
        dioxus_ssr::render(&self.dom)
    }

    /// Taps the button or link called `name`.
    pub fn tap(&mut self, name: &str) {
        self.send_event("click", name, SerializedMouseData::default());
    }

    /// Holds the button called `name` long enough to be more than a tap, then lets go.
    pub fn hold(&mut self, name: &str) {
        self.send_event("pointerdown", name, pointer());
        self.wait(500);
        self.send_event("pointerup", name, pointer());
        self.tap(name);
    }

    /// Replaces the text of the field called `name`.
    pub fn type_into(&mut self, name: &str, text: &str) {
        self.send_event(
            "input",
            name,
            SerializedFormData::new(text.to_string(), vec![]),
        );
    }

    fn send_event(&mut self, event: &str, name: &str, data: impl Any) {
        let element = self.page.find(event, name);
        let data: Rc<dyn Any> = Rc::new(PlatformEventData::new(Box::new(data)));
        self.dom
            .runtime()
            .handle_event(event, Event::new(data, true), element);
        self.settle();
    }

    /// Lets time pass.
    pub fn wait(&mut self, milliseconds: Time) {
        NOW.set(NOW.get() + milliseconds);
        let duration = Duration::from_millis(milliseconds as u64);
        self.timers.block_on(tokio::time::advance(duration));
        self.settle();
    }

    pub fn press_back(&mut self) {
        self.web_view.send("phone-back", true.into());
        self.settle();
    }

    pub fn html_in_french(mut self) -> String {
        self.change_languages(&["fr-FR"]);
        self.html()
    }

    /// The last script that called this method of `phone`.
    pub fn last_call(&self, method: &str) -> String {
        let scripts = self.web_view.0.borrow();
        let call = scripts.iter().rev().find(|script| {
            script.source.contains("window.phone?.") && script.source.contains(method)
        });
        call.unwrap_or_else(|| panic!("{method} was not called"))
            .source
            .clone()
    }

    /// Runs effects and tasks until nothing is left to do, and everything is saved.
    fn settle(&mut self) {
        self.run_tasks();
        let saver = self
            .dom
            .in_scope(ScopeId::APP, || consume_context::<State>().saver());
        self.timers.block_on(saver.finish());
        self.run_tasks();
    }

    fn run_tasks(&mut self) {
        let _runtime = self.timers.enter();
        while self.dom.wait_for_work().now_or_never().is_some() {
            self.dom.render_immediate(&mut self.page);
        }
    }
}

/// A finger somewhere on the screen. The type can only be built from what the web view sends.
fn pointer() -> SerializedPointerData {
    serde_json::from_value(serde_json::json!({
        "alt_key": false, "ctrl_key": false, "meta_key": false, "shift_key": false,
        "button": 0, "buttons": 1, "client_x": 0.0, "client_y": 0.0, "offset_x": 0.0,
        "offset_y": 0.0, "page_x": 0.0, "page_y": 0.0, "screen_x": 0.0, "screen_y": 0.0,
        "pointer_id": 1, "width": 1.0, "height": 1.0, "pressure": 0.5,
        "tangential_pressure": 0.0, "tilt_x": 0, "tilt_y": 0, "twist": 0,
        "pointer_type": "touch", "is_primary": true,
    }))
    .unwrap()
}

/// Records the scripts the app runs, and can send messages back to them.
#[derive(Clone, Default)]
struct WebView(Rc<RefCell<Vec<Script>>>);

struct Script {
    source: String,
    messages: Rc<RefCell<Messages>>,
}

#[derive(Default)]
struct Messages {
    waiting: VecDeque<Value>,
    waker: Option<Waker>,
}

impl WebView {
    /// Sends `message` to the app from the script that listens to `event`.
    fn send(&self, event: &str, message: Value) {
        let scripts = self.0.borrow();
        let listener = scripts
            .iter()
            .rev()
            .find(|script| script.source.contains(event))
            .unwrap_or_else(|| panic!("nothing listens to {event}"));
        let mut messages = listener.messages.borrow_mut();
        messages.waiting.push_back(message);
        if let Some(waker) = messages.waker.take() {
            waker.wake();
        }
    }
}

impl Document for WebView {
    fn eval(&self, source: String) -> Eval {
        let messages = Rc::<RefCell<Messages>>::default();
        self.0.borrow_mut().push(Script {
            source,
            messages: messages.clone(),
        });
        // The app may use the result for as long as it runs, so it is never freed
        let owner = Box::leak(Box::<Owner>::default());
        Eval::new(owner.insert(Box::new(Running(messages)) as Box<dyn Evaluator>))
    }

    /// Styles and titles are not under test.
    fn create_head_component(&self) -> bool {
        false
    }
}

/// A script that never ends.
struct Running(Rc<RefCell<Messages>>);

impl Evaluator for Running {
    fn send(&self, _: Value) -> Result<(), EvalError> {
        Ok(())
    }

    fn poll_recv(&mut self, context: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        let mut messages = self.0.borrow_mut();
        match messages.waiting.pop_front() {
            Some(message) => Poll::Ready(Ok(message)),
            None => {
                messages.waker = Some(context.waker().clone());
                Poll::Pending
            }
        }
    }

    fn poll_join(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
        Poll::Pending
    }
}
