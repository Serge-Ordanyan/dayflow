mod i18n;
mod model;
mod translate;

use i18n::{text, LANGS};
use leptos::{prelude::*, task::spawn_local};
use model::{new_id, Data, Side, Task};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::time::Duration;
use wasm_bindgen::JsValue;

const DATA_KEY: &str = "dayflow-tasks-v1";
const PREFS_KEY: &str = "dayflow-prefs";

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Prefs { ui: String, from: String, to: String, theme: String }

fn storage() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

fn load<T: DeserializeOwned + Default>(key: &str) -> T {
    storage().and_then(|s| s.get_item(key).ok().flatten())
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

fn store<T: Serialize>(key: &str, value: &T) -> bool {
    match (storage(), serde_json::to_string(value)) {
        (Some(s), Ok(json)) => s.set_item(key, &json).is_ok(),
        _ => false,
    }
}

fn load_prefs() -> Prefs {
    let mut p: Prefs = load(PREFS_KEY);
    if p.ui.is_empty() { p.ui = "en".into(); }
    if p.from.is_empty() { p.from = "hy".into(); }
    if p.to.is_empty() { p.to = "en".into(); }
    if p.theme.is_empty() {
        let dark = window().match_media("(prefers-color-scheme: dark)").ok().flatten().is_some_and(|m| m.matches());
        p.theme = if dark { "dark" } else { "light" }.into();
    }
    p
}

fn today(locale: &str) -> String {
    let options = js_sys::Object::new();
    for (k, v) in [("weekday", "long"), ("month", "long"), ("day", "numeric"), ("year", "numeric")] {
        let _ = js_sys::Reflect::set(&options, &JsValue::from_str(k), &JsValue::from_str(v));
    }
    js_sys::Date::new_0().to_locale_date_string(locale, &options).into()
}

/// Brings one translated row up to date with the right column's language.
fn update_translation(data: RwSignal<Data>, id: String, to: String) {
    let mut job = None;
    data.update(|d| {
        let Some(e) = d.eng.iter_mut().find(|e| e.id == id) else { return };
        let Some(t) = d.arm.iter().find(|t| Some(&t.id) == e.src.as_ref()) else { return };
        let from = t.lang.clone().unwrap_or_else(|| "hy".into());
        e.text = e.tr.get(&to).cloned().unwrap_or_else(|| if from == to { t.text.clone() } else { String::new() });
        e.lang = Some(to.clone());
        e.failed = false;
        e.pending = e.text.is_empty();
        if e.pending { job = Some((t.text.clone(), from)); }
    });
    let Some((asked, from)) = job else { return };
    spawn_local(async move {
        let out = translate::translate(&asked, &from, &to).await;
        data.update(|d| {
            let Some(e) = d.eng.iter_mut().find(|e| e.id == id) else { return };
            let same = d.arm.iter().any(|t| Some(&t.id) == e.src.as_ref() && t.text == asked);
            if !same || !e.pending || e.lang.as_deref() != Some(to.as_str()) { return; }
            e.pending = false;
            e.failed = out.is_none();
            e.text = out.clone().unwrap_or_default();
            if let Some(o) = out { e.tr.insert(to.clone(), o); }
        });
    });
}

#[component]
fn Row(side: Side, id: String, data: RwSignal<Data>, prefs: RwSignal<Prefs>) -> impl IntoView {
    let key = StoredValue::new(id.clone());
    // Separate memos, so an unrelated change never overwrites what is being typed.
    let task = move || data.with(|d| key.with_value(|id| d.find(side, id).cloned().unwrap_or_default()));
    let value = Memo::new(move |_| task().text);
    let done = Memo::new(move |_| task().done);
    let hint = move || {
        let t = task();
        let words = prefs.with(|p| text(&p.ui));
        if t.pending { words.translating } else if t.failed { words.failed } else { "" }
    };

    let edit = move |ev| {
        let new = event_target_value(&ev).trim().to_string();
        let id = key.get_value();
        let from = prefs.get_untracked().from;
        data.update(|d| {
            if new.is_empty() { d.remove(side, &id); return; }
            let Some(t) = d.list_mut(side).iter_mut().find(|t| t.id == id) else { return };
            t.text = new.clone();
            t.pending = false;
            t.failed = false;
            if side == Side::Left {
                t.lang = Some(from);
                if let Some(e) = d.eng.iter_mut().find(|e| e.src.as_deref() == Some(id.as_str())) { e.tr.clear(); }
            } else if t.src.is_some() {
                if let Some(lang) = t.lang.clone() { t.tr.insert(lang, new.clone()); }
            }
        });
        if side == Side::Left {
            let pair = data.with_untracked(|d| d.eng.iter().find(|e| e.src.as_deref() == Some(id.as_str())).map(|e| e.id.clone()));
            if let Some(pair) = pair { update_translation(data, pair, prefs.get_untracked().to); }
        }
    };

    view! {
        <div class="task" class:done=move || done.get()>
            <input type="checkbox" aria-label="Done" prop:checked=move || done.get()
                on:change=move |ev| data.update(|d| d.toggle(side, &key.get_value(), event_target_checked(&ev)))/>
            <input type="text" aria-label="Edit" prop:value=move || value.get() placeholder=hint on:change=edit/>
            <button class="delete" type="button" aria-label="Delete"
                on:click=move |_| data.update(|d| d.remove(side, &key.get_value()))>"×"</button>
        </div>
    }
}

fn options(selected: String) -> impl IntoView {
    LANGS.map(|(code, name)| view! { <option value=code selected=code == selected>{name}</option> })
}

#[component]
fn Column(side: Side, data: RwSignal<Data>, prefs: RwSignal<Prefs>) -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let words = move || prefs.with(|p| text(&p.ui));
    let lang = move || prefs.with(|p| if side == Side::Left { p.from.clone() } else { p.to.clone() });

    let change_lang = move |ev| {
        let code = event_target_value(&ev);
        prefs.update(|p| if side == Side::Left { p.from = code.clone() } else { p.to = code.clone() });
        if side == Side::Right {
            let ids: Vec<String> = data.with_untracked(|d| d.eng.iter().filter(|e| e.src.is_some()).map(|e| e.id.clone()).collect());
            for id in ids { update_translation(data, id, code.clone()); }
        }
    };

    let add = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let value = draft.get_untracked().trim().to_string();
        if value.is_empty() { return; }
        draft.set(String::new());
        let mut task = Task { id: new_id(), text: value, ..Default::default() };
        let mut pair = None;
        data.update(|d| {
            if side == Side::Left {
                task.lang = Some(prefs.get_untracked().from);
                let e = Task { id: new_id(), src: Some(task.id.clone()), ..Default::default() };
                pair = Some(e.id.clone());
                d.eng.push(e);
            }
            d.list_mut(side).push(task);
        });
        if let Some(id) = pair { update_translation(data, id, prefs.get_untracked().to); }
    };

    view! {
        <section class="column">
            <div class="colhead"><div>
                <div class="lang">{if side == Side::Left { "01" } else { "02" }}</div>
                <div class="heading"><select aria-label="Column language" on:change=change_lang>{options(lang())}</select></div>
            </div></div>
            <div class="tasks">
                <For each=move || data.with(|d| d.list(side).iter().map(|t| t.id.clone()).collect::<Vec<_>>())
                    key=|id| id.clone()
                    children=move |id| view! { <Row side=side id=id data=data prefs=prefs/> }/>
                <Show when=move || data.with(|d| d.list(side).is_empty())>
                    <div class="empty">{move || words().empty}</div>
                </Show>
            </div>
            <form class="add" on:submit=add>
                <input autocomplete="off" placeholder=move || text(&lang()).write
                    prop:value=move || draft.get() on:input=move |ev| draft.set(event_target_value(&ev))/>
                <button>{move || words().add}</button>
            </form>
            <div class="count">{move || words().count.replace("{n}", &data.with(|d| d.list(side).len()).to_string())}</div>
        </section>
    }
}

