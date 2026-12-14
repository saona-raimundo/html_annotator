//! Every annotation in document order, under its nearest heading (F4).
//!
//! Clicking one brings it into view and puts it in focus. Annotations whose
//! text cannot be found are listed apart, under "Unanchored", rather than
//! dropped: their comments still say something, and deleting them is the
//! reader's decision.

use leptos::prelude::*;

use super::{Ui, View};

/// How much of a quote an entry shows.
const EXCERPT: usize = 240;

#[component]
pub fn Sidebar() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <aside class="sidebar" aria-label="Annotations">
            {move || {
                let views = ui.views.get();
                let (anchored, unanchored): (Vec<View>, Vec<View>) = views
                    .into_iter()
                    .partition(|view| view.unanchored.is_none());
                let total = anchored.len() + unanchored.len();
                let mut previous: Option<Option<String>> = None;
                let entries = anchored
                    .into_iter()
                    .map(|view| {
                        let label = (previous.as_ref() != Some(&view.heading))
                            .then(|| view.heading.clone())
                            .flatten();
                        previous = Some(view.heading.clone());
                        // A heading label each time the heading changes.
                        view! {
                            {label.map(|heading| view! { <li class="group">{heading}</li> })}
                            <Entry view=view />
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
                                    .map(|view| view! { <Entry view=view /> })
                                    .collect_view()}
                            </ol>
                        }
                    });
                view! {
                    <h2>
                        {match total {
                            0 => "No annotations yet".to_string(),
                            1 => "1 annotation".to_string(),
                            n => format!("{n} annotations"),
                        }}
                    </h2>
                    <ol class="entries">{entries}</ol>
                    {lost}
                }
            }}
        </aside>
    }
}

#[component]
fn Entry(view: View) -> impl IntoView {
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
    let label = confirming.clone();
    let places = view.spans.len();
    view! {
        <li class="entry" class:unanchored=!anchored on:click=reveal data-id=id.clone()>
            <blockquote>{clip(&view.excerpt, EXCERPT)}</blockquote>
            {match &view.comment {
                Some(comment) => view! { <p class="comment">{comment.clone()}</p> }.into_any(),
                None => view! { <p class="comment plain">"Highlight"</p> }.into_any(),
            }}
            <p class="meta">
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
            <p class="actions">
                <button on:click=edit>"Edit"</button>
                <button on:click=delete class:danger=confirming>
                    {move || if label() { "Confirm delete" } else { "Delete" }}
                </button>
            </p>
        </li>
    }
}

/// "Rai · 2026-10-11", whichever parts there are.
pub fn meta(view: &View) -> String {
    [view.creator.clone(), view.date.clone()]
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
