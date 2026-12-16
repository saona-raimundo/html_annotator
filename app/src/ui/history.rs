//! Undo and redo. Every change the reader makes to the annotations, a
//! comment, a highlight, an edit, a deletion or an import into the open
//! document, is one step of a history that can be walked back and forth,
//! with the buttons between + and the download icon or with the keys
//! editors use.
//!
//! A step keeps only the annotations it touched, as they were before it and
//! as they are after, each with its place in the list: undoing takes the
//! after out and puts the before back, and redoing does the reverse. A
//! document opened starts a history of its own, from the annotations it
//! came with: those this browser kept, those the file carried and those
//! chosen beside it.

use std::collections::{HashMap, HashSet};

use html_annotator::Annotation;
use leptos::prelude::*;
use wasm_bindgen::JsValue;

use super::{Editing, Overlay, Ui, icons};

/// The steps that can be undone, the last one last, and those undone that
/// can be redone, the next one last.
#[derive(Clone, Debug, Default)]
pub struct History {
    undo: Vec<Step>,
    redo: Vec<Step>,
}

impl History {
    /// What *Undo* would undo, such as "the new comment".
    pub fn to_undo(&self) -> Option<&str> {
        self.undo.last().map(|step| step.what.as_str())
    }

    /// What *Redo* would redo.
    pub fn to_redo(&self) -> Option<&str> {
        self.redo.last().map(|step| step.what.as_str())
    }
}

/// One change: what it was, and the annotations it touched, before and
/// after, each at its index in the list it was in.
#[derive(Clone, Debug)]
struct Step {
    what: String,
    before: Vec<(usize, Annotation)>,
    after: Vec<(usize, Annotation)>,
}

impl Step {
    /// The step from `before` to `after`, or `None` when nothing changed.
    fn between(what: String, before: &[Annotation], after: &[Annotation]) -> Option<Step> {
        let step = Step {
            what,
            before: touched(before, &by_id(after)),
            after: touched(after, &by_id(before)),
        };
        (!step.before.is_empty() || !step.after.is_empty()).then_some(step)
    }
}

fn by_id(list: &[Annotation]) -> HashMap<&str, &Annotation> {
    list.iter().map(|a| (a.id.as_str(), a)).collect()
}

/// Those of `list` that `other` does not hold as they are, with their places.
fn touched(list: &[Annotation], other: &HashMap<&str, &Annotation>) -> Vec<(usize, Annotation)> {
    list.iter()
        .enumerate()
        .filter(|(_, a)| other.get(a.id.as_str()).copied() != Some(*a))
        .map(|(i, a)| (i, a.clone()))
        .collect()
}

/// Take the annotations of `out` from `annotations`, by id, and put those of
/// `back` in at their places. Every change keeps the order of what it does
/// not touch, so putting them back in order of place gives the list as it
/// was.
fn swap(
    annotations: &mut Vec<Annotation>,
    out: &[(usize, Annotation)],
    back: &[(usize, Annotation)],
) {
    let gone: HashSet<&str> = out.iter().map(|(_, a)| a.id.as_str()).collect();
    annotations.retain(|a| !gone.contains(a.id.as_str()));
    for (at, annotation) in back {
        annotations.insert((*at).min(annotations.len()), annotation.clone());
    }
}

impl Ui {
    /// Make a change the reader can undo: whatever `change` does to the
    /// annotations becomes one step, called `what`, and nothing is left to
    /// redo. A change that changes nothing is no step.
    pub(super) fn record<R>(&self, what: impl Into<String>, change: impl FnOnce() -> R) -> R {
        let before = self.annotations.get_untracked();
        let result = change();
        let step = self
            .annotations
            .with_untracked(|after| Step::between(what.into(), &before, after));
        if let Some(step) = step {
            self.history.update(|history| {
                history.undo.push(step);
                history.redo.clear();
            });
        }
        result
    }

    pub fn undo(&self) {
        if let Some(step) = self.history.try_update(|h| h.undo.pop()).flatten() {
            self.annotations
                .update(|annotations| swap(annotations, &step.after, &step.before));
            self.history.update(|history| history.redo.push(step));
            self.settle();
        }
    }

    pub fn redo(&self) {
        if let Some(step) = self.history.try_update(|h| h.redo.pop()).flatten() {
            self.annotations
                .update(|annotations| swap(annotations, &step.before, &step.after));
            self.history.update(|history| history.undo.push(step));
            self.settle();
        }
    }

