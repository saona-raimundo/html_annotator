//! Everything that touches the rendered document.
//!
//! The document lives in an `<iframe sandbox="allow-same-origin">` without
//! `allow-scripts`: this app can read and highlight its DOM, and the page's own
//! scripts never run. Everything is therefore driven from out here, in the
//! app's window: the listeners, the highlight registry, the stylesheet. Phase 0
//! checked that this works in Chromium and Firefox; see `app/README.md`.
//!
//! Positions leave this module as code points of the text projection, a
//! [`Span`], which is what the core counts in. The DOM counts UTF-16 code
//! units, and the conversion happens here, one Text node at a time.
//!
//! # The frame is another realm
//!
//! Every node of the document was made by the frame's own `Element`, `Text`
//! and `Range`, not the app's. `JsCast::dyn_ref` and `dyn_into` test
//! `instanceof` against the app's, so they fail for every one of those nodes.
//! This module tells nodes apart by `node_type()` and casts with
//! `unchecked_ref`, and nothing that takes a node of the frame may do
//! otherwise.

use std::sync::Arc;

use html_annotator::{Heading, Outline, Projection, Span};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{Document, Element, Event, EventTarget, Node, Range, Text, Window};

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";
const XHTML: &str = "http://www.w3.org/1999/xhtml";

// ------------------------------------------------------------------ the page

/// The text projection of a document, the Text nodes it was read from, and
/// its formulas.
pub struct Page {
    /// Shared, so that the interface's state can hold it without copying the
    /// text of the whole document.
    pub projection: Arc<Projection>,
    /// Every non-empty Text node in the projection, in document order.
    pieces: Vec<Piece>,
    /// Every outermost `<math>` with rendered text, in document order.
    formulas: Vec<Formula>,
    /// Every `<h1>` to `<h6>` with text, in document order.
    headings: Vec<Heading>,
}

/// A box of the frame's viewport, in CSS pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

struct Piece {
    node: Text,
    /// Code point of the projection where this node's data begins.
    start: usize,
    /// Length of the data in code points.
    len: usize,
    /// The node's data, kept to convert UTF-16 offsets without asking the DOM
    /// again.
    data: String,
}

/// A `<math>` element.
///
/// Atomic: a selection never holds part of one. Highlighted whole, by an
/// attribute on the element rather than a highlight range, because browsers
/// do not paint `::highlight()` on stretchy operators (see
/// `escalations/mathml-highlight`). And the source of the TeX the Markdown
/// export shows in place of the rendered text.
pub struct Formula {
    element: Element,
    /// Where its rendered text lies in the projection. Never empty.
    pub span: Span,
    /// `<annotation encoding="application/x-tex">`, trimmed: Pandoc puts the
    /// TeX of display math between newlines.
    pub tex: Option<String>,
    /// `display="block"`, which the export writes as `$$…$$`.
    pub display: bool,
}

impl Page {
    /// Read the projection of `document`.
    ///
    /// The `data` of every Text node under `<body>`, in document order, kept
    /// exactly as in the DOM, skipping:
    ///
    /// * `<script>`, `<style>`, `<noscript>` and `<template>`;
    /// * every child of a MathML `<semantics>` but its first *element*, the
    ///   rendered formula. The rest is its TeX and other encodings. The
    ///   specification says "the first child"; pretty-printed MathML puts a
    ///   whitespace Text node first, and taken literally the rule would keep
    ///   that and drop the formula.
    ///
    /// `<noscript>` content is displayed in the frame, since its scripts are
    /// off, but it is not projected: with scripts on it is a single raw Text
    /// node that no DOM-based tool counts. Such text can be seen and not
    /// annotated, and offsets stay the same whether page scripts run or not.
    ///
    /// Iterative rather than recursive, so a deeply nested document cannot
    /// exhaust the stack.
    pub fn read(document: &Document) -> Option<Page> {
        let body = document.body()?;
        let mut reader = Reader::default();
        reader.read(&body);
        Some(Page {
            projection: Arc::new(Projection::new(reader.text)),
            pieces: reader.pieces,
            formulas: reader.formulas,
            headings: reader.headings,
        })
    }

    /// The headings and formulas, as the core needs them to group
    /// annotations and to write formulas as TeX.
    pub fn outline(&self) -> Outline {
        Outline {
            headings: self.headings.clone(),
            formulas: self
                .formulas
                .iter()
                .map(|formula| html_annotator::Formula {
                    span: formula.span,
                    tex: formula.tex.clone(),
                    display: formula.display,
                })
                .collect(),
        }
    }

