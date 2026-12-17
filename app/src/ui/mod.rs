//! The interface: open a document, select to comment, click to read, edit
//! and delete, undo and redo, and a sidebar listing it all. F1 to F4 and F8
//! of the specification.
//!
//! The W3C annotations are the state. [`Ui::annotations`] holds them exactly
//! as they will be exported, and everything on screen is derived from them
//! and from what the DOM layer read out of the frame. Nothing here touches the
//! document except through [`crate::dom`].

mod colours;
mod files;
mod folder;
mod history;
mod icons;
pub mod incoming;
mod keys;
mod overlays;
mod picker;
mod settings;
mod sidebar;
pub mod written;

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use html_annotator::{
    About, Anchoring, Annotation, Colour, Identity, Math, Method, Outline, Placed, Projection,
    Region, Span, SpecificResource, Unanchored, anchor, anchor_annotation, embed, ni, place_with,
    select, timestamp,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, HtmlIFrameElement, Window};

use crate::dom::{self, Layer, Listener, Page, Painter, Rect, Watcher};
pub use settings::Settings;
use written::Written;

/// The bundled sample: the Quarto fixture of the test corpus.
const SAMPLE: &str = "samples/quarto-1.8.27.html";

/// How long an annotation picked in the sidebar stays in focus.
const FLASH: Duration = Duration::from_millis(1200);

/// How long a page's scripts must leave it alone before it is read again: a
/// script that builds a page in a burst of changes is read once, at the end.
const QUIET: Duration = Duration::from_millis(150);

/// How long a selection must rest before the menu is offered for it, when
/// no pointer is lifted to say it is done: one made by touch, whose handles
/// move without any pointer event reaching the page.
const SETTLE: Duration = Duration::from_millis(400);

/// Start the app on `<body>`.
pub fn start() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> });
}

/// A document as it was read from disk.
#[derive(Clone)]
struct Opened {
    name: String,
    /// The document's bytes, without any annotations it carried: what was
    /// annotated, and what *Save with annotations* writes them into.
    bytes: Arc<[u8]>,
    /// What the frame shows, decoded as UTF-8.
    html: Arc<str>,
    /// `ni:` hash of the bytes.
    hash: String,
    /// The file's last modification, as an `xsd:dateTime`.
    modified: Option<String>,
    /// The JSON of the annotations the file carried, merged in once the
    /// frame is read.
    carried: Option<String>,
    /// The `blob:` URLs `html` refers to, when it came in a folder: held
    /// for as long as the document is open.
    _resources: Option<Arc<folder::Resources>>,
    /// Numbers the times a document is shown, this one again included, so
    /// that each gets a frame of its own (see [`App`]).
    showing: u64,
}

/// What the DOM layer read from the frame once it loaded.
#[derive(Clone)]
struct Reading {
    projection: Arc<Projection>,
    outline: Arc<Outline>,
    identity: Identity,
    /// `target.source` of new annotations: the canonical URL if the document
    /// declares one, its hash otherwise.
    source: String,
    title: String,
}

/// One annotation, as the sidebar and the popover show it.
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub id: String,
    /// Empty when unanchored; more than one when the quote is ambiguous.
    pub spans: Vec<Span>,
    pub unanchored: Option<Unanchored>,
    /// The nearest heading before it, as it reads.
    pub heading: Option<String>,
    /// The quoted text as it reads, formulas as rendered.
    pub excerpt: String,
    pub comment: Option<Written>,
    /// Its texts meant as something else than a comment, a tag or a
    /// question say, each with what it is meant as.
    pub purposed: Vec<Purposed>,
    pub creator: Option<String>,
    /// UTC date of its last change.
    pub date: Option<String>,
    /// Made on another version of the document, and found by its quote.
    pub other_version: bool,
    /// Found only approximately: its text has changed since.
    pub approximate: bool,
    pub colour: Colour,
    pub kind: Kind,
    /// The replies in its thread, in the order they were made.
    pub replies: Vec<Reply>,
}

/// A text meant as something else than a comment, as the interface shows
/// it: labelled with what it is meant as.
#[derive(Clone, Debug, PartialEq)]
pub struct Purposed {
    /// What it is meant as, "Tag" or "Question" say, from its purposes
    /// (§3.3.5).
    pub label: String,
    pub text: Written,
}

