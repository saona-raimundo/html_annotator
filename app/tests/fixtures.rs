//! The fixture corpus, in a real browser.
//!
//! Every family under `tests/` with an `expected.json` is checked against
//! every one of its renderings in `producers/` (listed by `build.rs`).
//! `expected.json` states what the document means. It is never adjusted to
//! match a rendering or this implementation, and nothing is allowlisted, as
//! in pdf_annotation_extractor: a quote that does not come out as expected
//! fails, and the suite is red until it is fixed. Failures are collected
//! across the whole corpus before the test fails, so one does not hide the
//! next.
//!
//! Two kinds of family:
//!
//! * `projection`: one document. Its projection, headings and formulas are
//!   read as stated; each quote, selected the way a reader selects, widens
//!   to the stated `exact`, falls under the stated heading, exports as the
//!   stated Markdown, and anchors back to itself, by position when the file
//!   is the same and by its quote when it is not. Its annotations also
//!   survive export, import and export unchanged.
//! * `reanchor`: two versions of one document. Each quote is made on the
//!   first and anchored on the second, with the stated outcome.

use html_annotator::{
    Anchoring, Identity, Math, Method, Span, Unanchored, anchor, export, import, place, select,
};
use html_annotator_app::dom::Page;
use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Document, HtmlIFrameElement, Window};

wasm_bindgen_test_configure!(run_in_browser);

struct Family {
    name: &'static str,
    expected: &'static str,
    producers: &'static [(&'static str, &'static str)],
}

include!(concat!(env!("OUT_DIR"), "/fixtures.rs"));

// ------------------------------------------------------------ expected.json

#[derive(Deserialize)]
struct Expected {
    kind: String,
    #[serde(default)]
    projection: Option<Projection>,
    #[serde(default)]
    headings: Option<Vec<String>>,
    #[serde(default)]
    versions: Option<Versions>,
    quotes: Vec<Quote>,
}

#[derive(Deserialize)]
struct Projection {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    code_points: Option<usize>,
    #[serde(default)]
    text_nodes: Option<usize>,
    formulas: usize,
    tex: usize,
    display: usize,
}

#[derive(Deserialize)]
struct Versions {
    before: String,
    after: String,
}

/// A selection, from the `occurrence`-th `from` to the end of the first `to`
/// at or after it, and what it must become.
#[derive(Deserialize)]
struct Quote {
    id: String,
    from: String,
    #[serde(default = "first")]
    occurrence: usize,
    to: String,
    exact: String,
    #[serde(default)]
    heading: Option<String>,
    #[serde(default)]
    markdown: Option<String>,
    #[serde(default)]
    after: Option<After>,
}

fn first() -> usize {
    1
}

/// Where a quote made on the first version lands in the second.
#[derive(Deserialize)]
struct After {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    occurrence: Option<usize>,
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    unanchored: Option<String>,
}

fn expected(family: &Family) -> Expected {
    serde_json::from_str(family.expected)
        .unwrap_or_else(|e| panic!("tests/{}/expected.json did not parse: {e}", family.name))
}

// ------------------------------------------------------------------ harness

/// A document in a sandboxed iframe, as the app shows it, removed when
/// dropped. Deliberately duplicated from `tests/dom.rs`: a test file that
/// builds its own fixtures cannot be broken by a change in another.
struct Frame {
    iframe: HtmlIFrameElement,
    window: Window,
    document: Document,
}

impl Frame {
    async fn load(html: &str) -> Frame {
        let host = web_sys::window().unwrap().document().unwrap();
        let iframe: HtmlIFrameElement = host.create_element("iframe").unwrap().unchecked_into();
        iframe
            .set_attribute("sandbox", "allow-same-origin")
            .unwrap();
        iframe
            .set_attribute(
                "style",
                "position: fixed; top: 0; left: 0; width: 900px; height: 700px; border: 0",
            )
            .unwrap();
        let loaded = js_sys::Promise::new(&mut |resolve, _| iframe.set_onload(Some(&resolve)));
        iframe.set_srcdoc(html);
        host.body().unwrap().append_child(&iframe).unwrap();
        JsFuture::from(loaded).await.unwrap();
        Frame {
            window: iframe.content_window().unwrap(),
            document: iframe.content_document().unwrap(),
            iframe,
        }
    }