#[component]
fn App() -> impl IntoView {
    let mut saved: Data = load(DATA_KEY);
    saved.upgrade();
    let data = RwSignal::new(saved);
    let prefs = RwSignal::new(load_prefs());
    let stored = RwSignal::new(true);
    let armed = RwSignal::new(0u32);
    let words = move || prefs.with(|p| text(&p.ui));
    let percent = move || { let (d, n) = data.with(|x| x.progress()); if n == 0 { 0 } else { (d * 100 + n / 2) / n } };

    Effect::new(move |_| stored.set(data.with(|d| store(DATA_KEY, d))));
    Effect::new(move |_| prefs.with(|p| {
        store(PREFS_KEY, p);
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("data-theme", &p.theme);
            let _ = root.set_attribute("lang", &p.ui);
        }
    }));

    // Retry translations that were interrupted or failed last time.
    let to = prefs.get_untracked().to;
    let stale: Vec<String> = data.with_untracked(|d| d.eng.iter()
        .filter(|e| e.src.is_some() && (e.pending || e.failed || e.lang.as_ref() != Some(&to)))
        .map(|e| e.id.clone()).collect());
    for id in stale { update_translation(data, id, to.clone()); }

    let reset = move |_| {
        if armed.get_untracked() != 0 {
            armed.set(0);
            data.set(Data::default());
            return;
        }
        let ticket = (js_sys::Math::random() * 1e9) as u32 + 1;
        armed.set(ticket);
        set_timeout(move || if armed.get_untracked() == ticket { armed.set(0) }, Duration::from_secs(3));
    };

    view! {
        <main class="app">
            <header class="top">
                <div>
                    <div class="eyebrow">{move || words().eyebrow}</div>
                    <div class="brand">"Dayflow"<span style="color:#cbd1d8">"."</span></div>
                    <div class="sub">{move || words().sub}</div>
                </div>
                <div>
                    <div class="tools">
                        <select aria-label="Language" on:change=move |ev| prefs.update(|p| p.ui = event_target_value(&ev))>
                            {options(prefs.get_untracked().ui)}
                        </select>
                        <button class="utility" type="button" aria-label="Dark or light mode"
                            on:click=move |_| prefs.update(|p| p.theme = if p.theme == "dark" { "light" } else { "dark" }.into())>
                            {move || if prefs.with(|p| p.theme == "dark") { "☀" } else { "☾" }}
                        </button>
                    </div>
                    <div class="date">{move || today(words().locale)}</div>
                    <div class="date-sub" style="text-align:right;margin-top:5px">{move || words().planner}</div>
                </div>
            </header>
            <section class="summary">
                <div class="summary-line"><strong>{move || words().progress}</strong>
                    <span id="percent">{move || words().percent.replace("{p}", &percent().to_string())}</span></div>
                <div class="track"><div class="fill" style:width=move || format!("{}%", percent())></div></div>
                <div class="summary-bottom">
                    <span id="total">{move || {
                        let (d, n) = data.with(|x| x.progress());
                        words().total.replace("{d}", &d.to_string()).replace("{n}", &n.to_string())
                    }}</span>
                    <button class="utility" on:click=move |_| data.update(|d| d.clear_done())>{move || words().clear}</button>
                </div>
            </section>
            <div class="columns">
                <Column side=Side::Left data=data prefs=prefs/>
                <Column side=Side::Right data=data prefs=prefs/>
            </div>
            <footer class="footer">
                <span class="footer-note">{move || words().note}</span>
                <button class="utility" id="reset" on:click=reset>{move || if armed.get() == 0 { words().reset } else { words().confirm }}</button>
            </footer>
            <div class="notice" aria-live="polite">{move || if stored.get() { words().saved } else { words().unsaved }}</div>
        </main>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}
