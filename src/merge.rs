//! Merging annotations by `id`.
//!
//! An `id` is a `urn:uuid` minted when the annotation is made, so the same
//! id arriving twice is the same annotation, perhaps edited since. Importing a
//! collaborator's file layers their annotations onto yours: new ids are
//! added, and a known id is replaced only by a version that changed later.

use std::collections::HashMap;

use crate::model::Annotation;
use crate::time::instant;

/// What a merge did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Merged {
    /// Annotations whose id was not there before.
    pub added: usize,
    /// Annotations replaced by a later version.
    pub updated: usize,
    /// Arrivals ignored because the version already there is as recent.
    pub kept: usize,
}

/// Merge `incoming` into `annotations`, by id.
///
/// The later of two versions wins, by `modified`, or `created` when there is
/// no `modified`, compared as instants. On a tie, or when neither time can be
/// read, the annotation already there stays: importing the same file twice
/// must change nothing. A version with a readable time beats one without.
///
/// New annotations are appended in the order they arrive; the caller sorts
/// for display.
pub fn merge(
    annotations: &mut Vec<Annotation>,
    incoming: impl IntoIterator<Item = Annotation>,
) -> Merged {
    let mut index: HashMap<String, usize> = annotations
        .iter()
        .enumerate()
        .map(|(i, a)| (a.id.clone(), i))
        .collect();
    let mut merged = Merged::default();

    for arrival in incoming {
        match index.get(&arrival.id) {
            Some(&i) => {
                if changed_later(&arrival, &annotations[i]) {
                    annotations[i] = arrival;
                    merged.updated += 1;
                } else {
                    merged.kept += 1;
                }
            }
            None => {
                index.insert(arrival.id.clone(), annotations.len());
                annotations.push(arrival);
                merged.added += 1;
            }
        }
    }
    merged
}

fn changed_later(arrival: &Annotation, present: &Annotation) -> bool {
    let time = |a: &Annotation| a.last_change().and_then(instant);
    // `Option` orders `None` first, so a readable time wins over none.
    time(arrival) > time(present)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::SpecificResource;

    fn annotation(id: &str, created: &str, modified: Option<&str>, comment: &str) -> Annotation {
        let target = SpecificResource::new("urn:example".to_string(), None, vec![]);
        let mut a = Annotation::new(id.to_string(), created.to_string(), None, target, comment);
        a.modified = modified.map(str::to_string);
        a
    }

    #[test]
    fn new_ids_are_added_in_order() {
        let mut mine = vec![annotation("urn:a", "2026-10-11T10:00:00Z", None, "mine")];
        let merged = merge(
            &mut mine,
            [
                annotation("urn:b", "2026-10-11T11:00:00Z", None, "theirs"),
                annotation("urn:c", "2026-10-11T09:00:00Z", None, "theirs too"),
            ],
        );
        assert_eq!(
            merged,
            Merged {
                added: 2,
                updated: 0,
                kept: 0
            }
        );
        let ids: Vec<&str> = mine.iter().map(|a| a.id.as_str()).collect();
        assert_eq!(ids, ["urn:a", "urn:b", "urn:c"]);
    }

    #[test]
    fn a_later_edit_replaces_the_earlier_one() {
        let mut mine = vec![annotation("urn:a", "2026-10-11T10:00:00Z", None, "first")];
        let edited = annotation(
            "urn:a",
            "2026-10-11T10:00:00Z",
            Some("2026-10-12T08:00:00Z"),
            "second",
        );
        assert_eq!(merge(&mut mine, [edited]).updated, 1);
        assert_eq!(mine[0].comment(), Some("second"));
    }

    #[test]
    fn an_older_version_does_not_undo_an_edit() {
        let mut mine = vec![annotation(
            "urn:a",
            "2026-10-11T10:00:00Z",
            Some("2026-10-12T08:00:00Z"),
            "edited",
        )];
        let stale = annotation("urn:a", "2026-10-11T10:00:00Z", None, "original");
        assert_eq!(merge(&mut mine, [stale]).kept, 1);
        assert_eq!(mine[0].comment(), Some("edited"));
    }

    #[test]
    fn importing_the_same_file_twice_changes_nothing() {
        let mut mine = vec![annotation("urn:a", "2026-10-11T10:00:00Z", None, "same")];
        let before = mine.clone();
        assert_eq!(merge(&mut mine, before.clone()).kept, 1);
        assert_eq!(mine, before);
    }

    #[test]
    fn times_compare_as_instants_not_strings() {
        // 09:30+00:00 is later than 10:00+01:00, though it sorts first.
        let mut mine = vec![annotation(
            "urn:a",
            "2026-10-11T10:00:00+01:00",
            None,
            "old",
        )];
        let arrival = annotation("urn:a", "2026-10-11T09:30:00+00:00", None, "new");
        assert_eq!(merge(&mut mine, [arrival]).updated, 1);
    }

    #[test]
    fn a_readable_time_beats_none() {
        let mut mine = vec![annotation("urn:a", "not a time", None, "unreadable")];
        let arrival = annotation("urn:a", "2026-10-11T10:00:00Z", None, "readable");
        assert_eq!(merge(&mut mine, [arrival]).updated, 1);
    }

    #[test]
    fn duplicates_within_one_import_merge_with_each_other() {
        let mut mine = Vec::new();
        let merged = merge(
            &mut mine,
            [
                annotation("urn:a", "2026-10-11T10:00:00Z", None, "first"),
                annotation(
                    "urn:a",
                    "2026-10-11T10:00:00Z",
                    Some("2026-10-11T12:00:00Z"),
                    "second",
                ),
            ],
        );
        assert_eq!(
            merged,
            Merged {
                added: 1,
                updated: 1,
                kept: 0
            }
        );
        assert_eq!(mine.len(), 1);
        assert_eq!(mine[0].comment(), Some("second"));
    }
}
