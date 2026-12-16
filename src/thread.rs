//! Threads: an annotation and the replies to it.
//!
//! A reply is an annotation with the motivation `replying` whose target is
//! the annotation it answers, by its IRI (§3.3.5). Threads are flat: a reply
//! to a reply joins the thread of the annotation its chain of replies began
//! from, and is listed under it with the others, in the order they were
//! made. A reply whose chain never reaches such an annotation, because one
//! it answers is not here or the chain loops, begins no thread and joins
//! none: it is listed apart, on its own.

use std::collections::{HashMap, HashSet};

use crate::model::Annotation;

/// Where an annotation goes among threads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thread {
    /// It begins a thread: it is not a reply.
    Head,
    /// A reply, in the thread begun by the annotation at this index.
    In(usize),
    /// A reply whose chain of replies does not reach an annotation that
    /// begins a thread.
    Orphan,
}

/// Where each of `annotations` goes, in the order given.
pub fn threads(annotations: &[Annotation]) -> Vec<Thread> {
    let index = by_id(annotations);
    (0..annotations.len())
        .map(|i| {
            if annotations[i].replies_to().is_none() {
                return Thread::Head;
            }
            match chain(annotations, &index, i, |_| false) {
                End::Head(head) => Thread::In(head),
                End::Lost | End::Met => Thread::Orphan,
            }
        })
        .collect()
}

/// The ids of the replies to the annotation `id`, and of the replies to
/// those, however deep, in the order given: what goes with it when it is
/// deleted.
pub fn answers<'a>(annotations: &'a [Annotation], id: &str) -> Vec<&'a str> {
    let index = by_id(annotations);
    (0..annotations.len())
        .filter(|&i| annotations[i].id != id)
        .filter(|&i| chain(annotations, &index, i, |iri| iri == id) == End::Met)
        .map(|i| annotations[i].id.as_str())
        .collect()
}

/// Where a chain of replies ends.
#[derive(Debug, PartialEq, Eq)]
enum End {
    /// At the annotation at this index, which is no reply.
    Head(usize),
    /// At an IRI `stop` accepted.
    Met,
    /// At an annotation that is not here, or where it began again.
    Lost,
}

/// Follow the replies from the annotation at `from`, each to the one it
/// answers, until one is no reply or answers an IRI `stop` accepts.
fn chain(
    annotations: &[Annotation],
    index: &HashMap<&str, usize>,
    from: usize,
    stop: impl Fn(&str) -> bool,
) -> End {
    let mut seen = HashSet::from([from]);
    let mut at = from;
    loop {
        let Some(iri) = annotations[at].replies_to() else {
            return End::Head(at);
        };
        if stop(iri) {
            return End::Met;
        }
        match index.get(iri) {
            Some(&next) if seen.insert(next) => at = next,
            _ => return End::Lost,
        }
    }
}

/// Each annotation's index by its id; the first of two with the same id.
fn by_id(annotations: &[Annotation]) -> HashMap<&str, usize> {
    let mut index = HashMap::new();
    for (i, annotation) in annotations.iter().enumerate() {
        index.entry(annotation.id.as_str()).or_insert(i);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SpecificResource;

    fn comment(id: &str) -> Annotation {
        Annotation::new(
            id.to_string(),
            "2026-12-16T10:00:00Z".to_string(),
            None,
            SpecificResource::whole("ni:///sha-256;here".to_string(), None),
            "A comment.",
        )
    }

    fn reply(id: &str, to: &str) -> Annotation {
        Annotation::reply(
            id.to_string(),
            "2026-12-16T11:00:00Z".to_string(),
            None,
            to,
            "A reply.",
        )
        .unwrap()
    }

    #[test]
    fn a_reply_to_a_reply_joins_the_thread_its_chain_began_from() {
        let annotations = [
            reply("urn:second", "urn:first"),
            comment("urn:comment"),
            reply("urn:first", "urn:comment"),
            comment("urn:other"),
        ];
        assert_eq!(
            threads(&annotations),
            [Thread::In(1), Thread::Head, Thread::In(1), Thread::Head]
        );
    }

    #[test]
    fn a_reply_that_reaches_no_comment_is_an_orphan() {
        let annotations = [
            // To one that is not here, and one to that.
            reply("urn:lost", "urn:deleted"),
            reply("urn:to-lost", "urn:lost"),
            // Two that answer each other, and one that answers itself.
            reply("urn:ping", "urn:pong"),
            reply("urn:pong", "urn:ping"),
            reply("urn:self", "urn:self"),
        ];
        assert!(threads(&annotations).iter().all(|t| *t == Thread::Orphan));
    }

    #[test]
    fn what_goes_with_an_annotation_is_every_reply_that_leads_to_it() {
        let annotations = [
            comment("urn:comment"),
            reply("urn:first", "urn:comment"),
            reply("urn:second", "urn:first"),
            reply("urn:also", "urn:comment"),
            comment("urn:other"),
            reply("urn:elsewhere", "urn:other"),
            reply("urn:ping", "urn:pong"),
            reply("urn:pong", "urn:ping"),
        ];
        assert_eq!(
            answers(&annotations, "urn:comment"),
            ["urn:first", "urn:second", "urn:also"]
        );
        assert_eq!(answers(&annotations, "urn:first"), ["urn:second"]);
        assert!(answers(&annotations, "urn:second").is_empty());
        // A loop ends.
        assert_eq!(answers(&annotations, "urn:ping"), ["urn:pong"]);
    }
}
