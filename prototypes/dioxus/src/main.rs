// PROTOTYPE: throwaway scoring screen, to see whether Dioxus survives a real phone.
// Question: https://github.com/SabatierBoris/KeepScore/issues/6
use std::path::PathBuf;

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "patched")]
mod web_view_history;

fn main() {
    dioxus::launch(App);
}

/// Hundredths of a point, so scores stay exact.
type Cents = i64;

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    player: usize,
    cents: Cents,
}

#[derive(Clone, Serialize, Deserialize)]
struct Store {
    cold_starts: u32,
    players: Vec<String>,
    entries: Vec<Entry>,
}

impl Store {
    fn path() -> PathBuf {
        let cmdline = std::fs::read_to_string("/proc/self/cmdline").unwrap_or_default();
        let package = cmdline.split('\0').next().unwrap_or_default();
        PathBuf::from(format!("/data/data/{package}/files/PROTOTYPE-wipe-me.json"))
    }

    fn load() -> Self {
        let mut store = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|json| serde_json::from_str(&json).ok())
            .unwrap_or(Store {
                cold_starts: 0,
                players: ["Alice", "Bruno", "Chloé", "David"].map(String::from).to_vec(),
                entries: vec![],
            });
        store.cold_starts += 1;
        store.save();
        store
    }

    fn save(&self) {
        let path = Self::path();
        let temporary = path.with_extension("tmp");
        let result = std::fs::create_dir_all(path.parent().unwrap())
            .and_then(|_| std::fs::write(&temporary, serde_json::to_string(self).unwrap()))
            .and_then(|_| std::fs::rename(&temporary, &path));
        if let Err(error) = result {
            eprintln!("PROTOTYPE save failed: {error}");
        }
    }

    fn total(&self, player: usize) -> Cents {
        self.entries.iter().filter(|e| e.player == player).map(|e| e.cents).sum()
    }
}

static STORE: GlobalSignal<Store> = Signal::global(Store::load);

fn change(edit: impl FnOnce(&mut Store)) {
    let mut store = STORE.write();
    edit(&mut store);
    store.save();
}

fn show(cents: Cents) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let (whole, rest) = (cents.abs() / 100, cents.abs() % 100);
    match rest {
        0 => format!("{sign}{whole}"),
        r if r % 10 == 0 => format!("{sign}{whole}.{}", r / 10),
        r => format!("{sign}{whole}.{r:02}"),
    }
}

fn parse(text: &str) -> Option<Cents> {
    let text = text.trim().replace(',', ".");
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.as_str()),
    };
    let (whole, rest) = digits.split_once('.').unwrap_or((digits, ""));
    if rest.len() > 2 || (whole.is_empty() && rest.is_empty()) {
        return None;
    }
    if !whole.chars().chain(rest.chars()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let whole: Cents = if whole.is_empty() { 0 } else { whole.parse().ok()? };
    let rest: Cents = format!("{rest:0<2}").parse().ok()?;
    Some(sign * (whole.checked_mul(100)?.checked_add(rest)?))
}

#[derive(Clone, PartialEq, Routable)]
#[rustfmt::skip]
enum Route {
    #[layout(Frame)]
        #[route("/")]
        Home {},
        #[route("/match")]
        Scoring {},
        #[route("/player/:id")]
        Player { id: usize },
}

#[cfg(feature = "patched")]
#[component]
fn App() -> Element {
    use dioxus::{history::History, router::components::HistoryProvider};
    let history = web_view_history::use_web_view_history();
    rsx! {
        style { dangerous_inner_html: CSS }
        HistoryProvider {
            history: move |()| -> std::rc::Rc<dyn History> { history.clone() },
            Router::<Route> {}
        }
    }
}

#[cfg(not(feature = "patched"))]
#[component]
fn App() -> Element {
    rsx! {
        style { dangerous_inner_html: CSS }
        Router::<Route> {}
    }
}

/// Every screen shows the full state, so a lost or stale one is obvious.
#[component]
fn Frame() -> Element {
    let store = STORE.read();
    let pid = std::process::id();
    rsx! {
        main { Outlet::<Route> {} }
        footer {
            "starts={store.cold_starts} entries={store.entries.len()} pid={pid}"
        }
    }
}