/// A label for a text meant as `purposes`: each a word of the model's
/// (§3.3.5) as a reader says it, or as it is written when it is not one.
pub fn purpose_label(purposes: &[&str]) -> String {
    purposes
        .iter()
        .map(|purpose| match *purpose {
            "assessing" => "Assessment",
            "bookmarking" => "Bookmark",
            "classifying" => "Classification",
            "commenting" => "Comment",
            "describing" => "Description",
            "editing" => "Edit",
            "highlighting" => "Highlight",
            "identifying" => "Identification",
            "linking" => "Link",
            "moderating" => "Moderation",
            "questioning" => "Question",
            "replying" => "Reply",
            "tagging" => "Tag",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// A reply, as its thread shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Reply {
    pub id: String,
    pub comment: Written,
    pub creator: Option<String>,
    /// UTC date of its last change.
    pub date: Option<String>,
}

/// What an annotation is about, as the interface shows it.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// Text: its spans are highlighted.
    Text,
    /// An element, by its CSS selector, and what it is to a reader, `figure
    /// #fig-1`: a margin goes round it. Its spans are where its text lies,
    /// or where it stands.
    Element { css: String, what: String },
    /// A region of an image, by the image's selector, and what the image is
    /// to a reader: a box goes round the region. Its spans are where the
    /// image stands.
    Region {
        css: String,
        region: Region,
        what: String,
    },
    /// The whole document, before everything in it.
    Document,
    /// A reply to an annotation that is not here, listed on its own.
    Reply,
}

/// What an overlay is placed by.
#[derive(Clone, Debug, PartialEq)]
pub enum Anchor {
    /// Text, under its last line or over its first.
    Text(Span),
    /// An element, by its selector, under it or over it.
    Element(String),
    /// A region of an image, by the image's selector, under it or over it.
    Region(String, Region),
    /// The whole document: the top of the frame.
    Document,
}

impl View {
    /// What its overlays are placed by; `None` when it is not in this
    /// document.
    pub fn anchor(&self) -> Option<Anchor> {
        match &self.kind {
            Kind::Document => Some(Anchor::Document),
            Kind::Element { css, .. } if self.unanchored.is_none() => {
                Some(Anchor::Element(css.clone()))
            }
            Kind::Region { css, region, .. } if self.unanchored.is_none() => {
                Some(Anchor::Region(css.clone(), *region))
            }
            Kind::Element { .. } | Kind::Region { .. } | Kind::Reply => None,
            Kind::Text => self.spans.first().map(|&span| Anchor::Text(span)),
        }
    }

    fn of(placed: &Placed, reading: &Reading, kind: Kind) -> View {
        let annotation = placed.annotation;
        let spans = placed.anchoring.spans().to_vec();
        let excerpt = match spans.first() {
            Some(&span) => reading
                .outline
                .text(&reading.projection, span, Math::Rendered),
            // Nothing to read in this document: say what it quoted.
            None => annotation
                .specific_targets()
                .find_map(|target| target.quote())
                .map(|quote| quote.exact.split_whitespace().collect::<Vec<_>>().join(" "))
                .unwrap_or_default(),
        };
        // An element without text of its own, an image say, reads as what
        // it is; the whole document as itself.
        let excerpt = match &kind {
            Kind::Document => "The whole document".to_string(),
            Kind::Element { what, .. } if excerpt.trim().is_empty() => what.clone(),
            // A region reads as where it lies in its image.
            Kind::Region { region, what, .. } => format!("{what}, {}", region.describe()),
            Kind::Reply => "A reply to an annotation that is not here".to_string(),
            _ => excerpt,
        };
        View {
            id: annotation.id.clone(),
            unanchored: match placed.anchoring {
                Anchoring::Unanchored(why) => Some(why),
                Anchoring::Anchored { .. } => None,
            },
            heading: placed.heading.map(|heading| {
                reading
                    .outline
                    .text(&reading.projection, heading, Math::Rendered)
            }),
            excerpt,
            comment: annotation.comment_text().map(Written::from),
            purposed: annotation
                .purposed_texts()
                .filter(|(_, text)| !text.value.trim().is_empty())
                .map(|(purposes, text)| Purposed {
                    label: purpose_label(&purposes),
                    text: text.into(),
                })
                .collect(),
            creator: annotation.creator_name().map(str::to_string),
            date: annotation.last_change().and_then(html_annotator::date),
            other_version: !placed.on_this_document,
            approximate: matches!(
                placed.anchoring,
                Anchoring::Anchored {
                    method: html_annotator::Method::Fuzzy,
                    ..
                }
            ),
            colour: annotation.colour(),
            kind,
            spans,
            replies: placed
                .replies
                .iter()
                .map(|reply| Reply {
                    id: reply.id.clone(),
                    comment: reply.comment_text().map(Written::from).unwrap_or(Written {
                        value: String::new(),
                        format: html_annotator::Format::Plain,
                    }),
                    creator: reply.creator_name().map(str::to_string),
                    date: reply.last_change().and_then(html_annotator::date),
                })
                .collect(),
        }
    }
}

/// How an annotation that is not about text lies in the frame's document:
/// an element, by its selector, where its text lies, or where it stands; the
/// whole document, before everything. `None` for text, which the core
/// anchors.
fn anchor_in_frame(frame: &Option<Frame>, annotation: &Annotation) -> Option<Anchoring> {
    match annotation.about() {
        About::Document => Some(Anchoring::Anchored {
            spans: vec![Span::new(0, 0)],
            method: Method::Document,
        }),
        // A region stands where its image does.
        About::Element(css) | About::Region(css, _) => Some(
            frame
                .as_ref()
                .and_then(|f| {
                    let element = dom::find(&f.document, css)?;
                    f.page.element_span(&f.document, &element)
                })
                .map_or(Anchoring::Unanchored(Unanchored::NotFound), |span| {
                    Anchoring::Anchored {
                        spans: vec![span],
                        method: Method::Element,
                    }
                }),
        ),
        // A reply is in a thread, and never anchored itself.
        About::Text | About::Other | About::Reply(_) => None,
    }
}

/// What `annotation` is about, as the sidebar shows it.
fn kind_in_frame(frame: &Option<Frame>, annotation: &Annotation) -> Kind {
    match annotation.about() {
        About::Document => Kind::Document,
        About::Element(css) => Kind::Element {
            css: css.to_string(),
            what: what_in_frame(frame, css),
        },
        About::Region(css, region) => Kind::Region {
            css: css.to_string(),
            region,
            what: what_in_frame(frame, css),
        },
        About::Reply(_) => Kind::Reply,
        About::Text | About::Other => Kind::Text,
    }
}

/// What the element `css` selects is to a reader, `figure #fig-1`, or its
/// selector when it is not there.
fn what_in_frame(frame: &Option<Frame>, css: &str) -> String {
    frame
        .as_ref()
        .and_then(|f| dom::find(&f.document, css))
        .map_or_else(|| css.to_string(), |element| dom::describe(&element))
}

/// A box over each region commented on, in its annotation's colour, or in
/// the focus's while it is in focus: drawn over the frame, since nothing in
/// CSS outlines part of an image. Clipped to the frame, and transparent to
/// the pointer, whose clicks the frame hit-tests (`Ui::pointer`).
#[component]
fn Regions() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <div class="regions">
            {move || {
                ui.tick.track();
                let mut focused = ui.flash.get();
                if let Overlay::Popover { ids, .. } = ui.overlay.get() {
                    focused.extend(ids);
                }
                ui.regions_of(None)
                    .into_iter()
                    .filter_map(|(id, css, region, colour)| {
                        let rect = ui.region_rect(&css, region)?;
                        let focus = focused.contains(&id);
                        let paint = colour.shades()[0];
                        let deepest = *colour.shades().last()?;
                        let [r, g, b] = paint.rgb;
                        let frame = if focus {
                            dom::FOCUS_FRAME.to_string()
                        } else {
                            let [r, g, b] = deepest
                                .over_white()
                                .map(|channel| (channel * 255.0).round() as u8);
                            format!("rgb({r} {g} {b})")
                        };
                        let fill = if focus {
                            "rgb(28 28 36 / 0.12)".to_string()
                        } else {
                            format!("rgb({r} {g} {b} / 0.22)")
                        };
                        Some(
                            view! {
                                <div
                                    class="region"
                                    class:focus=focus
                                    data-id=id
                                    style:left=format!("{}px", rect.left)
                                    style:top=format!("{}px", rect.top)
                                    style:width=format!("{}px", rect.right - rect.left)
                                    style:height=format!("{}px", rect.bottom - rect.top)
                                    style:border-color=frame
                                    style:background-color=fill
                                ></div>
                            },
                        )
                    })
                    .collect::<Vec<_>>()
            }}
        </div>
    }
}

/// What floats over the document. One at a time.
#[derive(Clone, Debug, PartialEq)]
pub enum Overlay {
    None,
    /// Text was selected: offer to comment on it or highlight it.
    Menu(Span),
    /// The annotations under a click.
    Popover {
        at: Anchor,
        ids: Vec<String>,
    },
    /// Writing a comment.
    Editor(Editing),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Editing {
    /// A comment on this span, which becomes an annotation when saved.
    New(Span),
    /// The comment of the annotation with this id.
    Existing(String),
    /// A comment on the element this CSS selector selects.
    NewElement(String),
    /// A comment on a region of the image this CSS selector selects.
    NewRegion(String, Region),
    /// A note on the whole document.
    NewDocument,
    /// A reply to the annotation with this id, in its thread.
    Reply(String),
}

/// The loaded frame, as the DOM layer sees it.
///
/// Text nodes and listeners are JavaScript objects and not `Send`, so this
/// lives in local storage rather than a signal.
struct Frame {
    window: Window,
    document: Document,
    page: Page,
    painter: Painter,
    /// Held for their `Drop`, which removes them along with the document.
    _listeners: Vec<Listener>,
    /// Watching for the page's own scripts to change it, when they run.
    _watcher: Option<Watcher>,
}

/// The interface's state, shared with its components as a context.
#[derive(Clone, Copy)]
pub struct Ui {
    pub annotations: RwSignal<Vec<Annotation>>,
    opened: RwSignal<Option<Opened>>,
    reading: RwSignal<Option<Reading>>,
    pub views: Memo<Vec<View>>,
    pub overlay: RwSignal<Overlay>,
    /// The text of the open editor.
    pub draft: RwSignal<String>,
    /// The colour in the open editor of an annotation: its own until another
    /// is picked, and given to it, with the text, on *Save*.
    pub draft_colour: RwSignal<Colour>,
    pub settings: RwSignal<Settings>,
    /// Bumped when the frame scrolls or resizes, so that overlays measure
    /// again.
    pub tick: RwSignal<u64>,
    /// The annotations picked in the sidebar, in focus for a moment.
    flash: RwSignal<Vec<String>>,
    flashes: StoredValue<u64>,
    /// Counts the changes the page's scripts make, to read it again only
    /// after the last.
    changes: StoredValue<u64>,
    /// The last number given to [`Opened::showing`].
    showings: StoredValue<u64>,
    /// The annotation whose Delete was pressed once, waiting for a second
    /// press.
    pub confirming: RwSignal<Option<String>>,
    pub notice: RwSignal<Option<String>>,
    /// The hash of the document whose kept annotations were brought back,
    /// so that they are brought back once and only then kept again.
    restored: RwSignal<Option<String>>,
    frame: StoredValue<Option<Frame>, LocalStorage>,
    /// The folder opened last, whose documents and files are at hand.
    folder: StoredValue<Option<Rc<folder::Folder>>, LocalStorage>,
    /// Its documents, when it holds several and the reader is to choose.
    choices: RwSignal<Vec<String>>,
    /// Whether the sidebar shows, and how wide.
    pub sidebar: RwSignal<sidebar::Layout>,
    /// Annotation files chosen with a document, by name, and their text:
    /// added to it once it is shown.
    pending: StoredValue<Vec<(String, String)>>,
    /// The reader's changes to the annotations, to undo and redo.
    pub history: RwSignal<history::History>,
    /// The annotation the keyboard is on (`keys.rs`).
    pub current: RwSignal<Option<String>>,
    /// The entry to give the focus back to once the overlay opened from it
    /// closes.
    pub return_to: StoredValue<Option<String>>,
    /// Whether the overlay about to open takes the focus: it was opened
    /// from the keyboard.
    pub focus_overlay: StoredValue<bool>,
    /// Whether a pointer is down on the document, still selecting.
    pressing: StoredValue<bool>,
    /// Counts the selection's changes, to offer the menu after the last.
    selections: StoredValue<u64>,
    /// Whether an element of the document is being picked to comment on
    /// (`picker.rs`).
    pub picking: RwSignal<bool>,
    /// The element under the pointer while picking: what it is, and its
    /// box.
    pub hovered: RwSignal<Option<Hovered>>,
    /// That element.
    candidate: StoredValue<Option<web_sys::Element>, LocalStorage>,
    /// The elements climbed from with ↑, to come back down to.
    trail: StoredValue<Vec<web_sys::Element>, LocalStorage>,
    /// What a region is being drawn on, and where the drawing began.
    drawing: StoredValue<Option<Drawing>, LocalStorage>,
    /// The rectangle drawn so far, in the frame's viewport.
    pub drawn: RwSignal<Option<Rect>>,
    /// The click that ends a drawing takes nothing.
    swallow: StoredValue<bool>,
}

/// What a region is being drawn on, and where in the frame's viewport the
/// drawing began.
type Drawing = (web_sys::Element, (f64, f64));

/// The element under the pointer while picking, as its label shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct Hovered {
    /// Its tag, and its id or first class: `figure#fig-1`.
    pub name: String,
    pub rect: Rect,
    /// Whether a region of it can be drawn.
    pub drawable: bool,
}