    /// The boxes `span` occupies in the frame's viewport, one per line.
    pub fn rects(&self, document: &Document, span: Span) -> Vec<Rect> {
        let Some(range) = self.range_of(document, span) else {
            return Vec::new();
        };
        let rects: Vec<Rect> = range
            .get_client_rects()
            .map(|list| {
                (0..list.length())
                    .filter_map(|i| list.get(i))
                    .filter(|rect| rect.width() > 0.0 || rect.height() > 0.0)
                    .map(|rect| Rect {
                        left: rect.left(),
                        top: rect.top(),
                        right: rect.right(),
                        bottom: rect.bottom(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        if !rects.is_empty() {
            return rects;
        }
        // A collapsed range has no client rects, only a bounding one.
        let rect = range.get_bounding_client_rect();
        vec![Rect {
            left: rect.left(),
            top: rect.top(),
            right: rect.right(),
            bottom: rect.bottom(),
        }]
    }

    pub fn text_nodes(&self) -> usize {
        self.pieces.len()
    }

    pub fn formulas(&self) -> &[Formula] {
        &self.formulas
    }

    fn formula_spans(&self) -> impl Iterator<Item = Span> + '_ {
        self.formulas.iter().map(|formula| formula.span)
    }

    /// The span of the frame's current selection, widened to whole formulas
    /// and whole grapheme clusters; `None` when nothing is selected.
    ///
    /// Several ranges, which Firefox allows, count from the start of the
    /// first to the end of the last.
    pub fn selection(&self, window: &Window, document: &Document) -> Option<Span> {
        let selection = window.get_selection().ok()??;
        if selection.is_collapsed() || selection.range_count() == 0 {
            return None;
        }
        let first = selection.get_range_at(0).ok()?;
        let last = selection.get_range_at(selection.range_count() - 1).ok()?;
        let start = self.locate(
            document,
            &first.start_container().ok()?,
            first.start_offset().ok()?,
        )?;
        let end = self.locate(
            document,
            &last.end_container().ok()?,
            last.end_offset().ok()?,
        )?;
        let span = Span::new(start, end.max(start)).widen_over(self.formula_spans());
        let span = self.projection.snap(span);
        (!span.is_empty()).then_some(span)
    }

    /// The projection span a DOM range covers, as it is: not widened.
    pub fn span_of(&self, document: &Document, range: &Range) -> Option<Span> {
        let start = self.locate(
            document,
            &range.start_container().ok()?,
            range.start_offset().ok()?,
        )?;
        let end = self.locate(
            document,
            &range.end_container().ok()?,
            range.end_offset().ok()?,
        )?;
        Some(Span::new(start, end.max(start)))
    }

    /// The DOM range of a projection span.
    pub fn range_of(&self, document: &Document, span: Span) -> Option<Range> {
        let (start_node, start_offset) = self.boundary(span.start, true)?;
        let (end_node, end_offset) = self.boundary(span.end, false)?;
        let range = document.create_range().ok()?;
        range.set_start(start_node, start_offset).ok()?;
        range.set_end(end_node, end_offset).ok()?;
        Some(range)
    }

    /// What lies under the point `(x, y)` of the frame's viewport: a whole
    /// formula, or one grapheme cluster. `None` over margins, images and
    /// empty space.
    ///
    /// `caretPositionFromPoint` gives the gap between two characters nearest
    /// the point, not the character the point is on, and it gives one even
    /// in the margin. So both neighbours of the gap are measured, and the
    /// point must fall inside one of their boxes.
    pub fn hit(&self, document: &Document, x: f64, y: f64) -> Option<Span> {
        if let Some(math) = document
            .element_from_point(x as f32, y as f32)
            .and_then(|element| element.closest("math").ok().flatten())
        {
            return self
                .formulas
                .iter()
                .find(|formula| formula.element == math)
                .map(|formula| formula.span);
        }

        // Chrome 128 and Firefox 20 have it; calling a missing method through
        // its binding would throw past wasm-bindgen.
        if !js_sys::Reflect::has(document, &JsValue::from_str("caretPositionFromPoint"))
            .unwrap_or(false)
        {
            return None;
        }
        let caret = document.caret_position_from_point(x as f32, y as f32)?;
        let at = self.locate(document, &caret.offset_node()?, caret.offset())?;
        [Some(at), at.checked_sub(1)]
            .into_iter()
            .flatten()
            .filter(|&c| c < self.projection.len())
            .map(|c| self.projection.snap(Span::new(c, c + 1)))
            .find(|&span| {
                self.range_of(document, span)
                    .and_then(|range| range.get_client_rects())
                    .is_some_and(|rects| {
                        (0..rects.length())
                            .filter_map(|i| rects.get(i))
                            .any(|rect| {
                                rect.left() <= x
                                    && x <= rect.right()
                                    && rect.top() <= y
                                    && y <= rect.bottom()
                            })
                    })
            })
    }

    /// Scroll the frame so that `span` is in the middle of the view.
    pub fn scroll_to(&self, document: &Document, span: Span) {
        let Some(node) = self
            .range_of(document, span)
            .and_then(|range| range.start_container().ok())
        else {
            return;
        };
        let element = match as_element(&node) {
            Some(element) => element.clone(),
            None => match node.parent_element() {
                Some(parent) => parent,
                None => return,
            },
        };
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Center);
        element.scroll_into_view_with_scroll_into_view_options(&options);
    }

    /// Code point of the projection at a DOM boundary point.
    ///
    /// Inside a Text node that is part of the projection, the UTF-16 offset
    /// is converted to code points. Anywhere else (between elements, inside
    /// hidden TeX, inside a script) the boundary maps to the start of the
    /// first projected Text node after it. Text nodes are in document order,
    /// so that one is found by bisection with `Range.comparePoint`.
    fn locate(&self, document: &Document, container: &Node, offset: u32) -> Option<usize> {
        let probe = document.create_range().ok()?;
        probe.set_start(container, offset).ok()?;
        probe.collapse_with_to_start(true);
        let after = self.pieces.partition_point(|piece| {
            probe
                .compare_point(&piece.node, 0)
                .map(|order| order < 0)
                .unwrap_or(false)
        });
        if let Some(piece) = after.checked_sub(1).map(|i| &self.pieces[i])
            && piece.node.is_same_node(Some(container))
        {
            return Some(piece.start + code_points_in(&piece.data, offset));
        }
        Some(
            self.pieces
                .get(after)
                .map_or(self.projection.len(), |piece| piece.start),
        )
    }

    /// The Text node and UTF-16 offset of code point `at`.
    ///
    /// A code point where one node ends and the next begins belongs to both.
    /// A range's start takes the later node and its end the earlier one, so a
    /// highlight never reaches into a node it covers nothing of.
    fn boundary(&self, at: usize, is_start: bool) -> Option<(&Text, u32)> {
        let i = if is_start {
            self.pieces
                .partition_point(|piece| piece.start + piece.len <= at)
        } else {
            self.pieces
                .partition_point(|piece| piece.start + piece.len < at)
        };
        let piece = self.pieces.get(i).or_else(|| self.pieces.last())?;
        let within = at.saturating_sub(piece.start).min(piece.len);
        Some((&piece.node, utf16_units_in(&piece.data, within)))
    }
}

/// One step of the walk over the document.
enum Step {
    Visit(Node),
    /// Leaving an outermost `<math>`, which began at this code point.
    LeaveMath(Element, usize),
    /// Leaving the heading at this index of `Reader::headings`.
    LeaveHeading(usize),
}

#[derive(Default)]
struct Reader {
    text: String,
    len: usize,
    pieces: Vec<Piece>,
    formulas: Vec<Formula>,
    headings: Vec<Heading>,
}

impl Reader {
    fn read(&mut self, body: &Element) {
        let mut steps = Vec::new();
        push_children(&mut steps, body);
        let mut in_math = false;

        while let Some(step) = steps.pop() {
            let node = match step {
                Step::Visit(node) => node,
                Step::LeaveMath(element, start) => {
                    in_math = false;
                    if self.len > start {
                        self.formulas
                            .push(Formula::new(element, Span::new(start, self.len)));
                    }
                    continue;
                }
                Step::LeaveHeading(i) => {
                    self.headings[i].span.end = self.len;
                    continue;
                }
            };
            match node.node_type() {
                Node::TEXT_NODE => self.text(node.unchecked_ref()),
                Node::ELEMENT_NODE => {
                    let element: &Element = node.unchecked_ref();
                    match element.local_name().as_str() {
                        "script" | "style" | "noscript" | "template" => {}
                        "semantics" if is_mathml(element) => {
                            if let Some(first) = element.first_element_child() {
                                steps.push(Step::Visit(first.into()));
                            }
                        }
                        // A formula nested in another, through <mtext> and
                        // HTML, is part of the outer one.
                        "math" if is_mathml(element) && !in_math => {
                            in_math = true;
                            steps.push(Step::LeaveMath(element.clone(), self.len));
                            push_children(&mut steps, element);
                        }
                        // Its span ends where its text does, so a heading
                        // reads as the projection shows it: no hidden TeX,
                        // which `textContent` would include.
                        name @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6")
                            if element.namespace_uri().as_deref() == Some(XHTML) =>
                        {
                            self.headings.push(Heading {
                                span: Span::new(self.len, self.len),
                                level: name.as_bytes()[1] - b'0',
                            });
                            steps.push(Step::LeaveHeading(self.headings.len() - 1));
                            push_children(&mut steps, element);
                        }
                        _ => push_children(&mut steps, element),
                    }
                }
                _ => {}
            }
        }
        self.headings.retain(|heading| !heading.span.is_empty());
    }

    fn text(&mut self, text: &Text) {
        let data = text.data();
        let len = data.chars().count();
        if len == 0 {
            return;
        }
        self.text.push_str(&data);
        self.pieces.push(Piece {
            node: text.clone(),
            start: self.len,
            len,
            data,
        });
        self.len += len;
    }
}

/// Push `parent`'s children so that they pop in document order.
fn push_children(steps: &mut Vec<Step>, parent: &Node) {
    let mut child = parent.last_child();
    while let Some(node) = child {
        child = node.previous_sibling();
        steps.push(Step::Visit(node));
    }
}

impl Formula {
    fn new(element: Element, span: Span) -> Self {
        let tex = element
            .query_selector(":scope > semantics > annotation[encoding='application/x-tex' i]")
            .ok()
            .flatten()
            .and_then(|annotation| annotation.text_content())
            .map(|tex| tex.trim().to_string());
        let display = element
            .get_attribute("display")
            .is_some_and(|display| display.eq_ignore_ascii_case("block"));
        Formula {
            element,
            span,
            tex,
            display,
        }
    }
}

fn is_mathml(element: &Element) -> bool {
    element.namespace_uri().as_deref() == Some(MATHML)
}

/// `node` as an element, if it is one. See the module documentation for why
/// this is not `dyn_ref`.
fn as_element(node: &Node) -> Option<&Element> {
    (node.node_type() == Node::ELEMENT_NODE).then(|| node.unchecked_ref())
}

/// Code points in the first `units` UTF-16 code units of `data`.
///
/// A boundary between the two halves of a surrogate pair, which the DOM
/// allows, rounds up to after the character.
pub fn code_points_in(data: &str, units: u32) -> usize {
    let mut seen = 0;
    for (i, c) in data.chars().enumerate() {
        if seen >= units {
            return i;
        }
        seen += c.len_utf16() as u32;
    }
    data.chars().count()
}

/// UTF-16 code units in the first `code_points` characters of `data`.
pub fn utf16_units_in(data: &str, code_points: usize) -> u32 {
    data.chars()
        .take(code_points)
        .map(|c| c.len_utf16() as u32)
        .sum()
}

/// The document's canonical URL, if it declares an absolute one.
///
/// It becomes `target.source`, so that collaborators who annotate the
/// published copy and the local file meet on the same IRI. A relative URL is
/// ignored rather than resolved: the frame's base is this app's own address,
/// where the document never was.
pub fn canonical_url(document: &Document) -> Option<String> {
    let href = document
        .query_selector("link[rel~='canonical' i][href]")
        .ok()??
        .get_attribute("href")?;
    let href = href.trim();
    web_sys::Url::new(href).ok().map(|_| href.to_string())
}

// ------------------------------------------------------------------ painting

// The CSS Custom Highlight API, bound by hand.
//
// web-sys has `Highlight` and `HighlightRegistry`, but only behind
// `--cfg=web_sys_unstable_apis`, which would reach the `-D warnings` and MSRV
// jobs. And its `CSS::highlights()` is the *app's* registry: the static is
// bound to the global it is called from. The registry that paints a document
// is that document's, so it has to be reached through the iframe's window,
// which a binding of our own can do and the generated one cannot.
#[wasm_bindgen]
extern "C" {
    /// A window, seen through the one property read from it here. Methods
    /// cannot be added to `web_sys::Window` from this crate.
    type CssWindow;

    #[wasm_bindgen(method, getter, js_name = CSS)]
    fn css(this: &CssWindow) -> Option<CssNamespace>;

    type CssNamespace;

    type HighlightRegistry;

    /// `undefined` in a browser without the API.
    #[wasm_bindgen(method, getter)]
    fn highlights(this: &CssNamespace) -> Option<HighlightRegistry>;

    #[wasm_bindgen(method)]
    fn set(this: &HighlightRegistry, name: &str, highlight: &JsValue);

    #[wasm_bindgen(method)]
    fn get(this: &HighlightRegistry, name: &str) -> JsValue;

    #[wasm_bindgen(method)]
    fn delete(this: &HighlightRegistry, name: &str) -> bool;
}

fn registry(window: &Window) -> Option<HighlightRegistry> {
    window
        .unchecked_ref::<CssWindow>()
        .css()
        .and_then(|css| css.highlights())
}

/// What a set of highlights stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Every anchored annotation.
    Annotations,
    /// The annotations in focus: picked in the sidebar, or under the pointer.
    /// Painted over the others.
    Focus,
}

impl Layer {
    /// Its name in `CSS.highlights` and in `::highlight()`.
    pub fn highlight(self) -> &'static str {
        match self {
            Layer::Annotations => "html-annotator",
            Layer::Focus => "html-annotator-focus",
        }
    }

    /// The attribute that marks a formula as highlighted on this layer.
    pub fn attribute(self) -> &'static str {
        match self {
            Layer::Annotations => "data-html-annotator",
            Layer::Focus => "data-html-annotator-focus",
        }
    }