    /// Select `quote` as a reader would, and read the selection back as the
    /// app does: widened to whole formulas and grapheme clusters.
    fn select(&self, page: &Page, quote: &Quote) -> Result<Span, String> {
        let span = find(
            page.projection.as_str(),
            &quote.from,
            quote.occurrence,
            &quote.to,
        )
        .ok_or_else(|| format!("{:?} … {:?} is not in the text", quote.from, quote.to))?;
        let range = page.range_of(&self.document, span).ok_or("no range")?;
        let selection = self.window.get_selection().unwrap().unwrap();
        selection.remove_all_ranges().unwrap();
        selection.add_range(&range).unwrap();
        page.selection(&self.window, &self.document)
            .ok_or_else(|| "the selection reads as nothing".to_string())
    }
}

impl Drop for Frame {
    fn drop(&mut self) {
        self.iframe.remove();
    }
}

/// From the `occurrence`-th `from` to the end of the first `to` at or after
/// its start, in code points.
fn find(text: &str, from: &str, occurrence: usize, to: &str) -> Option<Span> {
    let start = text.match_indices(from).nth(occurrence.checked_sub(1)?)?.0;
    let end = start + text[start..].find(to)? + to.len();
    let cp = |byte: usize| text[..byte].chars().count();
    Some(Span::new(cp(start), cp(end)))
}

/// Code point where the `occurrence`-th `needle` starts.
fn nth(text: &str, needle: &str, occurrence: usize) -> Option<usize> {
    let byte = text
        .match_indices(needle)
        .nth(occurrence.checked_sub(1)?)?
        .0;
    Some(text[..byte].chars().count())
}

const BEFORE: &str = "2026-10-10T18:20:00Z";
const AFTER: &str = "2026-11-02T09:00:00Z";

// -------------------------------------------------------------------- tests

#[wasm_bindgen_test]
fn the_corpus_is_found() {
    let names: Vec<&str> = FAMILIES.iter().map(|family| family.name).collect();
    for family in [
        "plain", "quarto", "reanchor", "tex", "katex", "mathjax3", "mathjax4",
    ] {
        assert!(names.contains(&family), "{family} missing from {names:?}");
    }
}