impl Ui {
    fn new() -> Ui {
        let annotations = RwSignal::new(Vec::<Annotation>::new());
        let reading = RwSignal::new(None::<Reading>);
        // Anchorings kept between placings, for the document they were made
        // in. Everything is placed again whenever one annotation changes, and
        // one that cannot be found costs an approximate search over the whole
        // document each time; its anchoring only changes with the document
        // or with its target, which together are the key.
        let anchorings = StoredValue::new((0usize, HashMap::<String, Anchoring>::new()));
        let frame = StoredValue::new_local(None::<Frame>);
        let views = Memo::new(move |_| {
            reading.with(|reading| match reading {
                None => Vec::new(),
                Some(r) => annotations.with(|annotations| {
                    let document = Arc::as_ptr(&r.projection) as usize;
                    anchorings.update_value(|(seen, kept)| {
                        if *seen != document {
                            *seen = document;
                            kept.clear();
                        }
                    });
                    place_with(annotations, &r.outline, &r.identity, |annotation| {
                        // An element or the whole document, found in the
                        // frame rather than by the core.
                        if let Some(anchoring) =
                            frame.with_value(|frame| anchor_in_frame(frame, annotation))
                        {
                            return anchoring;
                        }
                        let key = format!(
                            "{}\u{0}{}",
                            annotation.id,
                            serde_json::to_string(&annotation.target).unwrap_or_default()
                        );
                        if let Some(kept) =
                            anchorings.with_value(|(_, kept)| kept.get(&key).cloned())
                        {
                            return kept;
                        }
                        let anchoring = anchor_annotation(annotation, &r.projection, &r.identity);
                        anchorings.update_value(|(_, kept)| {
                            kept.insert(key, anchoring.clone());
                        });
                        anchoring
                    })
                    .iter()
                    .map(|placed| {
                        let kind =
                            frame.with_value(|frame| kind_in_frame(frame, placed.annotation));
                        View::of(placed, r, kind)
                    })
                    .collect()
                }),
            })
        });
        Ui {
            annotations,
            opened: RwSignal::new(None),
            reading,
            views,
            overlay: RwSignal::new(Overlay::None),
            draft: RwSignal::new(String::new()),
            draft_colour: RwSignal::new(Colour::default()),
            settings: RwSignal::new(Settings::load()),
            tick: RwSignal::new(0),
            flash: RwSignal::new(Vec::new()),
            flashes: StoredValue::new(0),
            changes: StoredValue::new(0),
            showings: StoredValue::new(0),
            confirming: RwSignal::new(None),
            notice: RwSignal::new(None),
            restored: RwSignal::new(None),
            frame,
            folder: StoredValue::new_local(None),
            choices: RwSignal::new(Vec::new()),
            sidebar: RwSignal::new(sidebar::Layout::load()),
            pending: StoredValue::new(Vec::new()),
            history: RwSignal::new(history::History::default()),
            current: RwSignal::new(None),
            return_to: StoredValue::new(None),
            focus_overlay: StoredValue::new(false),
            pressing: StoredValue::new(false),
            selections: StoredValue::new(0),
            picking: RwSignal::new(false),
            hovered: RwSignal::new(None),
            candidate: StoredValue::new_local(None),
            trail: StoredValue::new_local(Vec::new()),
            drawing: StoredValue::new_local(None),
            drawn: RwSignal::new(None),
            swallow: StoredValue::new(false),
        }
    }

    pub fn view(&self, id: &str) -> Option<View> {
        self.views
            .with_untracked(|views| views.iter().find(|view| view.id == id).cloned())
    }

    /// The thread annotation `id` is in: its own, or that of the annotation
    /// its reply is listed under.
    pub fn thread(&self, id: &str) -> Option<View> {
        self.views.with_untracked(|views| {
            views
                .iter()
                .find(|view| view.id == id || view.replies.iter().any(|reply| reply.id == id))
                .cloned()
        })
    }

    /// Whether annotation `id` is a reply.
    pub fn is_reply(&self, id: &str) -> bool {
        self.annotations.with_untracked(|annotations| {
            annotations
                .iter()
                .any(|a| a.id == id && a.replies_to().is_some())
        })
    }

    /// How many replies go with annotation `id` when it is deleted: those to
    /// it, and those to them.
    pub fn answers(&self, id: &str) -> usize {
        self.annotations
            .with(|annotations| html_annotator::answers(annotations, id).len())
    }

    /// Every span of the annotations about text with these ids.
    fn spans_of(&self, ids: &[String]) -> Vec<Span> {
        self.views.with(|views| {
            views
                .iter()
                .filter(|view| view.kind == Kind::Text && ids.contains(&view.id))
                .flat_map(|view| view.spans.iter().copied())
                .collect()
        })
    }

    /// The elements of the annotations on elements with these ids, by their
    /// selectors, each with its annotation's colour.
    fn elements_of(&self, ids: Option<&[String]>) -> Vec<(String, Colour)> {
        self.views.with(|views| {
            views
                .iter()
                .filter(|view| view.unanchored.is_none())
                .filter(|view| ids.is_none_or(|ids| ids.contains(&view.id)))
                .filter_map(|view| match &view.kind {
                    Kind::Element { css, .. } => Some((css.clone(), view.colour)),
                    _ => None,
                })
                .collect()
        })
    }

    /// The regions commented on, of the annotations with these ids: each
    /// annotation's id, its image's selector, the region, and its colour.
    pub fn regions_of(&self, ids: Option<&[String]>) -> Vec<(String, String, Region, Colour)> {
        self.views.with(|views| {
            views
                .iter()
                .filter(|view| view.unanchored.is_none())
                .filter(|view| ids.is_none_or(|ids| ids.contains(&view.id)))
                .filter_map(|view| match &view.kind {
                    Kind::Region { css, region, .. } => {
                        Some((view.id.clone(), css.clone(), *region, view.colour))
                    }
                    _ => None,
                })
                .collect()
        })
    }

    /// Where `region` of the image `css` selects lies, in the frame's
    /// viewport.
    pub fn region_rect(&self, css: &str, region: Region) -> Option<Rect> {
        self.frame.with_value(|frame| {
            let f = frame.as_ref()?;
            let element = dom::find(&f.document, css)?;
            Some(dom::region_rect(
                dom::content_rect(&f.window, &element),
                region,
            ))
        })
    }

    /// What the element `css` selects is, and what it says: for the editor
    /// of a comment on it.
    pub fn describe(&self, css: &str) -> String {
        self.frame.with_value(|frame| {
            let Some(f) = frame.as_ref() else {
                return String::new();
            };
            let Some(element) = dom::find(&f.document, css) else {
                return String::new();
            };
            let what = dom::describe(&element);
            let text = f
                .page
                .element_span(&f.document, &element)
                .map(|span| self.text(span))
                .unwrap_or_default();
            match text.trim() {
                "" => what,
                text => format!("{what}: {text}"),
            }
        })
    }

