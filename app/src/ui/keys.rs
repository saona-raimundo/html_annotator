//! The keyboard, beyond the controls' own: `j` and `k` for the next and
//! previous annotation, from the app or the document, as mail and feed
//! readers have them; with text selected, `c` to comment on it and `h` to
//! highlight it; and `e` to pick an element to comment on (`picker.rs`). The sidebar's entries take ↑ and ↓ themselves
//! (`sidebar.rs`), and undo its keys (`history.rs`).
//!
//! The annotation the keyboard is on is [`Ui::current`]: its entry in the
//! sidebar holds the focus, or, with the sidebar hidden, its popover is
//! open.

use std::time::Duration;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::{Overlay, Ui, history};

/// Whether `event` was one of these keys, and taken. Keys with Ctrl, Alt or
/// ⌘ are someone else's, and so is what is typed into a text field.
pub(super) fn shortcut(ui: &Ui, event: &web_sys::KeyboardEvent) -> bool {
    if event.alt_key()
        || event.ctrl_key()
        || event.meta_key()
        || event.default_prevented()
        || history::in_text_field(event.target())
    {
        return false;
    }
    match event.key().as_str() {
        "j" => ui.step(1),
        "k" => ui.step(-1),
        "e" if ui.reading.with_untracked(Option::is_some) => ui.start_picking(),
        key @ ("c" | "h") => {
            let Overlay::Menu(span) = ui.overlay.get_untracked() else {
                return false;
            };
            if key == "c" {
                ui.comment(span);
            } else {
                ui.create(span, "");
            }
        }
        _ => return false,
    }
    event.prevent_default();
    true
}

impl Ui {
    /// Move `delta` annotations on from the current one, in the sidebar's
    /// order: the anchored in reading order, then the unanchored. From none,
    /// forward starts at the first and back at the last; past either end,
    /// it stays there.
    pub fn step(&self, delta: isize) {
        let ids = self.order();
        let Some(last) = ids.len().checked_sub(1) else {
            return;
        };
        let at = self
            .current
            .with_untracked(|current| ids.iter().position(|id| Some(id) == current.as_ref()));
        let next = match at {
            Some(at) => at.saturating_add_signed(delta).min(last),
            None if delta > 0 => 0,
            None => last,
        };
        self.go_to(&ids[next]);
    }

    /// The annotations in the sidebar's order.
    fn order(&self) -> Vec<String> {
        self.views.with_untracked(|views| {
            let (anchored, unanchored): (Vec<_>, Vec<_>) =
                views.iter().partition(|view| view.unanchored.is_none());
            anchored
                .into_iter()
                .chain(unanchored)
                .map(|view| view.id.clone())
                .collect()
        })
    }

    /// The annotation after `id` in the sidebar's order, or before it when
    /// it is the last: what takes its place once it is deleted.
    pub(super) fn neighbour(&self, id: &str) -> Option<String> {
        let ids = self.order();
        let at = ids.iter().position(|other| other == id)?;
        ids.get(at + 1)
            .or_else(|| at.checked_sub(1).and_then(|before| ids.get(before)))
            .cloned()
    }

    /// Make annotation `id` the current one: its entry in the sidebar takes
    /// the focus, which brings the annotation into view; with the sidebar
    /// hidden, its popover opens instead, and takes the focus.
    pub fn go_to(&self, id: &str) {
        self.current.set(Some(id.to_string()));
        if self.sidebar.with_untracked(|layout| layout.open) && focus_entry(id) {
            return;
        }
        self.reveal(id);
        if let Some(at) = self.view(id).and_then(|view| view.anchor()) {
            self.focus_overlay.set_value(true);
            self.confirming.set(None);
            self.overlay.set(Overlay::Popover {
                at,
                ids: vec![id.to_string()],
            });
        }
    }

    /// Give the focus back to the entry it came from, once the overlay
    /// opened from it has closed and the sidebar has drawn itself again.
    pub(super) fn focus_back(&self) {
        if let Some(id) = self.return_to.try_update_value(Option::take).flatten() {
            set_timeout(
                move || {
                    focus_entry(&id);
                },
                Duration::ZERO,
            );
        }
    }
}

/// Focus the sidebar's entry of annotation `id`; whether there is one that
/// shows.
pub(super) fn focus_entry(id: &str) -> bool {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return false;
    };
    let Ok(entries) = document.query_selector_all(".sidebar .entry") else {
        return false;
    };
    let entry = (0..entries.length())
        .filter_map(|i| entries.get(i))
        .map(|node| node.unchecked_into::<web_sys::HtmlElement>())
        .find(|entry| entry.get_attribute("data-id").as_deref() == Some(id));
    match entry {
        Some(entry) if entry.offset_parent().is_some() => entry.focus().is_ok(),
        _ => false,
    }
}
