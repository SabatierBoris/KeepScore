//! Runs the whole app in tests, with a stand-in for the web view and the phone.

use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::Rc,
    task::{Context, Poll, Waker},
};

use dioxus::{
    core::NoOpMutations,
    document::{Document, Eval, EvalError, Evaluator},
    history::{History, MemoryHistory},
    prelude::*,
    router::components::HistoryProvider,
};
use futures_util::FutureExt;
use serde_json::Value;

use crate::App;

pub struct TestApp {
    dom: VirtualDom,
    web_view: WebView,
}

impl TestApp {
    /// The app, opened at `path`.
    pub fn at(path: &'static str) -> Self {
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
            .with_root_context(Rc::new(web_view.clone()) as Rc<dyn Document>);
        let mut app = Self { dom, web_view };
        app.dom.rebuild_in_place();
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

    /// Runs effects and tasks until nothing is left to do.
    fn settle(&mut self) {
        while self.dom.wait_for_work().now_or_never().is_some() {
            self.dom.render_immediate(&mut NoOpMutations);
        }
    }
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
