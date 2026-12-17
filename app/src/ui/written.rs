//! Comments, replies and other texts as they are written: in Markdown with
//! formulas, in HTML, or in plain text.
//!
//! Each is built into the page node by node, never from a string of HTML.
//! Markdown is read into events by the core's parser,
//! [`html_annotator::format::markdown`], and each event becomes the node it
//! means, made here; raw HTML in it is shown as text. A line break is a line
//! break, as it was typed. Links go only to `http`, `https` and `mailto`
//! addresses, and open in a new tab. An image is never loaded: it is a link
//! to where it is, by its description.
//!
//! A formula becomes MathML through math-core, and a body in HTML comes from
//! another tool. Both are read by DOMParser into a document of their own,
//! which runs no script and loads nothing, and only what the allow-lists
//! below name is copied out of it, element by element and attribute by
//! attribute. A formula math-core cannot read is shown as its TeX, with the
//! error as its tip.

use html_annotator::format::pulldown_cmark::{Alignment, Event, Tag, TagEnd};
use html_annotator::format::{self, Format};
use leptos::prelude::*;
use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
use wasm_bindgen::JsCast;
use web_sys::{Document, DocumentFragment, DomParser, Element, Node, SupportedType};

use super::View;

/// A text as it is written: a comment, a reply, or a text with another
/// purpose.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub value: String,
    pub format: Format,
}

impl From<html_annotator::Text<'_>> for Written {
    fn from(text: html_annotator::Text<'_>) -> Self {
        Written {
            value: text.value.to_string(),
            format: text.format,
        }
    }
}

impl Written {
    /// Its format, as the `data-format` of what shows it.
    pub fn format_name(&self) -> &'static str {
        match self.format {
            Format::Plain => "plain",
            Format::Markdown => "markdown",
            Format::Html => "html",
        }
    }
}

/// What an annotation says, as its entry and its popover show it: its
/// comment, then its texts meant as something else, each labelled with what
/// it is meant as; "Highlight" when it says nothing at all.
pub fn said(view: &View) -> AnyView {
    if view.comment.is_none() && view.purposed.is_empty() {
        return view! { <p class="comment plain">"Highlight"</p> }.into_any();
    }
    let comment = view
        .comment
        .as_ref()
        .map(|comment| shown(comment, "comment written"));
    let purposed = view
        .purposed
        .iter()
        .map(|purposed| {
            let label = purposed.label.clone();
            view! {
                <div class="purposed">
                    <p class="purpose">{label}</p>
                    {shown(&purposed.text, "written")}
                </div>
            }
        })
        .collect_view();
    view! {
        {comment}
        {purposed}
    }
    .into_any()
}

/// `text` as it is written, in a `div` of the classes `class`, which says
/// its format in `data-format`.
pub fn shown(text: &Written, class: &'static str) -> impl IntoView + use<> {
    let format = text.format_name();
    let text = text.clone();
    view! { <div class=class data-format=format use:filled=text></div> }
}

/// A `use:` directive: `el` filled with `text`, as it is written.
///
/// It runs again when a view is rebuilt in place, as an entry is when its
/// comment is edited, on the same element with the text it now has: what
/// was there goes first.
pub fn filled(el: Element, text: Written) {
    if let Some(document) = el.owner_document() {
        el.set_text_content(None);
        let _ = el.append_child(&render(&document, &text));
    }
}

/// `text` as nodes of `document`, as it is written.
pub fn render(document: &Document, text: &Written) -> DocumentFragment {
    let fragment = document.create_document_fragment();
    match text.format {
        Format::Plain => {
            let _ = fragment.append_child(&document.create_text_node(&text.value));
        }
        Format::Markdown => markdown(document, &fragment, &text.value),
        Format::Html => {
            if let Some(body) = parsed(&text.value).and_then(|parsed| parsed.body()) {
                copy(document, &body, &fragment);
            }
        }
    }
    fragment
}

// ------------------------------------------------------------------ markdown

/// The table being built: its columns' alignments, the column of the next
/// cell, whether the cells are its head's, and its body once it has one.
#[derive(Default)]
struct Table {
    alignments: Vec<Alignment>,
    column: usize,
    head: bool,
    body: Option<Element>,
}

