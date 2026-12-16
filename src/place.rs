//! Annotations in reading order, each with where it lies.
//!
//! What the sidebar lists and the Markdown export writes: every annotation
//! anchored in the loaded document, sorted by where it starts and with the
//! heading it falls under; then those that could not be anchored, in the
//! order they were made. They are listed apart rather than dropped: an
//! annotation that no longer finds its text still says something.
//!
//! A reply is not anchored: it is listed with the annotation whose thread
//! it is in (`thread.rs`), and one in no thread is listed apart.

use std::collections::HashMap;

use crate::anchor::{Anchoring, Method, Unanchored, anchor};
use crate::model::Annotation;
use crate::outline::Outline;
use crate::projection::{Projection, Span};
use crate::thread::{Thread, threads};
use crate::time::instant;

/// What identifies the loaded document.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Identity {
    /// Every IRI that names it: the `ni:` hash of its bytes, and its
    /// canonical URL if it declares one.
    pub iris: Vec<String>,
    /// When the file was last modified, as an `xsd:dateTime`.
    pub modified: Option<String>,
}

impl Identity {
    fn names(&self, iri: Option<&str>) -> bool {
        iri.is_some_and(|iri| self.iris.iter().any(|known| known == iri))
    }
}

/// One annotation, and where it lies in the loaded document.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed<'a> {
    pub annotation: &'a Annotation,
    pub anchoring: Anchoring,
    /// The nearest heading at or before where it starts.
    pub heading: Option<Span>,
    /// Whether one of its targets names this document. One that does not
    /// was made on another version of it (a recompiled report, say) and was
    /// found again by its quote, which the specification says to warn about
    /// but still anchor.
    pub on_this_document: bool,
    /// The replies in its thread, in the order they were made.
    pub replies: Vec<&'a Annotation>,
}

impl Placed<'_> {
    /// Where it starts; `None` when unanchored.
    pub fn start(&self) -> Option<usize> {
        self.anchoring.spans().first().map(|span| span.start)
    }
}

/// Anchor `annotation`, trying its targets in turn and those that name this
/// document first.
///
/// The first target that anchors wins. When none does, the reason reported
/// is the most telling one: a quote that is no longer there says more than a
/// target with no text selector at all.
pub fn anchor_annotation(
    annotation: &Annotation,
    projection: &Projection,
    identity: &Identity,
) -> Anchoring {
    let mut targets: Vec<_> = annotation.specific_targets().collect();
    // Stable, so targets keep their own order within each group.
    targets.sort_by_key(|target| !identity.names(target.source_iri()));

    let mut reason = Unanchored::NoSelector;
    for target in targets {
        match anchor(projection, target, identity.modified.as_deref()) {
            anchored @ Anchoring::Anchored { .. } => return anchored,
            Anchoring::Unanchored(Unanchored::NotFound) => reason = Unanchored::NotFound,
            // A target is never a reply's: only threads say that.
            Anchoring::Unanchored(Unanchored::NoSelector | Unanchored::Orphan) => {}
        }
    }
    Anchoring::Unanchored(reason)
}

/// Anchor every annotation and put them in reading order: the anchored ones
/// by where they start, then the rest in the order given; each reply in the
/// thread it is in.
pub fn place<'a>(
    annotations: &'a [Annotation],
    projection: &Projection,
    outline: &Outline,
    identity: &Identity,
) -> Vec<Placed<'a>> {
    place_with(annotations, outline, identity, |annotation| {
        anchor_annotation(annotation, projection, identity)
    })
}

