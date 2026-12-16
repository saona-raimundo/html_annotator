//! What floats over the document: the menu after a selection (F2), the
//! popover over a highlight (F3), and the comment editor.
//!
//! They are placed in the frame's viewport coordinates, which are the
//! stage's: the frame fills the stage from its top-left corner. Each one
//! measures its span again whenever the frame scrolls or resizes, so it stays
//! by the text it belongs to.

use html_annotator::Span;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::sidebar::{Replies, clip, delete_label, meta};
use super::{Anchor, Editing, Kind, Overlay, Ui, View, colours, icons};

/// Width given to an overlay when keeping it inside the frame.
const WIDTH: f64 = 340.0;

/// Room needed below a span before an overlay goes above it instead.
const ROOM: f64 = 240.0;

/// Where an overlay by `anchor` goes: under its text's last line, or over
/// its first, when there is no room below; under an element, or over it.
/// `None` before the frame can measure it, and for the whole document, which
/// is at the top.
fn place(ui: Ui, anchor: &Anchor) -> Option<(f64, f64, bool)> {
    ui.tick.track();
    let rects = match anchor {
        Anchor::Text(span) => ui.rects(*span),
        Anchor::Element(css) => ui.element_rect(css).into_iter().collect(),
        Anchor::Region(css, region) => ui.region_rect(css, *region).into_iter().collect(),
        Anchor::Document => Vec::new(),
    };
    let (first, last) = (rects.first()?, rects.last()?);
    let (width, height) = ui.viewport();
    let left = |x: f64| x.min(width - WIDTH - 8.0).max(8.0);
    if last.bottom + ROOM <= height || first.top < ROOM {
        Some((left(last.left), last.bottom + 6.0, false))
    } else {
        Some((left(first.left), first.top - 6.0, true))
    }
}

/// An overlay's box, placed by `anchor`, or at the top of the frame without
/// one: an unanchored annotation has nowhere to point at, and the whole
/// document is everywhere.
#[component]
fn Floating(anchor: Option<Anchor>, class: &'static str, children: Children) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let position = Memo::new(move |_| anchor.as_ref().and_then(|anchor| place(ui, anchor)));
    view! {
        <div
            class=format!("overlay {class}")
            class:above=move || position.get().is_some_and(|(_, _, above)| above)
            style:left=move || format!("{}px", position.get().map_or(16.0, |(x, _, _)| x))
            style:top=move || format!("{}px", position.get().map_or(16.0, |(_, y, _)| y))
        >
            {children()}
        </div>
    }
}

#[component]
pub fn Overlays() -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Keyed on the kind of overlay only, not on the draft: typing must not
    // rebuild the editor and lose its caret.
    move || match ui.overlay.get() {
        Overlay::None => ().into_any(),
        Overlay::Menu(span) => view! { <Menu span=span /> }.into_any(),
        Overlay::Popover { at, ids } => view! { <Popover at=at ids=ids /> }.into_any(),
        Overlay::Editor(editing) => view! { <Editor editing=editing /> }.into_any(),
    }
}

#[component]
fn Menu(span: Span) -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        // Two icons, as chat and reading apps have them over a selection: a
        // speech bubble to comment, a highlighter to highlight. Their tips,
        // and their names for assistive technology, say which.
        <Floating anchor=Some(Anchor::Text(span)) class="menu">
            <button
                class="icon-button"
                aria-label="Comment"
                title="Comment"
                on:click=move |_| ui.comment(span)
            >
                <icons::Comment />
            </button>
            <button
                class="icon-button"
                aria-label="Highlight"
                title="Highlight"
                on:click=move |_| ui.create(span, "")
            >
                <icons::Highlighter />
            </button>
        </Floating>
    }
}

#[component]
fn Popover(at: Anchor, ids: Vec<String>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Opened from the keyboard, it takes the focus, on its first button.
    let list = NodeRef::<leptos::html::Ol>::new();
    Effect::new(move |_| {
        if let Some(list) = list.get()
            && ui.focus_overlay.try_update_value(std::mem::take) == Some(true)
            && let Ok(Some(button)) = list.query_selector("button")
        {
            let _ = button.unchecked_into::<web_sys::HtmlElement>().focus();
        }
    });
    let items = ids
        .into_iter()
        .filter_map(|id| ui.view(&id))
        .map(|view| {
            let edit = {
                let id = view.id.clone();
                move |_| ui.edit(&id)
            };
            let delete = {
                let id = view.id.clone();
                move |_| ui.press_delete(&id)
            };
            let confirming = {
                let id = view.id.clone();
                move || ui.confirming.with(|c| c.as_deref() == Some(id.as_str()))
            };
            let label = delete_label(ui, view.id.clone());
            let reply = (view.kind != Kind::Reply).then(|| {
                let id = view.id.clone();
                view! { <button on:click=move |_| ui.reply(&id)>"Reply"</button> }
            });
            view! {
                // In its thread's colour, as its entry in the sidebar is.
                <li style=format!("--mark: {}", view.colour.shades()[0].css())>
                    {match &view.comment {
                        Some(comment) => {
                            view! { <p class="comment">{comment.clone()}</p> }.into_any()
                        }
                        None => view! { <p class="comment plain">"Highlight"</p> }.into_any(),
                    }} <p class="meta">{meta(&view)}</p> <Replies replies=view.replies.clone() />
                    <p class="actions">
                        <button on:click=edit>"Edit"</button>
                        <button on:click=delete class:danger=confirming>
                            {label}
                        </button>
                        {reply}
                    </p>
                </li>
            }
        })
        .collect_view();
    view! {
        <Floating anchor=Some(at) class="popover">
            <ol role="dialog" aria-label="Annotations here" node_ref=list>
                {items}
            </ol>
        </Floating>
    }
}