/// `text`, read as Markdown, built into `into`.
fn markdown(document: &Document, into: &Node, text: &str) {
    // The open elements, innermost last.
    let mut open: Vec<Node> = vec![into.clone()];
    let mut table = Table::default();
    for event in format::markdown(text) {
        let Some(parent) = open.last().cloned() else {
            break;
        };
        let add = |node: &Node| {
            let _ = parent.append_child(node);
        };
        match event {
            Event::Start(tag) => {
                let node: Element = match tag {
                    Tag::Paragraph => element(document, "p"),
                    // The page's own headings stay the page's: one in a
                    // comment is a line of its own, in bold.
                    Tag::Heading { .. } => classed(element(document, "p"), "heading"),
                    Tag::BlockQuote(_) => element(document, "blockquote"),
                    Tag::CodeBlock(_) => {
                        let pre = element(document, "pre");
                        add(&pre);
                        let code = element(document, "code");
                        let _ = pre.append_child(&code);
                        open.push(code.into());
                        continue;
                    }
                    // Raw HTML is shown as text, its lines as they are.
                    Tag::HtmlBlock => classed(element(document, "p"), "raw"),
                    Tag::List(Some(start)) => {
                        let list = element(document, "ol");
                        if start != 1 {
                            let _ = list.set_attribute("start", &start.to_string());
                        }
                        list
                    }
                    Tag::List(None) => element(document, "ul"),
                    Tag::Item => element(document, "li"),
                    Tag::Table(alignments) => {
                        table = Table {
                            alignments,
                            ..Table::default()
                        };
                        element(document, "table")
                    }
                    Tag::TableHead => {
                        let head = element(document, "thead");
                        add(&head);
                        let row = element(document, "tr");
                        let _ = head.append_child(&row);
                        table.head = true;
                        table.column = 0;
                        open.push(row.into());
                        continue;
                    }
                    Tag::TableRow => {
                        let body = table.body.get_or_insert_with(|| {
                            let body = element(document, "tbody");
                            add(&body);
                            body
                        });
                        let row = element(document, "tr");
                        let _ = body.append_child(&row);
                        table.column = 0;
                        open.push(row.into());
                        continue;
                    }
                    Tag::TableCell => {
                        let cell = element(document, if table.head { "th" } else { "td" });
                        let align = match table.alignments.get(table.column) {
                            Some(Alignment::Left) => Some("left"),
                            Some(Alignment::Center) => Some("center"),
                            Some(Alignment::Right) => Some("right"),
                            _ => None,
                        };
                        if let Some(align) = align {
                            let _ = cell.set_attribute("style", &format!("text-align: {align}"));
                        }
                        table.column += 1;
                        cell
                    }
                    Tag::Emphasis => element(document, "em"),
                    Tag::Strong => element(document, "strong"),
                    Tag::Strikethrough => element(document, "del"),
                    Tag::Superscript => element(document, "sup"),
                    Tag::Subscript => element(document, "sub"),
                    Tag::Link {
                        dest_url, title, ..
                    } => {
                        let link = match linkable(&dest_url) {
                            Some(href) => link(document, &href),
                            None => element(document, "span"),
                        };
                        if !title.is_empty() {
                            let _ = link.set_attribute("title", &title);
                        }
                        link
                    }
                    // Its description is what it reads as; `End` gives it
                    // its address when it has none.
                    Tag::Image { dest_url, .. } => image(document, &dest_url),
                    // Not read in this dialect: kept as blocks of their text.
                    Tag::FootnoteDefinition(_)
                    | Tag::DefinitionList
                    | Tag::DefinitionListTitle
                    | Tag::DefinitionListDefinition
                    | Tag::MetadataBlock(_) => element(document, "div"),
                };
                add(&node);
                open.push(node.into());
            }
            Event::End(TagEnd::TableHead) => {
                table.head = false;
                open.pop();
            }
            Event::End(TagEnd::Table) => {
                table = Table::default();
                open.pop();
            }
            Event::End(TagEnd::Image) => {
                if !parent.has_child_nodes() {
                    let href = parent
                        .dyn_ref::<Element>()
                        .and_then(|image| image.get_attribute("data-address"));
                    parent.set_text_content(Some(href.as_deref().unwrap_or("image")));
                }
                if let Some(image) = parent.dyn_ref::<Element>() {
                    let _ = image.remove_attribute("data-address");
                }
                open.pop();
            }
            Event::End(_) => {
                open.pop();
            }
            Event::Text(text) | Event::Html(text) | Event::InlineHtml(text) => {
                add(&document.create_text_node(&text));
            }
            Event::Code(code) => {
                let node = element(document, "code");
                node.set_text_content(Some(&code));
                add(&node);
            }
            Event::InlineMath(tex) => add(&formula(document, &tex, false)),
            Event::DisplayMath(tex) => add(&formula(document, &tex, true)),
            Event::SoftBreak | Event::HardBreak => add(&element(document, "br")),
            Event::Rule => add(&element(document, "hr")),
            Event::FootnoteReference(name) => {
                add(&document.create_text_node(&format!("[^{name}]")));
            }
            Event::TaskListMarker(done) => {
                add(&document.create_text_node(if done { "[x] " } else { "[ ] " }));
            }
        }
    }
}

