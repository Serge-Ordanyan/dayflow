use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Same JSON shape as the JavaScript version, so saved tasks carry over.
#[derive(Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    pub text: String,
    pub done: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    pub tr: BTreeMap<String, String>,
    pub pending: bool,
    pub failed: bool,
}

/// `arm` is the left (source) column, `eng` is the right (translated) column.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Data {
    pub arm: Vec<Task>,
    pub eng: Vec<Task>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Side { Left, Right }

pub fn new_id() -> String {
    format!("{:x}{:x}", js_sys::Date::now() as u64, (js_sys::Math::random() * 1e9) as u64)
}

impl Data {
    pub fn list(&self, side: Side) -> &Vec<Task> {
        match side { Side::Left => &self.arm, Side::Right => &self.eng }
    }

    pub fn list_mut(&mut self, side: Side) -> &mut Vec<Task> {
        match side { Side::Left => &mut self.arm, Side::Right => &mut self.eng }
    }

    pub fn find(&self, side: Side, id: &str) -> Option<&Task> {
        self.list(side).iter().find(|t| t.id == id)
    }

    /// Fill in fields that older saved data does not have.
    pub fn upgrade(&mut self) {
        for t in &mut self.arm {
            if t.id.is_empty() { t.id = new_id(); }
            t.lang.get_or_insert_with(|| "hy".into());
        }
        for e in &mut self.eng {
            if e.id.is_empty() { e.id = new_id(); }
            if e.src.is_some() {
                let lang = e.lang.get_or_insert_with(|| "en".into()).clone();
                if e.tr.is_empty() && !e.text.is_empty() { e.tr.insert(lang, e.text.clone()); }
            }
        }
    }

    pub fn toggle(&mut self, side: Side, id: &str, done: bool) {
        let Some(t) = self.list_mut(side).iter_mut().find(|t| t.id == id) else { return };
        t.done = done;
        let pair = match side {
            Side::Left => self.eng.iter_mut().find(|e| e.src.as_deref() == Some(id)),
            Side::Right => {
                let src = self.eng.iter().find(|e| e.id == id).and_then(|e| e.src.clone());
                self.arm.iter_mut().find(|t| Some(&t.id) == src.as_ref())
            }
        };
        if let Some(p) = pair { p.done = done; }
    }

    pub fn remove(&mut self, side: Side, id: &str) {
        self.list_mut(side).retain(|t| t.id != id);
        if side == Side::Left { self.eng.retain(|e| e.src.as_deref() != Some(id)); }
    }

    pub fn clear_done(&mut self) {
        self.arm.retain(|t| !t.done);
        self.eng.retain(|t| !t.done);
    }

    /// (done, total), counting a task and its translation once.
    pub fn progress(&self) -> (usize, usize) {
        let extra = self.eng.iter().filter(|e| !self.arm.iter().any(|t| Some(&t.id) == e.src.as_ref()));
        let all: Vec<&Task> = self.arm.iter().chain(extra).collect();
        (all.iter().filter(|t| t.done).count(), all.len())
    }
}
