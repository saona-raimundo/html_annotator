//! The DOM layer, in a real browser.
//!
//! Runs under wasm-bindgen-test; see `app/README.md` for how. Documents come
//! two ways. `parse` uses DOMParser, which parses with scripting disabled as
//! the sandboxed frame does, and is enough for the projection and for ranges.
//! `Fixture` loads a document into a sandboxed iframe exactly as the app
//! does, for what needs a window or layout: selections, highlights,
//! hit-testing.

use std::cell::Cell;
use std::rc::Rc;

use html_annotator::{Colour, Region, Span, select};
use html_annotator_app::dom::{self, Layer, Listener, Notation, Page, Painter, Shade};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Document, Element, HtmlIFrameElement, Window};

wasm_bindgen_test_configure!(run_in_browser);

/// The Quarto fixture, as phase 0 measured it in Chromium and Firefox.
const QUARTO: &str = include_str!("../../tests/quarto/producers/quarto-1.8.27.html");

fn wrap(body: &str) -> String {
    format!(
        "<!doctype html><html><head><meta charset=utf-8><title>t</title></head><body>{body}</body></html>"
    )
}

fn parse(body: &str) -> Document {
    parse_document(&wrap(body))
}

fn parse_document(html: &str) -> Document {
    web_sys::DomParser::new()
        .unwrap()
        .parse_from_string(html, web_sys::SupportedType::TextHtml)
        .unwrap()
}

/// A document in a sandboxed iframe, removed when dropped.
///
/// Fixed in the top-left corner and opaque, so it is laid out and on screen
/// whatever else the runner's page holds.
struct Fixture {
    iframe: HtmlIFrameElement,
    window: Window,
    document: Document,
}

impl Fixture {
    async fn body(body: &str) -> Fixture {
        Fixture::document(&wrap(body)).await
    }

    async fn document(html: &str) -> Fixture {
        let host = web_sys::window().unwrap().document().unwrap();
        let iframe: HtmlIFrameElement = host.create_element("iframe").unwrap().unchecked_into();
        iframe
            .set_attribute("sandbox", "allow-same-origin")
            .unwrap();
        iframe
            .set_attribute(
                "style",
                "position: fixed; top: 0; left: 0; width: 800px; height: 600px; \
                 border: 0; background: white; z-index: 1",
            )
            .unwrap();
        let loaded = js_sys::Promise::new(&mut |resolve, _| iframe.set_onload(Some(&resolve)));
        iframe.set_srcdoc(html);
        host.body().unwrap().append_child(&iframe).unwrap();
        JsFuture::from(loaded).await.unwrap();
        Fixture {
            window: iframe.content_window().unwrap(),
            document: iframe.content_document().unwrap(),
            iframe,
        }
    }

    fn page(&self) -> Page {
        Page::read(&self.document).unwrap()
    }

    /// Make `range` the frame's selection, as a mouse would.
    fn select(&self, range: &web_sys::Range) {
        let selection = self.window.get_selection().unwrap().unwrap();
        selection.remove_all_ranges().unwrap();
        selection.add_range(range).unwrap();
    }

    /// The `i`-th element matching `selector`, cast without `instanceof`:
    /// it belongs to the frame's realm.
    fn element(&self, selector: &str, i: u32) -> Element {
        self.document
            .query_selector_all(selector)
            .unwrap()
            .get(i)
            .unwrap()
            .unchecked_into()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.iframe.remove();
    }
}

// ---------------------------------------------------------------- blocks

/// The document part of the export for an LLM of `page`, unannotated: what
/// the blocks it was read with make of it.
fn markdown(page: &Page) -> String {
    let export = html_annotator::llm::render(
        &[],
        &page.projection,
        &page.outline(),
        "",
        "",
        "2026-12-16T00:00:00Z",
        String::new,
    );
    let start = export.text.find("<document>\n").unwrap() + "<document>\n".len();
    let end = export.text.find("\n</document>").unwrap();
    export.text[start..end].to_string()
}

#[wasm_bindgen_test]
fn the_blocks_of_a_document_are_read_for_its_markdown() {
    let document = parse(
        "<h1>Title</h1>\n<p>One<br>two <img alt=\"A plot\" src=\"data:image/png;base64,AAAA\"> \
         <img alt=\"B\" src=\"b.svg\"></p>\
         <ul><li>a</li><li>b<ol start=\"3\"><li>c</li></ol></li></ul>\
         <pre class=\"sourceCode python code-with-copy\"><code class=\"sourceCode python\">x = 1\n</code></pre>\
         <pre><code class=\"language-r\">y &lt;- 2</code></pre>\
         <blockquote><p>Quoted</p></blockquote><hr>\
         <table><caption>Sizes</caption><thead><tr><th>A</th><th>B</th></tr></thead>\
         <tbody><tr><td>1</td><td>2</td></tr></tbody></table>\
         <table><tr><td colspan=\"2\">wide</td></tr></table>\
         <table><tr><td colspan=\"0\">one</td><td>two</td></tr></table>\
         <table><tr><td rowspan=\"0\">down</td><td>a</td></tr><tr><td>b</td></tr></table>\
         <figure><p><img alt=\"Fig\"></p><figcaption>Figure 1: A figure.</figcaption></figure>\
         <div>Loose <span>inline</span> text</div><div>apart</div>",
    );
    let page = Page::read(&document).unwrap();
    assert_eq!(
        markdown(&page),
        "# Title\n\n\
         One\ntwo ![A plot]() ![B](b.svg)\n\n\
         - a\n- b\n  3. c\n\n\
         ```python\nx = 1\n```\n\n\
         ```r\ny <- 2\n```\n\n\
         > Quoted\n\n\
         ---\n\n\
         Sizes\n\n| A | B |\n| --- | --- |\n| 1 | 2 |\n\n\
         <table>\n<tr><td colspan=\"2\">wide</td></tr>\n</table>\n\n\
         |  |  |\n| --- | --- |\n| one | two |\n\n\
         <table>\n<tr><td rowspan=\"0\">down</td><td>a</td></tr>\n<tr><td>b</td></tr>\n</table>\n\n\
         ![Fig]()\n\n\
         Figure 1: A figure.\n\n\
         Loose inline text\n\n\
         apart"
    );
}

#[wasm_bindgen_test]
fn the_quarto_sample_reads_as_markdown() {
    let page = Page::read(&parse_document(QUARTO)).unwrap();
    let markdown = markdown(&page);
    for expected in [
        "# Convergence of a toy estimator\n",
        "\n## 3. Convergence\n\nUnder assumption A2, the value converges at rate $O(1/n)$. This follows",
        "\n$$\\operatorname{Var}\\big(\\hat{p}_n(a)\\big) = \\frac{p(a)\\,(1 - p(a))}{n}.$$\n",
        "\n| Symbol | Meaning |\n| --- | --- |\n| $n$ | sample size |\n| $k$ | alphabet size |\n",
        "\n```python\ndef frequency(xs, a):\n    return sum(x == a for x in xs) / len(xs)\n```\n",
        "\n![A log-log plot of error against sample size: ten points falling along a dashed line of slope minus one.]()\n",
        "\nFigure 1: Mean squared error of the empirical frequency",
    ] {
        assert!(
            markdown.contains(expected),
            "{expected:?} not in\n{markdown}"
        );
    }
}

// ----------------------------------------------------------------- projection

