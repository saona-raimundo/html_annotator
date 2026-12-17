//! Every file this crate writes, against the W3C's own conformance tests.
//!
//! The Web Annotation Working Group wrote the tests for the data model as
//! JSON Schemas, one per requirement, grouped by `.test` files into the MUSTs
//! and the optional features (`tests/w3c/annotation-tests`, unmodified). Here
//! the annotations and collections this crate makes, made the way the app
//! makes them, are validated against all of them:
//!
//! * every MUST holds, for annotations, collections and pages;
//! * every optional feature the specification says this tool implements
//!   (creator, created, generator, a TextualBody, a specific resource with a
//!   TimeState and both selectors…) is found, by name;
//! * a reply's motivation and its text's purpose are among those the model
//!   lists;
//! * comments and replies are in Markdown, `text/markdown`, a media type
//!   the suite recognises;
//! * the replies the export for an LLM asks a model to fill in meet every
//!   MUST once filled, as software's, in Markdown, and come back as replies;
//! * the questions put to models in `tests/llm`, written as the app writes
//!   annotations, meet every MUST too, and the answers real models gave
//!   meet them and come back as replies, each under the thread it was asked
//!   for;
//! * and, to check the harness rather than the crate, every example of the
//!   Recommendation passes every MUST too.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use html_annotator::{
    Agent, Anchoring, Annotation, Colour, Method, Outline, Placed, Projection, Region, Span,
    SpecificResource, export, import, llm, merge, select, timestamp,
};

fn suite() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/w3c/annotation-tests")
}

fn read(path: &Path) -> Value {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{} is not JSON: {e}", path.display()))
}

/// Serves `definitions/*.json` by the names the assertions refer to them by,
/// `annotations.json#/definitions/…`: the suite's own harness resolves them
/// the same way, side by side.
struct Definitions(Vec<(String, Value)>);

impl jsonschema::Retrieve for Definitions {
    fn retrieve(
        &self,
        uri: &jsonschema::Uri<String>,
    ) -> Result<Value, Box<dyn std::error::Error + Send + Sync>> {
        let name = uri.path().as_str().rsplit('/').next().unwrap_or_default();
        self.0
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, definition)| definition.clone())
            .ok_or_else(|| format!("no definition for {uri}").into())
    }
}

/// One requirement: its schema, compiled, and what it says about itself.
struct Assertion {
    name: String,
    kind: String,
    expected_valid: bool,
    validator: jsonschema::Validator,
}

impl Assertion {
    fn holds(&self, instance: &Value) -> bool {
        self.validator.is_valid(instance) == self.expected_valid
    }
}

/// The assertions of one `.test` file, `annotations/annotationMusts.test`
/// for instance, with the definitions they refer to registered under the
/// names they use for them.
fn assertions(test: &str) -> Vec<Assertion> {
    let root = suite();
    let definitions = definitions();
    read(&root.join(test))["assertions"]
        .as_array()
        .unwrap_or_else(|| panic!("{test} lists no assertions"))
        .iter()
        .map(|path| {
            let path = path.as_str().expect("assertions are paths");
            let schema = read(&root.join(path));
            let validator = jsonschema::options()
                .with_draft(jsonschema::Draft::Draft4)
                .should_validate_formats(true)
                .with_retriever(Definitions(definitions.clone()))
                .build(&schema)
                .unwrap_or_else(|e| panic!("{path} does not compile: {e}"));
            Assertion {
                name: path
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .trim_end_matches(".json")
                    .to_string(),
                kind: schema["assertionType"]
                    .as_str()
                    .unwrap_or("must")
                    .to_string(),
                expected_valid: schema["expectedResult"].as_str() != Some("invalid"),
                validator,
            }
        })
        .collect()
}

