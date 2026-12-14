//! HTML annotator: the spike, on the DOM layer of phase 2.
//!
//! Loads an HTML file into a script-disabled iframe and, for each selection
//! made in it, shows both selectors and highlights what they select. Clicking
//! a highlight, or a selection in the side panel, puts it in focus. The real
//! interface (the comment editor, the popover, the sidebar) is phase 3; this
//! one exists to exercise `dom.rs` by hand.
//!
//! `?selftest` loads the Quarto sample and makes three selections itself,
//! through the same path a mouse selection takes, so a browser can be checked
//! without anyone at the controls.

#![forbid(unsafe_code)]

use std::time::Duration;

use html_annotator::{Anchoring, Projection, Span, anchor, ni, select, timestamp};
use html_annotator_app::dom::{self, Layer, Listener, Page, Painter};
use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Document, Window};

const SAMPLE: &str = "samples/quarto-1.8.27.html";

/// How long a highlight stays in focus after a click.
const FOCUS: Duration = Duration::from_millis(1200);

/// A document as it was read from disk.
#[derive(Clone)]
struct Loaded {
    name: String,
    html: String,
    /// The canonical URL once the document turns out to declare one, and the
    /// `ni:` hash of the bytes until then.
    source: String,
    modified: Option<String>,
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
}

/// What the DOM layer read from the document.
#[derive(Clone, Default, PartialEq)]
struct Stats {
    code_points: usize,
    text_nodes: usize,
    formulas: usize,
    tex: usize,
}

/// One selection, as selectors and as found again.
#[derive(Clone, PartialEq)]
struct Made {
    span: Span,
    selectors: String,
    anchored: String,
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(|| view! { <App /> })
}