    fn priority(self) -> i32 {
        match self {
            Layer::Annotations => 0,
            Layer::Focus => 1,
        }
    }
}

/// The styles of both layers, prose and formulas alike.
///
/// Background colour only: Firefox paints neither `text-decoration` nor
/// `text-shadow` on a highlight yet. A formula is marked on its children, not
/// on `<math>` itself: display math is a block box as wide as the page, and
/// its single child (`<semantics>` or `<mrow>`) is as wide as the formula.
const STYLE: &str = "
::highlight(html-annotator) { background-color: rgb(255 200 0 / 0.5); }
::highlight(html-annotator-focus) { background-color: rgb(255 120 0 / 0.55); }
math[data-html-annotator] > * { background-color: rgb(255 200 0 / 0.5); }
math[data-html-annotator-focus] > * { background-color: rgb(255 120 0 / 0.55); }
";

/// Paints highlights into one document.
pub struct Painter {
    window: Window,
    document: Document,
}

impl Painter {
    /// Prepare `document` for highlights: check for the API, and add the
    /// stylesheet that `::highlight()` and the formula marks need.
    ///
    /// The stylesheet is a `<style>` in `<head>`. A constructed stylesheet in
    /// `adoptedStyleSheets` would leave the DOM alone, but it has to be made
    /// by the frame's own `CSSStyleSheet`, and `<head>` is outside the
    /// projection anyway.
    pub fn install(window: &Window, document: &Document) -> Result<Painter, JsValue> {
        if registry(window).is_none() {
            return Err(JsValue::from_str(
                "this browser does not support the CSS Custom Highlight API",
            ));
        }
        let style = document.create_element("style")?;
        style.set_text_content(Some(STYLE));
        let parent: Node = match document.head() {
            Some(head) => head.into(),
            None => document
                .document_element()
                .ok_or_else(|| JsValue::from_str("no document element"))?
                .into(),
        };
        parent.append_child(&style)?;
        Ok(Painter {
            window: window.clone(),
            document: document.clone(),
        })
    }