#[wasm_bindgen_test]
fn the_projection_skips_scripts_styles_noscript_and_template() {
    let document = parse(
        "<p>a<script>no()</script>b<style>p {}</style>c</p>\
         <noscript><p>shown with scripts off, never projected</p></noscript>\
         <template><p>inert</p></template><p>d</p>",
    );
    assert_eq!(Page::read(&document).unwrap().projection.as_str(), "abcd");
}

#[wasm_bindgen_test]
fn the_projection_keeps_only_the_rendered_part_of_semantics() {
    // Pretty-printed, so a whitespace Text node comes before the formula: the
    // specification's "first child" would keep that and drop the formula.
    let document = parse(
        r#"<p>x <math><semantics>
            <mrow><msup><mi>x</mi><mn>2</mn></msup></mrow>
            <annotation encoding="application/x-tex">x^2</annotation>
            <annotation-xml encoding="MathML-Content"><ci>x</ci></annotation-xml>
        </semantics></math> y</p>"#,
    );
    assert_eq!(Page::read(&document).unwrap().projection.as_str(), "x x2 y");
}

#[wasm_bindgen_test]
fn whitespace_is_kept_as_it_is_in_the_dom() {
    let document = parse("<p>one\n   two</p>\n<p>\tthree</p>");
    assert_eq!(
        Page::read(&document).unwrap().projection.as_str(),
        "one\n   two\n\tthree"
    );
}

#[wasm_bindgen_test]
fn formulas_are_recorded_with_their_tex_and_display() {
    let document = parse(
        r#"<p>Let <math><semantics><mi>𝒜</mi><annotation encoding="application/x-tex">\mathcal{A}</annotation></semantics></math> be</p>
<math display="block"><semantics><mrow><mi>a</mi><mo>=</mo><mi>b</mi></mrow><annotation encoding="application/x-tex">
a = b
</annotation></semantics></math><p><math><mi>z</mi></math></p><p><math></math></p>"#,
    );
    let page = Page::read(&document).unwrap();
    let formulas = page.formulas();
    // The empty fourth one has no text to select, and is not recorded.
    assert_eq!(formulas.len(), 3);
    let text: Vec<&str> = formulas
        .iter()
        .map(|f| page.projection.get(f.span).unwrap())
        .collect();
    assert_eq!(text, ["𝒜", "a=b", "z"]);
    // 𝒜 is one code point, after the four of "Let ".
    assert_eq!(formulas[0].span, Span::new(4, 5));
    assert_eq!(formulas[0].tex.as_deref(), Some("\\mathcal{A}"));
    assert!(!formulas[0].display);
    // Display TeX arrives between newlines, and leaves without them.
    assert_eq!(formulas[1].tex.as_deref(), Some("a = b"));
    assert!(formulas[1].display);
    assert_eq!(formulas[2].tex, None);
}

#[wasm_bindgen_test]
fn a_formula_inside_a_formula_is_part_of_it() {
    let document = parse("<p><math><mtext><math><mi>y</mi></math></mtext><mi>x</mi></math></p>");
    let page = Page::read(&document).unwrap();
    assert_eq!(page.formulas().len(), 1);
    assert_eq!(page.formulas()[0].span, Span::new(0, 2));
}

// ---------------------------------------------------------------- conversions

#[wasm_bindgen_test]
fn utf16_offsets_become_code_points() {
    // 𝒜 is two UTF-16 code units, so "b" is at DOM offset 4 and code point 3.
    let document = parse("<p>a\u{1D49C} b</p>");
    let page = Page::read(&document).unwrap();
    let text = document
        .query_selector("p")
        .unwrap()
        .unwrap()
        .first_child()
        .unwrap();
    let range = document.create_range().unwrap();
    range.set_start(&text, 4).unwrap();
    range.set_end(&text, 5).unwrap();
    assert_eq!(String::from(range.to_string()), "b");
    assert_eq!(page.span_of(&document, &range), Some(Span::new(3, 4)));
}

#[wasm_bindgen_test]
fn a_boundary_inside_a_surrogate_pair_rounds_up() {
    assert_eq!(dom::code_points_in("a\u{1D49C}b", 2), 2);
    assert_eq!(dom::utf16_units_in("a\u{1D49C}b", 2), 3);
}

#[wasm_bindgen_test]
fn a_boundary_between_elements_maps_to_the_next_text() {
    let document = parse("<p>ab</p><p>cd</p>");
    let page = Page::read(&document).unwrap();
    let body = document.body().unwrap();
    let second = document.query_selector_all("p").unwrap().get(1).unwrap();
    let range = document.create_range().unwrap();
    range.set_start(&body, 1).unwrap();
    range.set_end(&second, 0).unwrap();
    assert_eq!(page.span_of(&document, &range), Some(Span::new(2, 2)));
}

#[wasm_bindgen_test]
fn a_boundary_in_hidden_tex_maps_past_it() {
    let document = parse(
        r#"<p>a<math><semantics><mi>x</mi><annotation encoding="application/x-tex">x</annotation></semantics></math>b</p>"#,
    );
    let page = Page::read(&document).unwrap();
    let tex = document
        .query_selector("annotation")
        .unwrap()
        .unwrap()
        .first_child()
        .unwrap();
    let range = document.create_range().unwrap();
    range.set_start(&tex, 0).unwrap();
    assert_eq!(page.span_of(&document, &range), Some(Span::new(2, 2)));
}

#[wasm_bindgen_test]
fn every_span_round_trips_through_a_range() {
    // Several Text nodes, element boundaries, characters outside the BMP and
    // a five-code-point cluster.
    let document =
        parse("<p>ab<b>c\u{1D49C}d</b></p><p>e\u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467}f</p>");
    let page = Page::read(&document).unwrap();
    let len = page.projection.len();
    assert_eq!(len, 12);
    for start in 0..=len {
        for end in start..=len {
            let span = Span::new(start, end);
            let range = page.range_of(&document, span).unwrap();
            assert_eq!(page.span_of(&document, &range), Some(span), "{span:?}");
            assert_eq!(
                String::from(range.to_string()),
                page.projection.get(span).unwrap(),
                "{span:?}"
            );
        }
    }
}

// ----------------------------------------------------------------- selections

#[wasm_bindgen_test]
async fn a_selection_ending_inside_a_formula_takes_all_of_it() {
    let f = Fixture::body(
        "<p>rate <math><mi>O</mi><mo>(</mo><mn>1</mn><mo>/</mo><mi>n</mi><mo>)</mo></math>. Then</p>",
    )
    .await;
    let page = f.page();
    // "rate O(1", which stops between the 1 and the slash.
    f.select(&page.range_of(&f.document, Span::new(0, 8)).unwrap());
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(0, 11))
    );
    // And one starting inside it, from the other side.
    f.select(&page.range_of(&f.document, Span::new(9, 14)).unwrap());
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(5, 14))
    );
}

#[wasm_bindgen_test]
async fn a_selection_inside_a_formula_takes_part_of_it_by_whole_tokens() {
    // "rate sin x+12 then": `sin` and 12 are a token each, 5..8 and 11..13.
    let f = Fixture::body(
        "<p>rate <math><mi>sin</mi><mo>\u{2061}</mo><mi>x</mi><mo>+</mo><mn>12</mn></math> then</p>",
    )
    .await;
    let page = f.page();
    assert_eq!(page.projection.as_str(), "rate sin\u{2061}x+12 then");
    // From inside `sin` to the plus: all of `sin`, and no further.
    f.select(&page.range_of(&f.document, Span::new(6, 11)).unwrap());
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(5, 11))
    );
    // From the plus to inside 12: all of 12.
    f.select(&page.range_of(&f.document, Span::new(10, 12)).unwrap());
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(10, 13))
    );
}