#[component]
fn App() -> impl IntoView {
    let loaded = RwSignal::new(None::<Loaded>);
    let error = RwSignal::new(None::<String>);
    let stats = RwSignal::new(Stats::default());
    let made = RwSignal::new(Vec::<Made>::new());
    // Which of `made` the last click landed on, and on what.
    let hit = RwSignal::new(None::<(Span, Vec<usize>)>);
    let frame = StoredValue::new_local(None::<Frame>);
    let iframe = NodeRef::<leptos::html::Iframe>::new();
    let selftest = window()
        .location()
        .search()
        .is_ok_and(|query| query.contains("selftest"));

    let report = move |result: Result<(), JsValue>| {
        if let Err(e) = result {
            error.set(Some(e.as_string().unwrap_or_else(|| format!("{e:?}"))));
        }
    };

    let repaint = move || {
        let spans: Vec<Span> = made.with_untracked(|made| made.iter().map(|m| m.span).collect());
        frame.with_value(|frame| {
            if let Some(f) = frame {
                report(f.painter.paint(&f.page, Layer::Annotations, &spans));
            }
        });
    };

    // Paint `spans` in focus for a moment.
    let focus = move |spans: Vec<Span>| {
        frame.with_value(|frame| {
            if let Some(f) = frame {
                report(f.painter.paint(&f.page, Layer::Focus, &spans));
            }
        });
        set_timeout(
            move || {
                frame.with_value(|frame| {
                    if let Some(f) = frame {
                        report(f.painter.paint(&f.page, Layer::Focus, &[]));
                    }
                })
            },
            FOCUS,
        );
    };

    // Turn the frame's current selection into selectors and a highlight.
    let commit = move || {
        let Some((source, modified)) =
            loaded.with_untracked(|l| l.as_ref().map(|l| (l.source.clone(), l.modified.clone())))
        else {
            return;
        };
        let result = frame.with_value(|frame| {
            let f = frame.as_ref()?;
            let span = f.page.selection(&f.window, &f.document)?;
            let selection = select(&f.page.projection, span)?;
            let span = selection.span;
            let target = selection.into_target(source, modified.clone());
            let anchored = describe(&anchor(&f.page.projection, &target, modified.as_deref()));
            let selectors = serde_json::to_string_pretty(&target.selector).unwrap_or_default();
            if let Ok(Some(native)) = f.window.get_selection() {
                let _ = native.remove_all_ranges();
            }
            Some(Made {
                span,
                selectors,
                anchored,
            })
        });
        if let Some(result) = result {
            made.update(|made| made.push(result));
            repaint();
        }
    };

    // A click that selected nothing: what is under it?
    let click = move |x: f64, y: f64| {
        let Some(under) = frame.with_value(|frame| {
            let f = frame.as_ref()?;
            f.page.hit(&f.document, x, y)
        }) else {
            hit.set(None);
            return;
        };
        let (indices, spans): (Vec<usize>, Vec<Span>) = made.with_untracked(|made| {
            made.iter()
                .enumerate()
                .filter(|(_, m)| m.span.overlaps(under))
                .map(|(i, m)| (i, m.span))
                .unzip()
        });
        hit.set(Some((under, indices)));
        focus(spans);
    };

    let on_load = move |_| {
        let Some(element) = iframe.get_untracked() else {
            return;
        };
        let (Some(document), Some(window)) = (element.content_document(), element.content_window())
        else {
            return;
        };
        let Some(page) = Page::read(&document) else {
            error.set(Some("the document has no body".to_string()));
            return;
        };
        if let Some(url) = dom::canonical_url(&document) {
            loaded.update(|l| {
                if let Some(l) = l {
                    l.source = url;
                }
            });
        }
        stats.set(Stats {
            code_points: page.projection.len(),
            text_nodes: page.text_nodes(),
            formulas: page.formulas().len(),
            tex: page.formulas().iter().filter(|f| f.tex.is_some()).count(),
        });
        made.set(Vec::new());
        hit.set(None);

        let painter = match Painter::install(&window, &document) {
            Ok(painter) => painter,
            Err(e) => {
                report(Err(e));
                return;
            }
        };
        let listeners = [
            Listener::new(&document, "pointerup", move |event| {
                let pointer: &web_sys::MouseEvent = event.unchecked_ref();
                let selected = frame.with_value(|frame| {
                    frame
                        .as_ref()
                        .and_then(|f| f.page.selection(&f.window, &f.document))
                        .is_some()
                });
                if selected {
                    commit();
                } else {
                    click(f64::from(pointer.client_x()), f64::from(pointer.client_y()));
                }
            }),
            Listener::new(&document, "keyup", move |_| commit()),
        ]
        .into_iter()
        .filter_map(|listener| listener.map_err(|e| report(Err(e))).ok())
        .collect();

        frame.set_value(Some(Frame {
            window,
            document,
            page,
            painter,
            _listeners: listeners,
        }));

        if selftest {
            run_selftest(frame, commit);
        }
    };

    let take_bytes = move |name: String, bytes: Vec<u8>, modified: Option<String>| {
        error.set(None);
        // The old frame's listeners and Text nodes go with its document.
        frame.set_value(None);
        loaded.set(Some(Loaded {
            name,
            source: ni::sha256(&bytes),
            html: String::from_utf8_lossy(&bytes).into_owned(),
            modified,
        }));
    };

    let take_file = move |file: web_sys::File| {
        spawn_local(async move {
            let name = file.name();
            let modified = timestamp(file.last_modified() as i64);
            match JsFuture::from(file.array_buffer()).await {
                Ok(buffer) => take_bytes(name, js_sys::Uint8Array::new(&buffer).to_vec(), modified),
                Err(_) => error.set(Some(format!("could not read {name}"))),
            }
        });
    };

    let take_sample = move || {
        spawn_local(async move {
            match fetch_bytes(SAMPLE).await {
                Ok(bytes) => {
                    let name = SAMPLE.rsplit('/').next().unwrap_or(SAMPLE).to_string();
                    take_bytes(name, bytes, None)
                }
                Err(e) => error.set(Some(e)),
            }
        });
    };

    // Picked in the side panel: bring it into view and focus it.
    let pick = move |span: Span| {
        frame.with_value(|frame| {
            if let Some(f) = frame {
                f.page.scroll_to(&f.document, span);
            }
        });
        focus(vec![span]);
    };

    if selftest {
        take_sample();
    }

    view! {
        <header>
            <h1>"HTML annotator"</h1>
            <span class="tagline">"spike, on the phase 2 DOM layer"</span>
            <input
                type="file"
                accept=".html,.htm,text/html"
                on:change=move |ev| {
                    let input: web_sys::HtmlInputElement = ev.target().unwrap().unchecked_into();
                    if let Some(file) = input.files().and_then(|fs| fs.get(0)) {
                        take_file(file);
                    }
                }
            />
            <button on:click=move |_| take_sample()>"Quarto sample"</button>
            {move || error.get().map(|e| view! { <span class="error">{e}</span> })}
        </header>

        <main
            on:dragover=move |ev| ev.prevent_default()
            on:drop=move |ev| {
                ev.prevent_default();
                if let Some(file) = ev
                    .data_transfer()
                    .and_then(|dt| dt.files())
                    .and_then(|fs| fs.get(0))
                {
                    take_file(file);
                }
            }
        >
            {move || match loaded.get() {
                None => {
                    view! {
                        <div class="empty">
                            <p>
                                <strong>"Drop an HTML file here"</strong>
                                ", or pick one above."
                            </p>
                            <p>"Its scripts will not run. Nothing leaves this page."</p>
                        </div>
                    }
                        .into_any()
                }
                Some(l) => {
                    view! {
                        <iframe
                            title=l.name.clone()
                            sandbox="allow-same-origin"
                            srcdoc=l.html
                            node_ref=iframe
                            on:load=on_load
                        ></iframe>
                    }
                        .into_any()
                }
            }}
            <aside>
                <Panel loaded stats made hit pick />
            </aside>
        </main>
    }
}