    /// Show `spans` on `layer`, replacing whatever it showed before.
    ///
    /// Prose is painted with the Highlight API. A formula that any span
    /// overlaps is marked whole with the layer's attribute instead, and left
    /// out of the highlight ranges, so it is never painted half in one way
    /// and half in another.
    pub fn paint(&self, page: &Page, layer: Layer, spans: &[Span]) -> Result<(), JsValue> {
        let ranges: Vec<Range> = spans
            .iter()
            .flat_map(|span| span.split_around(page.formula_spans()))
            .filter_map(|piece| page.range_of(&self.document, piece))
            .collect();
        let registry = registry(&self.window)
            .ok_or_else(|| JsValue::from_str("the highlight registry went away"))?;
        registry.delete(layer.highlight());
        if !ranges.is_empty() {
            let highlight = self.highlight(&ranges)?;
            js_sys::Reflect::set(
                &highlight,
                &JsValue::from_str("priority"),
                &JsValue::from(layer.priority()),
            )?;
            registry.set(layer.highlight(), &highlight);
        }

        for formula in &page.formulas {
            let marked = spans.iter().any(|span| span.overlaps(formula.span));
            formula
                .element
                .toggle_attribute_with_force(layer.attribute(), marked)?;
        }
        Ok(())
    }

    /// A `Highlight` of `ranges`, made with the frame's own constructor.
    ///
    /// An object from another realm in a document's registry is a case the
    /// specification does not obviously cover, and nothing is gained by
    /// finding out. `Function` from another realm also fails `instanceof`,
    /// hence a `typeof` check and `unchecked_ref` rather than `dyn_into`.
    fn highlight(&self, ranges: &[Range]) -> Result<JsValue, JsValue> {
        let constructor = js_sys::Reflect::get(&self.window, &JsValue::from_str("Highlight"))?;
        if !constructor.is_function() {
            return Err(JsValue::from_str(
                "this browser has no Highlight constructor",
            ));
        }
        let constructor: &js_sys::Function = constructor.unchecked_ref();
        let arguments: js_sys::Array = ranges.iter().collect();
        js_sys::Reflect::construct(constructor, &arguments)
    }

