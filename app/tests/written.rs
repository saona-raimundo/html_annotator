//! Comments as they are written, in a real browser: Markdown with formulas
//! built into the page node by node, and HTML from other tools copied
//! through the allow-lists.
//!
//! Runs under wasm-bindgen-test; see `app/README.md` for how. Each test
//! renders a text into an element of the test page that is never attached,
//! and reads what was built.

use html_annotator::Format;
use html_annotator_app::ui::written::{Written, render};
use wasm_bindgen_test::*;
use web_sys::Element;

wasm_bindgen_test_configure!(run_in_browser);

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

/// `value`, written in `format`, as the interface shows it.
fn shown(value: &str, format: Format) -> Element {
    let document = web_sys::window().unwrap().document().unwrap();
    let into = document.create_element("div").unwrap();
    let text = Written {
        value: value.to_string(),
        format,
    };
    into.append_child(&render(&document, &text)).unwrap();
    into
}

fn all(within: &Element, selector: &str) -> Vec<Element> {
    let found = within.query_selector_all(selector).unwrap();
    (0..found.length())
        .filter_map(|i| found.get(i))
        .map(wasm_bindgen::JsCast::unchecked_into::<Element>)
        .collect()
}

fn text(within: &Element, selector: &str) -> String {
    within
        .query_selector(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("nothing is {selector} in {}", within.inner_html()))
        .text_content()
        .unwrap_or_default()
}

// ------------------------------------------------------------------ markdown

#[wasm_bindgen_test]
fn markdown_becomes_the_elements_it_means() {
    let shown = shown(
        "**bold** *em* ~~gone~~ `code`\n\n\
         - a\n- b\n\n\
         3. third\n\n\
         > quoted\n\n\
         ```\nlet x = 1;\n```\n\n\
         ---\n\n\
         # Heading\n\n\
         | left | right |\n|:-|-:|\n| 1 | 2 |",
        Format::Markdown,
    );
    assert_eq!(
        shown.inner_html(),
        "<p><strong>bold</strong> <em>em</em> <del>gone</del> <code>code</code></p>\
         <ul><li>a</li><li>b</li></ul>\
         <ol start=\"3\"><li>third</li></ol>\
         <blockquote><p>quoted</p></blockquote>\
         <pre><code>let x = 1;\n</code></pre>\
         <hr>\
         <p class=\"heading\">Heading</p>\
         <table><thead><tr><th style=\"text-align: left\">left</th>\
         <th style=\"text-align: right\">right</th></tr></thead>\
         <tbody><tr><td style=\"text-align: left\">1</td>\
         <td style=\"text-align: right\">2</td></tr></tbody></table>"
    );
}

#[wasm_bindgen_test]
fn a_line_break_is_a_line_break_as_it_was_typed() {
    assert_eq!(
        shown("one\ntwo", Format::Markdown).inner_html(),
        "<p>one<br>two</p>"
    );
}

#[wasm_bindgen_test]
fn raw_html_in_markdown_is_text() {
    let shown = shown(
        "a <b onclick=\"alert(1)\">bold</b> claim\n\n<script>alert(1)</script>",
        Format::Markdown,
    );
    assert!(
        all(&shown, "b, script").is_empty(),
        "{}",
        shown.inner_html()
    );
    assert_eq!(
        text(&shown, "p"),
        "a <b onclick=\"alert(1)\">bold</b> claim"
    );
    assert_eq!(text(&shown, "p.raw"), "<script>alert(1)</script>");
}

#[wasm_bindgen_test]
fn links_go_to_the_web_and_to_mail_only_and_open_apart() {
    let shown = shown(
        "[web](https://example.org/a) [mail](mailto:a@example.org) \
         <https://example.org/auto> [script](javascript:alert(1)) \
         [spaced](java%0Ascript:alert(1)) [here](/relative) [data](data:text/html,x)",
        Format::Markdown,
    );
    let links = all(&shown, "a");
    let hrefs: Vec<String> = links
        .iter()
        .filter_map(|link| link.get_attribute("href"))
        .collect();
    assert_eq!(
        hrefs,
        [
            "https://example.org/a",
            "mailto:a@example.org",
            "https://example.org/auto"
        ]
    );
    for link in &links {
        assert_eq!(link.get_attribute("target").as_deref(), Some("_blank"));
        assert_eq!(
            link.get_attribute("rel").as_deref(),
            Some("noopener noreferrer")
        );
    }
    // The others are their text alone.
    let content = shown.text_content().unwrap();
    for word in ["script", "spaced", "here", "data"] {
        assert!(content.contains(word), "{content}");
    }
}