#[wasm_bindgen_test]
async fn a_selection_takes_whole_grapheme_clusters() {
    let f = Fixture::body("<p>cafe\u{301}!</p>").await;
    let page = f.page();
    f.select(&page.range_of(&f.document, Span::new(0, 4)).unwrap());
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(0, 5))
    );
}

#[wasm_bindgen_test]
async fn nothing_selected_is_no_selection() {
    let f = Fixture::body("<p>text</p>").await;
    let page = f.page();
    assert_eq!(page.selection(&f.window, &f.document), None);
    f.select(&page.range_of(&f.document, Span::new(2, 2)).unwrap());
    assert_eq!(page.selection(&f.window, &f.document), None);
}

// ----------------------------------------------------------------- highlights

/// "a x=1 b y c": the formulas are code points 2..5 and 8..9.
const TWO_FORMULAS: &str =
    "<p>a <math><mi>x</mi><mo>=</mo><mn>1</mn></math> b <math><mi>y</mi></math> c</p>";

#[wasm_bindgen_test]
async fn prose_is_highlighted_and_formulas_are_marked() {
    let f = Fixture::body(TWO_FORMULAS).await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let (first, second) = (f.element("math", 0), f.element("math", 1));
    let attribute = Layer::Annotations.attribute();

    // "a x=1 b": prose on both sides of a formula it covers.
    painter
        .paint(&page, Layer::Annotations, &[Span::new(0, 7)])
        .unwrap();
    assert_eq!(painter.painted(Layer::Annotations), 2, "'a ' and ' b'");
    assert!(first.has_attribute(attribute));
    assert!(!second.has_attribute(attribute));

    // A span that cuts into a formula, as one made elsewhere may, marks
    // what it covers of it: the 1, not the formula.
    painter
        .paint(&page, Layer::Annotations, &[Span::new(4, 7)])
        .unwrap();
    assert_eq!(painter.painted(Layer::Annotations), 1);
    assert!(!first.has_attribute(attribute));
    assert!(f.element("mn", 0).has_attribute(attribute));

    // Painting replaces what was there.
    painter.paint(&page, Layer::Annotations, &[]).unwrap();
    assert_eq!(painter.painted(Layer::Annotations), 0);
    assert!(!first.has_attribute(attribute));
    assert!(!f.element("mn", 0).has_attribute(attribute));
}

#[wasm_bindgen_test]
async fn a_part_of_a_formula_is_marked_on_the_largest_elements_it_covers() {
    // X_i = a, at 0..4: the subscript holds X and i.
    let f =
        Fixture::body("<p><math><msub><mi>X</mi><mi>i</mi></msub><mo>=</mo><mi>a</mi></math></p>")
            .await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let marked = || {
        let list = f
            .document
            .query_selector_all(&format!("[{}]", Layer::Annotations.attribute()))
            .unwrap();
        (0..list.length())
            .map(|i| {
                list.get(i)
                    .unwrap()
                    .unchecked_into::<Element>()
                    .local_name()
            })
            .collect::<Vec<_>>()
    };

    // X_i and the equals sign: the subscript is one box, not two.
    painter
        .paint(&page, Layer::Annotations, &[Span::new(0, 3)])
        .unwrap();
    assert_eq!(marked(), ["msub", "mo"]);
    // Half of the subscript: what that covers, the i.
    painter
        .paint(&page, Layer::Annotations, &[Span::new(1, 2)])
        .unwrap();
    assert_eq!(marked(), ["mi"]);
    assert_eq!(f.element("mi", 1).text_content().as_deref(), Some("i"));
    assert!(
        f.element("mi", 1)
            .has_attribute(Layer::Annotations.attribute())
    );
    // Two spans that cover all of it between them: the formula, whole.
    painter
        .paint(
            &page,
            Layer::Annotations,
            &[Span::new(0, 2), Span::new(2, 4)],
        )
        .unwrap();
    assert_eq!(marked(), ["math"]);
    // None of it is painted as a highlight range.
    assert_eq!(painter.painted(Layer::Annotations), 0);
}

#[wasm_bindgen_test]
async fn focus_is_a_layer_of_its_own() {
    let f = Fixture::body(TWO_FORMULAS).await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    painter
        .paint(
            &page,
            Layer::Annotations,
            &[Span::new(0, 1), Span::new(10, 11)],
        )
        .unwrap();
    painter
        .paint(&page, Layer::Focus, &[Span::new(8, 11)])
        .unwrap();
    assert_eq!(painter.painted(Layer::Annotations), 2);
    assert_eq!(painter.painted(Layer::Focus), 1);
    assert!(f.element("math", 1).has_attribute(Layer::Focus.attribute()));

    painter.paint(&page, Layer::Focus, &[]).unwrap();
    assert_eq!(painter.painted(Layer::Annotations), 2);
    assert_eq!(painter.painted(Layer::Focus), 0);
}

/// A CSS colour, `rgb(…)` or `rgba(…)`: its channels, then its alpha.
fn rgba(color: &str) -> [f64; 4] {
    let numbers: Vec<f64> = color
        .split(|c: char| !(c.is_ascii_digit() || c == '.'))
        .filter_map(|part| part.parse().ok())
        .collect();
    [
        numbers[0],
        numbers[1],
        numbers[2],
        numbers.get(3).copied().unwrap_or(1.0),
    ]
}

/// The colour `top` gives over `under`.
fn over(top: [f64; 4], under: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| top[3] * top[i] + (1.0 - top[3]) * under[i])
}

const WHITE: [f64; 3] = [255.0; 3];

/// How light a CSS colour looks over white: the sum of its channels once
/// composited, 765 for white itself.
fn lightness(color: &str) -> f64 {
    over(rgba(color), WHITE).iter().sum()
}