    /// The box of the element `css` selects, in the frame's viewport.
    pub fn element_rect(&self, css: &str) -> Option<Rect> {
        self.frame.with_value(|frame| {
            let f = frame.as_ref()?;
            dom::find(&f.document, css).map(|element| dom::rect_of(&element))
        })
    }

    /// Every annotation placed in the loaded document as the sidebar places
    /// them: elements and the whole document included, which the core
    /// cannot find alone.
    fn placed<'a>(&self, annotations: &'a [Annotation], reading: &Reading) -> Vec<Placed<'a>> {
        self.frame.with_value(|frame| {
            place_with(
                annotations,
                &reading.outline,
                &reading.identity,
                |annotation| {
                    anchor_in_frame(frame, annotation).unwrap_or_else(|| {
                        anchor_annotation(annotation, &reading.projection, &reading.identity)
                    })
                },
            )
        })
    }

    /// The quoted text of `span`, as it reads.
    pub fn text(&self, span: Span) -> String {
        self.reading.with_untracked(|reading| {
            reading
                .as_ref()
                .map(|r| r.outline.text(&r.projection, span, Math::Rendered))
                .unwrap_or_default()
        })
    }

    /// The boxes `span` occupies in the frame's viewport.
    pub fn rects(&self, span: Span) -> Vec<Rect> {
        self.frame.with_value(|frame| {
            frame
                .as_ref()
                .map(|f| f.page.rects(&f.document, span))
                .unwrap_or_default()
        })
    }

    /// Width and height of the frame's viewport.
    pub fn viewport(&self) -> (f64, f64) {
        self.frame.with_value(|frame| {
            let size = |value: Result<JsValue, JsValue>| value.ok().and_then(|v| v.as_f64());
            frame
                .as_ref()
                .and_then(|f| {
                    Some((
                        size(f.window.inner_width())?,
                        size(f.window.inner_height())?,
                    ))
                })
                .unwrap_or((800.0, 600.0))
        })
    }

    // ------------------------------------------------------------ documents

    /// Show `bytes` in the frame, forgetting the document shown before.
    /// A file saved with its annotations is taken apart first: the block
    /// goes, and the hash is that of the document as it was annotated, so the
    /// annotations it carried still name it.
    pub fn open(&self, name: String, bytes: Vec<u8>, modified: Option<String>) {
        self.folder.set_value(None);
        self.choices.set(Vec::new());
        self.show(name, bytes, modified, None);
    }

    /// Show the document `bytes`, the one at `path` of the folder opened
    /// last when it came in one.
    fn show(&self, name: String, bytes: Vec<u8>, modified: Option<String>, path: Option<String>) {
        self.notice.set(None);
        self.overlay.set(Overlay::None);
        self.frame.set_value(None);
        self.reading.set(None);
        self.restored.set(None);
        self.annotations.set(Vec::new());
        // A document starts a history of its own, from what it comes with.
        self.history.set(history::History::default());
        let (bytes, carried) = match embed::extract(&bytes) {
            Some((original, json)) => (original, Some(json)),
            None => (bytes, None),
        };
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let shown = path.and_then(|path| {
            self.folder
                .with_value(|folder| folder.as_ref()?.show(&path, &text))
        });
        let (html, resources) = match shown {
            Some((html, resources)) => (html, Some(Arc::new(resources))),
            None => (text, None),
        };
        self.opened.set(Some(Opened {
            name,
            hash: ni::sha256(&bytes),
            html: Arc::from(html),
            bytes: Arc::from(bytes),
            modified,
            carried,
            _resources: resources,
            showing: self.next_showing(),
        }));
        // Annotations chosen with the document come in with it.
        let pending = self
            .pending
            .try_update_value(std::mem::take)
            .unwrap_or_default();
        for (name, text) in pending {
            self.import_text(&name, &text);
        }
    }

    /// Show the open document again, in a fresh frame, keeping its
    /// annotations: a frame's sandbox applies from its first navigation, so
    /// a change of sandbox needs a new frame.
    fn show_again(&self) {
        let showing = self.next_showing();
        self.opened.update(|opened| {
            if let Some(opened) = opened {
                opened.showing = showing;
            }
        });
    }

    fn next_showing(&self) -> u64 {
        let showing = self.showings.get_value() + 1;
        self.showings.set_value(showing);
        showing
    }

    fn open_file(&self, file: web_sys::File) {
        let ui = *self;
        spawn_local(async move {
            let name = file.name();
            let modified = timestamp(file.last_modified() as i64);
            match JsFuture::from(file.array_buffer()).await {
                Ok(buffer) => ui.open(name, js_sys::Uint8Array::new(&buffer).to_vec(), modified),
                Err(_) => ui.notice.set(Some(format!("Could not read {name}."))),
            }
        });
    }

    fn open_sample(&self) {
        self.pending.set_value(Vec::new());
        let ui = *self;
        spawn_local(async move {
            match fetch_bytes(SAMPLE).await {
                Ok(bytes) => {
                    let name = SAMPLE.rsplit('/').next().unwrap_or(SAMPLE).to_string();
                    ui.open(name, bytes, None);
                }
                Err(e) => ui.notice.set(Some(e)),
            }
        });
    }

    /// The frame has loaded: read it, and start listening to it.
    fn loaded(&self, iframe: &HtmlIFrameElement) {
        let (Some(document), Some(window)) = (iframe.content_document(), iframe.content_window())
        else {
            return;
        };
        let Some(opened) = self.opened.get_untracked() else {
            return;
        };
        let Some(page) = Page::read(&document) else {
            self.notice
                .set(Some("This document has no body to annotate.".to_string()));
            return;
        };
        let painter = match Painter::install(&window, &document) {
            Ok(painter) => painter,
            Err(e) => {
                self.notice.set(Some(message(&e)));
                return;
            }
        };
        let canonical = dom::canonical_url(&document);
        let mut iris = vec![opened.hash.clone()];
        iris.extend(canonical.clone());
        let reading = Reading {
            projection: page.projection.clone(),
            outline: Arc::new(page.outline()),
            identity: Identity {
                iris,
                modified: opened.modified.clone(),
            },
            source: canonical.unwrap_or_else(|| opened.hash.clone()),
            title: document.title(),
        };

        let ui = *self;
        let listeners = [
            // A press in the document is outside every menu of the bar,
            // and a drop of files on it is for the app: the app's own window
            // never hears either.
            Listener::new(&document, "pointerdown", move |event| {
                close_menus(None);
                ui.swallow.set_value(false);
                // Picking, a press selects no text, and may begin a region.
                if ui.picking.get_untracked() {
                    event.prevent_default();
                    picker::pressed(&ui, &event);
                } else {
                    ui.pressing.set_value(true);
                }
            }),
            // Picking an element: the one under the pointer is outlined, a
            // click takes it, and a drag on an image draws a region of it
            // (`picker.rs`).
            Listener::new(&document, "pointermove", move |event| {
                if ui.picking.get_untracked() {
                    picker::moved(&ui, &event);
                }
            }),
            Listener::new(&document, "dragstart", move |event| {
                if ui.picking.get_untracked() {
                    event.prevent_default();
                }
            }),
            Listener::new(&document, "click", move |event| {
                picker::clicked(&ui, &event);
            }),
            Listener::new(&document, "pointercancel", move |_| {
                ui.pressing.set_value(false)
            }),
            // A selection made by touch, or by keys, or changed by its
            // handles: offered the menu once it rests.
            Listener::new(&document, "selectionchange", move |_| {
                ui.selection_changed()
            }),
            Listener::new(&document, "dragover", move |event| {
                incoming::allow_drop(event.unchecked_ref());
            }),
            Listener::new(&document, "drop", move |event| {
                ui.dropped(event.unchecked_ref())
            }),
            Listener::new(&document, "paste", move |event| {
                ui.paste(event.unchecked_ref())
            }),
            Listener::new(&document, "pointerup", move |event| {
                ui.pressing.set_value(false);
                if ui.picking.get_untracked() {
                    picker::released(&ui, &event);
                    return;
                }
                let pointer: &web_sys::MouseEvent = event.unchecked_ref();
                ui.pointer(f64::from(pointer.client_x()), f64::from(pointer.client_y()));
            }),
            // Undo and redo, and the keyboard's other keys, answer in the
            // document too.
            Listener::new(&document, "keydown", move |event| {
                let key: &web_sys::KeyboardEvent = event.unchecked_ref();
                let _ = picker::keys(&ui, key)
                    || history::shortcut(&ui, key)
                    || keys::shortcut(&ui, key);
            }),
            Listener::new(&document, "keyup", move |event| {
                let key: &web_sys::KeyboardEvent = event.unchecked_ref();
                if key.key() == "Escape" {
                    close_menus(None);
                    ui.dismiss();
                } else {
                    ui.keys();
                }
            }),
            Listener::new(&document, "scroll", move |_| ui.tick.update(|t| *t += 1)),
            Listener::new(&window, "resize", move |_| ui.tick.update(|t| *t += 1)),
        ]
        .into_iter()
        .filter_map(Result::ok)
        .collect();

        // With its scripts running, a page may rewrite itself after it
        // loaded; read it again once it has been quiet for a moment.
        let watcher = self
            .settings
            .with_untracked(|s| s.run_scripts)
            .then(|| Watcher::new(&document, move || ui.changed()).ok())
            .flatten();

        // A change to the previous document, still waiting to be read, is
        // moot now.
        self.changes.set_value(self.changes.get_value() + 1);
        self.frame.set_value(Some(Frame {
            window,
            document,
            page,
            painter,
            _listeners: listeners,
            _watcher: watcher,
        }));
        self.reading.set(Some(reading));
        self.restore(&opened.hash);
    }

    /// The document changed under the frame: read it again once the changes
    /// stop, and anchor everything again in what it now says.
    fn changed(&self) {
        let generation = self.changes.get_value() + 1;
        self.changes.set_value(generation);
        let ui = *self;
        set_timeout(
            move || {
                if ui.changes.get_value() == generation {
                    ui.reread();
                }
            },
            QUIET,
        );
    }

    fn reread(&self) {
        let page = self
            .frame
            .with_value(|frame| frame.as_ref().and_then(|f| Page::read(&f.document)));
        let Some(page) = page else {
            return;
        };
        let (projection, outline) = (page.projection.clone(), Arc::new(page.outline()));
        let before = self
            .reading
            .with_untracked(|r| r.as_ref().map(|r| (r.projection.clone(), r.source.clone())));
        self.frame.update_value(|frame| {
            if let Some(f) = frame {
                f.page = page;
            }
        });
        // Overlays point at spans of the old text: each follows its text to
        // where it went, unless the text is the same.
        let unchanged = before
            .as_ref()
            .is_some_and(|(before, _)| before.as_str() == projection.as_str());
        let follow = |span: Span| {
            before
                .as_ref()
                .and_then(|(before, source)| refind(before, span, &projection, source.clone()))
        };
        let overlay = self.overlay.get_untracked();
        let moved = match overlay.clone() {
            _ if unchanged => overlay.clone(),
            Overlay::None
            | Overlay::Editor(
                Editing::Existing(_)
                | Editing::NewElement(_)
                | Editing::NewRegion(..)
                | Editing::NewDocument
                | Editing::Reply(_),
            ) => overlay.clone(),
            Overlay::Menu(span) => follow(span).map_or(Overlay::None, Overlay::Menu),
            Overlay::Popover {
                at: Anchor::Text(at),
                ids,
            } => follow(at).map_or(Overlay::None, |at| Overlay::Popover {
                at: Anchor::Text(at),
                ids,
            }),
            Overlay::Popover { .. } => overlay.clone(),
            Overlay::Editor(Editing::New(span)) => match follow(span) {
                Some(span) => Overlay::Editor(Editing::New(span)),
                None => {
                    // Not on whatever text now has those offsets: closed,
                    // with the comment handed back rather than lost.
                    let draft = self.draft.get_untracked();
                    let mut notice = "The page changed the text you were commenting on. \
                                      Select it again to comment."
                        .to_string();
                    if !draft.trim().is_empty() {
                        notice.push_str(&format!(" Your comment was: {draft}"));
                    }
                    self.notice.set(Some(notice));
                    Overlay::None
                }
            },
        };
        if moved != overlay {
            self.overlay.set(moved);
        }
        self.reading.update(|reading| {
            if let Some(r) = reading {
                r.projection = projection;
                r.outline = outline;
            }
        });
    }

    /// The title the document gives itself, for exports.
    pub fn title(&self) -> Option<String> {
        self.reading
            .with_untracked(|reading| reading.as_ref().map(|r| r.title.clone()))
    }

    // --------------------------------------------------------------- events

    /// The frame's current selection, widened as quotes are.
    fn selection(&self) -> Option<Span> {
        self.frame.with_value(|frame| {
            frame
                .as_ref()
                .and_then(|f| f.page.selection(&f.window, &f.document))
        })
    }

    /// A pointer was released in the frame: after a selection, offer the
    /// menu; on highlights, open the popover; elsewhere, close what is open.
    fn pointer(&self, x: f64, y: f64) {
        if let Some(span) = self.selection() {
            self.overlay.set(Overlay::Menu(span));
            return;
        }
        let at = self
            .frame
            .with_value(|frame| frame.as_ref().and_then(|f| f.page.hit(&f.document, x, y)));
        let mut ids: Vec<String> = match at {
            Some(at) => self.views.with_untracked(|views| {
                views
                    .iter()
                    .filter(|view| view.kind == Kind::Text)
                    .filter(|view| view.spans.iter().any(|span| span.overlaps(at)))
                    .map(|view| view.id.clone())
                    .collect()
            }),
            None => Vec::new(),
        };
        // The elements and regions commented on that the point is inside,
        // innermost first: a region before the image it is of.
        let mut around: Vec<(f64, String, Anchor)> = self.frame.with_value(|frame| {
            let Some(f) = frame.as_ref() else {
                return Vec::new();
            };
            let Some(under) = f.document.element_from_point(x as f32, y as f32) else {
                return Vec::new();
            };
            let area = |rect: Rect| (rect.right - rect.left) * (rect.bottom - rect.top);
            let inside =
                |rect: Rect| rect.left <= x && x <= rect.right && rect.top <= y && y <= rect.bottom;
            self.views.with_untracked(|views| {
                views
                    .iter()
                    .filter(|view| view.unanchored.is_none())
                    .filter_map(|view| match &view.kind {
                        Kind::Element { css, .. } => {
                            let element = dom::find(&f.document, css)?;
                            element.contains(Some(&under)).then(|| {
                                let rect = dom::rect_of(&element);
                                (area(rect), view.id.clone(), Anchor::Element(css.clone()))
                            })
                        }
                        Kind::Region { css, region, .. } => {
                            let element = dom::find(&f.document, css)?;
                            let rect =
                                dom::region_rect(dom::content_rect(&f.window, &element), *region);
                            inside(rect).then(|| {
                                (
                                    area(rect),
                                    view.id.clone(),
                                    Anchor::Region(css.clone(), *region),
                                )
                            })
                        }
                        _ => None,
                    })
                    .collect()
            })
        });
        around.sort_by(|a, b| a.0.total_cmp(&b.0));
        let anchor = match (at, around.first()) {
            (Some(at), _) if !ids.is_empty() => Some(Anchor::Text(at)),
            (_, Some((_, _, anchor))) => Some(anchor.clone()),
            _ => None,
        };
        ids.extend(around.into_iter().map(|(_, id, _)| id));
        match anchor {
            Some(at) => {
                self.confirming.set(None);
                self.overlay.set(Overlay::Popover { at, ids });
            }
            None => self.dismiss(),
        }
    }

    /// The frame's selection changed: once it rests, offer the menu for
    /// it, or take back the menu of one that is gone. A pointer still down
    /// is still selecting, and lifting it decides (`pointer`); an editor
    /// holds a draft, and is left alone.
    fn selection_changed(&self) {
        if self.pressing.get_value() || self.picking.get_untracked() {
            return;
        }
        let generation = self.selections.get_value() + 1;
        self.selections.set_value(generation);
        let ui = *self;
        set_timeout(
            move || {
                // Not if another change came since, a pointer is down, or
                // the app is gone.
                if ui.selections.try_get_value() != Some(generation)
                    || ui.pressing.try_get_value() != Some(false)
                {
                    return;
                }
                let Some(overlay) = ui.overlay.try_get_untracked() else {
                    return;
                };
                match (ui.selection(), overlay) {
                    (_, Overlay::Editor(_)) => {}
                    (Some(span), Overlay::Menu(shown)) if shown == span => {}
                    (Some(span), _) => ui.overlay.set(Overlay::Menu(span)),
                    (None, Overlay::Menu(_)) => ui.overlay.set(Overlay::None),
                    (None, _) => {}
                }
            },
            SETTLE,
        );
    }

    /// A key was released in the frame, perhaps extending a selection.
    fn keys(&self) {
        match self.selection() {
            Some(span) => self.overlay.set(Overlay::Menu(span)),
            None => {
                if matches!(self.overlay.get_untracked(), Overlay::Menu(_)) {
                    self.overlay.set(Overlay::None);
                }
            }
        }
    }

    /// Close a menu or a popover. An editor stays: it holds a draft.
    pub fn dismiss(&self) {
        self.confirming.set(None);
        if !matches!(self.overlay.get_untracked(), Overlay::Editor(_)) {
            self.overlay.set(Overlay::None);
        }
    }

    // -------------------------------------------------------------- actions

    /// Open the editor for a new comment on `span`.
    pub fn comment(&self, span: Span) {
        self.draft.set(String::new());
        self.overlay.set(Overlay::Editor(Editing::New(span)));
    }

    /// Open the editor for a reply to annotation `id`.
    pub fn reply(&self, id: &str) {
        self.draft.set(String::new());
        self.confirming.set(None);
        self.overlay
            .set(Overlay::Editor(Editing::Reply(id.to_string())));
    }

    /// Open the editor on the comment of annotation `id`.
    pub fn edit(&self, id: &str) {
        let (comment, colour) = self.annotations.with_untracked(|annotations| {
            let annotation = annotations.iter().find(|a| a.id == id);
            (
                annotation.and_then(|a| a.comment()).map(str::to_string),
                annotation.map(Annotation::colour).unwrap_or_default(),
            )
        });
        self.draft.set(comment.unwrap_or_default());
        self.draft_colour.set(colour);
        self.confirming.set(None);
        self.overlay
            .set(Overlay::Editor(Editing::Existing(id.to_string())));
    }

    /// Save what the editor holds.
    pub fn save(&self) {
        let draft = self.draft.get_untracked();
        match self.overlay.get_untracked() {
            Overlay::Editor(Editing::New(span)) => self.create(span, &draft),
            Overlay::Editor(Editing::NewElement(css)) => {
                if let Some(reading) = self.reading.get_untracked() {
                    let target = SpecificResource::element(
                        reading.source.clone(),
                        reading.identity.modified.clone(),
                        css,
                    );
                    self.make(target, &draft);
                }
            }
            Overlay::Editor(Editing::NewRegion(css, region)) => {
                if let Some(reading) = self.reading.get_untracked() {
                    let target = SpecificResource::region(
                        reading.source.clone(),
                        reading.identity.modified.clone(),
                        css,
                        region,
                    );
                    self.make(target, &draft);
                }
            }
            Overlay::Editor(Editing::NewDocument) => {
                if let Some(reading) = self.reading.get_untracked() {
                    let target = SpecificResource::whole(
                        reading.source.clone(),
                        reading.identity.modified.clone(),
                    );
                    self.make(target, &draft);
                }
            }
            Overlay::Editor(Editing::Reply(to)) => {
                let creator = self.settings.with_untracked(Settings::creator);
                // A reply that says nothing is not made, and the editor
                // stays open.
                let Some(reply) = Annotation::reply(uuid(), now(), creator, &to, &draft) else {
                    return;
                };
                self.record("the new reply", || {
                    self.annotations
                        .update(|annotations| annotations.push(reply));
                });
                self.overlay.set(Overlay::None);
            }
            Overlay::Editor(Editing::Existing(id)) => {
                // A reply is not emptied: it would say nothing.
                let reply = self.is_reply(&id);
                if reply && draft.trim().is_empty() {
                    return;
                }
                // What changed of its text and its colour, both one step to
                // undo. Saved as it was, it is left as it was, its date
                // included: nothing to undo.
                let colour = self.draft_colour.get_untracked();
                let (text, hue) = self.annotations.with_untracked(|annotations| {
                    annotations
                        .iter()
                        .find(|a| a.id == id)
                        .map_or((false, false), |a| {
                            (
                                a.comment().unwrap_or_default() != draft.trim(),
                                a.colour() != colour,
                            )
                        })
                });
                let what = match (text, hue) {
                    (true, _) if reply => "the change to a reply",
                    (true, true) => "the change to a comment and its colour",
                    (true, false) => "the change to a comment",
                    (false, true) => "the change of colour",
                    (false, false) => "",
                };
                if text || hue {
                    let now = now();
                    self.record(what, || {
                        self.annotations.update(|annotations| {
                            if let Some(annotation) = annotations.iter_mut().find(|a| a.id == id) {
                                if text {
                                    annotation.set_comment(&draft, now.clone());
                                }
                                if hue {
                                    annotation.set_colour(colour, now);
                                }
                            }
                        });
                    });
                }
                self.overlay.set(Overlay::None);
            }
            Overlay::None | Overlay::Menu(_) | Overlay::Popover { .. } => {}
        }
    }

    /// Annotate `span` with `comment`; an empty one makes a plain highlight.
    pub fn create(&self, span: Span, comment: &str) {
        let Some(reading) = self.reading.get_untracked() else {
            return;
        };
        let Some(selection) = select(&reading.projection, span) else {
            return;
        };
        let target =
            selection.into_target(reading.source.clone(), reading.identity.modified.clone());
        self.make(target, comment);
        self.frame.with_value(|frame| {
            if let Some(Ok(Some(selection))) = frame.as_ref().map(|f| f.window.get_selection()) {
                let _ = selection.remove_all_ranges();
            }
        });
    }

    /// Annotate `target` with `comment`, in the reader's name and colour:
    /// one step to undo.
    fn make(&self, target: SpecificResource, comment: &str) {
        let creator = self.settings.with_untracked(Settings::creator);
        let colour = self.settings.with_untracked(|s| s.colour);
        let annotation =
            Annotation::new(uuid(), now(), creator, target, comment).with_colour(colour);
        let what = if comment.trim().is_empty() {
            "the new highlight"
        } else {
            "the new comment"
        };
        self.record(what, || {
            self.annotations
                .update(|annotations| annotations.push(annotation));
        });
        self.overlay.set(Overlay::None);
    }

    /// Delete on the second press; the first only asks.
    pub fn press_delete(&self, id: &str) {
        if self.confirming.get_untracked().as_deref() == Some(id) {
            self.delete(id);
        } else {
            self.confirming.set(Some(id.to_string()));
        }
    }

    /// Delete annotation `id`, and the replies to it with it: one step to
    /// undo.
    pub fn delete(&self, id: &str) {
        let gone: Vec<String> = self.annotations.with_untracked(|annotations| {
            std::iter::once(id)
                .chain(html_annotator::answers(annotations, id))
                .map(str::to_string)
                .collect()
        });
        let what = match (gone.len(), self.is_reply(id)) {
            (1, true) => "the deletion of a reply",
            (1, false) => "the deletion",
            _ => "the deletion of a thread",
        };
        self.record(what, || {
            self.annotations
                .update(|annotations| annotations.retain(|a| !gone.contains(&a.id)));
        });
        self.confirming.set(None);
        self.overlay.update(|overlay| match overlay {
            Overlay::Popover { ids, .. } => {
                ids.retain(|known| !gone.contains(known));
                if ids.is_empty() {
                    *overlay = Overlay::None;
                }
            }
            Overlay::Editor(Editing::Existing(editing) | Editing::Reply(editing))
                if gone.contains(editing) =>
            {
                *overlay = Overlay::None
            }
            _ => {}
        });
    }

    /// Bring annotation `id` into view and put it in focus for a moment.
    pub fn reveal(&self, id: &str) {
        let Some(anchor) = self.view(id).and_then(|view| view.anchor()) else {
            return;
        };
        self.frame.with_value(|frame| {
            let Some(f) = frame else {
                return;
            };
            match &anchor {
                Anchor::Text(span) => f.page.scroll_to(&f.document, *span),
                Anchor::Element(css) | Anchor::Region(css, _) => {
                    if let Some(element) = dom::find(&f.document, css) {
                        let options = web_sys::ScrollIntoViewOptions::new();
                        options.set_block(web_sys::ScrollLogicalPosition::Center);
                        element.scroll_into_view_with_scroll_into_view_options(&options);
                    }
                }
                Anchor::Document => {}
            }
        });
        let generation = self.flashes.get_value() + 1;
        self.flashes.set_value(generation);
        self.flash.set(vec![id.to_string()]);
        let ui = *self;
        set_timeout(
            move || {
                if ui.flashes.get_value() == generation {
                    ui.flash.set(Vec::new());
                }
            },
            FLASH,
        );
    }

    /// Mark the elements of `marks`, selectors each with its annotation's
    /// colour, on `layer`.
    fn mark_elements(&self, layer: Layer, marks: &[(String, Colour)]) {
        let result = self.frame.with_value(|frame| {
            frame.as_ref().map(|f| {
                let found: Vec<(web_sys::Element, Colour)> = marks
                    .iter()
                    .filter_map(|(css, colour)| Some((dom::find(&f.document, css)?, *colour)))
                    .collect();
                f.painter.mark_elements(layer, &found)
            })
        });
        if let Some(Err(e)) = result {
            self.notice.set(Some(message(&e)));
        }
    }

    /// Paint `marks`, spans each in its annotation's colour, on `layer`.
    fn paint(&self, layer: Layer, marks: &[(Span, Colour)]) {
        let result = self.frame.with_value(|frame| {
            frame
                .as_ref()
                .map(|f| f.painter.paint_coloured(&f.page, layer, marks))
        });
        if let Some(Err(e)) = result {
            self.notice.set(Some(message(&e)));
        }
    }
}