#[component]
fn Panel(
    loaded: RwSignal<Option<Loaded>>,
    stats: RwSignal<Stats>,
    made: RwSignal<Vec<Made>>,
    hit: RwSignal<Option<(Span, Vec<usize>)>>,
    pick: impl Fn(Span) + Copy + Send + Sync + 'static,
) -> impl IntoView {
    view! {
        <h2>"Document"</h2>
        {move || {
            loaded
                .with(|l| match l {
                    None => view! { <p class="muted">"Nothing loaded yet."</p> }.into_any(),
                    Some(l) => {
                        view! {
                            <dl>
                                <dt>"file"</dt>
                                <dd>{l.name.clone()}</dd>
                                <dt>"source"</dt>
                                <dd class="mono">{l.source.clone()}</dd>
                                <dt>"modified"</dt>
                                <dd>{l.modified.clone().unwrap_or_else(|| "unknown".into())}</dd>
                            </dl>
                        }
                            .into_any()
                    }
                })
        }}
        {move || {
            let s = stats.get();
            view! {
                <p class="muted">
                    {format!(
                        "Projection: {} code points from {} text nodes. {} formulas, {} with TeX.",
                        s.code_points,
                        s.text_nodes,
                        s.formulas,
                        s.tex,
                    )}
                </p>
            }
        }}

        <h2>"Under the pointer"</h2>
        {move || match hit.get() {
            None => view! { <p class="muted">"Click a highlight in the document."</p> }.into_any(),
            Some((span, indices)) => {
                let which = if indices.is_empty() {
                    "no selection".to_string()
                } else {
                    let numbers: Vec<String> = indices
                        .iter()
                        .map(|i| format!("#{}", i + 1))
                        .collect();
                    numbers.join(", ")
                };
                view! { <p>{format!("{}..{}: {which}.", span.start, span.end)}</p> }.into_any()
            }
        }}

        <h2>"Selections"</h2>
        {move || {
            let made = made.get();
            if made.is_empty() {
                return view! { <p class="muted">"Select some text in the document."</p> }
                    .into_any();
            }
            made.into_iter()
                .enumerate()
                .rev()
                .map(|(i, m)| {
                    let span = m.span;
                    view! {
                        <div class="made">
                            <p>
                                <button on:click=move |_| pick(
                                    span,
                                )>{format!("#{}", i + 1)}</button>
                                {format!(" {}..{}. {}", m.span.start, m.span.end, m.anchored)}
                            </p>
                            <pre>{m.selectors}</pre>
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        }}

        // For a browser driven by a script: the same, as JSON.
        <pre id="report" hidden>
            {move || {
                let s = stats.get();
                serde_json::json!(
                    {
                    "code_points": s.code_points,
                    "text_nodes": s.text_nodes,
                    "formulas": s.formulas,
                    "tex": s.tex,
                    "hit": hit.get().map(|(span, indices)| serde_json::json!({
                        "span": [span.start, span.end],
                        "selections": indices,
                    })),
                    "made": made.get().iter().map(|m| serde_json::json!({
                        "span": [m.span.start, m.span.end],
                        "anchored": m.anchored,
                        "selectors": serde_json::from_str::<serde_json::Value>(&m.selectors).ok(),
                    })).collect::<Vec<_>>(),
                }
                )
                    .to_string()
            }}
        </pre>
    }
}

fn describe(anchoring: &Anchoring) -> String {
    match anchoring {
        Anchoring::Anchored { spans, method } => {
            let spans: Vec<String> = spans
                .iter()
                .map(|s| format!("{}..{}", s.start, s.end))
                .collect();
            format!("Anchors back by {method:?} to {}.", spans.join(", "))
        }
        Anchoring::Unanchored(why) => format!("Does not anchor back: {why}."),
    }
}

/// Select three stretches of the sample the way a reader would, and commit
/// each as if the mouse had been released.
///
/// Each one ends inside something that must widen: a formula, a display
/// formula, a character outside the BMP.
fn run_selftest(frame: StoredValue<Option<Frame>, LocalStorage>, commit: impl Fn()) {
    for (from, to) in [
        // Ends inside the inline formula O(1/n).
        ("the value converges at rate", "O(1"),
        // Ends inside the display formula after "empirical frequency".
        ("empirical frequency", "1n"),
        // Characters outside the BMP: 𝒜 and 𝒫 are one code point each in
        // the projection and two UTF-16 code units each in the DOM.
        ("such as \u{1D49C}", "\u{1D4AB} lie"),
    ] {
        let selected = frame.with_value(|frame| {
            let f = frame.as_ref()?;
            let span = find(&f.page.projection, from, to)?;
            let range = f.page.range_of(&f.document, span)?;
            let selection = f.window.get_selection().ok()??;
            selection.remove_all_ranges().ok()?;
            selection.add_range(&range).ok()
        });
        if selected.is_some() {
            commit();
        }
    }
}

/// The span from the start of `from` to the end of the first `to` after it.
fn find(projection: &Projection, from: &str, to: &str) -> Option<Span> {
    let text = projection.as_str();
    let start = text.find(from)?;
    let end = start + text[start..].find(to)? + to.len();
    let cp = |byte: usize| text[..byte].chars().count();
    Some(Span::new(cp(start), cp(end)))
}

async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let window = web_sys::window().ok_or("no window")?;
    let response = JsFuture::from(window.fetch_with_str(url))
        .await
        .map_err(|_| format!("could not fetch {url}"))?
        .unchecked_into::<web_sys::Response>();
    if !response.ok() {
        return Err(format!("could not fetch {url}: {}", response.status()));
    }
    let buffer = JsFuture::from(response.array_buffer().map_err(|_| "no body")?)
        .await
        .map_err(|_| "could not read the response")?;
    Ok(js_sys::Uint8Array::new(&buffer).to_vec())
}
