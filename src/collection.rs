//! The export file, and reading what other tools write.
//!
//! Export is one `AnnotationCollection` with every annotation on a single
//! embedded `AnnotationPage`. Import is more forgiving, since files arrive from
//! collaborators and other tools: a single annotation, an array of them, a
//! collection, or a page. An item that cannot be read is reported and the rest
//! are still imported, because one malformed annotation is no reason to lose a
//! collaborator's other forty.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::model::{Annotation, CONTEXT, type_name};

/// The media type the REC gives for annotation documents, for downloads.
pub const MEDIA_TYPE: &str = "application/ld+json;profile=\"http://www.w3.org/ns/anno.jsonld\"";

type_name!(AnnotationCollectionType = "AnnotationCollection");
type_name!(AnnotationPageType = "AnnotationPage");

/// An ordered collection of annotations: the export file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnotationCollection {
    #[serde(rename = "@context", default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,
    pub id: String,
    #[serde(rename = "type")]
    kind: AnnotationCollectionType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<AnnotationPage>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One page of a collection.
///
/// The REC requires the page to have an `id` of its own, which the
/// specification's first draft left out.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnnotationPage {
    #[serde(rename = "@context", default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,
    pub id: String,
    #[serde(rename = "type")]
    kind: AnnotationPageType,
    #[serde(rename = "partOf", default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<Value>,
    #[serde(
        rename = "startIndex",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub start_index: Option<u64>,
    pub items: Vec<Annotation>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// `annotations` as one collection on one page, in the order given.
///
/// The collection carries the `@context`, so an item whose context is just
/// the annotation context drops its own, as in the REC's examples of pages.
/// An item with a richer context, naming further vocabularies, keeps it.
///
/// The two ids come from the caller, for the same reason as an annotation's:
/// minting a UUID is the platform's business. An empty collection has no
/// pages, since the REC says a page has at least one item.
///
/// The page's `partOf` describes the collection, `{id, label, total}`, as in
/// the REC's example of a page, rather than naming it by IRI alone as the
/// specification's example does. Both are valid, but the W3C's conformance
/// tests read `partOf` as an object and fail seven MUSTs on a bare IRI
/// (`tests/schemas.rs`), and a page served on its own is better off saying
/// what it belongs to.
pub fn export(
    annotations: &[Annotation],
    collection_id: String,
    page_id: String,
    label: Option<String>,
) -> AnnotationCollection {
    let plain = Value::String(CONTEXT.to_string());
    let items: Vec<Annotation> = annotations
        .iter()
        .cloned()
        .map(|mut a| {
            if a.context.as_ref() == Some(&plain) {
                a.context = None;
            }
            a
        })
        .collect();
    let total = items.len() as u64;
    let mut part_of = Map::new();
    part_of.insert("id".to_string(), Value::String(collection_id.clone()));
    if let Some(label) = &label {
        part_of.insert("label".to_string(), Value::String(label.clone()));
    }
    part_of.insert("total".to_string(), Value::from(total));
    let first = (!items.is_empty()).then(|| AnnotationPage {
        context: None,
        id: page_id,
        kind: AnnotationPageType,
        part_of: Some(Value::Object(part_of)),
        start_index: Some(0),
        items,
        extra: Map::new(),
    });

    AnnotationCollection {
        context: Some(plain),
        id: collection_id,
        kind: AnnotationCollectionType,
        label,
        total: Some(total),
        last: first.as_ref().map(|page| page.id.clone()),
        first,
        extra: Map::new(),
    }
}

/// What an import found.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Imported {
    pub annotations: Vec<Annotation>,
    /// What could not be read, and where.
    pub problems: Vec<Problem>,
}

/// One part of an imported file that could not be read.
#[derive(Clone, Debug, PartialEq)]
pub struct Problem {
    /// A JSON Pointer to it, such as `/first/items/3`.
    pub at: String,
    pub kind: ProblemKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProblemKind {
    /// An item given by its IRI rather than embedded. Fetching it would be a
    /// network request, and this tool makes none.
    Reference(String),
    /// A page given by its IRI rather than embedded, for the same reason.
    PageReference(String),
    /// An item whose types do not include `Annotation`.
    NotAnnotation,
    /// An annotation this model cannot read, with the reason.
    Unreadable(String),
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let at = if self.at.is_empty() { "/" } else { &self.at };
        match &self.kind {
            ProblemKind::Reference(iri) => {
                write!(f, "{at}: {iri} is a reference, not an embedded annotation")
            }
            ProblemKind::PageReference(iri) => {
                write!(
                    f,
                    "{at}: page {iri} is a reference, not embedded in the file"
                )
            }
            ProblemKind::NotAnnotation => write!(f, "{at}: not an annotation"),
            ProblemKind::Unreadable(reason) => write!(f, "{at}: {reason}"),
        }
    }
}

/// Why nothing at all could be imported.
#[derive(Debug)]
pub enum ImportError {
    /// The file is not JSON.
    Json(serde_json::Error),
    /// The file is JSON, but not an annotation, an array, a collection or a
    /// page.
    NotAnnotations,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Json(e) => write!(f, "not a JSON file: {e}"),
            ImportError::NotAnnotations => f.write_str(
                "not an annotation, an array of annotations, an AnnotationCollection or an AnnotationPage",
            ),
        }
    }
}