#[component]
pub fn App() -> impl IntoView {
    let ui = Ui::new();
    provide_context(ui);

    // Every anchored annotation is painted, in its colour: text highlighted,
    // an element given a margin.
    Effect::new(move |_| {
        let marks: Vec<(Span, Colour)> = ui.views.with(|views| {
            views
                .iter()
                .filter(|view| view.kind == Kind::Text)
                .flat_map(|view| view.spans.iter().map(|&span| (span, view.colour)))
                .collect()
        });
        ui.paint(Layer::Annotations, &marks);
        ui.mark_elements(Layer::Annotations, &ui.elements_of(None));
    });
    // Kept in this browser as they change, once what it kept before for
    // this document has been brought back.
    Effect::new(move |_| {
        let hash = ui
            .opened
            .with(|opened| opened.as_ref().map(|o| o.hash.clone()));
        let restored = ui.restored.get();
        let autosave = ui.settings.with(|s| s.autosave);
        ui.annotations.with(|annotations| {
            if let Some(hash) = hash
                && autosave
                && restored.as_deref() == Some(hash.as_str())
            {
                ui.keep(&hash, annotations);
            }
        });
    });
    // In focus: what the popover lists, and what was just picked.
    Effect::new(move |_| {
        let mut ids = ui.flash.get();
        if let Overlay::Popover { ids: listed, .. } = ui.overlay.get() {
            ids.extend(listed);
        }
        let marks: Vec<(Span, Colour)> = ui
            .spans_of(&ids)
            .into_iter()
            .map(|span| (span, Colour::default()))
            .collect();
        ui.paint(Layer::Focus, &marks);
        ui.mark_elements(Layer::Focus, &ui.elements_of(Some(&ids)));
    });

    // A menu of the bar closes on a press anywhere outside it, when the
    // focus moves out of it, and on Escape, as menus do. Presses in the
    // document are heard in the frame (`Ui::loaded`).
    let outside = |target: Option<web_sys::EventTarget>| {
        close_menus(
            target
                .as_ref()
                .and_then(|target| target.dyn_ref::<web_sys::Node>()),
        );
    };
    let pressed = window_event_listener(leptos::ev::pointerdown, move |ev| outside(ev.target()));
    let focused = window_event_listener(leptos::ev::focusin, move |ev| outside(ev.target()));
    let keys = window_event_listener(leptos::ev::keydown, move |ev| {
        // While picking, the picker's keys come first (`picker.rs`).
        if picker::keys(&ui, &ev) {
            return;
        }
        if ev.key() == "Escape" {
            close_menus(None);
            ui.dismiss();
        } else {
            let _ = history::shortcut(&ui, &ev) || keys::shortcut(&ui, &ev);
        }
    });
    // An overlay opened from an entry gives the focus back to it on
    // closing.
    Effect::new(move |_| {
        if ui.overlay.with(|overlay| *overlay == Overlay::None) {
            ui.focus_back();
        }
    });
    // Files dropped anywhere on the app come in, as under +; on the
    // document, the frame hears them (`Ui::loaded`).
    let over = window_event_listener(leptos::ev::dragover, |ev| incoming::allow_drop(&ev));
    let drop = window_event_listener(leptos::ev::drop, move |ev| ui.dropped(&ev));
    // Text pasted outside the app's fields comes in as annotations: a
    // model's answer to the export for an LLM. In the document, the frame
    // hears it (`Ui::loaded`).
    let paste = window_event_listener(leptos::ev::paste, move |ev| ui.paste(&ev));
    on_cleanup(move || {
        pressed.remove();
        focused.remove();
        keys.remove();
        over.remove();
        drop.remove();
        paste.remove();
    });

    let run_scripts = Memo::new(move |_| ui.settings.with(|s| s.run_scripts));
    // When the setting changes, the open document is shown again under the
    // new sandbox.
    Effect::new(move |previous: Option<bool>| {
        let now = run_scripts.get();
        if previous.is_some_and(|before| before != now) {
            ui.show_again();
        }
        now
    });
    // The pickers behind +, hidden: its items click them.
    let files = NodeRef::<leptos::html::Input>::new();
    let folder = NodeRef::<leptos::html::Input>::new();
    let pick = move |input: NodeRef<leptos::html::Input>| {
        if let Some(input) = input.get_untracked() {
            input.click();
        }
    };
    // What an input holds, taken before it is cleared, which may empty its
    // list; cleared, so that picking the same again is still a change.
    let taken = |ev: &leptos::ev::Event| {
        let input: web_sys::HtmlInputElement = event_target(ev);
        let picked: Vec<web_sys::File> = input
            .files()
            .map(|list| (0..list.length()).filter_map(|i| list.get(i)).collect())
            .unwrap_or_default();
        input.set_value("");
        picked
    };
    let files_picked = move |ev: leptos::ev::Event| {
        let picked = taken(&ev);
        if !picked.is_empty() {
            ui.take_files(picked);
        }
    };
    let folder_picked = move |ev: leptos::ev::Event| {
        let picked = taken(&ev);
        if !picked.is_empty() {
            ui.pending.set_value(Vec::new());
            ui.open_folder(picked.into_iter().map(folder::in_folder).collect());
        }
    };

    view! {
        <header class="bar">
            <h1>"HTML annotator"</h1>
            // What comes in, undo and redo, and what goes out, beside the
            // document's name; the app's own controls are at the other end.
            <details class="menu add">
                <summary
                    class="icon-button"
                    aria-label="Open"
                    title="Open documents, annotations or a folder"
                >
                    <icons::Plus />
                </summary>
                <div class="panel">
                    <button
                        title="HTML documents, and annotation files to add to them"
                        on:click=move |ev| {
                            close_menu(&ev);
                            pick(files);
                        }
                    >
                        "Files…"
                    </button>
                    <button
                        title="A document with its figures and styles beside it"
                        on:click=move |ev| {
                            close_menu(&ev);
                            pick(folder);
                        }
                    >
                        "Folder…"
                    </button>
                    <button
                        title="A Quarto report with formulas, to try the app on"
                        on:click=move |ev| {
                            close_menu(&ev);
                            ui.open_sample();
                        }
                    >
                        "Sample"
                    </button>
                </div>
            </details>
            <input
                type="file"
                name="files"
                class="hidden"
                multiple
                accept=incoming::ACCEPT
                node_ref=files
                on:change=files_picked
            />
            <input
                type="file"
                name="folder"
                class="hidden"
                multiple
                prop:webkitdirectory=true
                node_ref=folder
                on:change=folder_picked
            />
            <history::UndoRedo />
            <details class="menu export" class:disabled=move || ui.reading.with(Option::is_none)>
                <summary class="icon-button" aria-label="Export" title="Export the annotations">
                    <icons::Download />
                </summary>
                <div class="panel">
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.download_jsonld();
                    }>"W3C annotations (.jsonld)"</button>
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.download_markdown();
                    }>"Markdown (.md)"</button>
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.copy_markdown();
                    }>"Copy Markdown"</button>
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.download_llm();
                    }>"For an LLM (.md)"</button>
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.copy_llm();
                    }>"Copy for an LLM"</button>
                    <button on:click=move |ev| {
                        close_menu(&ev);
                        ui.download_html();
                    }>"HTML with annotations (.html)"</button>
                </div>
            </details>
            // Comment on an element, picked in the document as the browsers'
            // own *Pick an element* does.
            <button
                class="icon-button pick"
                aria-label="Comment on an element"
                title="Comment on an element: point at it in the document (e)"
                aria-pressed=move || if ui.picking.get() { "true" } else { "false" }
                disabled=move || ui.reading.with(Option::is_none)
                on:click=move |_| {
                    if ui.picking.get_untracked() {
                        ui.stop_picking()
                    } else {
                        ui.start_picking()
                    }
                }
            >
                <icons::Pick />
            </button>
            <span class="document">
                {move || ui.opened.with(|opened| opened.as_ref().map(|o| o.name.clone()))}
            </span>
            <span class="spacer"></span>
            <span class="tools">
                <sidebar::Toggle />
                <settings::SettingsMenu />
                <settings::IdentityMenu />
            </span>
        </header>
        {move || {
            ui.notice
                .get()
                .map(|notice| {
                    view! {
                        <p class="notice" role="status">
                            {notice}
                            " "
                            <button on:click=move |_| ui.notice.set(None)>"Dismiss"</button>
                        </p>
                    }
                })
        }}
        // The sidebar's width as a variable, which narrow screens, where it
        // goes below the document, leave unused.
        <main style=move || {
            format!("--sidebar-width: {}px", ui.sidebar.with(|layout| layout.width))
        }>
            <div class="stage">
                {move || ui.opened.with(Option::is_none).then(|| view! { <Welcome /> })}
                // A frame of its own each time a document is shown. One frame
                // for all, Leptos would update in place, leaving `srcdoc`
                // alone when it did not change: a document opened again, or
                // saved with its annotations and opened over itself, would
                // not load again, and nothing would read it.
                <For
                    each=move || ui.opened.get()
                    key=|opened| opened.showing
                    children=move |opened| {
                        view! {
                            <iframe
                                title=opened.name
                                sandbox=sandbox(run_scripts.get_untracked())
                                srcdoc=opened.html.to_string()
                                on:load=move |ev| ui.loaded(&event_target(&ev))
                            ></iframe>
                        }
                    }
                />
                {move || (!ui.choices.with(Vec::is_empty)).then(|| view! { <folder::Chooser /> })}
                <Regions />
                {move || {
                    ui.drawn
                        .get()
                        .map(|rect| {
                            view! {
                                <div
                                    class="drawn"
                                    style:left=format!("{}px", rect.left)
                                    style:top=format!("{}px", rect.top)
                                    style:width=format!("{}px", rect.right - rect.left)
                                    style:height=format!("{}px", rect.bottom - rect.top)
                                ></div>
                            }
                        })
                }}
                {move || {
                    ui.hovered
                        .get()
                        .map(|hovered| {
                            view! {
                                <div
                                    class="pick-label"
                                    style:left=format!("{}px", hovered.rect.left.max(0.0))
                                    style:top=format!("{}px", (hovered.rect.top - 26.0).max(0.0))
                                >
                                    <span class="name">{hovered.name}</span>
                                    {hovered
                                        .drawable
                                        .then(|| {
                                            view! { <span class="pick-hint">"drag for a region"</span> }
                                        })}
                                </div>
                            }
                        })
                }}
                <overlays::Overlays />
            </div>
            <sidebar::Splitter />
            <sidebar::Sidebar />
        </main>
    }
}