    /// How many ranges `layer` paints, for tests and diagnostics.
    pub fn painted(&self, layer: Layer) -> u32 {
        registry(&self.window)
            .map(|registry| registry.get(layer.highlight()))
            .and_then(|highlight| js_sys::Reflect::get(&highlight, &JsValue::from_str("size")).ok())
            .and_then(|size| size.as_f64())
            .map_or(0, |size| size as u32)
    }
}

// ----------------------------------------------------------------- listening

/// An event listener on a node of the frame, removed when dropped.
///
/// Rather than `Closure::forget`, which leaks one closure per listener for
/// the life of the app: a reader opens one document after another, and each
/// set of listeners should go with its document.
pub struct Listener {
    target: EventTarget,
    event: &'static str,
    closure: Closure<dyn FnMut(Event)>,
}

impl Listener {
    pub fn new(
        target: &EventTarget,
        event: &'static str,
        handler: impl FnMut(Event) + 'static,
    ) -> Result<Listener, JsValue> {
        let closure = Closure::<dyn FnMut(Event)>::new(handler);
        target.add_event_listener_with_callback(event, closure.as_ref().unchecked_ref())?;
        Ok(Listener {
            target: target.clone(),
            event,
            closure,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.event, self.closure.as_ref().unchecked_ref());
    }
}

/// Calls back when the text or the structure under `<body>` changes, until
/// dropped.
///
/// For documents whose own scripts run: they may rewrite the page after it
/// loaded, and the projection read at load then no longer matches it.
/// Attributes are not watched, so painting (which marks formulas with
/// attributes, and adds its stylesheet to `<head>`) does not set it off.
pub struct Watcher {
    observer: web_sys::MutationObserver,
    _callback: Closure<dyn FnMut(js_sys::Array, web_sys::MutationObserver)>,
}

impl Watcher {
    pub fn new(document: &Document, changed: impl FnMut() + 'static) -> Result<Watcher, JsValue> {
        let body = document
            .body()
            .ok_or_else(|| JsValue::from_str("the document has no body"))?;
        let mut changed = changed;
        let callback = Closure::<dyn FnMut(js_sys::Array, web_sys::MutationObserver)>::new(
            move |_: js_sys::Array, _: web_sys::MutationObserver| changed(),
        );
        let observer = web_sys::MutationObserver::new(callback.as_ref().unchecked_ref())?;
        let options = web_sys::MutationObserverInit::new();
        options.set_child_list(true);
        options.set_character_data(true);
        options.set_subtree(true);
        observer.observe_with_options(&body, &options)?;
        Ok(Watcher {
            observer,
            _callback: callback,
        })
    }
}

impl Drop for Watcher {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}