impl std::error::Error for ImportError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ImportError::Json(e) => Some(e),
            ImportError::NotAnnotations => None,
        }
    }
}

/// Read the annotations in `json`: one annotation, an array of them, an
/// `AnnotationCollection` or an `AnnotationPage`.
///
/// Pages are followed as long as they are embedded; a page given only by IRI
/// is reported, not fetched.
pub fn import(json: &str) -> Result<Imported, ImportError> {
    let value: Value = serde_json::from_str(json).map_err(ImportError::Json)?;
    let mut imported = Imported::default();
    match &value {
        Value::Array(items) => imported.items(items, ""),
        Value::Object(object) if has_type(object, "Annotation") => {
            imported.item(&value, String::new())
        }
        Value::Object(object) if has_type(object, "AnnotationCollection") => {
            match object.get("first") {
                Some(Value::Object(page)) => imported.pages(page, "/first".to_string()),
                Some(Value::String(iri)) => {
                    imported.problem("/first", ProblemKind::PageReference(iri.clone()))
                }
                Some(other) => imported.problem(
                    "/first",
                    ProblemKind::Unreadable(format!("expected a page, found {other}")),
                ),
                None => {}
            }
        }
        Value::Object(object) if has_type(object, "AnnotationPage") => {
            imported.pages(object, String::new())
        }
        _ => return Err(ImportError::NotAnnotations),
    }
    Ok(imported)
}

impl Imported {
    /// A page and every embedded page after it.
    fn pages(&mut self, mut page: &Map<String, Value>, mut at: String) {
        loop {
            match page.get("items") {
                Some(Value::Array(items)) => self.items(items, &format!("{at}/items")),
                _ => self.problem(
                    &at,
                    ProblemKind::Unreadable("a page without items".to_string()),
                ),
            }
            match page.get("next") {
                Some(Value::Object(next)) => {
                    page = next;
                    at.push_str("/next");
                }
                Some(Value::String(iri)) => {
                    self.problem(
                        &format!("{at}/next"),
                        ProblemKind::PageReference(iri.clone()),
                    );
                    return;
                }
                _ => return,
            }
        }
    }

    fn items(&mut self, items: &[Value], at: &str) {
        for (i, item) in items.iter().enumerate() {
            self.item(item, format!("{at}/{i}"));
        }
    }

    fn item(&mut self, item: &Value, at: String) {
        match item {
            Value::String(iri) => self.problem(&at, ProblemKind::Reference(iri.clone())),
            Value::Object(object) if has_type(object, "Annotation") => {
                match Annotation::deserialize(item) {
                    Ok(annotation) => self.annotations.push(annotation),
                    Err(e) => self.problem(&at, ProblemKind::Unreadable(e.to_string())),
                }
            }
            _ => self.problem(&at, ProblemKind::NotAnnotation),
        }
    }

    fn problem(&mut self, at: &str, kind: ProblemKind) {
        self.problems.push(Problem {
            at: at.to_string(),
            kind,
        });
    }
}