#[component]
fn Home() -> Element {
    let navigator = use_navigator();
    rsx! {
        h1 { "Matches" }
        button { class: "wide", onclick: move |_| { navigator.push(Route::Scoring {}); }, "Open match" }
        button { class: "wide", onclick: move |_| change(|s| s.entries.clear()), "Clear scores" }
    }
}

#[component]
fn Scoring() -> Element {
    let navigator = use_navigator();
    let store = STORE.read();
    rsx! {
        h1 { "Scoring" }
        for (id, name) in store.players.iter().cloned().enumerate() {
            div { class: "row", key: "{id}",
                button { class: "name", onclick: move |_| { navigator.push(Route::Player { id }); }, "{name}" }
                button { onclick: move |_| change(|s| s.entries.push(Entry { player: id, cents: -100 })), "−1" }
                output { "{show(store.total(id))}" }
                button { onclick: move |_| change(|s| s.entries.push(Entry { player: id, cents: 100 })), "+1" }
                button { onclick: move |_| change(|s| s.entries.push(Entry { player: id, cents: 500 })), "+5" }
            }
        }
    }
}

#[component]
fn Player(id: usize) -> Element {
    let mut typed = use_signal(String::new);
    let store = STORE.read();
    let name = store.players.get(id).cloned().unwrap_or_default();
    let valid = parse(&typed.read());
    let entries: Vec<_> = store.entries.iter().enumerate().filter(|(_, e)| e.player == id)
        .map(|(index, e)| (index, show(e.cents))).rev().collect();
    let mut add = move || {
        if let Some(cents) = parse(&typed.read()) {
            change(|s| s.entries.push(Entry { player: id, cents }));
        } else {
            return;
        }
        typed.set(String::new());
    };
    rsx! {
        h1 { "Player" }
        label { "Name"
            input { value: "{name}", oninput: move |event| change(|s| s.players[id] = event.value()) }
        }
        label { "Exact score, such as -4.25"
            input { inputmode: "text", value: "{typed}",
                oninput: move |event| typed.set(event.value()),
                onkeydown: move |event| if event.key() == Key::Enter { add() },
            }
        }
        button { class: "wide", disabled: valid.is_none(), onclick: move |_| add(), "Add score" }
        p { "Total {show(store.total(id))}" }
        for (index, score) in entries {
            div { class: "row", key: "{index}",
                span { class: "name", "{score}" }
                button { onclick: move |_| change(|s| { s.entries.remove(index); }), "Delete" }
            }
        }
    }
}

const CSS: &str = r#"
:root { color-scheme: light dark; --bg: #fff; --fg: #1b1b1f; --soft: #e6e8f0; }
@media (prefers-color-scheme: dark) { :root { --bg: #131318; --fg: #eee; --soft: #33353f; } }
* { box-sizing: border-box; }
body { margin: 0; background: var(--bg); color: var(--fg); font: 18px system-ui, sans-serif; }
main { padding: 12px 12px 48px; max-width: 640px; margin: auto; }
h1 { font-size: 24px; margin: 8px 0 16px; }
.row { display: flex; gap: 8px; align-items: center; margin-bottom: 10px; }
button { min-width: 48px; min-height: 48px; border: 0; border-radius: 10px; background: var(--soft);
  color: inherit; font: inherit; touch-action: manipulation; }
button:active { filter: brightness(.8); }
button:disabled { opacity: .4; }
.name { flex: 1; text-align: left; padding: 0 12px; overflow: hidden; text-overflow: ellipsis; }
.wide { width: 100%; margin-bottom: 10px; }
output { min-width: 64px; text-align: center; font-size: 24px; font-variant-numeric: tabular-nums; }
label { display: block; margin-bottom: 12px; }
input { display: block; width: 100%; min-height: 48px; padding: 0 12px; font: inherit; color: inherit;
  background: var(--bg); border: 1px solid currentColor; border-radius: 10px; }
footer { position: fixed; bottom: 0; left: 0; right: 0; padding: 8px 12px; background: var(--soft); font: 13px monospace; }
"#;