#[component]
fn Welcome() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        // A scroll of its own, so that all of it can be read where it does
        // not fit: on a phone, or zoomed in. The stage cuts off what
        // overflows it, for the overlays' sake.
        <div class="welcome-area">
            <div class="welcome">
                <h2>"Annotate an HTML document"</h2>
                <p>
                    "Drop an HTML file on the page, or open one with "
                    <strong>"+"</strong>
                    ": a Quarto report a collaborator sent, a saved web page. "
                    "Select text to comment on it; click a highlight to read, edit or delete."
                </p>
                <p>
                    "A report whose figures and styles lie in a folder beside it, "
                    <code>"report_files/"</code>
                    " for one, opens whole as a folder: drop the folder, or choose "
                    <em>"Folder…"</em>
                    ". Annotations a collaborator sent, a "
                    <code>".jsonld"</code>
                    " file, come in the same ways, with the document or into the one open."
                </p>
                <p>
                    "The document is shown with its scripts off, and nothing leaves this page: "
                    "there is no server and no account."
                </p>
                <p>
                    "From the keyboard, " <kbd>"j"</kbd> " and " <kbd>"k"</kbd>
                    " move through the annotations, and with text selected, " <kbd>"c"</kbd>
                    " comments and " <kbd>"h"</kbd> " highlights."
                </p>
                <p>
                    <button on:click=move |_| ui.open_sample()>"Open the sample"</button>
                </p>
            </div>
        </div>
    }
}