/// Whether `object`'s `type` is `name`, or an array containing it.
fn has_type(object: &Map<String, Value>, name: &str) -> bool {
    match object.get("type") {
        Some(Value::String(t)) => t == name,
        Some(Value::Array(types)) => types.iter().any(|t| t.as_str() == Some(name)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Agent, SpecificResource};
    use serde_json::json;

    fn annotation(id: &str, comment: &str) -> Annotation {
        Annotation::new(
            id.to_string(),
            "2026-10-11T14:02:11Z".to_string(),
            Some(Agent::person("urn:uuid:me".to_string(), "Rai".to_string())),
            SpecificResource::new("urn:example".to_string(), None, vec![]),
            comment,
        )
    }

    fn collection(annotations: &[Annotation]) -> AnnotationCollection {
        export(
            annotations,
            "urn:uuid:collection".to_string(),
            "urn:uuid:page".to_string(),
            Some("Annotations on «Document title»".to_string()),
        )
    }

    // ------------------------------------------------------------- export

    #[test]
    fn export_has_the_shape_the_specification_shows() {
        let exported = serde_json::to_value(collection(&[annotation("urn:a", "x")])).unwrap();
        assert_eq!(exported["@context"], CONTEXT);
        assert_eq!(exported["type"], "AnnotationCollection");
        assert_eq!(exported["label"], "Annotations on «Document title»");
        assert_eq!(exported["total"], 1);
        assert_eq!(exported["first"]["id"], "urn:uuid:page");
        assert_eq!(exported["first"]["type"], "AnnotationPage");
        assert_eq!(exported["first"]["partOf"]["id"], "urn:uuid:collection");
        assert_eq!(exported["first"]["partOf"]["total"], 1);
        assert_eq!(exported["first"]["startIndex"], 0);
        assert_eq!(exported["first"]["items"][0]["id"], "urn:a");
        assert_eq!(exported["last"], "urn:uuid:page");
    }

    #[test]
    fn exported_items_take_the_collection_s_context() {
        let mut rich = annotation("urn:b", "y");
        rich.context = Some(json!([CONTEXT, {"schema": "http://schema.org/"}]));
        let exported = serde_json::to_value(collection(&[annotation("urn:a", "x"), rich])).unwrap();
        assert!(exported["first"]["items"][0].get("@context").is_none());
        assert_eq!(
            exported["first"]["items"][1]["@context"][1]["schema"],
            "http://schema.org/"
        );
    }

    #[test]
    fn an_empty_export_has_no_pages() {
        let exported = serde_json::to_value(collection(&[])).unwrap();
        assert_eq!(exported["total"], 0);
        assert!(exported.get("first").is_none());
        assert!(exported.get("last").is_none());
    }

    #[test]
    fn export_import_export_is_stable() {
        let annotations = [annotation("urn:a", "x"), annotation("urn:b", "")];
        let once = serde_json::to_string_pretty(&collection(&annotations)).unwrap();
        let imported = import(&once).unwrap();
        assert!(imported.problems.is_empty());
        let twice = serde_json::to_string_pretty(&collection(&imported.annotations)).unwrap();
        assert_eq!(once, twice);
    }

    // ------------------------------------------------------------- import

    #[test]
    fn imports_a_single_annotation() {
        let one = serde_json::to_string(&annotation("urn:a", "x")).unwrap();
        let imported = import(&one).unwrap();
        assert_eq!(imported.annotations.len(), 1);
        assert_eq!(imported.annotations[0].comment(), Some("x"));
    }

    #[test]
    fn imports_an_array() {
        let many =
            serde_json::to_string(&[annotation("urn:a", "x"), annotation("urn:b", "y")]).unwrap();
        assert_eq!(import(&many).unwrap().annotations.len(), 2);
    }

    #[test]
    fn imports_a_bare_page_and_follows_embedded_next_pages() {
        let page = json!({
            "id": "urn:p1",
            "type": "AnnotationPage",
            "items": [serde_json::to_value(annotation("urn:a", "x")).unwrap()],
            "next": {
                "id": "urn:p2",
                "type": "AnnotationPage",
                "items": [serde_json::to_value(annotation("urn:b", "y")).unwrap()],
                "next": "http://example.org/page3"
            }
        });
        let imported = import(&page.to_string()).unwrap();
        assert_eq!(imported.annotations.len(), 2);
        assert_eq!(
            imported.problems,
            vec![Problem {
                at: "/next/next".to_string(),
                kind: ProblemKind::PageReference("http://example.org/page3".to_string()),
            }]
        );
    }

    #[test]
    fn a_collection_whose_pages_are_elsewhere_is_reported() {
        let remote = json!({
            "@context": CONTEXT,
            "id": "http://example.org/collection1",
            "type": "AnnotationCollection",
            "total": 42023,
            "first": "http://example.org/page1"
        });
        let imported = import(&remote.to_string()).unwrap();
        assert!(imported.annotations.is_empty());
        assert_eq!(
            imported.problems[0].kind,
            ProblemKind::PageReference("http://example.org/page1".to_string())
        );
    }

    #[test]
    fn one_bad_item_does_not_lose_the_rest() {
        let file = json!([
            serde_json::to_value(annotation("urn:a", "x")).unwrap(),
            "http://example.org/anno2",
            {"id": "urn:c", "type": "Annotation"},
            {"id": "urn:d", "type": "Person"},
            serde_json::to_value(annotation("urn:e", "y")).unwrap(),
        ]);
        let imported = import(&file.to_string()).unwrap();
        let ids: Vec<&str> = imported.annotations.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["urn:a", "urn:e"]);
        let at: Vec<&str> = imported.problems.iter().map(|p| p.at.as_str()).collect();
        assert_eq!(at, ["/1", "/2", "/3"]);
        assert_eq!(
            imported.problems[0].kind,
            ProblemKind::Reference("http://example.org/anno2".to_string())
        );
        // No target: an annotation the REC would not accept either.
        assert!(matches!(
            imported.problems[1].kind,
            ProblemKind::Unreadable(_)
        ));
        assert_eq!(imported.problems[2].kind, ProblemKind::NotAnnotation);
    }

    #[test]
    fn what_is_not_annotations_is_refused() {
        assert!(matches!(import("{not json"), Err(ImportError::Json(_))));
        assert!(matches!(
            import(r#"{"type": "Person"}"#),
            Err(ImportError::NotAnnotations)
        ));
        assert!(matches!(import("42"), Err(ImportError::NotAnnotations)));
    }

    #[test]
    fn types_may_be_an_array() {
        let mut value = serde_json::to_value(annotation("urn:a", "x")).unwrap();
        value["type"] = json!(["Annotation", "schema:Comment"]);
        let imported = import(&value.to_string()).unwrap();
        assert_eq!(imported.annotations.len(), 1);
        assert!(imported.annotations[0].is_annotation());
        // And it goes back out as it came in.
        assert_eq!(
            serde_json::to_value(&imported.annotations[0]).unwrap(),
            value
        );
    }
}
