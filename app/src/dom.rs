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

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use html_annotator::mathml::{self, ATTRIBUTES};
use html_annotator::{
    Block, BlockKind, Colour, Heading, Outline, Projection, Region, Span, colour, coverage_with,
};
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
    /// Every outermost formula with projected text, in document order.
    formulas: Vec<Formula>,
    /// The headings, formulas and blocks as the core reads them.
    outline: Outline,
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

/// A formula: native MathML, KaTeX's or MathJax's rendering of TeX, or TeX
/// that no script rendered.
///
/// A selection holds all of one, or part of one that is native MathML, by
/// whole tokens (`Outline::widen`): what a script drew shows no text of the
/// projection's to select a part of, and TeX shown as written is source,
/// whose parts rarely mean anything. Highlighted by an attribute rather than
/// a highlight range: on the element when all of it is covered, else on the
/// largest of its MathML elements that are. Browsers do not paint
/// `::highlight()` on stretchy operators (see `escalations/mathml-highlight`),
/// and MathJax 3 draws its glyphs from CSS, with no text to paint. And the
/// source of the TeX the Markdown export shows in place of the rendered text.
pub struct Formula {
    element: Element,
    pub notation: Notation,
    /// Where its projected text lies when that is hidden from the eye, as
    /// KaTeX's MathML and MathJax 3's assistive MathML are. What shows is the
    /// rest of `element`, and its text is not projected.
    hidden: Option<Element>,
    /// Where its rendered text lies in the projection. Never empty.
    pub span: Span,
    /// Its TeX, trimmed: Pandoc puts the TeX of display math between
    /// newlines. `None` where the page does not carry it.
    pub tex: Option<String>,
    /// Display rather than inline math, which the export writes as `$$…$$`.
    pub display: bool,
    /// Every element of the MathML whose text is projected, in document
    /// order: the elements to mark when part of the formula is highlighted.
    parts: Vec<Part>,
    /// The same elements as the core reads them, if there are any.
    mathml: Option<mathml::Node>,
}

/// An element of a formula's MathML.
struct Part {
    element: Element,
    /// Where its text lies in the projection; empty for an element without
    /// text, such as `<mspace>`.
    span: Span,
    /// How many of the formula's MathML elements hold it.
    depth: usize,
}

/// How deep into a formula's MathML its elements are read: deeper than any
/// formula a person writes, and shallow enough that nothing made of them
/// can exhaust the stack. What lies deeper is read as part of the elements
/// above it.
const DEEPEST: usize = 100;