/// The suite's definitions, `definitions/*.json`, by file name.
fn definitions() -> Vec<(String, Value)> {
    std::fs::read_dir(suite().join("definitions"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .map(|path| {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            (name, read(&path))
        })
        .collect()
}

/// One of the suite's definitions of a specific resource's parts,
/// `specificResource.json#/definitions/{name}`, compiled on its own.
fn definition(name: &str) -> jsonschema::Validator {
    definition_in("specificResource.json", name)
}

/// One of the suite's definitions, `{file}#/definitions/{name}`, compiled on
/// its own.
fn definition_in(file: &str, name: &str) -> jsonschema::Validator {
    let schema = serde_json::json!({
        "id": "definition.json",
        "$ref": format!("{file}#/definitions/{name}")
    });
    jsonschema::options()
        .with_draft(jsonschema::Draft::Draft4)
        .should_validate_formats(true)
        .with_retriever(Definitions(definitions()))
        .build(&schema)
        .unwrap_or_else(|e| panic!("{name} does not compile: {e}"))
}

/// Names of the assertions in `test` of `kind` that `instance` fails.
fn failing(test: &[Assertion], kind: &str, instance: &Value) -> Vec<String> {
    test.iter()
        .filter(|a| a.kind == kind && !a.holds(instance))
        .map(|a| a.name.clone())
        .collect()
}

fn holding(test: &[Assertion], instance: &Value) -> Vec<String> {
    test.iter()
        .filter(|a| a.kind != "must" && a.holds(instance))
        .map(|a| a.name.clone())
        .collect()
}

// --------------------------------------------------------------- our files

const SOURCE: &str = "ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk";

/// Annotations made as the app makes them: a comment by a named reader
/// with an ORCID iD, later edited; an anonymous highlight in aqua; a comment
/// by a reader with only the id made for their browser, in a hue of their
/// own. Each has both selectors and a TimeState.
fn ours() -> Vec<Annotation> {
    let projection = Projection::new(
        "Under assumption A2, the value converges at rate O(1/n). This follows from the bias.",
    );
    let target = |start: usize, end: usize| {
        select(&projection, Span::new(start, end))
            .unwrap()
            .into_target(SOURCE.to_string(), timestamp(1_791_655_200_000))
    };
    let created = timestamp(1_791_727_331_000).unwrap();
    let mut commented = Annotation::new(
        "urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21".to_string(),
        created.clone(),
        Some(Agent::person(
            "https://orcid.org/0000-0002-1825-0097".to_string(),
            "Rai".to_string(),
        )),
        target(21, 55),
        "Is this bound tight?",
    );
    commented.set_comment(
        "Is this bound tight? The example in §3 suggests otherwise.",
        timestamp(1_791_727_540_000).unwrap(),
    );
    let highlight = Annotation::new(
        "urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37".to_string(),
        created.clone(),
        None,
        target(57, 84),
        "",
    )
    .with_colour(Colour::AQUA);
    let browser = Annotation::new(
        "urn:uuid:9a8b7c6d-5e4f-4a3b-8c2d-1e0f9a8b7c6d".to_string(),
        created,
        Some(Agent::person(
            "urn:uuid:3e1f2d4c-5b6a-4789-8a0b-1c2d3e4f5a6b".to_string(),
            "Renée".to_string(),
        )),
        target(0, 19),
        "Which assumption?",
    )
    .with_colour(Colour::from_hue(217));
    vec![commented, highlight, browser]
}

fn collection() -> Value {
    serde_json::to_value(export(
        &ours(),
        "urn:uuid:a3e1c0de-0000-4000-8000-000000000001".to_string(),
        "urn:uuid:5c7d0000-0000-4000-8000-000000000002".to_string(),
        Some("Annotations on «Document title»".to_string()),
    ))
    .unwrap()
}

#[test]
fn our_annotations_meet_every_must() {
    let musts = assertions("annotations/annotationMusts.test");
    assert_eq!(musts.len(), 54);
    for annotation in ours() {
        let value = serde_json::to_value(&annotation).unwrap();
        assert_eq!(
            failing(&musts, "must", &value),
            Vec::<String>::new(),
            "{}",
            annotation.id
        );
    }
}

#[test]
fn our_collection_and_its_page_meet_every_must() {
    let collection = collection();
    let musts = assertions("collections/collectionMusts.test");
    assert_eq!(failing(&musts, "must", &collection), Vec::<String>::new());

    // The page is embedded, and takes the collection's context; validated on
    // its own, it is given that context, as a server would serve it.
    let mut page = collection["first"].clone();
    page["@context"] = collection["@context"].clone();
    let musts = assertions("collections/pages/pageMusts.test");
    assert_eq!(failing(&musts, "must", &page), Vec::<String>::new());
}

#[test]
fn the_optional_features_the_specification_promises_are_there() {
    // The edited comment by a named reader carries everything.
    let value = serde_json::to_value(&ours()[0]).unwrap();
    let mut found: Vec<String> = Vec::new();
    for test in [
        "annotations/annotationOptionals.test",
        "annotations/annotationsAgentOptionals.test",
    ] {
        found.extend(holding(&assertions(test), &value));
    }
    for promised in [
        // The specification, *Data model*: creator, created and modified,
        // generator, motivation.
        "3.3.1-annotationCreatedImplemented",
        "3.3.1-annotationModifiedImplemented",
        "3.3.1-annotationCreatorImplemented",
        "3.3.1-annotationGeneratorImplemented",
        "3.3.5-annotationMotivationImplemented",
        // An Agent SHOULD have an IRI, a type and a name.
        "3.3.2-annotationCreatorAgentIdImplemented",
        "3.3.2-annotationCreatorAgentTypeImplemented",
        "3.3.2-annotationCreatorAgentNameImplemented",
        "3.3.2-annotationGeneratorAgentTypeImplemented",
        "3.3.2-annotationGeneratorAgentNameImplemented",
        // The body: a TextualBody in a format, with a purpose, repeating its
        // creator and created.
        "3.2.4-bodyETBTypeTextualBody",
        "3.2.1-bodyFormat",
        "3.3.5-bodyPurpose",
        "3.3.1-bodyCreator",
        "3.3.1-bodyCreated",
        // A SpecificResource with a TimeState and both text selectors, the
        // quote with prefix and suffix.
        "4-targSpecificResource",
        "4.2-selectorFound",
        "4.2.4-textQuoteSelector",
        "4.2.4-prefix",
        "4.2.4-suffix",
        "4.2.5-textPositionSelector",
        "4.3-stateFound",
        "4.3.1-timeState",
    ] {
        assert!(
            found.iter().any(|name| name == promised),
            "{promised} is not met; met are {found:?}"
        );
    }
}

#[test]
fn a_colour_is_the_recommendation_s_styles() {
    // The highlight in aqua and the comment in a hue of its own: a
    // stylesheet of the annotation's, and a class on the target.
    for annotation in &ours()[1..] {
        let value = serde_json::to_value(annotation).unwrap();
        let found = holding(&assertions("annotations/annotationOptionals.test"), &value);
        for promised in ["4.4-annotationStylesheetImplemented", "4.4-styleClass"] {
            assert!(
                found.iter().any(|name| name == promised),
                "{promised} is not met by {}; met are {found:?}",
                annotation.id
            );
        }
    }
}

/// A comment on a figure and a note on the whole document, as the app makes
/// them: a CSS selector, and a target that selects nothing.
fn not_on_text() -> Vec<Annotation> {
    let created = timestamp(1_791_727_331_000).unwrap();
    let modified = timestamp(1_791_655_200_000);
    vec![
        Annotation::new(
            "urn:uuid:4b1f2c3d-5e6f-4a7b-8c9d-0e1f2a3b4c5d".to_string(),
            created.clone(),
            Some(Agent::person(
                "https://orcid.org/0000-0002-1825-0097".to_string(),
                "Rai".to_string(),
            )),
            SpecificResource::element(
                SOURCE.to_string(),
                modified.clone(),
                "#fig-convergence".to_string(),
            ),
            "Would a log scale show the rate better?",
        ),
        Annotation::new(
            "urn:uuid:5c2a3b4d-6e7f-4a8b-9c0d-1e2f3a4b5c6d".to_string(),
            created.clone(),
            None,
            SpecificResource::whole(SOURCE.to_string(), modified.clone()),
            "Clear overall.",
        ),
        Annotation::new(
            "urn:uuid:6d3b4c5e-7f8a-4b9c-8d1e-2f3a4b5c6d7e".to_string(),
            created,
            None,
            SpecificResource::region(
                SOURCE.to_string(),
                modified,
                "#fig-convergence > figure:nth-of-type(1) > div:nth-of-type(1) > img:nth-of-type(1)"
                    .to_string(),
                Region::new(70, 55, 20, 30).unwrap(),
            ),
            "This point sits above the line.",
        ),
    ]
}

#[test]
fn an_element_and_the_whole_document_meet_every_must() {
    let musts = assertions("annotations/annotationMusts.test");
    for annotation in not_on_text() {
        let value = serde_json::to_value(&annotation).unwrap();
        assert_eq!(
            failing(&musts, "must", &value),
            Vec::<String>::new(),
            "{}",
            annotation.id
        );
    }
    // The figure, by a CSS selector the suite recognises as one.
    let value = serde_json::to_value(&not_on_text()[0]).unwrap();
    let found = holding(&assertions("annotations/annotationOptionals.test"), &value);
    assert!(
        found.iter().any(|name| name == "4.2.2-cssSelector"),
        "met are {found:?}"
    );
}

#[test]
fn a_region_is_a_css_selector_refined_by_a_media_fragment_the_suite_recognises() {
    let region = serde_json::to_value(&not_on_text()[2]).unwrap();
    let selector = &region["target"]["selector"];
    let found = holding(&assertions("annotations/annotationOptionals.test"), &region);
    assert!(
        found.iter().any(|name| name == "4.2.2-cssSelector"),
        "met are {found:?}"
    );
    // The suite's `4.3.3-refinedBy` holds for any target with a selector or
    // a state, so it says nothing here: its detection names the definition
    // it means by a key with a space, `"$ref "`, which is no reference, and
    // that definition puts `required` beside a `$ref`, which draft 4
    // ignores. So the refinement is checked against the definitions of the
    // parts themselves. A selector of the model refines the image's (§4.2.9):
    let css = &selector[0];
    let refined = definition("refinedByDefined");
    assert!(refined.is_valid(css), "{css}");
    // a fragment selector, which says what it conforms to, as §4.2.1 says
    // it SHOULD: Media Fragments.
    let fragment = &css["refinedBy"];
    assert!(
        definition("fragmentSelectorDetected").is_valid(fragment),
        "{fragment}"
    );
    let conforms = definition("conformsToPropertyFound");
    assert!(conforms.is_valid(fragment), "{fragment}");
    assert_eq!(fragment["conformsTo"], "http://www.w3.org/TR/media-frags/");
    assert_eq!(fragment["value"], "xywh=percent:70,55,20,30");
    // Neither holds of what is not so: the checks mean something.
    let mut broken = css.clone();
    broken["refinedBy"] = serde_json::json!({"type": "Nonsense", "value": "x"});
    assert!(!refined.is_valid(&broken));
    let mut broken = fragment.clone();
    broken.as_object_mut().unwrap().remove("conformsTo");
    assert!(!conforms.is_valid(&broken));
}

/// A reply to the edited comment of [`ours`], as the app makes one.
fn reply() -> Annotation {
    Annotation::reply(
        "urn:uuid:7e4c5d6f-8a9b-4c0d-9e1f-3a4b5c6d7e8f".to_string(),
        timestamp(1_791_730_000_000).unwrap(),
        Some(Agent::person(
            "urn:uuid:3e1f2d4c-5b6a-4789-8a0b-1c2d3e4f5a6b".to_string(),
            "Renée".to_string(),
        )),
        &ours()[0].id,
        "It is: the example in §3 has a constant factor.",
    )
    .unwrap()
}

#[test]
fn a_reply_meets_every_must_and_replies_in_the_suite_s_terms() {
    let value = serde_json::to_value(reply()).unwrap();
    let musts = assertions("annotations/annotationMusts.test");
    assert_eq!(failing(&musts, "must", &value), Vec::<String>::new());
    // The comment answered, by its IRI.
    assert_eq!(value["target"], serde_json::json!(ours()[0].id));
    let mut found: Vec<String> = Vec::new();
    for test in [
        "annotations/annotationOptionals.test",
        "annotations/annotationsAgentOptionals.test",
    ] {
        found.extend(holding(&assertions(test), &value));
    }
    for promised in [
        "3.3.1-annotationCreatedImplemented",
        "3.3.1-annotationCreatorImplemented",
        "3.3.1-annotationGeneratorImplemented",
        "3.3.5-annotationMotivationImplemented",
        "3.2.4-bodyETBTypeTextualBody",
        "3.2.1-bodyFormat",
        "3.3.5-bodyPurpose",
        "3.3.1-bodyCreator",
        "3.3.1-bodyCreated",
    ] {
        assert!(
            found.iter().any(|name| name == promised),
            "{promised} is not met; met are {found:?}"
        );
    }
    // `replying` is one of the motivations the model lists (§3.3.5), for the
    // annotation and, as its purpose, for its text; and the checks mean
    // something, since a word it does not list fails them.
    let motivation = definition_in("annotations.json", "motivationRecognizedIfPresent");
    let purpose = definition_in("otherProperties.json", "purposeRecognizedIfPresent");
    assert_eq!(value["motivation"], "replying");
    assert_eq!(value["body"]["purpose"], "replying");
    assert!(motivation.is_valid(&value));
    assert!(purpose.is_valid(&value["body"]));
    let mut broken = value.clone();
    broken["motivation"] = serde_json::json!("answering");
    broken["body"]["purpose"] = serde_json::json!("answering");
    assert!(!motivation.is_valid(&broken));
    assert!(!purpose.is_valid(&broken["body"]));
}

#[test]
fn comments_and_replies_are_markdown_in_a_format_the_suite_recognises() {
    // `format` SHOULD be a media type (§3.2.1), and `text/markdown` is one
    // (RFC 7763). The suite's check means something: a format without its
    // top-level type fails it.
    let format = definition_in("bodyTarget.json", "formatValidIfPresent");
    let comment = serde_json::to_value(&ours()[0]).unwrap();
    let reply = serde_json::to_value(reply()).unwrap();
    for body in [&comment["body"], &reply["body"]] {
        assert_eq!(body["format"], "text/markdown");
        assert!(format.is_valid(body));
        let mut broken = body.clone();
        broken["format"] = serde_json::json!("markdown");
        assert!(!format.is_valid(&broken));
    }
}

/// The replies the export for an LLM asks for, on the comments of
/// [`ours`], filled in as a model fills them in.
fn filled_in() -> Value {
    let annotations = ours();
    let projection = Projection::new(
        "Under assumption A2, the value converges at rate O(1/n). This follows from the bias.",
    );
    let placed: Vec<Placed> = [(0, Span::new(21, 55)), (2, Span::new(0, 19))]
        .into_iter()
        .map(|(i, span)| Placed {
            annotation: &annotations[i],
            anchoring: Anchoring::Anchored {
                spans: vec![span],
                method: Method::Quote,
            },
            heading: None,
            on_this_document: true,
            replies: Vec::new(),
        })
        .collect();
    let mut ids = [
        "urn:uuid:5d2e1f0a-9b8c-4d7e-a6f5-0e1d2c3b4a59",
        "urn:uuid:c4b3a291-8f7e-4d6c-b5a4-93827160f5e4",
    ]
    .into_iter();
    let export = llm::render(
        &placed,
        &projection,
        &Outline::default(),
        "A report",
        llm::INSTRUCTIONS,
        &timestamp(1_791_730_000_000).unwrap(),
        || ids.next().unwrap().to_string(),
    );
    let start = export.text.rfind("```json\n").unwrap();
    let mut replies: Value = serde_json::from_str(llm::unfence(&export.text[start..])).unwrap();
    replies[0]["body"]["value"] =
        serde_json::json!("It is tight: the variance is $\\frac{p(1-p)}{n}$.");
    replies[1]["body"]["value"] = serde_json::json!("**A2**, that every letter is likely.");
    replies
}

#[test]
fn the_replies_an_llm_fills_in_meet_every_must_and_come_back_as_replies() {
    let replies = filled_in();
    let replies = replies.as_array().unwrap();
    assert_eq!(replies.len(), 2);
    let musts = assertions("annotations/annotationMusts.test");
    let optionals: Vec<Assertion> = [
        "annotations/annotationOptionals.test",
        "annotations/annotationsAgentOptionals.test",
    ]
    .iter()
    .flat_map(|test| assertions(test))
    .collect();
    let motivation = definition_in("annotations.json", "motivationRecognizedIfPresent");
    let purpose = definition_in("otherProperties.json", "purposeRecognizedIfPresent");
    for reply in replies {
        assert_eq!(failing(&musts, "must", reply), Vec::<String>::new());
        let found = holding(&optionals, reply);
        for promised in [
            "3.3.1-annotationCreatedImplemented",
            "3.3.1-annotationCreatorImplemented",
            "3.3.2-annotationCreatorAgentTypeImplemented",
            "3.3.2-annotationCreatorAgentNameImplemented",
            "3.3.5-annotationMotivationImplemented",
            "3.2.4-bodyETBTypeTextualBody",
            "3.2.1-bodyFormat",
            "3.3.5-bodyPurpose",
        ] {
            assert!(
                found.iter().any(|name| name == promised),
                "{promised} is not met; met are {found:?}"
            );
        }
        assert!(motivation.is_valid(reply));
        assert!(purpose.is_valid(&reply["body"]));
        // By software (§3.3.2), in Markdown (RFC 7763), whose TeX is intact.
        assert_eq!(reply["creator"]["type"], "Software");
        assert_eq!(reply["body"]["format"], "text/markdown");
    }

    let mut annotations = ours();
    let imported = import(&Value::Array(replies.clone()).to_string()).unwrap();
    assert!(imported.problems.is_empty(), "{:?}", imported.problems);
    let merged = merge(&mut annotations, imported.annotations);
    assert_eq!(merged.added, 2);
    let answered: Vec<Option<&str>> = annotations[3..]
        .iter()
        .map(Annotation::replies_to)
        .collect();
    assert_eq!(
        answered,
        [Some(ours()[0].id.as_str()), Some(ours()[2].id.as_str())]
    );
    assert_eq!(
        annotations[3].comment(),
        Some("It is tight: the variance is $\\frac{p(1-p)}{n}$.")
    );
    assert!(!llm::mangled(annotations[3].comment().unwrap()));
}

#[test]
fn the_questions_for_an_llm_meet_every_must_and_import_whole() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/llm/questions.jsonld");
    let text = std::fs::read_to_string(path).unwrap();
    let collection: Value = serde_json::from_str(&text).unwrap();
    let musts = assertions("collections/collectionMusts.test");
    assert_eq!(failing(&musts, "must", &collection), Vec::<String>::new());
    let mut page = collection["first"].clone();
    page["@context"] = collection["@context"].clone();
    let musts = assertions("collections/pages/pageMusts.test");
    assert_eq!(failing(&musts, "must", &page), Vec::<String>::new());

    // Each annotation in the page, given the collection's context.
    let musts = assertions("annotations/annotationMusts.test");
    let items = collection["first"]["items"].as_array().unwrap();
    for item in items {
        let mut annotation = item.clone();
        annotation["@context"] = collection["@context"].clone();
        assert_eq!(
            failing(&musts, "must", &annotation),
            Vec::<String>::new(),
            "{}",
            item["id"]
        );
    }

    // Imported, every reply answers a question in the file.
    let imported = import(&text).unwrap();
    assert_eq!(imported.annotations.len(), items.len());
    let questions: Vec<&str> = imported
        .annotations
        .iter()
        .filter(|annotation| annotation.replies_to().is_none())
        .map(|annotation| annotation.id.as_str())
        .collect();
    assert_eq!(questions.len(), 10);
    for annotation in &imported.annotations {
        if let Some(to) = annotation.replies_to() {
            assert!(questions.contains(&to), "{} answers {to}", annotation.id);
        }
    }
}

/// What a model's answer in `tests/llm/answers` makes of the questions it
/// was given: replies new, refused, left out as blank, and holding TeX that
/// JSON escapes took.
struct Outcome {
    added: usize,
    refused: usize,
    empty: usize,
    mangled: usize,
}

/// Each answer kept, and what it is to come to.
const ANSWERS: [(&str, Outcome); 1] = [(
    "haiku-4.5-low.md",
    Outcome {
        added: 9,
        refused: 0,
        empty: 0,
        mangled: 0,
    },
)];

#[test]
fn the_answers_of_real_models_come_back_as_replies() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/llm");
    let read = |path: PathBuf| std::fs::read_to_string(path).unwrap();
    let questions = import(&read(dir.join("questions.jsonld")))
        .unwrap()
        .annotations;
    // The replies the export asks for: their ids and targets.
    let export = read(dir.join("quarto-1.8.27.llm.md"));
    let start = export.rfind("```json\n").unwrap() + "```json\n".len();
    let end = start + export[start..].find("\n```").unwrap();
    let asked: Value = serde_json::from_str(&export[start..end]).unwrap();
    let asked: BTreeMap<&str, &str> = asked
        .as_array()
        .unwrap()
        .iter()
        .map(|reply| {
            (
                reply["id"].as_str().unwrap(),
                reply["target"].as_str().unwrap(),
            )
        })
        .collect();

    // Every answer kept is one this test knows what to expect of. A model's
    // thinking, kept beside its answer, is not one.
    let mut kept: Vec<String> = std::fs::read_dir(dir.join("answers"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.ends_with(".md"))
        .collect();
    kept.sort();
    let mut known: Vec<&str> = ANSWERS.iter().map(|(file, _)| *file).collect();
    known.sort();
    assert_eq!(kept, known);

    let musts = assertions("annotations/annotationMusts.test");
    for (file, expected) in &ANSWERS {
        let answer = read(dir.join("answers").join(file));
        let json = llm::unfence(&answer);
        let replies: Value = serde_json::from_str(json).unwrap();
        for reply in replies.as_array().unwrap() {
            assert_eq!(
                failing(&musts, "must", reply),
                Vec::<String>::new(),
                "{file}: {}",
                reply["id"]
            );
        }
        let imported = import(json).unwrap().annotations;
        let mangled = imported
            .iter()
            .filter(|reply| reply.comment().is_some_and(llm::mangled))
            .count();
        let mut annotations = questions.clone();
        let merged = merge(&mut annotations, imported);
        assert_eq!(
            (merged.added, merged.refused, merged.empty, mangled),
            (
                expected.added,
                expected.refused,
                expected.empty,
                expected.mangled
            ),
            "{file}: new, refused, blank and mangled"
        );
        // The questions are as they were, and each reply asked for is under
        // the thread it was asked for.
        for question in &questions {
            let now = annotations.iter().find(|a| a.id == question.id);
            assert_eq!(now, Some(question), "{file}");
        }
        for reply in &annotations[questions.len()..] {
            assert_eq!(
                asked.get(reply.id.as_str()).copied(),
                reply.replies_to(),
                "{file}: {}",
                reply.id
            );
        }
    }
}

#[test]
fn the_harness_passes_the_recommendation_s_own_examples() {
    // If these failed, the harness would be wrong, not the examples: they
    // come from the same working group as the schemas. All but three pass.
    // Examples 39 to 41 target a Composite, a List and Independents, names
    // the Recommendation settled on after the suite was written: its
    // definitions still know only "Choice" (`definitions/choiceSet.json`).
    // The gap is the suite's, and pinned here so that any other failure
    // still shows.
    let musts = assertions("annotations/annotationMusts.test");
    let mut failures: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for n in 1..=43 {
        let example = read(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("tests/w3c/anno{n}.json")),
        );
        let failed = failing(&musts, "must", &example);
        if !failed.is_empty() {
            failures.insert(format!("anno{n}"), failed);
        }
    }
    let gap = vec!["3.2-targetObjectsRecognized".to_string()];
    let expected: BTreeMap<String, Vec<String>> = ["anno39", "anno40", "anno41"]
        .into_iter()
        .map(|name| (name.to_string(), gap.clone()))
        .collect();
    assert_eq!(failures, expected);
}

#[test]
fn a_must_that_is_broken_is_caught() {
    // The negative control: without its @context, an annotation fails the
    // MUST that asks for one, so a pass above means something.
    let musts = assertions("annotations/annotationMusts.test");
    let mut value = serde_json::to_value(&ours()[1]).unwrap();
    value.as_object_mut().unwrap().remove("@context");
    assert_eq!(
        failing(&musts, "must", &value),
        vec!["3.1-annotationContextValidated".to_string()]
    );
}