    /// What showed an annotation that an undo or redo took away closes, as
    /// after a deletion; a comment being written on it is handed back.
    fn settle(&self) {
        let exists = |id: &str| {
            self.annotations
                .with_untracked(|annotations| annotations.iter().any(|a| a.id == id))
        };
        self.confirming.set(None);
        match self.overlay.get_untracked() {
            Overlay::Popover { at, ids } => {
                let ids: Vec<String> = ids.into_iter().filter(|id| exists(id)).collect();
                self.overlay.set(if ids.is_empty() {
                    Overlay::None
                } else {
                    Overlay::Popover { at, ids }
                });
            }
            Overlay::Editor(Editing::Existing(id)) if !exists(&id) => {
                let draft = self.draft.get_untracked();
                let mut notice = "The annotation you were editing is gone.".to_string();
                if !draft.trim().is_empty() {
                    notice.push_str(&format!(" Your comment was: {draft}"));
                }
                self.notice.set(Some(notice));
                self.overlay.set(Overlay::None);
            }
            Overlay::Editor(Editing::Reply(to)) if !exists(&to) => {
                let draft = self.draft.get_untracked();
                let mut notice = "The annotation you were replying to is gone.".to_string();
                if !draft.trim().is_empty() {
                    notice.push_str(&format!(" Your reply was: {draft}"));
                }
                self.notice.set(Some(notice));
                self.overlay.set(Overlay::None);
            }
            _ => {}
        }
    }
}

/// Undo on Ctrl+Z, ⌘Z on a Mac; redo on Ctrl+Shift+Z, ⇧⌘Z, or Ctrl+Y.
/// Whether `event` was one of them, and taken. Keys pressed in a text field
/// are left to it: its text has an undo of its own.
pub(super) fn shortcut(ui: &Ui, event: &web_sys::KeyboardEvent) -> bool {
    if event.alt_key()
        || !(event.ctrl_key() || event.meta_key())
        || event.default_prevented()
        || in_text_field(event.target())
    {
        return false;
    }
    // By the key's letter, which follows the keyboard's layout; by its
    // place, as on a QWERTY keyboard, only when the layout writes no Latin
    // letter there, as a Cyrillic one does not.
    let key = event.key();
    let code = event.code();
    let is = |letter: &str| {
        key.eq_ignore_ascii_case(letter)
            || (!key.is_ascii() && code == format!("Key{}", letter.to_ascii_uppercase()))
    };
    let redo = if is("z") {
        event.shift_key()
    } else if is("y") && event.ctrl_key() && !event.shift_key() {
        true
    } else {
        return false;
    };
    event.prevent_default();
    if redo {
        ui.redo();
    } else {
        ui.undo();
    }
    true
}

/// Whether `target` takes text: a text input, a text area, a list or
/// anything editable. Read by property, since the document's elements
/// belong to the frame's window and are no instances of this one's.
pub(super) fn in_text_field(target: Option<web_sys::EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let get = |name: &str| js_sys::Reflect::get(&target, &JsValue::from_str(name)).ok();
    let text = |name: &str| {
        get(name)
            .and_then(|value| value.as_string())
            .unwrap_or_default()
            .to_ascii_lowercase()
    };
    let editable = get("isContentEditable").and_then(|value| value.as_bool()) == Some(true);
    match text("tagName").as_str() {
        "textarea" | "select" => true,
        "input" => !matches!(
            text("type").as_str(),
            "checkbox" | "radio" | "button" | "submit" | "reset" | "file" | "range" | "color"
        ),
        _ => editable,
    }
}

/// How the keys read here: ⌘Z on a Mac, Ctrl+Z elsewhere.
fn on_a_mac() -> bool {
    web_sys::window()
        .and_then(|window| window.navigator().platform().ok())
        .is_some_and(|platform| platform.starts_with("Mac") || platform.starts_with("iP"))
}

/// The two buttons, between what comes in and what goes out. Each says
/// what it would undo or redo, and is off when there is nothing.
#[component]
pub fn UndoRedo() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let (undo_keys, redo_keys) = if on_a_mac() {
        ("⌘Z", "⇧⌘Z")
    } else {
        ("Ctrl+Z", "Ctrl+Shift+Z")
    };
    let undo_tip = move || {
        ui.history.with(|history| match history.to_undo() {
            Some(what) => format!("Undo {what} ({undo_keys})"),
            None => "Nothing to undo".to_string(),
        })
    };
    let redo_tip = move || {
        ui.history.with(|history| match history.to_redo() {
            Some(what) => format!("Redo {what} ({redo_keys})"),
            None => "Nothing to redo".to_string(),
        })
    };
    view! {
        <span class="history">
            <button
                class="icon-button"
                aria-label="Undo"
                aria-keyshortcuts="Control+Z Meta+Z"
                title=undo_tip
                disabled=move || ui.history.with(|history| history.to_undo().is_none())
                on:click=move |_| ui.undo()
            >
                <icons::Undo />
            </button>
            <button
                class="icon-button"
                aria-label="Redo"
                aria-keyshortcuts="Control+Shift+Z Meta+Shift+Z Control+Y"
                title=redo_tip
                disabled=move || ui.history.with(|history| history.to_redo().is_none())
                on:click=move |_| ui.redo()
            >
                <icons::Redo />
            </button>
        </span>
    }
}
