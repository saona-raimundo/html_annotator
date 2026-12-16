//! Every annotation in document order, under its nearest heading (F4).
//!
//! Clicking one brings it into view and puts it in focus. Annotations whose
//! text cannot be found are listed apart, under "Unanchored", rather than
//! dropped: their comments still say something, and deleting them is the
//! reader's decision.
//!
//! The reader decides how much room it takes: its edge is dragged, or moved
//! with the arrow keys, and an icon in the bar hides it and shows it again.
//! Both are kept in this browser, as the settings are.

use std::sync::Arc;

use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::{Kind, Reply, Ui, View, icons, settings};

/// How much of a quote an entry shows.
const EXCERPT: usize = 240;

const OPEN: &str = "html-annotator/sidebar";
const WIDTH: &str = "html-annotator/sidebar-width";

/// How wide it is until made otherwise, 24rem.
const DEFAULT_WIDTH: f64 = 384.0;
/// The narrowest it can be made, where an excerpt still reads as text.
pub const MIN_WIDTH: f64 = 240.0;
/// The room it always leaves the document.
pub const MIN_DOCUMENT: f64 = 320.0;
/// How far an arrow key moves its edge.
const STEP: f64 = 16.0;

/// How the sidebar is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Shown beside the document, or hidden.
    pub open: bool,
    /// In CSS pixels.
    pub width: f64,
}

impl Layout {
    pub fn load() -> Layout {
        let width = settings::read(WIDTH)
            .and_then(|width| width.parse::<f64>().ok())
            .filter(|width| width.is_finite())
            .unwrap_or(DEFAULT_WIDTH);
        Layout {
            open: settings::read(OPEN).as_deref() != Some("hidden"),
            width: width.max(MIN_WIDTH),
        }
    }

    fn store(&self) {
        settings::write(OPEN, if self.open { "shown" } else { "hidden" });
        settings::write(WIDTH, &self.width.round().to_string());
    }
}

impl Ui {
    /// Hide the sidebar, or show it again.
    pub fn toggle_sidebar(&self) {
        self.sidebar.update(|layout| {
            layout.open = !layout.open;
            layout.store();
        });
    }
}

/// `width`, between the narrowest the sidebar may be and what leaves the
/// document its room in a main area `room` wide.
fn clamp(width: f64, room: f64) -> f64 {
    width.min(room - MIN_DOCUMENT).max(MIN_WIDTH)
}

/// The main area an event happened in.
fn main_of(ev: &web_sys::Event) -> Option<web_sys::Element> {
    ev.target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest("main")
        .ok()
        .flatten()
}

/// The edge between the document and the sidebar: dragged, or moved with
/// the arrow keys, it makes the sidebar wider or narrower.
///
/// The pointer is captured for the drag, and the frame ignores it until the
/// drag ends: over a frame, its moves would otherwise go to the document.
#[component]
pub fn Splitter() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let dragging = StoredValue::new(false);
    let stop = move |ev: leptos::ev::PointerEvent| {
        if dragging.get_value() {
            dragging.set_value(false);
            if let Some(main) = main_of(&ev) {
                let _ = main.class_list().remove_1("resizing");
            }
            ui.sidebar.with_untracked(Layout::store);
        }
    };
    view! {
        <div
            class="splitter"
            role="separator"
            aria-orientation="vertical"
            aria-label="Width of the annotations"
            aria-controls="sidebar"
            aria-valuemin=MIN_WIDTH
            aria-valuenow=move || ui.sidebar.with(|layout| layout.width.round())
            tabindex="0"
            hidden=move || ui.sidebar.with(|layout| !layout.open)
            on:pointerdown=move |ev| {
                ev.prevent_default();
                let splitter: web_sys::Element = event_target(&ev);
                let _ = splitter.set_pointer_capture(ev.pointer_id());
                dragging.set_value(true);
                if let Some(main) = main_of(&ev) {
                    let _ = main.class_list().add_1("resizing");
                }
            }
            on:pointermove=move |ev| {
                if !dragging.get_value() {
                    return;
                }
                if let Some(main) = main_of(&ev) {
                    let area = main.get_bounding_client_rect();
                    let width = area.right() - f64::from(ev.client_x());
                    ui.sidebar.update(|layout| layout.width = clamp(width, area.width()));
                }
            }
            on:pointerup=stop
            on:pointercancel=stop
            on:keydown=move |ev| {
                let change = match ev.key().as_str() {
                    "ArrowLeft" => STEP,
                    "ArrowRight" => -STEP,
                    _ => return,
                };
                ev.prevent_default();
                if let Some(main) = main_of(&ev) {
                    let room = main.get_bounding_client_rect().width();
                    ui.sidebar
                        .update(|layout| {
                            layout.width = clamp(layout.width + change, room);
                            layout.store();
                        });
                }
            }
        ></div>
    }
}