fn element(document: &Document, name: &str) -> Element {
    document
        .create_element(name)
        .expect("an element of a name of the HTML specification")
}

fn classed(element: Element, class: &str) -> Element {
    element.set_class_name(class);
    element
}

/// `url` if a comment may link to it: an absolute `http`, `https` or
/// `mailto` address, as the browser reads it, in the form it reads it.
fn linkable(url: &str) -> Option<String> {
    let url = web_sys::Url::new(url).ok()?;
    matches!(url.protocol().as_str(), "http:" | "https:" | "mailto:").then(|| url.href())
}

/// A link to `href`, which opens in a new tab and tells it nothing of the
/// page it came from.
fn link(document: &Document, href: &str) -> Element {
    let link = element(document, "a");
    let _ = link.set_attribute("href", href);
    let _ = link.set_attribute("target", "_blank");
    let _ = link.set_attribute("rel", "noopener noreferrer");
    link
}

/// What stands for an image at `url`, never loaded: a link to it, or its
/// description alone when it cannot be linked to. It reads as its address
/// until a description is put in it.
fn image(document: &Document, url: &str) -> Element {
    let image = match linkable(url) {
        Some(href) => link(document, &href),
        None => element(document, "span"),
    };
    image.set_class_name("image");
    let _ = image.set_attribute("data-address", url);
    image
}

// ------------------------------------------------------------------ formulas

thread_local! {
    static CONVERTER: LatexToMathML = LatexToMathML::new(MathCoreConfig::default(), Vec::new())
        .expect("no macros to read");
}

/// The formula `tex` as MathML, in a line or displayed; or its TeX between
/// its dollars, as written, with why it could not be read as its tip.
fn formula(document: &Document, tex: &str, display: bool) -> Node {
    let how = if display {
        MathDisplay::Block
    } else {
        MathDisplay::Inline
    };
    match CONVERTER.with(|converter| converter.convert_with_local_state(tex, how)) {
        Ok(converted) => {
            let fragment = document.create_document_fragment();
            if let Some(body) = parsed(&converted.mathml).and_then(|parsed| parsed.body()) {
                copy(document, &body, &fragment);
            }
            fragment.into()
        }
        Err(error) => {
            let code = classed(element(document, "code"), "tex");
            let _ = code.set_attribute("title", &error.to_string());
            let dollars = if display { "$$" } else { "$" };
            code.set_text_content(Some(&format!("{dollars}{tex}{dollars}")));
            code.into()
        }
    }
}

// ------------------------------------------------------------ allow-lists

const XHTML: &str = "http://www.w3.org/1999/xhtml";
const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// `html` read into a document of its own, which runs no script and loads
/// nothing: DOMParser's, with no window.
fn parsed(html: &str) -> Option<Document> {
    DomParser::new()
        .ok()?
        .parse_from_string(html, SupportedType::TextHtml)
        .ok()
}