/// Where the text at `span` of `before` is in `after`: found by its quote and
/// context as an annotation's would be, and where that leaves several, the
/// one nearest to where it was; `None` when it is gone.
fn refind(before: &Projection, span: Span, after: &Projection, source: String) -> Option<Span> {
    let target = select(before, span)?.into_target(source, None);
    match anchor(after, &target, None) {
        Anchoring::Anchored { spans, .. } => spans
            .into_iter()
            .min_by_key(|found| found.start.abs_diff(span.start)),
        Anchoring::Unanchored(_) => None,
    }
}

/// Close every open menu of the bar but the one holding `inside`.
fn close_menus(inside: Option<&web_sys::Node>) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Ok(open) = document.query_selector_all("details.menu[open]") else {
        return;
    };
    for menu in (0..open.length()).filter_map(|i| open.get(i)) {
        if inside.is_some_and(|node| menu.contains(Some(node))) {
            continue;
        }
        if let Ok(menu) = menu.dyn_into::<web_sys::Element>() {
            let _ = menu.remove_attribute("open");
        }
    }
}

/// Close the `<details>` menu a click came from.
fn close_menu(ev: &leptos::ev::MouseEvent) {
    if let Some(details) = ev
        .target()
        .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
        .and_then(|element| element.closest("details").ok().flatten())
    {
        let _ = details.remove_attribute("open");
    }
}