/// [`place`], anchoring each annotation with `anchor`.
///
/// For a caller that keeps anchorings between calls: an annotation that is
/// not found costs an approximate search over the whole document, and the
/// interface places every annotation again each time one changes.
pub fn place_with<'a>(
    annotations: &'a [Annotation],
    outline: &Outline,
    identity: &Identity,
    mut anchor: impl FnMut(&Annotation) -> Anchoring,
) -> Vec<Placed<'a>> {
    let threads = threads(annotations);
    let mut replies: HashMap<usize, Vec<&'a Annotation>> = HashMap::new();
    for (annotation, thread) in annotations.iter().zip(&threads) {
        if let Thread::In(head) = thread {
            replies.entry(*head).or_default().push(annotation);
        }
    }
    let mut placed: Vec<Placed<'a>> = annotations
        .iter()
        .zip(&threads)
        .enumerate()
        .filter_map(|(i, (annotation, thread))| {
            let anchoring = match thread {
                Thread::In(_) => return None,
                Thread::Orphan => Anchoring::Unanchored(Unanchored::Orphan),
                Thread::Head => anchor(annotation),
            };
            // In the order they were made, as instants: the same time can be
            // written in more than one way. Stable, so that those made in
            // the same second keep the order given, and those without a time
            // come last in it.
            let mut replies = replies.remove(&i).unwrap_or_default();
            replies.sort_by_key(|reply| {
                let made = reply.created.as_deref().and_then(instant);
                (made.is_none(), made)
            });
            // A note on the whole document is under no heading: it comes
            // before all of them.
            let heading = match anchoring {
                Anchoring::Anchored {
                    method: Method::Document,
                    ..
                } => None,
                _ => anchoring
                    .spans()
                    .first()
                    .and_then(|span| outline.heading_before(span.start))
                    .map(|heading| heading.span),
            };
            Some(Placed {
                annotation,
                heading,
                on_this_document: annotation
                    .specific_targets()
                    .any(|target| identity.names(target.source_iri())),
                anchoring,
                replies,
            })
        })
        .collect();
    // Stable: equal starts keep the order they were made in, and every
    // unanchored annotation sorts after every anchored one.
    placed.sort_by_key(|p| {
        let first = p.anchoring.spans().first().copied();
        (first.is_none(), first.map(|span| (span.start, span.end)))
    });
    placed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Selector, SpecificResource, TextQuoteSelector};
    use crate::outline::Heading;

    const HERE: &str = "ni:///sha-256;here";

    fn identity() -> Identity {
        Identity {
            iris: vec![HERE.to_string(), "https://example.org/report".to_string()],
            modified: None,
        }
    }

    fn target(source: &str, exact: &str) -> SpecificResource {
        SpecificResource::new(
            source.to_string(),
            None,
            vec![Selector::TextQuote(TextQuoteSelector::new(
                exact.to_string(),
                String::new(),
                String::new(),
            ))],
        )
    }

    fn annotation(id: &str, source: &str, exact: &str) -> Annotation {
        Annotation::new(
            id.to_string(),
            "2026-10-11T10:00:00Z".to_string(),
            None,
            target(source, exact),
            "",
        )
    }

    fn ids(placed: &[Placed]) -> Vec<String> {
        placed.iter().map(|p| p.annotation.id.clone()).collect()
    }

    #[test]
    fn annotations_come_in_reading_order_then_the_unanchored() {
        let projection = Projection::new("alpha beta gamma");
        let annotations = [
            annotation("urn:gamma", HERE, "gamma"),
            annotation("urn:gone", HERE, "delta"),
            annotation("urn:alpha", HERE, "alpha"),
            annotation("urn:also-gone", HERE, "epsilon"),
            annotation("urn:beta", HERE, "beta"),
        ];
        let placed = place(&annotations, &projection, &Outline::default(), &identity());
        assert_eq!(
            ids(&placed),
            [
                "urn:alpha",
                "urn:beta",
                "urn:gamma",
                "urn:gone",
                "urn:also-gone"
            ]
        );
        assert_eq!(
            placed[3].anchoring,
            Anchoring::Unanchored(Unanchored::NotFound)
        );
        assert_eq!(placed[3].start(), None);
    }

    #[test]
    fn each_falls_under_its_nearest_heading() {
        let projection = Projection::new("One\nfirst words\nTwo\nsecond words");
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![
                Heading {
                    span: Span::new(0, 3),
                    level: 2,
                },
                Heading {
                    span: Span::new(16, 19),
                    level: 2,
                },
            ],
            formulas: vec![],
        };
        let annotations = [
            annotation("urn:a", HERE, "first"),
            annotation("urn:b", HERE, "second"),
        ];
        let placed = place(&annotations, &projection, &outline, &identity());
        assert_eq!(placed[0].heading, Some(Span::new(0, 3)));
        assert_eq!(placed[1].heading, Some(Span::new(16, 19)));
    }

    #[test]
    fn another_version_is_anchored_and_flagged() {
        let projection = Projection::new("some text");
        let annotations = [
            annotation("urn:mine", HERE, "text"),
            annotation("urn:canonical", "https://example.org/report", "text"),
            annotation("urn:older", "ni:///sha-256;older", "text"),
        ];
        let placed = place(&annotations, &projection, &Outline::default(), &identity());
        let flags: Vec<bool> = placed.iter().map(|p| p.on_this_document).collect();
        assert_eq!(flags, [true, true, false]);
        assert!(placed.iter().all(|p| p.start() == Some(5)));
    }

    #[test]
    fn the_target_naming_this_document_is_tried_first() {
        // Both quotes occur here; the target that names this document says
        // which one the annotation is about.
        let projection = Projection::new("left right");
        let mut both = annotation("urn:both", "ni:///sha-256;elsewhere", "left");
        both.target = crate::model::OneOrMany::Many(vec![
            crate::model::Target::Specific(target("ni:///sha-256;elsewhere", "left")),
            crate::model::Target::Specific(target(HERE, "right")),
        ]);
        assert_eq!(
            anchor_annotation(&both, &projection, &identity()).spans(),
            [Span::new(5, 10)]
        );
    }

    #[test]
    fn a_missing_quote_is_the_reason_given_over_a_missing_selector() {
        let projection = Projection::new("text");
        let mut two = annotation("urn:two", HERE, "absent");
        two.target = crate::model::OneOrMany::Many(vec![
            crate::model::Target::Specific(SpecificResource::new(HERE.to_string(), None, vec![])),
            crate::model::Target::Specific(target(HERE, "absent")),
        ]);
        assert_eq!(
            anchor_annotation(&two, &projection, &identity()),
            Anchoring::Unanchored(Unanchored::NotFound)
        );
    }

    fn reply(id: &str, to: &str, created: Option<&str>) -> Annotation {
        let mut reply =
            Annotation::reply(id.to_string(), String::new(), None, to, "A reply.").unwrap();
        reply.created = created.map(str::to_string);
        reply
    }

    #[test]
    fn replies_are_listed_in_their_thread_in_the_order_made_and_never_anchored() {
        let projection = Projection::new("alpha beta");
        let annotations = [
            reply("urn:undated", "urn:beta", None),
            reply("urn:later", "urn:beta", Some("2026-12-16T10:00:00Z")),
            annotation("urn:beta", HERE, "beta"),
            // Half past nine UTC, written in another zone: before ten.
            reply("urn:earlier", "urn:beta", Some("2026-12-16T11:30:00+02:00")),
            reply(
                "urn:to-a-reply",
                "urn:earlier",
                Some("2026-12-16T09:00:00Z"),
            ),
            annotation("urn:alpha", HERE, "alpha"),
            reply("urn:orphan", "urn:deleted", Some("2026-12-16T08:00:00Z")),
        ];
        let mut anchored = Vec::new();
        let placed = place_with(&annotations, &Outline::default(), &identity(), |a| {
            anchored.push(a.id.clone());
            anchor_annotation(a, &projection, &identity())
        });
        assert_eq!(anchored, ["urn:beta", "urn:alpha"]);
        assert_eq!(ids(&placed), ["urn:alpha", "urn:beta", "urn:orphan"]);
        let replies = |p: &Placed| -> Vec<String> {
            p.replies.iter().map(|reply| reply.id.clone()).collect()
        };
        assert!(replies(&placed[0]).is_empty());
        assert_eq!(
            replies(&placed[1]),
            ["urn:to-a-reply", "urn:earlier", "urn:later", "urn:undated"]
        );
        assert_eq!(
            placed[2].anchoring,
            Anchoring::Unanchored(Unanchored::Orphan)
        );
        assert!(replies(&placed[2]).is_empty());
    }

    #[test]
    fn a_note_on_the_whole_document_comes_first_under_no_heading() {
        let projection = Projection::new("Setup\nLet the alphabet be finite.");
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![Heading {
                span: Span::new(0, 5),
                level: 2,
            }],
            formulas: vec![],
        };
        let text = annotation("urn:text", HERE, "alphabet");
        let note = Annotation::new(
            "urn:note".to_string(),
            "2026-12-15T10:00:00Z".to_string(),
            None,
            SpecificResource::whole(HERE.to_string(), None),
            "Clear overall.",
        );
        let annotations = [text, note];
        let placed = place_with(&annotations, &outline, &identity(), |a| match a.about() {
            crate::model::About::Document => Anchoring::Anchored {
                spans: vec![Span::new(0, 0)],
                method: Method::Document,
            },
            _ => anchor_annotation(a, &projection, &identity()),
        });
        assert_eq!(placed[0].annotation.id, "urn:note");
        assert_eq!(placed[0].heading, None);
        assert_eq!(placed[1].heading, Some(Span::new(0, 5)));
    }
}