/// Hides the sidebar or shows it again: an icon of it, as editors have in
/// their title bars, filled while it shows. Its tooltip says what a click
/// does, and while the sidebar is hidden, how many annotations it holds.
#[component]
pub fn Toggle() -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = Signal::derive(move || ui.sidebar.with(|layout| layout.open));
    let tip = move || match (open.get(), ui.views.with(Vec::len)) {
        (true, _) => "Hide the annotations".to_string(),
        (false, 0) => "Show the annotations".to_string(),
        (false, count) => format!("Show the annotations ({count})"),
    };
    view! {
        <button
            class="icon-button sidebar-toggle"
            aria-label="Annotations"
            aria-controls="sidebar"
            aria-pressed=move || if open.get() { "true" } else { "false" }
            title=tip
            on:click=move |_| ui.toggle_sidebar()
        >
            <icons::Panel shown=open />
        </button>
    }
}

#[component]
pub fn Sidebar() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <aside
            class="sidebar"
            id="sidebar"
            aria-label="Annotations"
            hidden=move || ui.sidebar.with(|layout| !layout.open)
        >
            {move || {
                let views = ui.views.get();
                let (anchored, unanchored): (Vec<View>, Vec<View>) = views
                    .into_iter()
                    .partition(|view| view.unanchored.is_none());
                let total = anchored.len() + unanchored.len();
                let replies = anchored
                    .iter()
                    .chain(&unanchored)
                    .map(|view| view.replies.len())
                    .sum();
                // One stop for Tab in the list: the current entry, or the
                // first while none of these is current.
                let ids: Arc<[String]> = anchored
                    .iter()
                    .chain(&unanchored)
                    .map(|view| view.id.clone())
                    .collect();
                let stop = move |id: &str| {
                    let ids = ids.clone();
                    let id = id.to_string();
                    Signal::derive(move || {
                        ui.current.with(|current| match current {
                            Some(current) if ids.contains(current) => *current == id,
                            _ => ids.first() == Some(&id),
                        })
                    })
                };
                let mut previous: Option<Option<String>> = None;
                let entries = anchored
                    .into_iter()
                    .map(|view| {
                        let label = (previous.as_ref() != Some(&view.heading))
                            .then(|| view.heading.clone())
                            .flatten();
                        previous = Some(view.heading.clone());
                        // A heading label each time the heading changes.
                        let stop = stop(&view.id);
                        view! {
                            {label.map(|heading| view! { <li class="group">{heading}</li> })}
                            <Entry view=view stop=stop />
                        }
                    })
                    .collect_view();
                let lost = (!unanchored.is_empty())
                    .then(|| {
                        let count = unanchored.len();
                        view! {
                            <h3>{format!("Unanchored ({count})")}</h3>
                            <p class="hint">
                                "Their text is not in this document: it changed, or they were made on another one."
                            </p>
                            <ol class="entries">
                                {unanchored
                                    .into_iter()
                                    .map(|view| {
                                        let stop = stop(&view.id);
                                        view! { <Entry view=view stop=stop /> }
                                    })
                                    .collect_view()}
                            </ol>
                        }
                    });
                view! {
                    <h2>{count(total, replies)}</h2>
                    // A note on the whole document, which comes first.
                    <p class="note">
                        <button
                            disabled=move || ui.reading.with(Option::is_none)
                            on:click=move |_| ui.note_on_document()
                        >
                            "Note on the whole document"
                        </button>
                    </p>
                    <ol class="entries">{entries}</ol>
                    {lost}
                }
            }}
        </aside>
    }
}

