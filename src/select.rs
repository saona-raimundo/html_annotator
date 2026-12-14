//! Making the selectors for a span of text.
//!
//! An annotation is carried between tools by its quote, not its position:
//! tools that count script contents, or a document recompiled since, give the
//! same words different offsets. So the `TextQuoteSelector` gets enough
//! context to pick out *this* occurrence of the words, and the
//! `TextPositionSelector` beside it is a shortcut for reopening the very same
//! file.

use crate::model::{
    Selector, SpecificResource, State, TextPositionSelector, TextQuoteSelector, TimeState,
};
use crate::projection::{Projection, Span};

/// Code points of context taken on each side to begin with.
pub const CONTEXT_START: usize = 32;

/// The most context taken on each side, however often the quote repeats.
///
/// Past this a quote that still repeats with identical surroundings (a
/// boilerplate sentence in every section, say) is left to the position
/// selector, and to the REC's rule that an ambiguous quote selects every
/// occurrence.
pub const CONTEXT_MAX: usize = 256;

/// The selectors for one span, and the span they actually describe.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    /// The requested span, widened to grapheme boundaries. Highlight this
    /// rather than what was asked for.
    pub span: Span,
    pub quote: TextQuoteSelector,
    pub position: TextPositionSelector,
}

impl Selection {
    /// A target on `source`, whose last modification at `modified` becomes
    /// the `TimeState`: the REC RECOMMENDS a state beside a position
    /// selector, since offsets mean nothing without knowing which version of
    /// the document they count in.
    pub fn into_target(self, source: String, modified: Option<String>) -> SpecificResource {
        SpecificResource::new(
            source,
            modified.map(|date| State::Time(TimeState::new(date))),
            vec![
                Selector::TextQuote(self.quote),
                Selector::TextPosition(self.position),
            ],
        )
    }
}

/// The selectors for `span` of `projection`.
///
/// The span is first widened to whole grapheme clusters. `prefix` and
/// `suffix` start at [`CONTEXT_START`] code points and double until no other
/// occurrence of the quote has the same text on both sides, up to
/// [`CONTEXT_MAX`]. They are always present, and empty at the edges of the
/// document; their outer ends are cut on grapheme boundaries too.
///
/// `None` when the span is empty after widening or lies outside the text.
pub fn select(projection: &Projection, span: Span) -> Option<Selection> {
    if span.start > span.end || span.end > projection.len() {
        return None;
    }
    let span = projection.snap(span);
    if span.is_empty() {
        return None;
    }

    let text = projection.as_str();
    let (start, end) = (projection.byte(span.start), projection.byte(span.end));
    let exact = &text[start..end];
    let others: Vec<usize> = projection
        .find_all(exact)
        .into_iter()
        .filter(|&at| at != start)
        .collect();

    let mut context = CONTEXT_START;
    let (prefix, suffix) = loop {
        let prefix = &text[prefix_start(projection, span.start, context)..start];
        let suffix = &text[end..suffix_end(projection, span.end, context)];
        let unique = !others
            .iter()
            .any(|&at| surrounded_by(text, at, exact.len(), prefix, suffix));
        if unique || context >= CONTEXT_MAX {
            break (prefix, suffix);
        }
        context *= 2;
    };

    Some(Selection {
        span,
        quote: TextQuoteSelector::new(exact.to_string(), prefix.to_string(), suffix.to_string()),
        position: TextPositionSelector::new(span.start as u64, span.end as u64),
    })
}

/// Whether the occurrence at byte `at`, `len` bytes long, has exactly
/// `prefix` before it and `suffix` after it.
///
/// The one test of agreement, used both to make the context unique here and
/// to keep matching occurrences in `anchor`, so that a quote made on a
/// document finds itself, and only itself, on that document.
pub(crate) fn surrounded_by(text: &str, at: usize, len: usize, prefix: &str, suffix: &str) -> bool {
    text[..at].ends_with(prefix) && text[at + len..].starts_with(suffix)
}

/// Byte where a prefix of `context` code points before `start` begins.
///
/// Rounded *towards* the quote onto a grapheme boundary, so the prefix never
/// begins halfway through a cluster and never grows past `context`. `start`
/// itself is already a boundary, so the rounding cannot overshoot it.
fn prefix_start(projection: &Projection, start: usize, context: usize) -> usize {
    projection.ceil(projection.byte(start.saturating_sub(context)))
}

