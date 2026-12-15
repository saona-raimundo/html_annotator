//! The Recommendation's own examples, read and written back.
//!
//! Every example annotation in the Web Annotation Data Model must come back
//! out of the model types exactly as it went in, compared as JSON values. That
//! is what "no internal model that needs an adapter" means in practice: an
//! annotation from another tool loses nothing by passing through this one.
//!
//! A round trip alone cannot tell whether a selector was understood or merely
//! carried along as `Other`, so the examples this tool anchors by are also
//! checked to land in their typed variants.
//!
//! The files are the W3C's, unmodified; see `tests/w3c/README.md`.

use std::path::PathBuf;

use serde_json::Value;

use html_annotator::{
    About, Annotation, AnnotationCollection, Body, Selector, State, Target, import,
};

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/w3c")
}

fn read(name: &str) -> String {
    let path = dir().join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

fn example(n: usize) -> Annotation {
    let name = format!("anno{n}.json");
    serde_json::from_str(&read(&name)).unwrap_or_else(|e| panic!("{name} did not parse: {e}"))
}

#[test]
fn every_example_annotation_round_trips() {
    for n in 1..=43 {
        let name = format!("anno{n}.json");
        let text = read(&name);
        let original: Value = serde_json::from_str(&text).unwrap();
        let annotation: Annotation =
            serde_json::from_str(&text).unwrap_or_else(|e| panic!("{name} did not parse: {e}"));
        let written = serde_json::to_value(&annotation).unwrap();
        assert_eq!(written, original, "{name} changed in a round trip");
    }
}

#[test]
fn the_example_collection_round_trips() {
    let text = read("collection1.json");
    let original: Value = serde_json::from_str(&text).unwrap();
    let collection: AnnotationCollection = serde_json::from_str(&text).unwrap();
    assert_eq!(
        collection.first.as_ref().map(|page| page.items.len()),
        Some(43)
    );
    assert_eq!(serde_json::to_value(&collection).unwrap(), original);
}

#[test]
fn every_example_imports_without_problems() {
    for n in 1..=43 {
        let imported = import(&read(&format!("anno{n}.json"))).unwrap();
        assert_eq!(imported.annotations.len(), 1, "anno{n}.json");
        assert!(
            imported.problems.is_empty(),
            "anno{n}.json: {:?}",
            imported.problems
        );
    }
    let imported = import(&read("collection1.json")).unwrap();
    assert_eq!(imported.annotations.len(), 43);
    assert!(imported.problems.is_empty(), "{:?}", imported.problems);
}

// ------------------------------------------------------ read, not just kept

#[test]
fn a_quote_selector_without_a_resource_type_is_read() {
    // Example 23 leaves out `"type": "SpecificResource"`, as most of the REC's
    // examples do; `source` says what the object is.
    let anno = example(23);
    let target = anno.specific_targets().next().expect("a specific resource");
    let quote = target.quote().expect("a TextQuoteSelector");
    assert_eq!(quote.exact, "anotation");
    assert_eq!(quote.prefix.as_deref(), Some("this is an "));
    assert_eq!(quote.suffix.as_deref(), Some(" that has some"));
}

#[test]
fn a_position_selector_is_read() {
    let anno = example(24);
    let position = anno.specific_targets().next().and_then(|t| t.position());
    assert_eq!(position.map(|p| (p.start, p.end)), Some((412, 795)));
}

#[test]
fn a_time_state_is_read() {
    let anno = example(31);
    let target = anno.specific_targets().next().unwrap();
    assert_eq!(
        target.source_dates().collect::<Vec<_>>(),
        vec!["2015-07-20T13:30:00Z"]
    );
    // `cached` is not something this tool uses, and is carried along.
    let Some(html_annotator::OneOrMany::One(State::Time(state))) = &target.state else {
        panic!("expected one TimeState, got {:?}", target.state);
    };
    assert_eq!(state.extra["cached"], "http://archive.example.org/copy1");
}

#[test]
fn a_textual_body_is_a_comment_and_a_tag_is_not() {
    assert_eq!(example(7).comment(), Some("Comment text"));
    // `bodyValue` is the REC's shorthand for the same thing.
    assert_eq!(example(6).comment(), Some("Comment text"));
    // Example 15's bodies have purposes `tagging` and `describing`.
    assert_eq!(example(15).comment(), None);
}

#[test]
fn creator_names_are_read() {
    assert_eq!(example(12).creator_name(), Some("My Pseudonym"));
    // A creator given only by IRI has no name to show.
    assert_eq!(example(11).creator_name(), None);
}

#[test]
fn what_is_not_used_is_kept_whole() {
    // A selector given by IRI (19) is not anchored by, and stays as it
    // arrived.
    let anno = example(19);
    let target = anno.specific_targets().next().unwrap();
    assert!(target.selectors().all(|s| matches!(s, Selector::Other(_))));
    assert_eq!(anno.about(), About::Other);
    // Nor is a fragment of the page's IRI, refined by a quote (29): read as
    // a fragment selector, its refinement carried along.
    let anno = example(29);
    match anno.specific_targets().next().unwrap().selectors().next() {
        Some(Selector::Fragment(fragment)) => {
            assert_eq!(fragment.value, "para5");
            assert_eq!(fragment.region(), None);
            assert_eq!(fragment.extra["refinedBy"]["exact"], "Selected Text");
        }
        other => panic!("anno29.json: {other:?}"),
    }
    assert_eq!(anno.about(), About::Other);
    // A CSS selector (21) selects an element, which this tool comments on.
    let anno = example(21);
    match anno.specific_targets().next().unwrap().selectors().next() {
        Some(Selector::Css(css)) => assert_eq!(css.value, "#elemid > .elemclass + p"),
        other => panic!("anno21.json: {other:?}"),
    }
    assert_eq!(anno.about(), About::Element("#elemid > .elemclass + p"));
    // A target given by IRI alone is the whole document.
    assert_eq!(example(1).about(), About::Document);
    // A Choice body is not a textual body.
    let anno = example(10);
    assert!(matches!(
        anno.body.as_ref().and_then(|b| b.first()),
        Some(Body::Other(_))
    ));
    // A target given by IRI is not a specific resource.
    assert!(matches!(example(1).target.first(), Some(Target::Other(_))));
}