#[wasm_bindgen_test]
fn an_image_is_never_loaded_but_linked_to_by_its_description() {
    let shown = shown(
        "![A *graph*](https://example.org/g.png) ![](https://example.org/h.png) \
         ![local](figure.png)",
        Format::Markdown,
    );
    assert!(all(&shown, "img").is_empty());
    let images = all(&shown, ".image");
    let read: Vec<(Option<String>, String)> = images
        .iter()
        .map(|image| {
            (
                image.get_attribute("href"),
                image.text_content().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            (
                Some("https://example.org/g.png".to_string()),
                "A graph".to_string()
            ),
            (
                Some("https://example.org/h.png".to_string()),
                "https://example.org/h.png".to_string()
            ),
            // Not an address a comment links to: its description alone.
            (None, "local".to_string()),
        ]
    );
    assert!(
        images
            .iter()
            .all(|image| !image.has_attribute("data-address"))
    );
}

#[wasm_bindgen_test]
fn formulas_are_mathml_in_a_line_and_displayed() {
    let shown = shown(
        "So $x^2$ grows, and costs $5 or $10:\n\n$$\\frac{a}{b}$$",
        Format::Markdown,
    );
    let formulas = all(&shown, "math");
    assert_eq!(formulas.len(), 2, "{}", shown.inner_html());
    for formula in &formulas {
        assert_eq!(formula.namespace_uri().as_deref(), Some(MATHML));
    }
    assert_eq!(formulas[0].get_attribute("display"), None);
    assert!(formulas[0].query_selector("msup").unwrap().is_some());
    assert_eq!(
        formulas[1].get_attribute("display").as_deref(),
        Some("block")
    );
    assert!(formulas[1].query_selector("mfrac").unwrap().is_some());
    assert!(shown.text_content().unwrap().contains("costs $5 or $10"));
}

#[wasm_bindgen_test]
fn a_formula_that_cannot_be_read_is_its_tex_with_the_reason_as_its_tip() {
    // An unknown command, and a superscript of nothing. (`$\\frac{1}{$`
    // would be no formula at all: its braces do not balance.)
    let shown = shown("See $\\nosuchcommand$ and $$x^$$.", Format::Markdown);
    assert!(all(&shown, "math").is_empty());
    let failed = all(&shown, "code.tex");
    let read: Vec<String> = failed
        .iter()
        .map(|code| code.text_content().unwrap_or_default())
        .collect();
    assert_eq!(read, ["$\\nosuchcommand$", "$$x^$$"]);
    for code in &failed {
        assert!(!code.get_attribute("title").unwrap_or_default().is_empty());
    }
}

#[wasm_bindgen_test]
fn an_aligned_formula_keeps_its_alignment_and_its_colour() {
    // math-core lays out `aligned` and `\color` with `style`, which is kept
    // for the properties it uses.
    let shown = shown(
        "$$\\begin{aligned} a &= b \\\\ c &= {\\color{red} d} \\end{aligned}$$",
        Format::Markdown,
    );
    let styles: Vec<String> = all(&shown, "[style]")
        .iter()
        .filter_map(|element| element.get_attribute("style"))
        .collect();
    assert!(
        styles.iter().any(|style| style.contains("text-align")),
        "{styles:?}"
    );
    assert!(
        styles.iter().any(|style| style.contains("color")),
        "{styles:?}"
    );
}

// --------------------------------------------------------------- plain, html

#[wasm_bindgen_test]
fn plain_text_is_text_alone() {
    let shown = shown("a <b>c</b>\n*d* $x$", Format::Plain);
    assert_eq!(shown.child_element_count(), 0);
    assert_eq!(shown.text_content().unwrap(), "a <b>c</b>\n*d* $x$");
}

#[wasm_bindgen_test]
fn html_keeps_only_what_its_allow_list_names() {
    let shown = shown(
        "<p onclick=\"alert(1)\" style=\"color: red\" class=\"c\" id=\"sidebar\" title=\"kept\">\
         Hi <a href=\"javascript:alert(1)\">bad</a> \
         <a href=\"https://example.org/\" onclick=\"alert(1)\">good</a></p>\
         <script>alert(1)</script><style>p { color: red }</style>\
         <img src=\"https://example.org/i.png\" alt=\"a pixel\" onerror=\"alert(1)\">\
         <iframe src=\"https://example.org/\"></iframe>\
         <h1>Head</h1><custom-thing>kept text</custom-thing><!-- a comment -->\
         <ol start=\"4\" onclick=\"alert(1)\"><li>four</li></ol>",
        Format::Html,
    );
    assert_eq!(
        shown.inner_html(),
        "<p title=\"kept\">Hi bad \
         <a href=\"https://example.org/\" target=\"_blank\" rel=\"noopener noreferrer\">good</a></p>\
         <a href=\"https://example.org/i.png\" target=\"_blank\" rel=\"noopener noreferrer\" \
         class=\"image\">a pixel</a>\
         <p class=\"heading\">Head</p>kept text<ol start=\"4\"><li>four</li></ol>"
    );
}

#[wasm_bindgen_test]
fn mathml_keeps_only_what_its_allow_list_names() {
    let shown = shown(
        "<math><mrow href=\"javascript:alert(1)\" onclick=\"alert(1)\" id=\"sidebar\" \
         mathcolor=\"blue\" style=\"color: red; background: url(https://example.org/t.png); \
         width: expression(alert(1))\"><mi>x</mi></mrow>\
         <annotation-xml encoding=\"text/html\"><img src=\"x\" onerror=\"alert(1)\"></annotation-xml>\
         <maction actiontype=\"toggle\"><mi>y</mi></maction></math>",
        Format::Html,
    );
    let math = shown.query_selector("math").unwrap().unwrap();
    assert_eq!(math.namespace_uri().as_deref(), Some(MATHML));
    assert_eq!(
        math.inner_html(),
        "<mrow mathcolor=\"blue\" style=\"color: red\"><mi>x</mi></mrow>"
    );
}