/// The frame's sandbox: scripts off unless the reader asked for them.
///
/// `allow-same-origin` always, so that this app can read and paint the
/// document. With `allow-scripts` as well, the page's scripts could reach the
/// app, which is why the setting is off by default and says so.
fn sandbox(run_scripts: bool) -> &'static str {
    if run_scripts {
        "allow-same-origin allow-scripts"
    } else {
        "allow-same-origin"
    }
}

/// Now, as an `xsd:dateTime`.
fn now() -> String {
    timestamp(js_sys::Date::now() as i64).unwrap_or_default()
}

/// A fresh `urn:uuid`, version 4.
///
/// From `crypto.getRandomValues` rather than `crypto.randomUUID`, which
/// browsers only offer on secure origins: served over plain HTTP from another
/// machine, the app would otherwise be unable to make an annotation.
fn uuid() -> String {
    let mut bytes = [0u8; 16];
    if let Some(crypto) = web_sys::window().and_then(|window| window.crypto().ok()) {
        let _ = crypto.get_random_values_with_u8_array(&mut bytes);
    }
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!(
        "urn:uuid:{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )
}

/// What a JavaScript error says, for a notice.
fn message(error: &JsValue) -> String {
    error
        .as_string()
        .or_else(|| {
            js_sys::Reflect::get(error, &JsValue::from_str("message"))
                .ok()
                .and_then(|m| m.as_string())
        })
        .unwrap_or_else(|| format!("{error:?}"))
}

async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("no window")?;
    let response = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|_| format!("Could not fetch {url}."))?
        .unchecked_into::<web_sys::Response>();
    if !response.ok() {
        return Err(format!("Could not fetch {url}: {}.", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(|_| "no body")?)
        .await
        .map_err(|_| "Could not read the response.")?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}