/// HTML elements copied as they are, with the attributes [`HTML_ATTRIBUTES`]
/// names. Headings, links and images are made anew; see [`made`].
const HTML_ELEMENTS: &[&str] = &[
    "abbr",
    "b",
    "blockquote",
    "br",
    "caption",
    "cite",
    "code",
    "dd",
    "del",
    "details",
    "dfn",
    "div",
    "dl",
    "dt",
    "em",
    "figcaption",
    "figure",
    "hr",
    "i",
    "ins",
    "kbd",
    "li",
    "mark",
    "ol",
    "p",
    "pre",
    "q",
    "s",
    "samp",
    "small",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "time",
    "tr",
    "u",
    "ul",
    "var",
];

/// The attributes kept on HTML elements, for any element (`*`) or one, with
/// what their values must be.
const HTML_ATTRIBUTES: &[(&str, &str, Value)] = &[
    ("*", "title", Value::Any),
    ("*", "lang", Value::Any),
    ("*", "dir", Value::Any),
    ("ol", "start", Value::Number),
    ("ol", "reversed", Value::Any),
    ("li", "value", Value::Number),
    ("td", "colspan", Value::Number),
    ("td", "rowspan", Value::Number),
    ("th", "colspan", Value::Number),
    ("th", "rowspan", Value::Number),
    ("th", "scope", Value::Any),
    ("time", "datetime", Value::Any),
    ("details", "open", Value::Any),
];

/// MathML Core's elements, and `menclose`, which math-core writes for
/// `\boxed` and `\cancel`; not `annotation-xml`, which may hold HTML, nor
/// `maction`, which acts.
const MATHML_ELEMENTS: &[&str] = &[
    "annotation",
    "math",
    "menclose",
    "merror",
    "mfrac",
    "mi",
    "mmultiscripts",
    "mn",
    "mo",
    "mover",
    "mpadded",
    "mphantom",
    "mprescripts",
    "mroot",
    "mrow",
    "ms",
    "mspace",
    "msqrt",
    "mstyle",
    "msub",
    "msubsup",
    "msup",
    "mtable",
    "mtd",
    "mtext",
    "mtr",
    "munder",
    "munderover",
    "none",
    "semantics",
];

/// The attributes kept on MathML elements: how a formula is laid out, and
/// nothing that links or names. `style` is kept in part; see [`safe_style`].
const MATHML_ATTRIBUTES: &[&str] = &[
    "accent",
    "accentunder",
    "alttext",
    "columnalign",
    "columnlines",
    "columnspan",
    "depth",
    "dir",
    "display",
    "displaystyle",
    "encoding",
    "fence",
    "form",
    "frame",
    "height",
    "largeop",
    "linethickness",
    "lspace",
    "mathbackground",
    "mathcolor",
    "mathsize",
    "mathvariant",
    "maxsize",
    "minsize",
    "movablelimits",
    "notation",
    "rowalign",
    "rowlines",
    "rowspan",
    "rspace",
    "scriptlevel",
    "separator",
    "stretchy",
    "symmetric",
    "voffset",
    "width",
];

/// Elements whose content is no text to read, which go whole: code, styles,
/// what embeds or plays something else, a form's fields, a document's head.
const DROPPED: &[&str] = &[
    "annotation-xml",
    "applet",
    "audio",
    "base",
    "button",
    "canvas",
    "embed",
    "frame",
    "frameset",
    "head",
    "iframe",
    "input",
    "link",
    "maction",
    "meta",
    "noscript",
    "object",
    "param",
    "script",
    "select",
    "source",
    "style",
    "svg",
    "template",
    "textarea",
    "title",
    "track",
    "video",
];

/// What an attribute's value must be.
#[derive(Clone, Copy)]
enum Value {
    Any,
    /// An integer, as `start` or `colspan` take.
    Number,
}

/// The properties `style` keeps on MathML: alignment, padding and lines, as
/// math-core writes for tables, and colour, for `\color`.
const STYLES: &[&str] = &[
    "background-color",
    "border",
    "border-bottom",
    "border-left",
    "border-right",
    "border-top",
    "color",
    "justify-items",
    "padding-bottom",
    "padding-left",
    "padding-right",
    "padding-top",
    "text-align",
    "width",
];