/// What a reply answers, as its editor quotes it: the comment of the
/// annotation its thread is under, or what that annotation is about when it
/// has none. A reply in no thread quotes what it is.
fn answered(thread: &View) -> String {
    match &thread.comment {
        Some(comment) if thread.kind != Kind::Reply => comment.clone(),
        _ => thread.excerpt.clone(),
    }
}

#[component]
fn Editor(editing: Editing) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let replying = match &editing {
        Editing::Reply(_) => true,
        Editing::Existing(id) => ui.is_reply(id),
        _ => false,
    };
    // A reply is placed by its thread, and quotes what it answers.
    let in_thread = |id: &str, title| {
        let thread = ui.thread(id);
        (
            thread.as_ref().and_then(View::anchor),
            thread.map(|view| answered(&view)).unwrap_or_default(),
            title,
        )
    };
    let (anchor, quote, title) = match &editing {
        Editing::New(span) => (Some(Anchor::Text(*span)), ui.text(*span), "Comment"),
        Editing::Reply(id) => in_thread(id, "Reply"),
        Editing::Existing(id) if replying => in_thread(id, "Edit reply"),
        Editing::Existing(id) => {
            let view = ui.view(id);
            let title = match view.as_ref().map(|v| &v.kind) {
                Some(Kind::Element { .. }) => "Edit comment on an element",
                Some(Kind::Region { .. }) => "Edit comment on a region",
                Some(Kind::Document) => "Edit note on the whole document",
                _ => "Edit comment",
            };
            (
                view.as_ref().and_then(|v| v.anchor()),
                view.map(|v| v.excerpt).unwrap_or_default(),
                title,
            )
        }
        Editing::NewElement(css) => (
            Some(Anchor::Element(css.clone())),
            ui.describe(css),
            "Comment on an element",
        ),
        Editing::NewRegion(css, region) => (
            Some(Anchor::Region(css.clone(), *region)),
            format!("{}, {}", ui.describe(css), region.describe()),
            "Comment on a region",
        ),
        Editing::NewDocument => (
            Some(Anchor::Document),
            "The whole document".to_string(),
            "Note on the whole document",
        ),
    };
    let existing = match &editing {
        Editing::Existing(id) => Some(id.clone()),
        Editing::New(_)
        | Editing::NewElement(_)
        | Editing::NewRegion(..)
        | Editing::NewDocument
        | Editing::Reply(_) => None,
    };
    let textarea = NodeRef::<leptos::html::Textarea>::new();
    Effect::new(move |_| {
        if let Some(element) = textarea.get() {
            let _ = element.focus();
        }
    });
    let keydown = move |ev: leptos::ev::KeyboardEvent| {
        if ev.key() == "Enter" && (ev.ctrl_key() || ev.meta_key()) {
            ev.prevent_default();
            ui.save();
        } else if ev.key() == "Escape" {
            ui.overlay.set(Overlay::None);
        }
    };
    view! {
        <Floating anchor=anchor class="editor">
            <div role="dialog" aria-label=title>
                <p class="title">{title}</p>
                <blockquote>{clip(&quote, 160)}</blockquote>
                <textarea
                    node_ref=textarea
                    rows="4"
                    aria-label=if replying { "Reply" } else { "Comment" }
                    placeholder=if replying { "Your reply" } else { "Your comment" }
                    prop:value=move || ui.draft.get()
                    on:input=move |ev| ui.draft.set(event_target_value(&ev))
                    on:keydown=keydown
                ></textarea>
                // An annotation's colour is changed where it is edited, and
                // nowhere else: a new one is in its maker's colour. A reply
                // has none: it is in its thread's.
                {(existing.is_some() && !replying)
                    .then(|| {
                        view! {
                            <div class="field">
                                "Colour"
                                <colours::Picker
                                    current=Signal::derive(move || ui.draft_colour.get())
                                    pick=move |colour| ui.draft_colour.set(colour)
                                />
                            </div>
                        }
                    })}
                <p class="actions">
                    // A reply that says nothing is no reply.
                    <button
                        class="primary"
                        prop:disabled=move || {
                            replying && ui.draft.with(|draft| draft.trim().is_empty())
                        }
                        on:click=move |_| ui.save()
                    >
                        "Save"
                    </button>
                    <button on:click=move |_| ui.overlay.set(Overlay::None)>"Cancel"</button>
                    {existing
                        .map(|id| {
                            let confirming = {
                                let id = id.clone();
                                move || ui.confirming.with(|c| c.as_deref() == Some(id.as_str()))
                            };
                            let label = delete_label(ui, id.clone());
                            view! {
                                <button
                                    class:danger=confirming
                                    on:click=move |_| ui.press_delete(&id)
                                >
                                    {label}
                                </button>
                            }
                        })}
                </p>
                <p class="hint">
                    {if replying {
                        "Ctrl+Enter saves."
                    } else {
                        "Empty saves a plain highlight. Ctrl+Enter saves."
                    }}
                </p>
            </div>
        </Floating>
    }
}