#[wasm_bindgen_test]
async fn every_projection_family_reads_as_expected() {
    let mut failures: Vec<String> = Vec::new();
    for family in FAMILIES {
        let expected = expected(family);
        if expected.kind != "projection" {
            continue;
        }
        for (producer, html) in family.producers {
            let at = format!("{}/{producer}", family.name);
            let frame = Frame::load(html).await;
            let page = Page::read(&frame.document).unwrap();
            let outline = page.outline();
            let mut fail = |what: String| failures.push(format!("{at}: {what}"));

            if let Some(p) = &expected.projection {
                if let Some(text) = &p.text
                    && page.projection.as_str() != text
                {
                    fail(format!("projection reads {:?}", page.projection.as_str()));
                }
                if let Some(n) = p.code_points
                    && page.projection.len() != n
                {
                    fail(format!("{} code points, not {n}", page.projection.len()));
                }
                if let Some(n) = p.text_nodes
                    && page.text_nodes() != n
                {
                    fail(format!("{} text nodes, not {n}", page.text_nodes()));
                }
                let formulas = &outline.formulas;
                let counts = (
                    formulas.len(),
                    formulas.iter().filter(|f| f.tex.is_some()).count(),
                    formulas.iter().filter(|f| f.display).count(),
                );
                if counts != (p.formulas, p.tex, p.display) {
                    fail(format!("formulas, with TeX, display: {counts:?}"));
                }
            }
            if let Some(headings) = &expected.headings {
                let found: Vec<String> = outline
                    .headings
                    .iter()
                    .map(|h| outline.text(&page.projection, h.span, Math::Rendered))
                    .collect();
                if &found != headings {
                    fail(format!("headings {found:?}"));
                }
            }

            for quote in &expected.quotes {
                let id = &quote.id;
                let span = match frame.select(&page, quote) {
                    Ok(span) => span,
                    Err(e) => {
                        fail(format!("{id}: {e}"));
                        continue;
                    }
                };
                let Some(selection) = select(&page.projection, span) else {
                    fail(format!("{id}: no selectors"));
                    continue;
                };
                if selection.quote.exact != quote.exact {
                    fail(format!("{id}: exact {:?}", selection.quote.exact));
                }
                let heading = outline
                    .heading_before(span.start)
                    .map(|h| outline.text(&page.projection, h.span, Math::Rendered));
                if quote.heading.is_some() && heading != quote.heading {
                    fail(format!("{id}: heading {heading:?}"));
                }
                let markdown = outline.text(&page.projection, span, Math::Tex);
                if quote.markdown.as_ref().is_some_and(|m| m != &markdown) {
                    fail(format!("{id}: markdown {markdown:?}"));
                }

                // Anchored back: by position on the same file, by its quote
                // on any other, and to itself alone either way.
                let target = selection.into_target(
                    "ni:///sha-256;fixture".to_string(),
                    Some(BEFORE.to_string()),
                );
                for (modified, method) in [(BEFORE, Method::Position), (AFTER, Method::Quote)] {
                    let found = anchor(&page.projection, &target, Some(modified));
                    let wanted = Anchoring::Anchored {
                        spans: vec![span],
                        method,
                    };
                    if found != wanted {
                        fail(format!("{id}: anchored {found:?}, not {wanted:?}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[wasm_bindgen_test]
async fn every_reanchor_family_reanchors_as_expected() {
    let mut failures: Vec<String> = Vec::new();
    for family in FAMILIES {
        let expected = expected(family);
        if expected.kind != "reanchor" {
            continue;
        }
        let versions = expected
            .versions
            .as_ref()
            .expect("a reanchor family names its versions");
        // Renderings come in pairs, `v1-<rendering>.html` and `v2-<rendering>.html`.
        let before_prefix = format!("{}-", versions.before);
        let after_prefix = format!("{}-", versions.after);
        let pairs: Vec<(&str, &str, &str)> = family
            .producers
            .iter()
            .filter_map(|(name, html)| {
                let rendering = name.strip_prefix(&before_prefix)?;
                let after = family
                    .producers
                    .iter()
                    .find(|(other, _)| *other == format!("{after_prefix}{rendering}"))
                    .unwrap_or_else(|| {
                        panic!("{}: {name} has no {after_prefix}{rendering}", family.name)
                    });
                Some((rendering, *html, after.1))
            })
            .collect();
        assert!(!pairs.is_empty(), "{}: no pairs of renderings", family.name);

        for (rendering, before, after) in pairs {
            let at = format!("{}/{rendering}", family.name);
            let old = Frame::load(before).await;
            let old_page = Page::read(&old.document).unwrap();
            let new = Frame::load(after).await;
            let new_page = Page::read(&new.document).unwrap();

            for quote in &expected.quotes {
                let id = &quote.id;
                let mut fail = |what: String| failures.push(format!("{at}: {id}: {what}"));
                let span = match old.select(&old_page, quote) {
                    Ok(span) => span,
                    Err(e) => {
                        fail(e);
                        continue;
                    }
                };
                let selection = select(&old_page.projection, span).unwrap();
                if selection.quote.exact != quote.exact {
                    fail(format!(
                        "exact on {} is {:?}",
                        versions.before, selection.quote.exact
                    ));
                    continue;
                }
                let target = selection
                    .into_target("ni:///sha-256;before".to_string(), Some(BEFORE.to_string()));
                let found = anchor(&new_page.projection, &target, Some(AFTER));
                let after = quote
                    .after
                    .as_ref()
                    .expect("a reanchor quote says where it lands");
                match (&found, &after.unanchored) {
                    (Anchoring::Unanchored(why), Some(expected)) => {
                        if format!("{why:?}") != *expected {
                            fail(format!("unanchored as {why:?}, not {expected}"));
                        }
                    }
                    (Anchoring::Anchored { spans, method }, None) => {
                        let text = new_page.projection.get(spans[0]).unwrap_or_default();
                        if spans.len() != 1 {
                            fail(format!("ambiguous: {spans:?}"));
                        }
                        if after.text.as_deref() != Some(text) {
                            fail(format!("found {text:?}"));
                        }
                        if after.method.as_deref() != Some(&format!("{method:?}")) {
                            fail(format!("found by {method:?}"));
                        }
                        if let Some(occurrence) = after.occurrence {
                            let wanted = nth(new_page.projection.as_str(), text, occurrence);
                            if wanted != Some(spans[0].start) {
                                fail(format!(
                                    "found at {}, not occurrence {occurrence}",
                                    spans[0].start
                                ));
                            }
                        }
                    }
                    _ => fail(format!("{found:?}")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[wasm_bindgen_test]
async fn exports_survive_import_and_export_unchanged() {
    // The specification's round trip: export, import, then export again must
    // give the same file. Ids and times are fixed here, as they are in a
    // file; only a fresh export would mint new ones.
    for family in FAMILIES {
        let expected = expected(family);
        if expected.kind != "projection" {
            continue;
        }
        for (producer, html) in family.producers {
            let frame = Frame::load(html).await;
            let page = Page::read(&frame.document).unwrap();
            let annotations: Vec<html_annotator::Annotation> = expected
                .quotes
                .iter()
                .enumerate()
                .filter_map(|(i, quote)| {
                    let span = frame.select(&page, quote).ok()?;
                    let target = select(&page.projection, span)?.into_target(
                        "ni:///sha-256;fixture".to_string(),
                        Some(BEFORE.to_string()),
                    );
                    Some(html_annotator::Annotation::new(
                        format!("urn:uuid:00000000-0000-4000-8000-{i:012}"),
                        BEFORE.to_string(),
                        None,
                        target,
                        &format!("Comment on {}", quote.id),
                    ))
                })
                .collect();
            assert_eq!(
                annotations.len(),
                expected.quotes.len(),
                "{}/{producer}",
                family.name
            );

            let outline = page.outline();
            let identity = Identity {
                iris: vec!["ni:///sha-256;fixture".to_string()],
                modified: Some(BEFORE.to_string()),
            };
            let ordered: Vec<html_annotator::Annotation> =
                place(&annotations, &page.projection, &outline, &identity)
                    .into_iter()
                    .map(|placed| placed.annotation.clone())
                    .collect();
            let export_of = |items: &[html_annotator::Annotation]| {
                serde_json::to_string_pretty(&export(
                    items,
                    "urn:uuid:c0ffee00-0000-4000-8000-000000000001".to_string(),
                    "urn:uuid:c0ffee00-0000-4000-8000-000000000002".to_string(),
                    Some(format!("Annotations on «{}»", family.name)),
                ))
                .unwrap()
            };
            let once = export_of(&ordered);
            let imported = import(&once).unwrap();
            assert!(imported.problems.is_empty(), "{:?}", imported.problems);
            let twice = export_of(&imported.annotations);
            assert_eq!(once, twice, "{}/{producer}", family.name);
            // And every one of them anchors again in the document.
            for annotation in &imported.annotations {
                let anchoring =
                    html_annotator::anchor_annotation(annotation, &page.projection, &identity);
                assert!(
                    !matches!(
                        anchoring,
                        Anchoring::Unanchored(Unanchored::NotFound | Unanchored::NoSelector)
                    ),
                    "{}/{producer}: {} did not anchor",
                    family.name,
                    annotation.id
                );
            }
        }
    }
}