/// The declarations of `style` it keeps: those of [`STYLES`], with values of
/// words, numbers, lengths and colours alone. No parenthesis gets through,
/// and so no `url()`, nor any other function.
fn safe_style(style: &str) -> String {
    style
        .split(';')
        .filter_map(|declaration| {
            let (property, value) = declaration.split_once(':')?;
            let property = property.trim().to_ascii_lowercase();
            let value = value.trim();
            let plain = !value.is_empty()
                && value
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || " #%.,-".contains(c));
            (STYLES.contains(&property.as_str()) && plain).then(|| format!("{property}: {value}"))
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// Copy what `from`, read by DOMParser, holds into `into`, as new nodes of
/// `document`: text as text, and of elements only those the allow-lists
/// name, with only their allowed attributes. An element they do not name
/// gives its content in its place, but for those of [`DROPPED`], which go
/// whole. Comments and the rest go.
fn copy(document: &Document, from: &Node, into: &Node) {
    let children = from.child_nodes();
    for i in 0..children.length() {
        let Some(child) = children.item(i) else {
            continue;
        };
        match child.node_type() {
            Node::TEXT_NODE | Node::CDATA_SECTION_NODE => {
                let text = child.text_content().unwrap_or_default();
                let _ = into.append_child(&document.create_text_node(&text));
            }
            Node::ELEMENT_NODE => {
                let Ok(from) = child.dyn_into::<Element>() else {
                    continue;
                };
                let name = from.local_name();
                if DROPPED.contains(&name.as_str()) {
                    continue;
                }
                match made(document, &from, &name) {
                    Some(made) => {
                        let _ = into.append_child(&made);
                        copy(document, &from, &made);
                        // An image takes no content: it reads as its
                        // description, or its address.
                        if made.class_name() == "image" && !made.has_child_nodes() {
                            let alt = from.get_attribute("alt").unwrap_or_default();
                            let address = from.get_attribute("src").unwrap_or_default();
                            let text = [alt.trim(), address.trim(), "image"]
                                .into_iter()
                                .find(|text| !text.is_empty())
                                .unwrap_or_default();
                            made.set_text_content(Some(text));
                        }
                    }
                    None => copy(document, &from, into),
                }
            }
            _ => {}
        }
    }
}

/// The element of `document` that stands for `from`, which the allow-lists
/// let through, with the attributes they keep: `None` when they do not.
fn made(document: &Document, from: &Element, name: &str) -> Option<Element> {
    match from.namespace_uri().as_deref() {
        Some(XHTML) => match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
                Some(classed(element(document, "p"), "heading"))
            }
            "a" => {
                let href = from
                    .get_attribute("href")
                    .and_then(|href| linkable(&href))?;
                let made = link(document, &href);
                if let Some(title) = from.get_attribute("title") {
                    let _ = made.set_attribute("title", &title);
                }
                Some(made)
            }
            "img" => {
                let source = from.get_attribute("src").unwrap_or_default();
                let made = image(document, &source);
                let _ = made.remove_attribute("data-address");
                Some(made)
            }
            _ => {
                let name = *HTML_ELEMENTS.iter().find(|allowed| **allowed == name)?;
                let made = element(document, name);
                for (on, attribute, value) in HTML_ATTRIBUTES {
                    if *on != "*" && *on != name {
                        continue;
                    }
                    let Some(given) = from.get_attribute(attribute) else {
                        continue;
                    };
                    let fits = match value {
                        Value::Any => true,
                        Value::Number => given.trim().parse::<i64>().is_ok(),
                    };
                    if fits {
                        let _ = made.set_attribute(attribute, &given);
                    }
                }
                Some(made)
            }
        },
        Some(MATHML) => {
            let name = *MATHML_ELEMENTS.iter().find(|allowed| **allowed == name)?;
            let made = document.create_element_ns(Some(MATHML), name).ok()?;
            for attribute in MATHML_ATTRIBUTES {
                if let Some(given) = from.get_attribute(attribute) {
                    let _ = made.set_attribute(attribute, &given);
                }
            }
            if let Some(style) = from.get_attribute("style") {
                let style = safe_style(&style);
                if !style.is_empty() {
                    let _ = made.set_attribute("style", &style);
                }
            }
            Some(made)
        }
        _ => None,
    }
}