/// The contrast between two colours as WCAG measures it, from their
/// relative luminance: 1 for one colour, 21 for black and white.
fn contrast(a: [f64; 3], b: [f64; 3]) -> f64 {
    let luminance = |rgb: [f64; 3]| {
        let linear = rgb.map(|channel| {
            let c = channel / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// The background colour the frame's stylesheets give `selector`.
fn rule_background(document: &Document, selector: &str) -> Option<String> {
    rule_property(document, selector, "backgroundColor")
}

/// `property` as the frame's stylesheets give it to `selector`.
fn rule_property(document: &Document, selector: &str, property: &str) -> Option<String> {
    let get = |object: &JsValue, key: &str| js_sys::Reflect::get(object, &JsValue::from_str(key));
    let sheets = js_sys::Array::from(&get(document, "styleSheets").ok()?);
    for sheet in sheets.iter() {
        let Ok(rules) = get(&sheet, "cssRules") else {
            continue;
        };
        for rule in js_sys::Array::from(&rules).iter() {
            if get(&rule, "selectorText").ok()?.as_string().as_deref() == Some(selector) {
                return get(&get(&rule, "style").ok()?, property).ok()?.as_string();
            }
        }
    }
    None
}

#[wasm_bindgen_test]
async fn where_annotations_overlap_they_show_darker() {
    // The sentence is 0..32, and "converges" 10..19 inside it.
    let f = Fixture::body("<p>The value converges at rate one.</p>").await;
    let page = f.page();
    assert_eq!(page.projection.as_str(), "The value converges at rate one.");
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let (sentence, word) = (Span::new(0, 32), Span::new(10, 19));

    // The word in the second shade, the sentence on either side in the first.
    painter
        .paint(&page, Layer::Annotations, &[sentence, word])
        .unwrap();
    assert_eq!(painter.painted_in(Layer::Annotations, 1), 2);
    assert_eq!(painter.painted_in(Layer::Annotations, 2), 1);
    // A third over the word, darker still; and no darker than four.
    painter
        .paint(&page, Layer::Annotations, &[sentence, word, word])
        .unwrap();
    assert_eq!(painter.painted_in(Layer::Annotations, 2), 0);
    assert_eq!(painter.painted_in(Layer::Annotations, 3), 1);
    painter
        .paint(&page, Layer::Annotations, &[sentence; 6])
        .unwrap();
    assert_eq!(painter.painted_in(Layer::Annotations, 4), 1);
    assert_eq!(painter.painted(Layer::Annotations), 1);

    // Each shade darker than the one before, by enough to tell at a glance:
    // a contrast of 1.3 at least, over white. The first shades had 1.17
    // between one annotation and two, and an overlap was easy to miss.
    let colour =
        |name: &str| rgba(&rule_background(&f.document, &format!("::highlight({name})")).unwrap());
    let shades: Vec<[f64; 3]> = (1..=4)
        .map(|count| {
            over(
                colour(&Layer::Annotations.highlight(Shade::of(count))),
                WHITE,
            )
        })
        .collect();
    for pair in shades.windows(2) {
        let step = contrast(pair[0], pair[1]);
        assert!(step >= 1.3, "{step:.3} from {:?} to {:?}", pair[0], pair[1]);
    }
    // And what is in focus, over one annotation, looks like no number of
    // them: far, in colour, from every shade.
    let focus = over(colour(&Layer::Focus.highlight(Shade::of(1))), shades[0]);
    for shade in &shades {
        let apart = (0..3)
            .map(|i| (focus[i] - shade[i]).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(apart >= 50.0, "{focus:?} is {apart:.1} from {shade:?}");
    }

    // What is in focus is in focus once, however many say so.
    painter
        .paint(&page, Layer::Focus, &[sentence, word])
        .unwrap();
    assert_eq!(painter.painted(Layer::Focus), 1);
}

#[wasm_bindgen_test]
async fn each_annotation_shows_in_its_colour_darker_where_they_overlap() {
    // An aqua sentence, 0..32, with a pink word inside it, 10..19.
    let f = Fixture::body("<p>The value converges at rate one.</p>").await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let (sentence, word) = (Span::new(0, 32), Span::new(10, 19));
    painter
        .paint_coloured(
            &page,
            Layer::Annotations,
            &[(sentence, Colour::AQUA), (word, Colour::PINK)],
        )
        .unwrap();
    let aqua = |level| Shade {
        level,
        colour: Colour::AQUA,
    };
    let pink = |level| Shade {
        level,
        colour: Colour::PINK,
    };
    // The word in pink, the overlap's shade; the sentence around it aqua.
    assert_eq!(painter.painted_as(Layer::Annotations, aqua(1)), 2);
    assert_eq!(painter.painted_as(Layer::Annotations, pink(2)), 1);
    assert_eq!(painter.painted(Layer::Annotations), 3);
    // Made in the other order, the same: the shorter shows.
    painter
        .paint_coloured(
            &page,
            Layer::Annotations,
            &[(word, Colour::PINK), (sentence, Colour::AQUA)],
        )
        .unwrap();
    assert_eq!(painter.painted_as(Layer::Annotations, pink(2)), 1);
    // Nothing is left of yellow's shades, which painted nothing.
    assert_eq!(painter.painted_in(Layer::Annotations, 1), 0);

    // The stylesheet has every shade of each colour painted, as the core
    // makes them.
    for shade in [aqua(1), aqua(4), pink(2)] {
        let name = Layer::Annotations.highlight(shade);
        let css = rule_background(&f.document, &format!("::highlight({name})")).unwrap();
        let paint = shade.colour.shades()[shade.level - 1];
        let [r, g, b] = paint.rgb.map(f64::from);
        assert_eq!(rgba(&css), [r, g, b, paint.alpha], "{name}");
    }
    // A hue of one's own, too.
    let own = Colour::from_hue(217);
    painter
        .paint_coloured(&page, Layer::Annotations, &[(word, own)])
        .unwrap();
    assert_eq!(
        painter.painted_as(
            Layer::Annotations,
            Shade {
                level: 1,
                colour: own
            }
        ),
        1
    );
    let name = Layer::Annotations.highlight(Shade {
        level: 1,
        colour: own,
    });
    assert_eq!(name, "html-annotator-hue217");
    assert!(rule_background(&f.document, &format!("::highlight({name})")).is_some());
}

#[wasm_bindgen_test]
async fn what_is_in_focus_is_white_on_dark_over_every_colour() {
    let f = Fixture::body("<p>The value converges at rate one.</p>").await;
    let _painter = Painter::install(&f.window, &f.document).unwrap();
    let focus = format!("::highlight({})", Layer::Focus.highlight(Shade::of(1)));
    assert_eq!(
        rule_property(&f.document, &focus, "color").as_deref(),
        Some("white")
    );
    let band = rgba(&rule_background(&f.document, &focus).unwrap());
    // Over each shade of each named colour, and of hues all round, its text
    // reads, and it looks like none of the shades.
    for hue in (0..360).step_by(15) {
        let shades = Colour::from_hue(hue)
            .shades()
            .map(|paint| over(rgba(&paint.css()), WHITE));
        for under in shades {
            let seen = over(band, under);
            let text = contrast(seen, WHITE);
            assert!(text >= 7.0, "hue {hue}: white at {text:.1} on {seen:?}");
            for shade in &shades {
                assert!(
                    contrast(seen, *shade) >= 2.0,
                    "hue {hue}: {seen:?} near {shade:?}"
                );
            }
        }
    }
}

#[wasm_bindgen_test]
async fn what_is_in_focus_wins_over_a_formula_s_colour() {
    // A colour painted after the focus was styled still gives way to it:
    // the focus is the stylesheet's last rule.
    let f = Fixture::body("<p><math><mi>x</mi></math></p>").await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    painter
        .paint_coloured(
            &page,
            Layer::Annotations,
            &[(Span::new(0, 1), Colour::AQUA)],
        )
        .unwrap();
    painter
        .paint(&page, Layer::Focus, &[Span::new(0, 1)])
        .unwrap();
    let focus = format!("::highlight({})", Layer::Focus.highlight(Shade::of(1)));
    let band = rule_background(&f.document, &focus).unwrap();
    let style = f
        .window
        .get_computed_style(&f.element("mi", 0))
        .unwrap()
        .unwrap();
    assert_eq!(
        rgba(&style.get_property_value("background-color").unwrap()),
        rgba(&band)
    );
    assert_eq!(
        style.get_property_value("color").unwrap(),
        "rgb(255, 255, 255)"
    );
}

#[wasm_bindgen_test]
async fn a_formula_is_marked_in_its_annotation_s_colour() {
    let f =
        Fixture::body("<p><math><msub><mi>X</mi><mi>i</mi></msub><mo>=</mo><mi>a</mi></math></p>")
            .await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let mark = |selector: &str| {
        f.element(selector, 0)
            .get_attribute(Layer::Annotations.attribute())
    };
    painter
        .paint_coloured(
            &page,
            Layer::Annotations,
            &[
                (Span::new(0, 4), Colour::AQUA),
                (Span::new(0, 2), Colour::PINK),
            ],
        )
        .unwrap();
    // The subscript, under both, in the shorter's pink; the rest aqua.
    assert_eq!(mark("msub").as_deref(), Some("hue4-2"));
    assert_eq!(mark("mo").as_deref(), Some("hue184-1"));
    // And painted so: the rule of that value gives its background.
    let paint = Colour::PINK.shades()[1];
    let [r, g, b] = paint.rgb.map(f64::from);
    let background = f
        .window
        .get_computed_style(&f.element("msub", 0))
        .unwrap()
        .unwrap()
        .get_property_value("background-color")
        .unwrap();
    assert_eq!(rgba(&background), [r, g, b, paint.alpha]);
    // Yellow, as before there were colours, is the level alone.
    painter
        .paint(&page, Layer::Annotations, &[Span::new(0, 4)])
        .unwrap();
    assert_eq!(mark("math").as_deref(), Some("1"));
}

#[wasm_bindgen_test]
async fn where_annotations_overlap_in_a_formula_it_shows_darker() {
    // X_i = a, at 0..4, with a space after the equals sign: all of it
    // annotated, and X_i once more.
    let f = Fixture::body(
        "<p><math><msub><mi>X</mi><mi>i</mi></msub><mo>=</mo><mspace width='1em'></mspace><mi>a</mi></math></p>",
    )
    .await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let shade = |selector: &str, i: u32| {
        f.element(selector, i)
            .get_attribute(Layer::Annotations.attribute())
    };
    let style = |selector: &str, property: &str| {
        f.window
            .get_computed_style(&f.element(selector, 0))
            .unwrap()
            .unwrap()
            .get_property_value(property)
            .unwrap()
    };
    let laid_out = f.element("math", 0).get_bounding_client_rect();
    assert_eq!(style("mspace", "box-shadow"), "none");
    painter
        .paint(
            &page,
            Layer::Annotations,
            &[Span::new(0, 4), Span::new(0, 2)],
        )
        .unwrap();
    // Not one shade all over, so not marked as a whole: its parts are.
    assert_eq!(shade("math", 0), None);
    assert_eq!(shade("msub", 0).as_deref(), Some("2"));
    assert_eq!(shade("mo", 0).as_deref(), Some("1"));
    assert_eq!(shade("mi", 2).as_deref(), Some("1"));
    // Inside the subscript, nothing more: it is one box.
    assert_eq!(shade("mi", 0), None);
    // The space between shaded elements is shaded too, leaving no gap. It
    // has no height to paint a background on, so it casts its shade as a
    // band clipped to its width; and the formula is laid out as it was.
    assert_eq!(shade("mspace", 0).as_deref(), Some("1"));
    let band = style("mspace", "box-shadow");
    assert!(band.contains(&style("mo", "background-color")), "{band}");
    assert_ne!(style("mspace", "clip-path"), "none");
    let now = f.element("math", 0).get_bounding_client_rect();
    assert_eq!(
        (now.top(), now.height()),
        (laid_out.top(), laid_out.height())
    );
    let background = |selector: &str| {
        let style = f
            .window
            .get_computed_style(&f.element(selector, 0))
            .unwrap()
            .unwrap();
        lightness(&style.get_property_value("background-color").unwrap())
    };
    assert!(background("msub") < background("mo"));

    // All of it twice: the formula as a whole, in the second shade.
    painter
        .paint(
            &page,
            Layer::Annotations,
            &[Span::new(0, 4), Span::new(0, 4)],
        )
        .unwrap();
    assert_eq!(shade("math", 0).as_deref(), Some("2"));
    assert_eq!(shade("msub", 0), None);
}

#[wasm_bindgen_test]
async fn painting_leaves_the_projection_alone() {
    // The stylesheet goes into <head> and the marks are attributes: neither
    // is text, so offsets made before painting hold after it.
    let f = Fixture::body(TWO_FORMULAS).await;
    let before = f.page().projection;
    let painter = Painter::install(&f.window, &f.document).unwrap();
    painter
        .paint(&f.page(), Layer::Annotations, &[Span::new(0, 11)])
        .unwrap();
    assert_eq!(f.page().projection, before);
}

// --------------------------------------------------------------- hit-testing

#[wasm_bindgen_test]
async fn a_point_on_a_character_hits_that_character() {
    let f = Fixture::body("<p style='font: 24px monospace; margin: 8px'>abcdef</p>").await;
    let page = f.page();
    for c in 0..6 {
        let rect = page
            .range_of(&f.document, Span::new(c, c + 1))
            .unwrap()
            .get_bounding_client_rect();
        let (x, y) = (
            rect.left() + rect.width() / 2.0,
            rect.top() + rect.height() / 2.0,
        );
        assert_eq!(
            page.hit(&f.document, x, y),
            Some(Span::new(c, c + 1)),
            "character {c}"
        );
    }
}

#[wasm_bindgen_test]
async fn a_point_on_a_cluster_hits_all_of_it() {
    let f = Fixture::body("<p style='font: 24px serif; margin: 8px'>cafe\u{301}!</p>").await;
    let page = f.page();
    let rect = page
        .range_of(&f.document, Span::new(3, 4))
        .unwrap()
        .get_bounding_client_rect();
    let (x, y) = (
        rect.left() + rect.width() / 2.0,
        rect.top() + rect.height() / 2.0,
    );
    assert_eq!(page.hit(&f.document, x, y), Some(Span::new(3, 5)));
}

#[wasm_bindgen_test]
async fn a_point_on_a_formula_hits_the_element_under_it() {
    // "a x y b": the fraction's numerator is 2..3, its denominator 3..4.
    let f = Fixture::body(
        "<p style='font-size: 24px; margin: 8px'>a <math><mfrac><mi>x</mi><mi>y</mi></mfrac></math> b</p>",
    )
    .await;
    let page = f.page();
    let centre = |element: Element| {
        let rect = element.get_bounding_client_rect();
        (
            rect.left() + rect.width() / 2.0,
            rect.top() + rect.height() / 2.0,
        )
    };
    let (x, y) = centre(f.element("mi", 0));
    assert_eq!(page.hit(&f.document, x, y), Some(Span::new(2, 3)));
    let (x, y) = centre(f.element("mi", 1));
    assert_eq!(page.hit(&f.document, x, y), Some(Span::new(3, 4)));
}

#[wasm_bindgen_test]
async fn a_point_off_the_text_hits_nothing() {
    let f = Fixture::body("<p style='margin: 8px'>short</p>").await;
    assert_eq!(f.page().hit(&f.document, 700.0, 500.0), None);
}

// ------------------------------------------------------------------ listening

#[wasm_bindgen_test]
async fn a_listener_from_out_here_hears_the_frame_until_dropped() {
    let f = Fixture::body("<p>x</p>").await;
    let heard = Rc::new(Cell::new(0));
    let counter = heard.clone();
    let listener = Listener::new(&f.document, "pointerup", move |_| {
        counter.set(counter.get() + 1)
    })
    .unwrap();
    let event = web_sys::Event::new("pointerup").unwrap();
    f.document.dispatch_event(&event).unwrap();
    assert_eq!(heard.get(), 1);
    drop(listener);
    f.document.dispatch_event(&event).unwrap();
    assert_eq!(heard.get(), 1);
}

// ------------------------------------------------------------------ canonical

#[wasm_bindgen_test]
fn only_an_absolute_canonical_url_is_taken() {
    let with = |link: &str| {
        dom::canonical_url(&parse_document(&format!(
            "<!doctype html><html><head>{link}</head><body></body></html>"
        )))
    };
    assert_eq!(
        with("<link rel='canonical' href='https://example.org/report.html'>").as_deref(),
        Some("https://example.org/report.html")
    );
    assert_eq!(
        with("<link rel='alternate CANONICAL' href=' https://example.org/a '>").as_deref(),
        Some("https://example.org/a")
    );
    // Relative: the frame's base is this app's address, not the document's.
    assert_eq!(with("<link rel='canonical' href='report.html'>"), None);
    assert_eq!(with(""), None);
}

// --------------------------------------------------------------- the fixture

#[wasm_bindgen_test]
async fn the_quarto_fixture_projects_as_phase_0_measured_it() {
    // The same numbers in Chromium 152 and Firefox 162, and in Firefox and
    // Chrome 159 once section 3 had its figure, 257 code points and 9 text
    // nodes more: a change here moves every offset in every annotation made
    // on this document.
    let f = Fixture::document(QUARTO).await;
    let page = f.page();
    assert_eq!(page.projection.len(), 1723);
    assert_eq!(page.text_nodes(), 240);
    assert_eq!(page.formulas().len(), 16);
    assert!(page.formulas().iter().all(|formula| formula.tex.is_some()));
    assert_eq!(
        page.formulas()
            .iter()
            .filter(|formula| formula.display)
            .count(),
        2
    );
}

#[wasm_bindgen_test]
async fn the_specification_s_quote_comes_out_of_the_fixture() {
    let f = Fixture::document(QUARTO).await;
    let page = f.page();
    let text = page.projection.as_str();
    let start = text[..text.find("the value converges at rate").unwrap()]
        .chars()
        .count();
    // Stop inside the formula, after "O(1".
    let end = start + "the value converges at rate O(1".chars().count();
    f.select(&page.range_of(&f.document, Span::new(start, end)).unwrap());
    let span = page.selection(&f.window, &f.document).unwrap();
    let selection = select(&page.projection, span).unwrap();
    assert_eq!(selection.quote.exact, "the value converges at rate O(1/n)");
    assert_eq!(
        selection.quote.suffix.as_deref(),
        Some(". This follows from the bias–var")
    );
}

// ------------------------------------------------------------------- outline

#[wasm_bindgen_test]
fn headings_are_recorded_with_their_level_and_span() {
    let document = parse(
        r#"<h1>Title</h1><p>intro</p><h2>Rate <math><semantics><mi>n</mi><annotation encoding="application/x-tex">n</annotation></semantics></math></h2><p>body</p><h3></h3>"#,
    );
    let page = Page::read(&document).unwrap();
    let outline = page.outline();
    // The empty <h3> has nothing to group under, and is not recorded.
    let headings: Vec<(u8, &str)> = outline
        .headings
        .iter()
        .map(|h| (h.level, page.projection.get(h.span).unwrap()))
        .collect();
    // The heading's text is what the projection reads: no hidden TeX.
    assert_eq!(headings, [(1, "Title"), (2, "Rate n")]);
    // The outline carries the formulas too, with their TeX.
    assert_eq!(outline.formulas.len(), 1);
    assert_eq!(outline.formulas[0].tex.as_deref(), Some("n"));
    assert_eq!(outline.heading_before(12).map(|h| h.level), Some(2));
}

#[wasm_bindgen_test]
async fn a_span_measures_one_box_per_line() {
    let f =
        Fixture::body("<p style='font: 20px monospace; width: 6ch; margin: 0'>aaaa bbbb</p>").await;
    let page = f.page();
    // "aaaa bbbb" wraps after the space: two lines.
    let rects = page.rects(&f.document, Span::new(0, 9));
    assert_eq!(rects.len(), 2, "{rects:?}");
    assert!(rects[1].top >= rects[0].bottom - 1.0);
    // A collapsed span still has a place.
    assert_eq!(page.rects(&f.document, Span::new(2, 2)).len(), 1);
}

#[wasm_bindgen_test]
async fn the_fixture_s_quote_exports_with_its_tex() {
    // The whole chain on a real Quarto file: select, anchor, place, render.
    let f = Fixture::document(QUARTO).await;
    let page = f.page();
    let text = page.projection.as_str();
    let start = text[..text.find("the value converges at rate").unwrap()]
        .chars()
        .count();
    let end = start + "the value converges at rate O(1".chars().count();
    f.select(&page.range_of(&f.document, Span::new(start, end)).unwrap());
    let span = page.selection(&f.window, &f.document).unwrap();
    let target = select(&page.projection, span)
        .unwrap()
        .into_target("ni:///sha-256;fixture".to_string(), None);
    let annotations = [html_annotator::Annotation::new(
        "urn:uuid:1".to_string(),
        "2026-10-11T14:02:11Z".to_string(),
        None,
        target,
        "Is this bound tight?",
    )];
    let outline = page.outline();
    let identity = html_annotator::Identity {
        iris: vec!["ni:///sha-256;fixture".to_string()],
        modified: None,
    };
    let placed = html_annotator::place(&annotations, &page.projection, &outline, &identity);
    let markdown = html_annotator::markdown::render(
        &placed,
        &page.projection,
        &outline,
        "Convergence of a toy estimator",
        "2026-10-11",
    );
    assert!(markdown.contains("\n## 3. Convergence\n"), "{markdown}");
    assert!(
        markdown.contains("\n> the value converges at rate $O(1/n)$\n"),
        "{markdown}"
    );
}

// ------------------------------------------------ formulas drawn by scripts

/// KaTeX 0.19.1's rendering of "rate $O(1/n)$. Then", as in `tests/katex/`,
/// with the rules of its stylesheet that matter here: the MathML hidden,
/// the boxes inline blocks. "O(1/n)" is code points 5..11 of 17.
const KATEX: &str = r#"<style>
.katex .katex-mathml { border: 0; clip-path: inset(50%); height: 1px; overflow: hidden; padding: 0; position: absolute; width: 1px }
.katex .katex-base { display: inline-block }
</style><p style="font-size: 24px; margin: 8px">rate <span class="math inline"><span class="katex"><span class="katex-mathml"><math xmlns="http://www.w3.org/1998/Math/MathML"><semantics><mrow><mi>O</mi><mo stretchy="false">(</mo><mn>1</mn><mi mathvariant="normal">/</mi><mi>n</mi><mo stretchy="false">)</mo></mrow><annotation encoding="application/x-tex">O(1/n)</annotation></semantics></math></span><span class="katex-html" aria-hidden="true"><span class="katex-base"><span class="katex-strut" style="height: 1em; vertical-align: -0.25em;"></span><span class="mord mathnormal" style="margin-right: 0.0278em;">O</span><span class="mopen">(</span><span class="mord">1/</span><span class="mord mathnormal">n</span><span class="mclose">)</span></span></span></span></span>. Then</p>"#;

/// MathJax 3.2.2's rendering of the same, as in `tests/mathjax3/`: glyphs
/// that CSS would draw, without a Text node among them, and the assistive
/// MathML.
const MATHJAX3: &str = r#"<p>rate <span class="math inline"><mjx-container class="MathJax" jax="CHTML"><mjx-math class="MJX-TEX" aria-hidden="true"><mjx-mi class="mjx-i"><mjx-c class="mjx-c1D442 TEX-I"></mjx-c></mjx-mi><mjx-mo class="mjx-n"><mjx-c class="mjx-c28"></mjx-c></mjx-mo><mjx-mn class="mjx-n"><mjx-c class="mjx-c31"></mjx-c></mjx-mn><mjx-texatom texclass="ORD"><mjx-mo class="mjx-n"><mjx-c class="mjx-c2F"></mjx-c></mjx-mo></mjx-texatom><mjx-mi class="mjx-i"><mjx-c class="mjx-c1D45B TEX-I"></mjx-c></mjx-mi><mjx-mo class="mjx-n"><mjx-c class="mjx-c29"></mjx-c></mjx-mo></mjx-math><mjx-assistive-mml unselectable="on" display="inline"><math xmlns="http://www.w3.org/1998/Math/MathML"><mi>O</mi><mo stretchy="false">(</mo><mn>1</mn><mrow data-mjx-texclass="ORD"><mo>/</mo></mrow><mi>n</mi><mo stretchy="false">)</mo></math></mjx-assistive-mml></mjx-container></span>. Then</p>"#;

#[wasm_bindgen_test]
fn katex_and_mathjax_are_read_from_the_mathml_they_hide() {
    for (body, notation, tex) in [
        (KATEX, Notation::Katex, Some("O(1/n)")),
        (MATHJAX3, Notation::MathJax, None),
    ] {
        let page = Page::read(&parse(body)).unwrap();
        // Once, and without the zero-width spaces of KaTeX's boxes.
        assert_eq!(page.projection.as_str(), "rate O(1/n). Then");
        let formula = &page.formulas()[0];
        assert_eq!(formula.notation, notation);
        assert_eq!(formula.span, Span::new(5, 11));
        assert_eq!(formula.tex.as_deref(), tex);
        assert!(!formula.display);
    }
}

#[wasm_bindgen_test]
fn tex_that_no_script_rendered_is_a_formula() {
    let document = parse(
        "<p>rate <span class=\"math inline\">\\(O(1/n)\\)</span>, sum \
         <span class=\"math display\">\\[\nx+y\n\\]</span>, bare \
         <span class=\"math inline\">O(1/n)</span>, plain \
         <span class=\"math inline\"><em>x</em></span>.</p>",
    );
    let page = Page::read(&document).unwrap();
    let found: Vec<_> = page
        .formulas()
        .iter()
        .map(|f| (f.notation, f.tex.as_deref(), f.display))
        .collect();
    assert_eq!(
        found,
        [
            (Notation::Tex, Some("O(1/n)"), false),
            (Notation::Tex, Some("x+y"), true),
            // As Pandoc leaves it for KaTeX, without delimiters.
            (Notation::Tex, Some("O(1/n)"), false),
        ],
        "and Pandoc's own rendering, with elements, is not TeX"
    );
    // The reader sees the TeX, and the projection holds it as it is.
    assert!(
        page.projection
            .as_str()
            .starts_with("rate \\(O(1/n)\\), sum \\[\nx+y\n\\]")
    );
}

#[wasm_bindgen_test]
async fn a_selection_from_inside_what_katex_shows_takes_all_of_it() {
    let f = Fixture::body(KATEX).await;
    let page = f.page();
    // From inside the "1/" that shows to the end of the paragraph. Its
    // projected text, the MathML, lies before: without care, the selection
    // would begin after the formula.
    let shown = f.element(".katex-html .mord", 1).first_child().unwrap();
    let last = f.element("p", 0).last_child().unwrap();
    let range = f.document.create_range().unwrap();
    range.set_start(&shown, 1).unwrap();
    range.set_end(&last, 6).unwrap();
    f.select(&range);
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(5, 17))
    );
}

#[wasm_bindgen_test]
async fn a_selection_into_mathjax_s_glyphs_takes_all_of_it() {
    let f = Fixture::body(MATHJAX3).await;
    let page = f.page();
    // To the glyph "1", which is not text: an element boundary. The
    // projected text, the assistive MathML, lies after: without care, the
    // selection would end before the formula.
    let first = f.element("p", 0).first_child().unwrap();
    let range = f.document.create_range().unwrap();
    range.set_start(&first, 0).unwrap();
    range.set_end(&f.element("mjx-math mjx-mn", 0), 0).unwrap();
    f.select(&range);
    assert_eq!(
        page.selection(&f.window, &f.document),
        Some(Span::new(0, 11))
    );
}

#[wasm_bindgen_test]
async fn what_katex_shows_is_hit_and_measured() {
    let f = Fixture::body(KATEX).await;
    let page = f.page();
    let shown = f.element(".katex-base", 0).get_bounding_client_rect();
    let (x, y) = (
        shown.left() + shown.width() / 2.0,
        shown.top() + shown.height() / 2.0,
    );
    assert_eq!(page.hit(&f.document, x, y), Some(Span::new(5, 11)));

    // The formula's box is the one that shows, not the hidden MathML's.
    let rects = page.rects(&f.document, Span::new(5, 11));
    assert_eq!(rects.len(), 1, "{rects:?}");
    assert!((rects[0].left - shown.left()).abs() < 0.5, "{rects:?}");
    assert!((rects[0].right - shown.right()).abs() < 0.5, "{rects:?}");
    // And it falls in its place among the prose's.
    let rects = page.rects(&f.document, Span::new(0, 17));
    assert_eq!(rects.len(), 3, "{rects:?}");
    assert!(rects[0].right <= rects[1].left + 0.5 && rects[1].right <= rects[2].left + 0.5);
}

#[wasm_bindgen_test]
async fn formulas_drawn_by_scripts_are_coloured_on_what_shows() {
    let body = format!("{KATEX}{MATHJAX3}<p>and <span class=\"math inline\">\\(x\\)</span></p>");
    let f = Fixture::body(&body).await;
    let page = f.page();
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let everything = Span::new(0, page.projection.len());
    painter
        .paint(&page, Layer::Annotations, &[everything])
        .unwrap();
    assert_eq!(page.formulas().len(), 3);
    let background = |selector: &str| {
        f.window
            .get_computed_style(&f.element(selector, 0))
            .unwrap()
            .unwrap()
            .get_property_value("background-color")
            .unwrap()
    };
    let yellow = Colour::YELLOW.shades()[0];
    let [r, g, b] = yellow.rgb;
    let yellow = format!("rgba({r}, {g}, {b}, {})", yellow.alpha);
    for coloured in [".katex-base", "mjx-math", "span.math:not(:has(*))"] {
        assert_eq!(background(coloured), yellow, "{coloured}");
    }
    // Not the blocks around them, which may be as wide as the page.
    for plain in [".katex", ".katex-html", "mjx-container"] {
        assert_eq!(background(plain), "rgba(0, 0, 0, 0)", "{plain}");
    }
}

#[wasm_bindgen_test]
async fn mathjax_3_s_tex_is_read_from_its_own_objects() {
    let f = Fixture::body(MATHJAX3).await;
    assert_eq!(f.page().formulas()[0].tex, None);
    // MathJax 3.2.2's record of a formula, in the shape it has when the
    // page's scripts run (dumped from `tests/mathjax3/` in Chrome): the
    // container it typeset, the TeX, the input jax that read it.
    let set = |object: &JsValue, key: &str, value: &JsValue| {
        js_sys::Reflect::set(object, &JsValue::from_str(key), value).unwrap();
    };
    let object = || JsValue::from(js_sys::Object::new());
    let (item, jax, document, startup, mathjax) =
        (object(), object(), object(), object(), object());
    set(&item, "typesetRoot", &f.element("mjx-container", 0));
    set(&item, "math", &JsValue::from_str("O(1/n)"));
    set(&jax, "name", &JsValue::from_str("TeX"));
    set(&item, "inputJax", &jax);
    set(&document, "math", &js_sys::Array::of1(&item));
    set(&startup, "document", &document);
    set(&mathjax, "startup", &startup);
    set(&f.window, "MathJax", &mathjax);
    assert_eq!(f.page().formulas()[0].tex.as_deref(), Some("O(1/n)"));
}

// ---------------------------------------------------------------- elements

const FIGURES: &str = "<section id='sec-a'><p>One </p><figure id='fig-1'>\
    <img alt='plot' style='display:block;width:120px;height:60px'>\
    <figcaption>Figure one</figcaption></figure><p>Two </p>\
    <div><p>Three </p><p>Four </p></div></section><p>Outside </p>\
    <p id='dup'>A </p><p id='dup'>B </p><p id='a.b'>C</p>";

#[wasm_bindgen_test]
async fn an_element_is_named_by_its_id_or_by_a_path_from_one() {
    let f = Fixture::body(FIGURES).await;
    let path = |selector: &str, i: u32| dom::css_path(&f.document, &f.element(selector, i));
    // Its own id, as Quarto gives a labelled figure.
    assert_eq!(path("figure", 0), "#fig-1");
    // Else the steps from the nearest ancestor with one, or from the body.
    assert_eq!(path("img", 0), "#fig-1 > img:nth-of-type(1)");
    assert_eq!(
        path("div p", 1),
        "#sec-a > div:nth-of-type(1) > p:nth-of-type(2)"
    );
    assert_eq!(path("body > p", 0), "body > p:nth-of-type(1)");
    // Not an id two elements share, nor one CSS would have to escape.
    assert_eq!(path("body > p", 2), "body > p:nth-of-type(3)");
    assert_eq!(path("body > p", 3), "body > p:nth-of-type(4)");
    // Each finds its element again.
    for (selector, i) in [
        ("figure", 0),
        ("img", 0),
        ("div p", 1),
        ("body > p", 2),
        ("body > p", 3),
    ] {
        let element = f.element(selector, i);
        let found = dom::find(&f.document, &dom::css_path(&f.document, &element)).unwrap();
        assert!(found.is_same_node(Some(&element)), "{selector} {i}");
    }
    assert!(dom::find(&f.document, "#nothing").is_none());
    assert!(dom::find(&f.document, "not a [selector").is_none());
    assert_eq!(dom::describe(&f.element("figure", 0)), "figure #fig-1");
    assert_eq!(dom::describe(&f.element("img", 0)), "image");
}

#[wasm_bindgen_test]
async fn an_element_stands_where_its_text_begins() {
    let f = Fixture::body(FIGURES).await;
    let page = f.page();
    let text = |span: Span| page.projection.get(span).unwrap().to_string();
    // A figure: its caption.
    let figure = page
        .element_span(&f.document, &f.element("figure", 0))
        .unwrap();
    assert_eq!(text(figure), "Figure one");
    // An image, without text: where it stands, before the caption.
    let image = page
        .element_span(&f.document, &f.element("img", 0))
        .unwrap();
    assert!(image.is_empty());
    assert_eq!(image.start, figure.start);
}

#[wasm_bindgen_test]
async fn an_element_commented_on_has_a_margin_in_its_colour() {
    let f = Fixture::body(FIGURES).await;
    let painter = Painter::install(&f.window, &f.document).unwrap();
    let figure = f.element("figure", 0);
    let outline = |property: &str| {
        f.window
            .get_computed_style(&figure)
            .unwrap()
            .unwrap()
            .get_property_value(property)
            .unwrap()
    };
    assert_eq!(outline("outline-style"), "none");
    painter
        .mark_elements(Layer::Annotations, &[(figure.clone(), Colour::AQUA)])
        .unwrap();
    assert_eq!(
        figure
            .get_attribute(Layer::Annotations.element_attribute())
            .as_deref(),
        Some("hue184-1")
    );
    assert_eq!(outline("outline-style"), "solid");
    let [r, g, b] = Colour::AQUA.shades()[0]
        .over_white()
        .map(|c| (c * 255.0).round());
    assert_eq!(rgba(&outline("outline-color")), [r, g, b, 1.0]);
    // Two on it: darker, in the colour of the last.
    painter
        .mark_elements(
            Layer::Annotations,
            &[
                (figure.clone(), Colour::AQUA),
                (figure.clone(), Colour::PINK),
            ],
        )
        .unwrap();
    assert_eq!(
        figure
            .get_attribute(Layer::Annotations.element_attribute())
            .as_deref(),
        Some("hue4-2")
    );
    // In focus, the band's colour, over its own.
    painter
        .mark_elements(Layer::Focus, &[(figure.clone(), Colour::YELLOW)])
        .unwrap();
    assert_eq!(rgba(&outline("outline-color")), [28.0, 28.0, 36.0, 1.0]);
    // Painted again without it, it has none.
    painter.mark_elements(Layer::Focus, &[]).unwrap();
    painter.mark_elements(Layer::Annotations, &[]).unwrap();
    assert!(!figure.has_attribute(Layer::Annotations.element_attribute()));
    assert_eq!(outline("outline-style"), "none");
}

#[wasm_bindgen_test]
async fn a_region_is_in_percent_of_what_an_image_shows() {
    let f = Fixture::body(
        "<img style='position:absolute;left:100px;top:100px;width:200px;height:100px;\
         border:5px solid;padding:5px'><figure><p>Not an image</p></figure>",
    )
    .await;
    let image = f.element("img", 0);
    // Within its border and padding.
    let content = dom::content_rect(&f.window, &image);
    let rect = |left, top, right, bottom| dom::Rect {
        left,
        top,
        right,
        bottom,
    };
    assert_eq!(content, rect(110.0, 110.0, 310.0, 210.0));
    let region = dom::region_between(content, (160.0, 135.0), (260.0, 185.0)).unwrap();
    assert_eq!(region, Region::new(25, 25, 50, 50).unwrap());
    assert_eq!(
        dom::region_rect(content, region),
        rect(160.0, 135.0, 260.0, 185.0)
    );
    // Drawn from the far corner and past the edges: clipped to the image.
    assert_eq!(
        dom::region_between(content, (400.0, 300.0), (260.0, 160.0)),
        Region::new(75, 50, 25, 50)
    );
    // Off it: no region.
    assert_eq!(dom::region_between(content, (0.0, 0.0), (50.0, 50.0)), None);
    assert!(dom::drawable(&image));
    assert!(!dom::drawable(&f.element("figure", 0)));
}