/// How a page writes a formula, each with its own answer to what the
/// projection reads, what the eye sees, and where the TeX is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notation {
    /// `<math>`: its rendered text, the first element of each `<semantics>`,
    /// and the TeX of its `<annotation encoding="application/x-tex">`.
    MathMl,
    /// KaTeX's `<span class="katex">`, with the MathML it carries for screen
    /// readers: hidden, and read as native MathML is, TeX and all. Its HTML
    /// is what shows.
    Katex,
    /// MathJax's `<mjx-container>`. Version 3 carries assistive MathML,
    /// hidden, and draws its glyphs from CSS, so that no text shows; it keeps
    /// the TeX in its own objects, read while the page's scripts run.
    /// Version 4 writes its glyphs as text, in visual order, with the TeX in
    /// `data-latex`.
    MathJax,
    /// Pandoc's `<span class="math inline">` or `display`, holding TeX as
    /// text for a script that has not run: the reader sees the TeX itself.
    Tex,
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
    ///   that and drop the formula;
    /// * what KaTeX and MathJax 3 draw for the eye, since they also carry the
    ///   formula as MathML for screen readers, hidden: that MathML is read,
    ///   as native MathML is, and the formula is not quoted twice. See
    ///   [`Notation`].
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
        let mut reader = Reader {
            typeset: typeset_by_mathjax(document),
            ..Reader::default()
        };
        reader.read(&body);
        let outline = Outline {
            headings: reader.headings,
            blocks: reader.blocks,
            formulas: reader
                .formulas
                .iter()
                .map(|formula| html_annotator::Formula {
                    span: formula.span,
                    tex: formula.tex.clone(),
                    display: formula.display,
                    mathml: formula.mathml.clone(),
                })
                .collect(),
        };
        Some(Page {
            projection: Arc::new(Projection::new(reader.text)),
            pieces: reader.pieces,
            formulas: reader.formulas,
            outline,
        })
    }

    /// The headings, formulas and blocks, as the core needs them to group
    /// annotations, to quote formulas and to write them as TeX, and to write
    /// the whole document as Markdown.
    pub fn outline(&self) -> Outline {
        self.outline.clone()
    }

    /// The boxes `span` occupies in the frame's viewport, one per line, in
    /// document order.
    ///
    /// A formula whose projected text is hidden gives the boxes that show it
    /// instead: hidden text is laid out somewhere, at some size, but not
    /// where the formula is seen.
    pub fn rects(&self, document: &Document, span: Span) -> Vec<Rect> {
        let mut rects = Vec::new();
        let mut from = span.start;
        for formula in self
            .formulas
            .iter()
            .filter(|formula| formula.hidden.is_some() && formula.span.overlaps(span))
        {
            if formula.span.start > from {
                rects.extend(self.text_rects(document, Span::new(from, formula.span.start)));
            }
            for element in formula.boxes() {
                rects.extend(client_rects(&element.get_client_rects()));
            }
            from = formula.span.end;
        }
        if from < span.end {
            rects.extend(self.text_rects(document, Span::new(from, span.end)));
        }
        if !rects.is_empty() {
            return rects;
        }
        // A collapsed range has no client rects, only a bounding one.
        let Some(range) = self.range_of(document, span) else {
            return Vec::new();
        };
        vec![Rect::of(&range.get_bounding_client_rect())]
    }

    fn text_rects(&self, document: &Document, span: Span) -> Vec<Rect> {
        self.range_of(document, span)
            .and_then(|range| range.get_client_rects())
            .map(|list| client_rects(&list))
            .unwrap_or_default()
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

    /// The span of the frame's current selection, widened as quotes are:
    /// to whole formulas, or whole tokens of the one formula it lies inside
    /// when that is MathML (`Outline::widen`), and to whole grapheme
    /// clusters. `None` when nothing is selected.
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
        let start = self.edge(
            document,
            &first.start_container().ok()?,
            first.start_offset().ok()?,
            true,
        )?;
        let end = self.edge(
            document,
            &last.end_container().ok()?,
            last.end_offset().ok()?,
            false,
        )?;
        let span = self.outline.widen(Span::new(start, end.max(start)));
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

    /// Where `element`'s text lies in the projection: empty, where it
    /// stands, for an element without text, an image say.
    pub fn element_span(&self, document: &Document, element: &Element) -> Option<Span> {
        let range = document.create_range().ok()?;
        range.select_node_contents(element).ok()?;
        self.span_of(document, &range)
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

    /// What lies under the point `(x, y)` of the frame's viewport: one
    /// grapheme cluster, or in a formula the innermost of its MathML elements
    /// there, or the whole formula. `None` over margins, images and empty
    /// space.
    ///
    /// `caretPositionFromPoint` gives the gap between two characters nearest
    /// the point, not the character the point is on, and it gives one even
    /// in the margin. So both neighbours of the gap are measured, and the
    /// point must fall inside one of their boxes.
    pub fn hit(&self, document: &Document, x: f64, y: f64) -> Option<Span> {
        // Only near a formula is it worth asking each whether it holds the
        // point.
        if let Some(element) = document.element_from_point(x as f32, y as f32)
            && element.closest(FORMULAS).ok().flatten().is_some()
            && let Some(formula) = self
                .formulas
                .iter()
                .find(|formula| formula.element.contains(Some(&element)))
        {
            return Some(formula.under(&element, x, y));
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
        // A formula's projected text may be hidden, and laid out elsewhere.
        let element = if let Some(formula) = self
            .formulas
            .iter()
            .find(|formula| formula.span.start <= span.start && span.start < formula.span.end)
        {
            formula.element.clone()
        } else {
            let Some(node) = self
                .range_of(document, span)
                .and_then(|range| range.start_container().ok())
            else {
                return;
            };
            match as_element(&node) {
                Some(element) => element.clone(),
                None => match node.parent_element() {
                    Some(parent) => parent,
                    None => return,
                },
            }
        };
        let options = web_sys::ScrollIntoViewOptions::new();
        options.set_block(web_sys::ScrollLogicalPosition::Center);
        element.scroll_into_view_with_scroll_into_view_options(&options);
    }

    /// Code point of a selection's boundary: as [`Page::locate`] has it,
    /// except in what a formula shows but does not project (KaTeX's HTML,
    /// MathJax 3's glyphs). There it is the formula's start, or its end for
    /// the end of a selection: `locate` would put it before the hidden text
    /// or after it, and the formula would fall out of a selection that
    /// begins or ends inside it.
    fn edge(
        &self,
        document: &Document,
        container: &Node,
        offset: u32,
        is_start: bool,
    ) -> Option<usize> {
        match self
            .formulas
            .iter()
            .find(|formula| formula.shows(container))
        {
            Some(formula) if is_start => Some(formula.span.start),
            Some(formula) => Some(formula.span.end),
            None => self.locate(document, container, offset),
        }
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
    /// Leaving an outermost formula, which began at this code point, and
    /// whose MathML elements begin at this index of `Reader::parts`.
    LeaveFormula(Element, Notation, usize, usize),
    /// Leaving the heading at this index of `Reader::headings`.
    LeaveHeading(usize),
    /// Leaving the block at this index of `Reader::blocks`.
    LeaveBlock(usize),
    /// Leaving the MathML element at this index of `Reader::parts`.
    LeavePart(usize),
}

#[derive(Default)]
struct Reader {
    text: String,
    len: usize,
    pieces: Vec<Piece>,
    formulas: Vec<Formula>,
    headings: Vec<Heading>,
    /// Paragraphs, lists, tables and the like, each before those it holds.
    blocks: Vec<Block>,
    /// How many blocks the walk is inside.
    within: usize,
    /// The MathML elements of the formula being read, in document order.
    parts: Vec<Part>,
    /// How many of them the walk is inside.
    depth: usize,
    /// What MathJax typeset, and from which TeX.
    typeset: Vec<(Element, String)>,
}

impl Reader {
    fn read(&mut self, body: &Element) {
        let mut steps = Vec::new();
        push_children(&mut steps, body);
        let mut in_formula = false;

        while let Some(step) = steps.pop() {
            let node = match step {
                Step::Visit(node) => node,
                Step::LeaveFormula(element, notation, start, first_part) => {
                    in_formula = false;
                    let parts = self.parts.split_off(first_part);
                    if self.len > start {
                        let mut formula =
                            Formula::new(element, notation, Span::new(start, self.len), parts);
                        if formula.tex.is_none() && notation == Notation::MathJax {
                            formula.tex = self
                                .typeset
                                .iter()
                                .find(|(root, _)| *root == formula.element)
                                .and_then(|(_, tex)| trimmed(tex));
                        }
                        self.formulas.push(formula);
                    }
                    continue;
                }
                Step::LeaveHeading(i) => {
                    self.headings[i].span.end = self.len;
                    continue;
                }
                Step::LeaveBlock(i) => {
                    self.blocks[i].span.end = self.len;
                    self.within -= 1;
                    continue;
                }
                Step::LeavePart(i) => {
                    self.parts[i].span.end = self.len;
                    self.depth -= 1;
                    continue;
                }
            };
            match node.node_type() {
                Node::TEXT_NODE => self.text(node.unchecked_ref()),
                Node::ELEMENT_NODE => {
                    let element: &Element = node.unchecked_ref();
                    // A formula nested in another, through <mtext> and HTML,
                    // is part of the outer one.
                    if !in_formula && let Some(notation) = Notation::of(element) {
                        in_formula = true;
                        steps.push(Step::LeaveFormula(
                            element.clone(),
                            notation,
                            self.len,
                            self.parts.len(),
                        ));
                        if let Some(part) = notation.text(element) {
                            steps.push(Step::Visit(part.into()));
                            continue;
                        }
                        // Read on as any element: native MathML's `<math>`
                        // is the first element of its MathML.
                    }
                    if in_formula && is_mathml(element) && self.depth < DEEPEST {
                        self.parts.push(Part {
                            element: element.clone(),
                            span: Span::new(self.len, self.len),
                            depth: self.depth,
                        });
                        self.depth += 1;
                        steps.push(Step::LeavePart(self.parts.len() - 1));
                    }
                    // A block of the document, for its Markdown. Not one
                    // inside a formula, which is written whole, nor past a
                    // depth no document reaches: what lies deeper is read as
                    // the text of the block above it.
                    if !in_formula
                        && self.within < DEEPEST
                        && let Some(kind) = block_kind(element)
                    {
                        self.blocks.push(Block {
                            span: Span::new(self.len, self.len),
                            depth: self.within,
                            kind,
                        });
                        self.within += 1;
                        steps.push(Step::LeaveBlock(self.blocks.len() - 1));
                    }
                    match element.local_name().as_str() {
                        "script" | "style" | "noscript" | "template" => {}
                        "semantics" if is_mathml(element) => {
                            if let Some(first) = element.first_element_child() {
                                steps.push(Step::Visit(first.into()));
                            }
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

/// What `element` is as a block of Markdown, if it is one: HTML's blocks,
/// and the images and line breaks among their text.
fn block_kind(element: &Element) -> Option<BlockKind> {
    if element.namespace_uri().as_deref() != Some(XHTML) {
        return None;
    }
    let number = |name: &str| {
        element
            .get_attribute(name)
            .and_then(|value| value.trim().parse::<u32>().ok())
    };
    // The property, not the attribute: it is the cell's span by the rules of
    // HTML, and read as a property it needs no class of this realm.
    let span = |name: &str| {
        js_sys::Reflect::get(element, &JsValue::from_str(name))
            .ok()
            .and_then(|value| value.as_f64())
            .map_or(1, |n| n as u32)
    };
    Some(match element.local_name().as_str() {
        name @ ("h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
            BlockKind::Heading(name.as_bytes()[1] - b'0')
        }
        "ul" | "menu" | "dir" => BlockKind::List {
            ordered: false,
            start: 1,
        },
        "ol" => BlockKind::List {
            ordered: true,
            start: number("start").unwrap_or(1),
        },
        "li" => BlockKind::Item,
        "blockquote" => BlockKind::Quote,
        "pre" | "listing" | "xmp" => BlockKind::Code {
            language: language(element),
        },
        "table" => BlockKind::Table,
        "tr" => BlockKind::Row,
        // As the table reads them: a span of no columns is one, of no rows
        // the rest of its part.
        name @ ("td" | "th") => BlockKind::Cell {
            header: name == "th",
            columns: span("colSpan"),
            rows: span("rowSpan"),
        },
        "hr" => BlockKind::Rule,
        "br" => BlockKind::Break,
        "img" => BlockKind::Image {
            alt: element.get_attribute("alt").unwrap_or_default(),
            // An image embedded as a `data:` URL is the image itself,
            // which no model reads as text.
            source: element.get_attribute("src").filter(|source| {
                !source
                    .trim_start()
                    .get(..5)
                    .is_some_and(|scheme| scheme.eq_ignore_ascii_case("data:"))
            }),
        },
        "address" | "article" | "aside" | "caption" | "center" | "dd" | "details" | "dialog"
        | "div" | "dl" | "dt" | "fieldset" | "figcaption" | "figure" | "footer" | "form"
        | "header" | "hgroup" | "legend" | "main" | "nav" | "p" | "search" | "section"
        | "summary" | "tbody" | "tfoot" | "thead" => BlockKind::Division,
        _ => return None,
    })
}

/// The language of the code in `pre`, as its classes or its `<code>`'s
/// name it: `language-python`, `lang-r`, or Pandoc's `sourceCode python`.
fn language(pre: &Element) -> Option<String> {
    let mut classes: Vec<String> = pre
        .class_name()
        .split_whitespace()
        .map(String::from)
        .collect();
    if let Some(code) = pre
        .first_element_child()
        .filter(|child| child.local_name() == "code")
    {
        classes.extend(code.class_name().split_whitespace().map(String::from));
    }
    let named = classes.iter().find_map(|class| {
        class
            .strip_prefix("language-")
            .or_else(|| class.strip_prefix("lang-"))
    });
    // Pandoc's other classes, which name no language.
    const NOT_LANGUAGES: [&str; 8] = [
        "sourceCode",
        "code-with-copy",
        "numberSource",
        "number-lines",
        "cell-code",
        "code-annotation-code",
        "code-overflow-wrap",
        "code-overflow-scroll",
    ];
    let pandoc = || {
        classes
            .iter()
            .any(|class| class == "sourceCode")
            .then(|| {
                classes
                    .iter()
                    .find(|class| !NOT_LANGUAGES.contains(&class.as_str()))
                    .map(String::as_str)
            })
            .flatten()
    };
    named
        .or_else(pandoc)
        .filter(|language| {
            !language.is_empty()
                && language
                    .chars()
                    .all(|c| c.is_alphanumeric() || "+-_.#".contains(c))
        })
        .map(str::to_string)
}

/// Push `parent`'s children so that they pop in document order.
fn push_children(steps: &mut Vec<Step>, parent: &Node) {
    let mut child = parent.last_child();
    while let Some(node) = child {
        child = node.previous_sibling();
        steps.push(Step::Visit(node));
    }
}

/// Elements that may be, or hold, a formula: for hit-testing, a quick test
/// before asking every formula.
const FORMULAS: &str = "math, .katex, mjx-container, .math";

impl Formula {
    fn new(element: Element, notation: Notation, span: Span, parts: Vec<Part>) -> Self {
        Formula {
            notation,
            hidden: notation.hidden(&element),
            span,
            tex: notation.tex(&element),
            display: notation.display(&element),
            mathml: tree(&parts),
            parts,
            element,
        }
    }

    /// What a click at `(x, y)` on `element`, which is inside this formula,
    /// is on: where its MathML is what shows, the innermost of its elements
    /// with text there, and otherwise all of it.
    ///
    /// Innermost by the boxes MathML lays out, which hold what they show,
    /// and only between them by `element`: browsers find that by text boxes,
    /// and Chrome 159 gives the lower half of a fraction's numerator to its
    /// denominator, whose text box reaches up into it.
    fn under(&self, element: &Element, x: f64, y: f64) -> Span {
        if self.notation != Notation::MathMl {
            return self.span;
        }
        let with_text = || self.parts.iter().filter(|part| !part.span.is_empty());
        with_text()
            .filter(|part| {
                let rect = part.element.get_bounding_client_rect();
                rect.left() <= x && x <= rect.right() && rect.top() <= y && y <= rect.bottom()
            })
            .max_by_key(|part| part.depth)
            .or_else(|| {
                with_text()
                    .filter(|part| part.element.contains(Some(element)))
                    .max_by_key(|part| part.depth)
            })
            .map_or(self.span, |part| part.span)
    }

    /// Mark what the spans of `layer` cover of this formula, with the shade
    /// of how many cover it, and in whose colour, as the attribute's value:
    /// on the element when they cover all of it alike. Of native MathML they
    /// may cover a part, by whole tokens, or one part more often than
    /// another, and then the largest of its elements covered alike are
    /// marked, each but not inside another: one mark is one box of one shade.
    fn mark(&self, layer: Layer, marks: &[(Span, Colour)]) -> Result<(), JsValue> {
        let attribute = layer.attribute();
        let set = |element: &Element, shade: Option<Shade>| match shade {
            Some(shade) => element.set_attribute(attribute, &layer.value(shade)),
            None => element.remove_attribute(attribute),
        };
        let inside = |span: &Span| {
            let start = span.start.max(self.span.start);
            Span::new(start, span.end.min(self.span.end).max(start))
        };
        let mathml = self
            .mathml
            .as_ref()
            .filter(|_| self.notation == Notation::MathMl);
        let Some(mathml) = mathml else {
            // Whole, in the shade of the most spans over any of it.
            let inside: Vec<(Span, Colour)> = marks
                .iter()
                .map(|(span, colour)| (inside(span), *colour))
                .collect();
            let darkest = shaded(layer, &inside)
                .into_iter()
                .map(|(_, shade)| shade)
                .max_by_key(|shade| shade.level);
            return set(&self.element, darkest);
        };
        let stretches = shaded(
            layer,
            &marks
                .iter()
                .map(|(span, colour)| (mathml.snap(inside(span)), *colour))
                .collect::<Vec<_>>(),
        );
        // The shade of all of `span`, if all of it is in one. An element
        // without text, a space, takes the shade it stands inside, so that
        // it leaves no gap between the shaded elements around it.
        let alike = |span: Span| {
            stretches
                .iter()
                .find(|(stretch, _)| match span.is_empty() {
                    true => stretch.start < span.start && span.start < stretch.end,
                    false => stretch.start <= span.start && span.end <= stretch.end,
                })
                .map(|&(_, shade)| shade)
        };
        let whole = alike(self.span);
        set(&self.element, whole)?;
        // Whether each open element, or one around it, is marked.
        let mut open: Vec<(usize, bool)> = Vec::new();
        for part in &self.parts {
            while open.last().is_some_and(|&(depth, _)| depth >= part.depth) {
                open.pop();
            }
            if part.element.is_same_node(Some(&self.element)) {
                open.push((part.depth, whole.is_some()));
                continue;
            }
            let around = whole.is_some() || open.last().is_some_and(|&(_, marked)| marked);
            let shade = alike(part.span).filter(|_| !around);
            set(&part.element, shade)?;
            open.push((part.depth, around || shade.is_some()));
        }
        Ok(())
    }

    /// Whether `node` is in what this formula shows but does not project.
    fn shows(&self, node: &Node) -> bool {
        self.hidden
            .as_ref()
            .is_some_and(|hidden| self.element.contains(Some(node)) && !hidden.contains(Some(node)))
    }

    /// The boxes that show it, as wide as the formula, which `STYLE`
    /// colours when it is highlighted: the same selectors.
    fn boxes(&self) -> Vec<Element> {
        let selector = match self.notation {
            Notation::MathMl => ":scope > *",
            Notation::Katex => ":scope > .katex-html > :is(.base, .katex-base)",
            Notation::MathJax => ":scope > :is(mjx-math, svg)",
            Notation::Tex => return vec![self.element.clone()],
        };
        let boxes: Vec<Element> = self
            .element
            .query_selector_all(selector)
            .map(|list| {
                (0..list.length())
                    .filter_map(|i| list.get(i))
                    .filter_map(|node| as_element(&node).cloned())
                    .collect()
            })
            .unwrap_or_default();
        if boxes.is_empty() {
            vec![self.element.clone()]
        } else {
            boxes
        }
    }
}

/// The MathML of `parts` as the core reads it, with the attributes that
/// change its TeX: each part's children are the parts after it one level
/// deeper, up to the next at its own level. `None` without parts.
fn tree(parts: &[Part]) -> Option<mathml::Node> {
    let mut open: Vec<(usize, mathml::Node)> = Vec::new();
    let mut roots = Vec::new();
    for part in parts {
        close(&mut open, &mut roots, part.depth);
        let attributes = ATTRIBUTES
            .iter()
            .filter_map(|&name| Some((name.to_string(), part.element.get_attribute(name)?)))
            .collect();
        open.push((
            part.depth,
            mathml::Node {
                name: part.element.local_name(),
                span: part.span,
                attributes,
                children: Vec::new(),
            },
        ));
    }
    close(&mut open, &mut roots, 0);
    // One `<math>`, in every notation; were there several, their row.
    if roots.len() > 1 {
        let span = Span::new(roots[0].span.start, roots[roots.len() - 1].span.end);
        return Some(mathml::Node {
            name: "mrow".to_string(),
            span,
            attributes: Vec::new(),
            children: roots,
        });
    }
    roots.pop()
}

/// Close the open parts at `depth` or deeper, each into the one around it.
fn close(open: &mut Vec<(usize, mathml::Node)>, roots: &mut Vec<mathml::Node>, depth: usize) {
    while open.last().is_some_and(|(at, _)| *at >= depth) {
        let Some((_, node)) = open.pop() else {
            break;
        };
        match open.last_mut() {
            Some((_, parent)) => parent.children.push(node),
            None => roots.push(node),
        }
    }
}

impl Notation {
    /// How `element` writes a formula, if it is one.
    ///
    /// KaTeX counts only with its MathML, as it is by default: without it
    /// there is nothing but glyphs to read. Pandoc's `<span class="math">`
    /// counts only while it holds nothing but text: once a script rendered
    /// it, the rendering inside is the formula.
    fn of(element: &Element) -> Option<Notation> {
        let matches = |selector: &str| element.matches(selector).unwrap_or(false);
        match element.local_name().as_str() {
            "math" if is_mathml(element) => Some(Notation::MathMl),
            "mjx-container" => Some(Notation::MathJax),
            "span" if matches(".katex") && child(element, ".katex-mathml").is_some() => {
                Some(Notation::Katex)
            }
            "span"
                if matches(".math.inline, .math.display")
                    && element.first_element_child().is_none() =>
            {
                Some(Notation::Tex)
            }
            _ => None,
        }
    }

    /// The part of `element` whose text is projected, when not all of it.
    ///
    /// MathJax 4 has no assistive MathML; then its glyphs are read, and
    /// nothing else it may add, such as speech for screen readers.
    fn text(self, element: &Element) -> Option<Element> {
        match self {
            Notation::MathMl | Notation::Tex => None,
            Notation::Katex => child(element, ".katex-mathml"),
            Notation::MathJax => {
                child(element, "mjx-assistive-mml").or_else(|| child(element, "mjx-math"))
            }
        }
    }

    /// The part whose text is projected but hidden from the eye.
    fn hidden(self, element: &Element) -> Option<Element> {
        match self {
            Notation::Katex => child(element, ".katex-mathml"),
            Notation::MathJax => child(element, "mjx-assistive-mml"),
            Notation::MathMl | Notation::Tex => None,
        }
    }

    fn tex(self, element: &Element) -> Option<String> {
        const TEX: &str = "semantics > annotation[encoding='application/x-tex' i]";
        let tex = match self {
            Notation::MathMl => text_of(element, &format!(":scope > {TEX}")),
            Notation::Katex => text_of(element, &format!(":scope > .katex-mathml > math > {TEX}")),
            Notation::MathJax => child(element, "mjx-math")
                .and_then(|math| math.get_attribute("data-latex"))
                .or_else(|| {
                    text_of(
                        element,
                        &format!(":scope > mjx-assistive-mml > math > {TEX}"),
                    )
                }),
            Notation::Tex => element
                .text_content()
                .map(|text| without_delimiters(&text).to_string()),
        }?;
        trimmed(&tex)
    }

    fn display(self, element: &Element) -> bool {
        let attribute = |name: &str, value: &str| {
            element
                .get_attribute(name)
                .is_some_and(|found| found.eq_ignore_ascii_case(value))
        };
        match self {
            Notation::MathMl => attribute("display", "block"),
            Notation::Katex => element
                .parent_element()
                .is_some_and(|parent| parent.matches(".katex-display").unwrap_or(false)),
            Notation::MathJax => attribute("display", "true"),
            Notation::Tex => element.matches(".display").unwrap_or(false),
        }
    }
}

/// TeX without the whitespace around it, which Pandoc puts there for display
/// math; `None` when nothing is left.
fn trimmed(tex: &str) -> Option<String> {
    let tex = tex.trim();
    (!tex.is_empty()).then(|| tex.to_string())
}

/// Every formula MathJax typeset from TeX, its `<mjx-container>` and that
/// TeX, as MathJax's own objects record them.
///
/// MathJax 3 writes no TeX into the page; it keeps it in
/// `MathJax.startup.document.math`, documented API, which is there only
/// while the page's scripts run (as they must, for MathJax to typeset at
/// all). Reading it runs no code of the page's that its scripts could not
/// run anyway: with scripts on, they can reach this app. Empty for any
/// other page, and for any other shape of object.
fn typeset_by_mathjax(document: &Document) -> Vec<(Element, String)> {
    let get = |object: &JsValue, key: &str| {
        js_sys::Reflect::get(object, &JsValue::from_str(key))
            .ok()
            .filter(|value| value.is_object() || value.is_string())
    };
    let Some(list) = document
        .default_view()
        .and_then(|window| get(&window, "MathJax"))
        .and_then(|mathjax| get(&mathjax, "startup"))
        .and_then(|startup| get(&startup, "document"))
        .and_then(|mathjax_document| get(&mathjax_document, "math"))
    else {
        return Vec::new();
    };
    let Ok(Some(items)) = js_sys::try_iter(&list) else {
        return Vec::new();
    };
    items
        .filter_map(Result::ok)
        .filter(|item| {
            get(item, "inputJax")
                .and_then(|jax| get(&jax, "name"))
                .and_then(|name| name.as_string())
                .as_deref()
                == Some("TeX")
        })
        .filter_map(|item| {
            let root = get(&item, "typesetRoot").filter(|root| root.is_object())?;
            let tex = get(&item, "math")?.as_string()?;
            Some((root.unchecked_into(), tex))
        })
        .collect()
}

/// The child of `element` that `selector` matches.
fn child(element: &Element, selector: &str) -> Option<Element> {
    element
        .query_selector(&format!(":scope > {selector}"))
        .ok()
        .flatten()
}

/// The text of the first descendant of `element` that `selector` matches.
fn text_of(element: &Element, selector: &str) -> Option<String> {
    element
        .query_selector(selector)
        .ok()
        .flatten()
        .and_then(|found| found.text_content())
}

/// TeX as Pandoc writes it for a script to render: between `\(` and `\)`,
/// between `\[` and `\]`, or bare, as it does for KaTeX.
fn without_delimiters(text: &str) -> &str {
    let text = text.trim();
    [("\\(", "\\)"), ("\\[", "\\]")]
        .into_iter()
        .find_map(|(open, close)| text.strip_prefix(open)?.strip_suffix(close))
        .unwrap_or(text)
}

/// The boxes of a list, leaving out the empty ones that a line break or a
/// collapsed element gives.
fn client_rects(list: &web_sys::DomRectList) -> Vec<Rect> {
    (0..list.length())
        .filter_map(|i| list.get(i))
        .filter(|rect| rect.width() > 0.0 || rect.height() > 0.0)
        .map(|rect| Rect::of(&rect))
        .collect()
}

impl Rect {
    fn of(rect: &web_sys::DomRect) -> Rect {
        Rect {
            left: rect.left(),
            top: rect.top(),
            right: rect.right(),
            bottom: rect.bottom(),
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

// ------------------------------------------------------------------ elements

/// A CSS selector for `element`, to find it again when the document is
/// opened again: its id, when only it has that id, as Quarto gives labelled
/// figures, tables and sections (`#fig-…`, `#tbl-…`); else the steps to it
/// from the nearest ancestor with such an id, or from the body, each a tag
/// and its place among its siblings of that tag.
pub fn css_path(document: &Document, element: &Element) -> String {
    let by_id = |element: &Element| {
        let id = element.id();
        let simple = id
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        let only = || {
            document
                .query_selector_all(&format!("#{id}"))
                .is_ok_and(|found| found.length() == 1)
        };
        (simple && only()).then(|| format!("#{id}"))
    };
    if let Some(id) = by_id(element) {
        return id;
    }
    let mut steps = Vec::new();
    let mut at = element.clone();
    loop {
        let tag = at.local_name();
        if tag == "body" {
            steps.push(tag);
            break;
        }
        let mut place = 1;
        let mut before = at.previous_element_sibling();
        while let Some(sibling) = before {
            if sibling.local_name() == tag {
                place += 1;
            }
            before = sibling.previous_element_sibling();
        }
        steps.push(format!("{tag}:nth-of-type({place})"));
        let Some(parent) = at.parent_element() else {
            break;
        };
        if let Some(id) = by_id(&parent) {
            steps.push(id);
            break;
        }
        at = parent;
    }
    steps.reverse();
    steps.join(" > ")
}

/// The element `css` selects in `document`, if it is a selector that
/// selects one.
pub fn find(document: &Document, css: &str) -> Option<Element> {
    document.query_selector(css).ok().flatten()
}

/// What `element` is, to a reader: `figure`, `image`, `table`… and its id.
pub fn describe(element: &Element) -> String {
    let tag = element.local_name();
    let what = match tag.as_str() {
        "img" | "picture" | "svg" | "canvas" => "image",
        "figure" => "figure",
        "table" => "table",
        "section" | "article" => "section",
        "p" => "paragraph",
        "pre" | "code" => "code",
        "ul" | "ol" | "dl" => "list",
        "math" => "formula",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "blockquote" => "quotation",
        "video" | "audio" => "media",
        _ => &tag,
    };
    match element.id() {
        id if id.is_empty() => what.to_string(),
        id => format!("{what} #{id}"),
    }
}

/// `element`'s box in the frame's viewport.
pub fn rect_of(element: &Element) -> Rect {
    Rect::of(&element.get_bounding_client_rect())
}

/// Whether a region of `element` can be drawn and commented on: an image,
/// a drawing, a canvas or a video, what a media fragment's spatial
/// dimension selects from (Media Fragments URI 1.0 §4.2.2).
pub fn drawable(element: &Element) -> bool {
    matches!(
        element.local_name().as_str(),
        "img" | "svg" | "canvas" | "video"
    )
}

/// What `element` shows, in the frame's viewport: its box within its border
/// and padding, which a region of it is in percent of.
pub fn content_rect(window: &Window, element: &Element) -> Rect {
    let rect = rect_of(element);
    let Ok(Some(style)) = window.get_computed_style(element) else {
        return rect;
    };
    let px = |property: &str| {
        style
            .get_property_value(property)
            .ok()
            .and_then(|value| value.trim_end_matches("px").parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    Rect {
        left: rect.left + px("border-left-width") + px("padding-left"),
        top: rect.top + px("border-top-width") + px("padding-top"),
        right: rect.right - px("border-right-width") - px("padding-right"),
        bottom: rect.bottom - px("border-bottom-width") - px("padding-bottom"),
    }
}

/// Where `region` of what `content` shows lies, in the same coordinates.
pub fn region_rect(content: Rect, region: Region) -> Rect {
    let (left, top, right, bottom) = region.fractions();
    let (width, height) = (content.right - content.left, content.bottom - content.top);
    Rect {
        left: content.left + left * width,
        top: content.top + top * height,
        right: content.left + right * width,
        bottom: content.top + bottom * height,
    }
}

/// The region of what `content` shows that the rectangle from `from` to
/// `to`, points in the same coordinates, covers: the whole percents around
/// it, clipped to it. `None` if it covers nothing of it.
pub fn region_between(content: Rect, from: (f64, f64), to: (f64, f64)) -> Option<Region> {
    let (width, height) = (content.right - content.left, content.bottom - content.top);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }
    let x = |at: f64| (at - content.left) / width;
    let y = |at: f64| (at - content.top) / height;
    Region::around(x(from.0), y(from.1), x(to.0), y(to.1))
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    /// Every anchored annotation.
    Annotations,
    /// The annotations in focus: picked in the sidebar, or under the pointer.
    /// Painted over the others.
    Focus,
}

/// How a stretch of text is painted on a layer: how many of its spans cover
/// it, up to the layer's last shade, and in whose colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shade {
    pub level: usize,
    pub colour: Colour,
}

impl Shade {
    /// `level` in yellow, the colour of an annotation without one.
    pub fn of(level: usize) -> Shade {
        Shade {
            level,
            colour: Colour::default(),
        }
    }
}

impl Layer {
    /// How many shades it has: one for each count of its spans over a
    /// stretch of text, the last for that many or more.
    pub fn shades(self) -> usize {
        match self {
            Layer::Annotations => colour::SHADES,
            Layer::Focus => 1,
        }
    }

    /// The name in `CSS.highlights` and in `::highlight()` of `shade`:
    /// yellow's as before there were colours, `html-annotator` and `-2` to
    /// `-4`; another hue's with its degrees, `html-annotator-hue184-2`. What
    /// is in focus is in one shade, whatever its colour.
    pub fn highlight(self, shade: Shade) -> String {
        match self {
            Layer::Focus => "html-annotator-focus".to_string(),
            Layer::Annotations => format!("html-annotator{}", self.suffix(shade)),
        }
    }

    /// The attribute that marks a formula as highlighted on this layer.
    pub fn attribute(self) -> &'static str {
        match self {
            Layer::Annotations => "data-html-annotator",
            Layer::Focus => "data-html-annotator-focus",
        }
    }

    /// The attribute that marks an element commented on, on this layer: its
    /// value as `value` gives it.
    pub fn element_attribute(self) -> &'static str {
        match self {
            Layer::Annotations => "data-html-annotator-element",
            Layer::Focus => "data-html-annotator-element-focus",
        }
    }

    /// The attribute's value for `shade`: its level, `2`, and its hue but
    /// yellow's, `hue184-2`.
    pub fn value(self, shade: Shade) -> String {
        let level = shade.level.clamp(1, self.shades());
        match self {
            Layer::Annotations if shade.colour != Colour::default() => {
                format!("hue{}-{level}", shade.colour.hue())
            }
            _ => level.to_string(),
        }
    }

    fn suffix(self, shade: Shade) -> String {
        let hue = match shade.colour == Colour::default() {
            true => String::new(),
            false => format!("-hue{}", shade.colour.hue()),
        };
        match shade.level.clamp(1, self.shades()) {
            1 => hue,
            level => format!("{hue}-{level}"),
        }
    }

    fn priority(self) -> i32 {
        match self {
            Layer::Annotations => 0,
            Layer::Focus => 1,
        }
    }
}

/// `coverage_with` of `marks` in the shades of `layer`: a count past its
/// last shade is that shade, a stretch is in the colour of the shortest
/// annotation over it, and stretches side by side in one shade are one.
/// What is in focus is in one shade, whatever covers it.
fn shaded(layer: Layer, marks: &[(Span, Colour)]) -> Vec<(Span, Shade)> {
    let mut stretches: Vec<(Span, Shade)> = Vec::new();
    for (stretch, count, colour) in coverage_with(marks) {
        let shade = match layer {
            Layer::Annotations => Shade {
                level: count.min(layer.shades()),
                colour,
            },
            Layer::Focus => Shade::of(1),
        };
        match stretches.last_mut() {
            Some((last, same)) if last.end == stretch.start && *same == shade => {
                last.end = stretch.end;
            }
            _ => stretches.push((stretch, shade)),
        }
    }
    stretches
}

/// What is in focus: white on a dark band over the shades. No hue, since an
/// annotation may be in any: in focus it is taken neither for another
/// colour nor for several annotations, and its own tints the band.
const FOCUS: &str = "rgb(28 28 36 / 0.78)";
const FOCUS_TEXT: &str = "white";
/// The margin of an element in focus: the band's colour, opaque.
pub const FOCUS_FRAME: &str = "rgb(28 28 36)";

/// The rules of `shade` on `layer`, prose and formulas alike: `background`,
/// and the text in `text` if given; and an element commented on, a margin
/// round it in `frame`, outside its box, so that the layout does not move.
///
/// Background and text colour only: Firefox paints neither
/// `text-decoration` nor `text-shadow` on a highlight yet. A formula is
/// marked on the boxes that show it (`Formula::boxes`), not on its element:
/// display math is a block box as wide as the page, in MathML as in KaTeX
/// and MathJax, while those boxes are as wide as the formula. A part of a
/// MathML formula is marked on its own elements, whose boxes are as wide as
/// they are; but MathML lays a space out without height, leaving its
/// background nothing to show, so a marked space casts its shade instead, a
/// band the height of a line clipped to its width, which changes nothing of
/// the layout. KaTeX named its boxes `base` until 0.19, and `katex-base`
/// since.
fn rules(layer: Layer, shade: Shade, background: &str, text: Option<&str>, frame: &str) -> String {
    let element = format!(
        "[{}=\"{}\"] {{ outline: 3px solid {frame}; outline-offset: 2px; }}\n",
        layer.element_attribute(),
        layer.value(shade)
    );
    let mark = format!("[{}=\"{}\"]", layer.attribute(), layer.value(shade));
    let text = text
        .map(|text| format!(" color: {text};"))
        .unwrap_or_default();
    format!(
        "::highlight({}) {{ background-color: {background};{text} }}\n\
         math{mark} > *,\nmath {mark},\n\
         .katex{mark} > .katex-html > :is(.base, .katex-base),\n\
         mjx-container{mark} > :is(mjx-math, svg),\n\
         span.math{mark} {{ background-color: {background};{text} }}\n\
         math mspace{mark} {{ box-shadow: 0 -0.3em 0 0.5em {background}; clip-path: inset(-1em 0); }}\n\
         {element}",
        layer.highlight(shade)
    )
}

/// The element under the pointer while picking one to comment on, outlined
/// as the browsers' own *Pick an element* does, and the crosshair over the
/// whole document meanwhile, with nothing in it to select; and on what a
/// region can be drawn on, a finger draws, rather than scrolling, and the
/// pointer does not drag the image away.
const PICKING: &str = "[data-html-annotator-pick] { outline: 2px dashed rgb(47 93 158) !important; \
     outline-offset: 2px !important; }\n\
     html[data-html-annotator-picking], html[data-html-annotator-picking] * { cursor: crosshair !important; \
     -webkit-user-select: none !important; user-select: none !important; }\n\
     html[data-html-annotator-picking] :is(img, svg, canvas, video) { touch-action: none !important; \
     -webkit-user-drag: none !important; }\n";

/// The attribute that outlines the element under the pointer while picking.
pub const PICK: &str = "data-html-annotator-pick";

/// The attribute on the document's root while picking: a crosshair over
/// everything, and nothing to select, since a press there points rather than
/// selects.
pub const PICKING_ATTRIBUTE: &str = "data-html-annotator-picking";

/// The stylesheet for `colours`: the shades of each, then what is in focus,
/// last, so that it wins where a formula is marked both ways.
fn stylesheet(colours: &[Colour]) -> String {
    let mut css = String::new();
    for &colour in colours {
        for (i, paint) in colour.shades().iter().enumerate() {
            let shade = Shade {
                level: i + 1,
                colour,
            };
            let [r, g, b] = paint
                .over_white()
                .map(|channel| (channel * 255.0).round() as u8);
            let frame = format!("rgb({r} {g} {b})");
            css.push_str(&rules(
                Layer::Annotations,
                shade,
                &paint.css(),
                None,
                &frame,
            ));
        }
    }
    css.push_str(&rules(
        Layer::Focus,
        Shade::of(1),
        FOCUS,
        Some(FOCUS_TEXT),
        FOCUS_FRAME,
    ));
    css.push_str(PICKING);
    css
}

/// Paints highlights into one document.
pub struct Painter {
    window: Window,
    document: Document,
    /// The `<style>` with the shades of every colour painted so far.
    style: Element,
    /// Those colours, yellow first.
    colours: RefCell<Vec<Colour>>,
    /// The highlights each layer painted last, by name: taken away when it
    /// paints again.
    painted: RefCell<HashMap<Layer, Vec<String>>>,
}

impl Painter {
    /// Prepare `document` for highlights: check for the API, and add the
    /// stylesheet that `::highlight()` and the formula marks need, with
    /// yellow's shades; another colour's are added when it is first painted.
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
        let colours = vec![Colour::default()];
        let style = document.create_element("style")?;
        style.set_text_content(Some(&stylesheet(&colours)));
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
            style,
            colours: RefCell::new(colours),
            painted: RefCell::new(HashMap::new()),
        })
    }

    /// Show `spans` on `layer` in yellow, as [`Painter::paint_coloured`].
    pub fn paint(&self, page: &Page, layer: Layer, spans: &[Span]) -> Result<(), JsValue> {
        let marks: Vec<(Span, Colour)> = spans
            .iter()
            .map(|&span| (span, Colour::default()))
            .collect();
        self.paint_coloured(page, layer, &marks)
    }

    /// Show `marks`, spans each in its annotation's colour, on `layer`,
    /// replacing whatever it showed before: each stretch in the shade of how
    /// many cover it, in the colour of the shortest (`shaded`).
    ///
    /// Prose is painted with the Highlight API, one highlight per shade.
    /// Formulas are marked with the layer's attribute instead, whole or,
    /// native MathML, in part (`Formula::mark`), and left out of the
    /// highlight ranges, so that none is painted half in one way and half in
    /// another.
    pub fn paint_coloured(
        &self,
        page: &Page,
        layer: Layer,
        marks: &[(Span, Colour)],
    ) -> Result<(), JsValue> {
        if layer == Layer::Annotations {
            self.style(marks.iter().map(|&(_, colour)| colour));
        }
        let mut shades: Vec<(String, Vec<Range>)> = Vec::new();
        for (stretch, shade) in shaded(layer, marks) {
            let name = layer.highlight(shade);
            let ranges = stretch
                .split_around(page.formula_spans())
                .into_iter()
                .filter_map(|piece| page.range_of(&self.document, piece));
            match shades.iter_mut().find(|(painted, _)| *painted == name) {
                Some((_, painted)) => painted.extend(ranges),
                None => shades.push((name, ranges.collect())),
            }
        }
        let registry = registry(&self.window)
            .ok_or_else(|| JsValue::from_str("the highlight registry went away"))?;
        let before = self.painted.borrow_mut().remove(&layer).unwrap_or_default();
        for name in before {
            registry.delete(&name);
        }
        let mut names = Vec::new();
        for (name, ranges) in shades {
            if ranges.is_empty() {
                continue;
            }
            let highlight = self.highlight(&ranges)?;
            js_sys::Reflect::set(
                &highlight,
                &JsValue::from_str("priority"),
                &JsValue::from(layer.priority()),
            )?;
            registry.set(&name, &highlight);
            names.push(name);
        }
        self.painted.borrow_mut().insert(layer, names);

        for formula in &page.formulas {
            let touching: Vec<(Span, Colour)> = marks
                .iter()
                .copied()
                .filter(|(span, _)| span.overlaps(formula.span))
                .collect();
            formula.mark(layer, &touching)?;
        }
        Ok(())
    }

    /// Mark the elements of `marks`, each with the colour of an annotation on
    /// it, on `layer`, replacing what it marked before: a margin round each,
    /// darker for each annotation more on it, in the colour of the last.
    pub fn mark_elements(&self, layer: Layer, marks: &[(Element, Colour)]) -> Result<(), JsValue> {
        if layer == Layer::Annotations {
            self.style(marks.iter().map(|&(_, colour)| colour));
        }
        let attribute = layer.element_attribute();
        let marked = self
            .document
            .query_selector_all(&format!("[{attribute}]"))?;
        for i in 0..marked.length() {
            if let Some(node) = marked.get(i) {
                node.unchecked_ref::<Element>()
                    .remove_attribute(attribute)?;
            }
        }
        let mut counted: Vec<(Element, usize, Colour)> = Vec::new();
        for (element, colour) in marks {
            match counted
                .iter_mut()
                .find(|(seen, _, _)| seen.is_same_node(Some(element)))
            {
                Some((_, count, last)) => {
                    *count += 1;
                    *last = *colour;
                }
                None => counted.push((element.clone(), 1, *colour)),
            }
        }
        for (element, count, colour) in counted {
            let shade = match layer {
                Layer::Annotations => Shade {
                    level: count.min(layer.shades()),
                    colour,
                },
                Layer::Focus => Shade::of(1),
            };
            element.set_attribute(attribute, &layer.value(shade))?;
        }
        Ok(())
    }

    /// Give the stylesheet the shades of every colour of `colours` it does
    /// not have yet.
    fn style(&self, colours: impl Iterator<Item = Colour>) {
        let mut styled = self.colours.borrow_mut();
        let before = styled.len();
        for colour in colours {
            if !styled.contains(&colour) {
                styled.push(colour);
            }
        }
        if styled.len() > before {
            self.style.set_text_content(Some(&stylesheet(&styled)));
        }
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

    /// How many ranges `layer` paints, in all its shades, for tests and
    /// diagnostics.
    pub fn painted(&self, layer: Layer) -> u32 {
        let names = self
            .painted
            .borrow()
            .get(&layer)
            .cloned()
            .unwrap_or_default();
        names.iter().map(|name| self.size(name)).sum()
    }

    /// How many ranges `layer` paints in yellow's shade for `count` spans.
    pub fn painted_in(&self, layer: Layer, count: usize) -> u32 {
        self.painted_as(layer, Shade::of(count))
    }

    /// How many ranges `layer` paints in `shade`.
    pub fn painted_as(&self, layer: Layer, shade: Shade) -> u32 {
        self.size(&layer.highlight(shade))
    }

    fn size(&self, name: &str) -> u32 {
        registry(&self.window)
            .map(|registry| registry.get(name))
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
