//! Annotations carried inside the document they annotate.
//!
//! *Save with annotations* writes the HTML file back with one
//! `<script type="application/ld+json">` holding an `AnnotationCollection`:
//! still pure W3C data, readable by anything that reads JSON-LD, and never
//! shown to a reader. Opening such a file takes the block out again, and what
//! remains is byte for byte the document that was annotated, so its hash,
//! and with it every annotation's `target.source`, is the same as before.
//!
//! Bytes rather than text throughout: a file that is not valid UTF-8 would
//! otherwise come back changed, and with it its hash.

/// How the block begins. The `id` is what marks it as this tool's, to take
/// out again, among whatever other JSON-LD a page carries.
const OPEN: &[u8] = b"<script type=\"application/ld+json\" id=\"html-annotator\">";
const CLOSE: &[u8] = b"</script>\n";

/// `document` with `collection` (its JSON) embedded just before `</body>`,
/// or at the end when there is no `</body>`.
///
/// Every `<` of the JSON is written `<`, which reads back as the same
/// JSON: a comment quoting `</script>` must not end the block early.
pub fn embed(document: &[u8], collection: &str) -> Vec<u8> {
    let json = collection.replace('<', "\\u003c");
    let at = last_body_close(document).unwrap_or(document.len());
    let mut out = Vec::with_capacity(document.len() + json.len() + OPEN.len() + CLOSE.len());
    out.extend_from_slice(&document[..at]);
    out.extend_from_slice(OPEN);
    out.extend_from_slice(json.as_bytes());
    out.extend_from_slice(CLOSE);
    out.extend_from_slice(&document[at..]);
    out
}

/// The document without its embedded annotations, and their JSON; `None`
/// when it carries none.
pub fn extract(document: &[u8]) -> Option<(Vec<u8>, String)> {
    let start = find(document, OPEN, 0)?;
    let json_start = start + OPEN.len();
    let end = find(document, CLOSE, json_start)?;
    let json = String::from_utf8_lossy(&document[json_start..end]).into_owned();
    let mut original = Vec::with_capacity(document.len());
    original.extend_from_slice(&document[..start]);
    original.extend_from_slice(&document[end + CLOSE.len()..]);
    Some((original, json))
}

/// Byte offset of the last `</body` followed by `>` or whitespace, in any
/// case.
fn last_body_close(document: &[u8]) -> Option<usize> {
    let tag = b"</body";
    (0..=document.len().checked_sub(tag.len())?)
        .rev()
        .find(|&at| {
            document[at..at + tag.len()].eq_ignore_ascii_case(tag)
                && document
                    .get(at + tag.len())
                    .is_some_and(|&next| next == b'>' || next.is_ascii_whitespace())
        })
}

fn find(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    haystack
        .get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| from + at)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOCUMENT: &[u8] = b"<!doctype html>\n<html><body>\n<p>Text.</p>\n</body>\n</html>\n";

    #[test]
    fn the_block_goes_before_the_end_of_the_body() {
        let embedded = embed(DOCUMENT, "{\"type\":\"AnnotationCollection\"}");
        let text = String::from_utf8(embedded).unwrap();
        assert!(text.contains(
            "<p>Text.</p>\n<script type=\"application/ld+json\" id=\"html-annotator\">{\"type\":\"AnnotationCollection\"}</script>\n</body>"
        ));
    }

    #[test]
    fn taking_it_out_gives_back_the_same_bytes() {
        let embedded = embed(DOCUMENT, "{\"total\":2}");
        let (original, json) = extract(&embedded).unwrap();
        assert_eq!(original, DOCUMENT);
        assert_eq!(json, "{\"total\":2}");
        // So the document keeps its hash, and its annotations their source.
        assert_eq!(crate::ni::sha256(&original), crate::ni::sha256(DOCUMENT));
    }

    #[test]
    fn a_script_end_tag_in_a_comment_cannot_close_the_block() {
        let json = serde_json::json!({"bodyValue": "see </script><b>here</b>"}).to_string();
        let embedded = embed(DOCUMENT, &json);
        let text = String::from_utf8(embedded.clone()).unwrap();
        assert_eq!(text.matches("</script>").count(), 1);
        let (_, back) = extract(&embedded).unwrap();
        // The escape reads back as the same JSON.
        let value: serde_json::Value = serde_json::from_str(&back).unwrap();
        assert_eq!(value["bodyValue"], "see </script><b>here</b>");
    }

    #[test]
    fn a_document_without_a_body_end_gets_the_block_at_the_end() {
        let embedded = embed(b"<p>Fragment", "{}");
        assert!(embedded.starts_with(b"<p>Fragment<script"));
        assert_eq!(extract(&embedded).unwrap().0, b"<p>Fragment");
    }

    #[test]
    fn the_body_end_tag_is_found_in_any_case_and_only_as_a_tag() {
        let document = b"<p>Not </bodyguard> here.</p></BODY >";
        let embedded = embed(document, "{}");
        let text = String::from_utf8(embedded).unwrap();
        assert!(text.ends_with("</script>\n</BODY >"), "{text}");
    }

    #[test]
    fn bytes_that_are_not_utf8_survive() {
        let document = b"<p>caf\xe9</p></body>";
        let (original, _) = extract(&embed(document, "{}")).unwrap();
        assert_eq!(original, document);
    }

    #[test]
    fn a_document_without_annotations_has_none_to_take_out() {
        assert_eq!(extract(DOCUMENT), None);
        // Another page's own JSON-LD is not ours.
        assert_eq!(
            extract(b"<script type=\"application/ld+json\">{}</script>"),
            None
        );
    }
}