/// Byte where a suffix of `context` code points after `end` ends. See
/// `prefix_start`.
fn suffix_end(projection: &Projection, end: usize, context: usize) -> usize {
    projection.floor(projection.byte(end.saturating_add(context).min(projection.len())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quote(text: &str, start: usize, end: usize) -> (String, String, String) {
        let selection = select(&Projection::new(text), Span::new(start, end)).unwrap();
        let q = selection.quote;
        (q.exact, q.prefix.unwrap(), q.suffix.unwrap())
    }

    #[test]
    fn prefix_and_suffix_start_at_32_code_points() {
        let text = format!("{}QUOTE{}", "p".repeat(40), "s".repeat(40));
        let (exact, prefix, suffix) = quote(&text, 40, 45);
        assert_eq!(exact, "QUOTE");
        assert_eq!(prefix, "p".repeat(32));
        assert_eq!(suffix, "s".repeat(32));
    }

    #[test]
    fn context_is_empty_at_the_edges_of_the_document() {
        assert_eq!(
            quote("whole text", 0, 10),
            ("whole text".into(), String::new(), String::new())
        );
    }

    #[test]
    fn context_is_counted_in_code_points() {
        // Thirty-two script capitals are 128 bytes and 64 UTF-16 code units;
        // the prefix is all of them and nothing more.
        let a = "\u{1D49C}";
        let text = format!("x{}Q", a.repeat(32));
        let (_, prefix, _) = quote(&text, 33, 34);
        assert_eq!(prefix, a.repeat(32));
    }

    #[test]
    fn context_does_not_begin_inside_a_grapheme_cluster() {
        // Code point 32 before the quote is the accent of "é": the prefix
        // starts after the whole cluster rather than on a bare accent.
        let text = format!("e\u{301}{}Q", "a".repeat(31));
        let (_, prefix, _) = quote(&text, 33, 34);
        assert_eq!(prefix, "a".repeat(31));

        // And the suffix stops before a cluster it cannot take whole.
        let text = format!("Q{}e\u{301}", "a".repeat(31));
        let (_, _, suffix) = quote(&text, 0, 1);
        assert_eq!(suffix, "a".repeat(31));
    }

    #[test]
    fn the_span_widens_to_whole_graphemes() {
        let selection = select(&Projection::new("cafe\u{301}!"), Span::new(0, 4)).unwrap();
        assert_eq!(selection.span, Span::new(0, 5));
        assert_eq!(selection.quote.exact, "cafe\u{301}");
        assert_eq!(selection.position, TextPositionSelector::new(0, 5));
    }

    #[test]
    fn context_grows_until_the_quote_is_unique() {
        // The same 40 characters precede both occurrences, and the same 40
        // follow them; only what lies further out tells them apart.
        let around = "x".repeat(40);
        let text = format!("A{around}quote{around}B{around}quote{around}C{around}");
        let second = text.rfind("quote").unwrap();
        let (_, prefix, suffix) = quote(&text, second, second + 5);
        assert_eq!(prefix.chars().count(), 64);
        assert_eq!(suffix.chars().count(), 64);
        assert!(prefix.starts_with('x') && prefix.contains('B'));
    }

    #[test]
    fn context_stops_growing_at_256() {
        let around = "x".repeat(300);
        let text = format!("{around}quote{around}quote{around}");
        let (_, prefix, suffix) = quote(&text, 300, 305);
        assert_eq!(prefix.chars().count(), 256);
        assert_eq!(suffix.chars().count(), 256);
    }

    #[test]
    fn overlapping_occurrences_count_as_others() {
        // In "aaa" the quote "aa" at 1 overlaps the one at 0. Missing it
        // would leave the prefix empty and the quote matching both.
        let (_, prefix, suffix) = quote("aaa", 1, 3);
        assert_eq!((prefix.as_str(), suffix.as_str()), ("a", ""));
    }

    #[test]
    fn nothing_is_selected_from_an_empty_or_outside_span() {
        let p = Projection::new("abc");
        assert_eq!(select(&p, Span::new(1, 1)), None);
        assert_eq!(select(&p, Span::new(2, 4)), None);
        assert_eq!(select(&p, Span::new(2, 1)), None);
    }

    #[test]
    fn the_target_carries_both_selectors_and_the_state() {
        let selection = select(&Projection::new("some text"), Span::new(5, 9)).unwrap();
        let target = selection.into_target(
            "ni:///sha-256;x".to_string(),
            Some("2026-10-10T18:20:00Z".to_string()),
        );
        assert_eq!(target.source_iri(), Some("ni:///sha-256;x"));
        assert_eq!(target.quote().map(|q| q.exact.as_str()), Some("text"));
        assert_eq!(target.position(), Some(&TextPositionSelector::new(5, 9)));
        assert_eq!(
            target.source_dates().collect::<Vec<_>>(),
            vec!["2026-10-10T18:20:00Z"]
        );
    }
}