#[component]
fn Entry(view: View, stop: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let id = view.id.clone();
    let anchored = !view.spans.is_empty();
    let reveal = {
        let id = id.clone();
        move |_| ui.reveal(&id)
    };
    let edit = {
        let id = id.clone();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ui.edit(&id);
        }
    };
    let delete = {
        let id = id.clone();
        move |ev: leptos::ev::MouseEvent| {
            ev.stop_propagation();
            ui.press_delete(&id);
        }
    };
    let confirming = {
        let id = id.clone();
        move || ui.confirming.with(|c| c.as_deref() == Some(id.as_str()))
    };
    let label = delete_label(ui, id.clone());
    let places = view.spans.len();
    let current = {
        let id = id.clone();
        move || ui.current.with(|c| c.as_deref() == Some(id.as_str()))
    };
    // Taking the focus, by Tab, a key or a click, makes it the current
    // annotation and brings it into view.
    let focused = {
        let id = id.clone();
        move |_| {
            ui.current.set(Some(id.clone()));
            ui.reveal(&id);
        }
    };
    // Its own keys, not those of the buttons inside it.
    let keydown = {
        let id = id.clone();
        move |ev: leptos::ev::KeyboardEvent| {
            if ev.target() != ev.current_target() {
                return;
            }
            match ev.key().as_str() {
                "ArrowDown" => ui.step(1),
                "ArrowUp" => ui.step(-1),
                "Home" => ui.step(isize::MIN),
                "End" => ui.step(isize::MAX),
                "Enter" => {
                    ui.return_to.set_value(Some(id.clone()));
                    ui.edit(&id);
                }
                "Delete" | "Backspace" => {
                    // Deleted, the focus goes to the entry that takes its
                    // place.
                    let confirmed = ui.confirming.with_untracked(|c| c.as_deref() == Some(&*id));
                    if confirmed {
                        ui.return_to.set_value(ui.neighbour(&id));
                    }
                    ui.press_delete(&id);
                    if confirmed {
                        ui.focus_back();
                    }
                }
                _ => return,
            }
            ev.prevent_default();
        }
    };
    view! {
        <li
            class="entry"
            class:unanchored=!anchored
            tabindex=move || if stop.get() { "0" } else { "-1" }
            aria-current=move || current().then_some("true")
            on:click=reveal
            on:focus=focused
            on:keydown=keydown
            data-id=id.clone()
            style=format!("--mark: {}", view.colour.shades()[0].css())
        >
            <blockquote>{clip(&view.excerpt, EXCERPT)}</blockquote>
            {match &view.comment {
                Some(comment) => view! { <p class="comment">{comment.clone()}</p> }.into_any(),
                None => view! { <p class="comment plain">"Highlight"</p> }.into_any(),
            }}
            <p class="meta">
                // What it is about, when not text.
                {match &view.kind {
                    Kind::Reply => None,
                    Kind::Element { what, .. } => {
                        Some(view! { <span class="badge about">{what.clone()}</span> }.into_any())
                    }
                    Kind::Region { what, .. } => {
                        Some(
                            view! { <span class="badge about">{format!("region of {what}")}</span> }
                                .into_any(),
                        )
                    }
                    Kind::Document => {
                        Some(view! { <span class="badge about">"whole document"</span> }.into_any())
                    }
                    Kind::Text => None,
                }}
                {meta(&view)}
                {(places > 1)
                    .then(|| view! { <span class="badge">{format!("in {places} places")}</span> })}
                {view
                    .approximate
                    .then(|| {
                        view! {
                            <span
                                class="badge warn"
                                title="Its text has changed since it was made; this is the closest match."
                            >
                                "found approximately"
                            </span>
                        }
                    })}
                {(view.other_version && anchored)
                    .then(|| {
                        view! {
                            <span
                                class="badge warn"
                                title="Made on another version of this document, and found by its quote."
                            >
                                "other version"
                            </span>
                        }
                    })}
            </p>
            <Replies replies=view.replies.clone() />
            <p class="actions">
                <button on:click=edit>"Edit"</button>
                <button on:click=delete class:danger=confirming>
                    {label}
                </button>
                {(view.kind != Kind::Reply)
                    .then(|| {
                        let id = id.clone();
                        view! {
                            <button on:click=move |ev| {
                                ev.stop_propagation();
                                ui.reply(&id);
                            }>"Reply"</button>
                        }
                    })}
            </p>
        </li>
    }
}

/// The replies in a thread, each with its byline and what can be done to
/// it; nothing when there are none.
#[component]
pub fn Replies(replies: Vec<Reply>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    (!replies.is_empty()).then(|| {
        let items = replies
            .into_iter()
            .map(|reply| {
                let id = reply.id.clone();
                // Clicks stop here: in the sidebar, the entry around takes
                // one to bring its annotation into view.
                let edit = {
                    let id = id.clone();
                    move |ev: leptos::ev::MouseEvent| {
                        ev.stop_propagation();
                        ui.edit(&id);
                    }
                };
                let delete = {
                    let id = id.clone();
                    move |ev: leptos::ev::MouseEvent| {
                        ev.stop_propagation();
                        ui.press_delete(&id);
                    }
                };
                let confirming = {
                    let id = id.clone();
                    move || ui.confirming.with(|c| c.as_deref() == Some(id.as_str()))
                };
                let label = delete_label(ui, id.clone());
                view! {
                    <li class="reply" data-id=id>
                        <p class="comment">{reply.comment.clone()}</p>
                        <p class="meta">
                            <span>{byline(&reply.creator, &reply.date)}</span>
                            <span class="actions">
                                <button on:click=edit>"Edit"</button>
                                <button on:click=delete class:danger=confirming>
                                    {label}
                                </button>
                            </span>
                        </p>
                    </li>
                }
            })
            .collect_view();
        view! { <ol class="replies" aria-label="Replies">{items}</ol> }
    })
}

/// How many annotations there are, and replies in their threads, as the
/// Markdown export counts them.
fn count(annotations: usize, replies: usize) -> String {
    let annotations = match annotations {
        0 => return "No annotations yet".to_string(),
        1 => "1 annotation".to_string(),
        n => format!("{n} annotations"),
    };
    match replies {
        0 => annotations,
        1 => format!("{annotations} and 1 reply"),
        n => format!("{annotations} and {n} replies"),
    }
}

/// What the Delete button of annotation `id` says: *Delete*, or, once
/// pressed and waiting for a second press, what will go.
pub fn delete_label(ui: Ui, id: String) -> impl Fn() -> String + Clone + 'static {
    move || {
        if ui.confirming.with(|c| c.as_deref() == Some(id.as_str())) {
            confirm_label(ui.answers(&id))
        } else {
            "Delete".to_string()
        }
    }
}

/// What a Delete button says once pressed, when it waits for a second
/// press: what will go, the replies to it included.
fn confirm_label(replies: usize) -> String {
    match replies {
        0 => "Confirm delete".to_string(),
        1 => "Delete with its reply".to_string(),
        n => format!("Delete with its {n} replies"),
    }
}

/// "Rai · 2026-10-11", whichever parts there are.
pub fn meta(view: &View) -> String {
    byline(&view.creator, &view.date)
}

/// Who and when, whichever there are.
fn byline(creator: &Option<String>, date: &Option<String>) -> String {
    [creator.clone(), date.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// At most `max` characters of `text`, with an ellipsis if cut.
pub fn clip(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut clipped: String = text.chars().take(max - 1).collect();
    clipped.push('…');
    clipped
}
