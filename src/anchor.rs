//! Finding where a target lies in a projection.
//!
//! The order is the specification's (*Anchoring order*), with states before
//! selectors as the REC requires:
//!
//! 1. If a `TimeState` matches the loaded file, try the `TextPositionSelector`,
//!    and accept it only if the text at those offsets is the quote.
//! 2. Otherwise search for the quote, and keep the occurrences whose
//!    surroundings agree with `prefix` and `suffix`, or every occurrence if
//!    none agree.
//! 3. Otherwise search again with every whitespace run treated as equal.
//! 4. Otherwise search for the quote approximately: a typo fixed, a number
//!    corrected. See `by_fuzzy_quote` for how little it tolerates.
//! 5. Otherwise the target is unanchored.
//!
//! Agreement means the text before an occurrence ends with the whole `prefix`
//! (and likewise after it with `suffix`). In step 2 that is tried first
//! exactly and then with whitespace runs treated as equal, before falling
//! back to every occurrence: the third step's tolerance, applied to the
//! context. Without it, a repeated quote whose *surroundings* Pandoc
//! re-wrapped would come back ambiguous although its context still tells the
//! occurrences apart word for word.
//!
//! Nothing looser than that. A test that accepted a few shared characters
//! would pick out a single occurrence on weak evidence, and an annotation
//! confidently attached to the wrong sentence is worse than one flagged as
//! ambiguous. Approximate matching came in as a step of its own, the fourth,
//! rather than by loosening this one, and it is held to the same rule: when
//! it cannot tell two places apart, it finds neither.

use crate::model::{SpecificResource, TextQuoteSelector};
use crate::projection::{Folded, Projection, Span, fold};
use crate::select::surrounded_by;
use crate::time::instant;

/// Where a target was found, or why it was not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Anchoring {
    /// One span, or several when the quote occurs more than once and nothing
    /// tells the occurrences apart: the REC says such a quote SHOULD select
    /// all of them. The sidebar flags these as ambiguous.
    Anchored {
        spans: Vec<Span>,
        method: Method,
    },
    Unanchored(Unanchored),
}

impl Anchoring {
    pub fn spans(&self) -> &[Span] {
        match self {
            Anchoring::Anchored { spans, .. } => spans,
            Anchoring::Unanchored(_) => &[],
        }
    }

    pub fn is_ambiguous(&self) -> bool {
        self.spans().len() > 1
    }
}

/// Which step of the anchoring order found the target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// The state matched the loaded file, and the position held the quote.
    Position,
    /// The quote, as it is.
    Quote,
    /// The quote, with whitespace runs treated as equal.
    Whitespace,
    /// The quote, approximately.
    Fuzzy,
    /// An element, by its CSS selector: found by the interface, which has
    /// the document's elements, at the element's beginning.
    Element,
    /// The whole document, before everything in it.
    Document,
}

/// Why a target could not be anchored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unanchored {
    /// There is no `TextQuoteSelector`, and no position a matching state
    /// vouches for. A target selected some other way (CSS, XPath, a range)
    /// lands here.
    NoSelector,
    /// The quote is not in the document, even with whitespace folded.
    NotFound,
    /// A reply to an annotation that is not here, deleted or never shared,
    /// directly or through the replies between them.
    Orphan,
}

impl std::fmt::Display for Unanchored {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unanchored::NoSelector => f.write_str("no quote or position selector to anchor by"),
            Unanchored::NotFound => f.write_str("the quoted text is not in this document"),
            Unanchored::Orphan => f.write_str("the annotation it replies to is not here"),
        }
    }
}

/// Anchor `target` in `projection`, the text of a file last modified at
/// `modified` (an `xsd:dateTime`, or `None` when unknown).
pub fn anchor(
    projection: &Projection,
    target: &SpecificResource,
    modified: Option<&str>,
) -> Anchoring {
    // An empty `exact` is not a quote. Searched for, it would occur at every
    // position in the document.
    let quote = target.quote().filter(|quote| !quote.exact.is_empty());

    if let Some(span) = by_position(projection, target, quote, modified) {
        return Anchoring::Anchored {
            spans: vec![span],
            method: Method::Position,
        };
    }
    let Some(quote) = quote else {
        return Anchoring::Unanchored(Unanchored::NoSelector);
    };
    if let Some(spans) = by_quote(projection, quote) {
        return Anchoring::Anchored {
            spans,
            method: Method::Quote,
        };
    }
    if let Some(spans) = by_folded_quote(projection, quote) {
        return Anchoring::Anchored {
            spans,
            method: Method::Whitespace,
        };
    }
    if let Some(span) = by_fuzzy_quote(projection, quote) {
        return Anchoring::Anchored {
            spans: vec![span],
            method: Method::Fuzzy,
        };
    }
    Anchoring::Unanchored(Unanchored::NotFound)
}

/// Step 1: the position, if a state says it counts in this very file.
///
/// Without a quote to check it against, a position is taken on the state's
/// word alone. A target carrying only a position is one the REC describes,
/// and the state is exactly the promise that the offsets still hold.
fn by_position(
    projection: &Projection,
    target: &SpecificResource,
    quote: Option<&TextQuoteSelector>,
    modified: Option<&str>,
) -> Option<Span> {
    let loaded = instant(modified?)?;
    if !target
        .source_dates()
        .filter_map(instant)
        .any(|date| date == loaded)
    {
        return None;
    }

    let position = target.position()?;
    let span = Span::new(
        usize::try_from(position.start).ok()?,
        usize::try_from(position.end).ok()?,
    );
    let text = projection.get(span).filter(|text| !text.is_empty())?;
    match quote {
        Some(quote) if quote.exact != text => None,
        _ => Some(span),
    }
}

/// Step 2: the quote as it is.
fn by_quote(projection: &Projection, quote: &TextQuoteSelector) -> Option<Vec<Span>> {
    let text = projection.as_str();
    let (exact, prefix, suffix) = parts(quote);
    let found = projection.find_all(exact);
    if found.is_empty() {
        return None;
    }
    let kept = keep_agreeing(
        found,
        |at| surrounded_by(text, at, exact.len(), prefix, suffix),
        |at| {
            ends_with_folded(&text[..at], prefix)
                && starts_with_folded(&text[at + exact.len()..], suffix)
        },
    );
    Some(
        kept.into_iter()
            .map(|at| {
                Span::new(
                    projection.code_point(at),
                    projection.code_point(at + exact.len()),
                )
            })
            .collect(),
    )
}

/// Step 3: the quote with whitespace runs folded to one space, in the quote
/// and in the document alike.
///
/// The quote and its context are also trimmed, because folding them apart
/// from the document is not the same as folding them in place: a prefix
/// ending in a space and a quote starting with one were one run on the page.
/// What is found is mapped back, so the span covers the whitespace actually
/// there.
fn by_folded_quote(projection: &Projection, quote: &TextQuoteSelector) -> Option<Vec<Span>> {
    let (exact, prefix, suffix) = parts(quote);
    let (exact, prefix, suffix) = (fold(exact), fold(prefix), fold(suffix));
    let (exact, prefix, suffix) = (exact.trim(), prefix.trim(), suffix.trim());
    if exact.is_empty() {
        return None;
    }

    let folded = Folded::of(projection);
    let text = folded.projection.as_str();
    let found = folded.projection.find_all(exact);
    if found.is_empty() {
        return None;
    }
    // The document is folded already, so trimming is all the tolerance left
    // to apply; the second test would only repeat the first.
    let agrees = |at: usize| {
        text[..at].trim_end().ends_with(prefix)
            && text[at + exact.len()..].trim_start().starts_with(suffix)
    };
    let kept = keep_agreeing(found, agrees, agrees);
    Some(
        kept.into_iter()
            .map(|at| {
                folded.original(Span::new(
                    folded.projection.code_point(at),
                    folded.projection.code_point(at + exact.len()),
                ))
            })
            .collect(),
    )
}

/// The shortest quote searched for approximately, in code points. Shorter
/// is a word or two, one edit away from too many other words.
const FUZZY_SHORTEST: usize = 10;

/// Code points of quote per edit tolerated: one edit in ten.
const FUZZY_RATE: usize = 10;

/// The largest search tried, in quote × document code points. Each costs a
/// cell of the table; past this, the answer is too slow to be worth having.
const FUZZY_CELLS: usize = 50_000_000;

/// Step 4: the quote approximately, as when a collaborator fixes a typo or
/// corrects a number inside it.
///
/// Sellers' algorithm over the folded text, as in step 3: the fewest edits
/// (characters inserted, deleted or replaced) that turn the quote into some
/// stretch of the document, for every place the stretch could end. A quote
/// of fewer than [`FUZZY_SHORTEST`] code points is not searched, and at most
/// one edit per [`FUZZY_RATE`] is tolerated.
///
/// The closest match wins only if no other is as close. If several are,
/// their context decides, folded as in step 2, and if it does not single one
/// out, nothing is found: two near misses are no evidence for either.
fn by_fuzzy_quote(projection: &Projection, quote: &TextQuoteSelector) -> Option<Span> {
    let (exact, prefix, suffix) = parts(quote);
    let pattern: Vec<char> = fold(exact).trim().chars().collect();
    let m = pattern.len();
    if m < FUZZY_SHORTEST {
        return None;
    }
    let budget = m / FUZZY_RATE;
    let folded = Folded::of(projection);
    let text: Vec<char> = folded.projection.as_str().chars().collect();
    if m.saturating_mul(text.len()) > FUZZY_CELLS {
        return None;
    }

    // One column of the table at a time: `cost[i]` is the fewest edits that
    // turn `pattern[..i]` into text ending at the current position, and
    // `start[i]` is where that text starts. Ties go to the later start, the
    // shorter stretch.
    let mut cost: Vec<usize> = (0..=m).collect();
    let mut start: Vec<usize> = vec![0; m + 1];
    let mut found: Vec<(usize, usize, usize)> = Vec::new();
    for (j, &c) in text.iter().enumerate() {
        let mut diagonal = (cost[0], start[0]);
        cost[0] = 0;
        start[0] = j + 1;
        for i in 1..=m {
            let left = (cost[i], start[i]);
            let up = (cost[i - 1], start[i - 1]);
            let best = [
                (diagonal.0 + usize::from(pattern[i - 1] != c), diagonal.1),
                (left.0 + 1, left.1),
                (up.0 + 1, up.1),
            ]
            .into_iter()
            .min_by_key(|&(cost, start)| (cost, std::cmp::Reverse(start)))
            .unwrap_or(left);
            diagonal = left;
            (cost[i], start[i]) = best;
        }
        if cost[m] <= budget {
            found.push((cost[m], start[m], j + 1));
        }
    }

    // Neighbouring ends describe one place; keep the best of each.
    let mut places: Vec<(usize, usize, usize)> = Vec::new();
    for candidate in found {
        match places.last_mut() {
            Some(place) if candidate.1 < place.2 => {
                let closer =
                    |(cost, start, end): (usize, usize, usize)| (cost, (end - start).abs_diff(m));
                if closer(candidate) < closer(*place) {
                    *place = candidate;
                }
            }
            _ => places.push(candidate),
        }
    }
    let best = places.iter().map(|place| place.0).min()?;
    let closest: Vec<&(usize, usize, usize)> =
        places.iter().filter(|place| place.0 == best).collect();
    let chosen = match closest.as_slice() {
        [only] => *only,
        several => {
            let folded_text = folded.projection.as_str();
            let byte = |cp: usize| folded.projection.byte(cp);
            let agreeing: Vec<&&(usize, usize, usize)> = several
                .iter()
                .filter(|(_, start, end)| {
                    ends_with_folded(&folded_text[..byte(*start)], prefix)
                        && starts_with_folded(&folded_text[byte(*end)..], suffix)
                })
                .collect();
            match agreeing.as_slice() {
                [only] => **only,
                _ => return None,
            }
        }
    };
    Some(folded.original(Span::new(chosen.1, chosen.2)))
}

fn parts(quote: &TextQuoteSelector) -> (&str, &str, &str) {
    (
        &quote.exact,
        quote.prefix.as_deref().unwrap_or(""),
        quote.suffix.as_deref().unwrap_or(""),
    )
}

/// The occurrences that agree with their context exactly; failing that, those
/// that agree with whitespace folded; failing that, all of them.
///
/// "None agree" is the common case after an edit near the quote, and when the
/// quote is unique it is no reason to lose the annotation.
fn keep_agreeing(
    found: Vec<usize>,
    exactly: impl Fn(usize) -> bool,
    folded: impl Fn(usize) -> bool,
) -> Vec<usize> {
    for agrees in [&exactly as &dyn Fn(usize) -> bool, &folded] {
        let agreeing: Vec<usize> = found.iter().copied().filter(|&at| agrees(at)).collect();
        if !agreeing.is_empty() {
            return agreeing;
        }
    }
    found
}

/// Whether `text` ends with `pattern` when every whitespace run in either
/// counts as one space, and whitespace at either end of `pattern`, or at the
/// end of `text`, does not count at all.
///
/// Walks back from the end only as far as the pattern reaches, so testing an
/// occurrence costs the length of its context, not of the document before it.
fn ends_with_folded(text: &str, pattern: &str) -> bool {
    folded_prefix_of(text.chars().rev(), pattern.trim().chars().rev())
}

/// `ends_with_folded`, at the other end.
fn starts_with_folded(text: &str, pattern: &str) -> bool {
    folded_prefix_of(text.chars(), pattern.trim().chars())
}

/// Whether `pattern` (already trimmed) is a prefix of `text` once leading
/// whitespace of `text` is skipped and whitespace runs are compared as one.
fn folded_prefix_of(text: impl Iterator<Item = char>, pattern: impl Iterator<Item = char>) -> bool {
    let mut text = text.skip_while(|c| c.is_whitespace()).peekable();
    let mut pattern = pattern.peekable();
    while let Some(p) = pattern.next() {
        if p.is_whitespace() {
            while pattern.next_if(|c| c.is_whitespace()).is_some() {}
            if !text.next().is_some_and(char::is_whitespace) {
                return false;
            }
            while text.next_if(|c| c.is_whitespace()).is_some() {}
        } else if text.next() != Some(p) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Selector, State, TextPositionSelector, TimeState};
    use crate::select::select;

    const LOADED: &str = "2026-10-10T18:20:00Z";

    fn target(exact: &str, prefix: &str, suffix: &str) -> SpecificResource {
        SpecificResource::new(
            "urn:example".to_string(),
            None,
            vec![Selector::TextQuote(TextQuoteSelector::new(
                exact.to_string(),
                prefix.to_string(),
                suffix.to_string(),
            ))],
        )
    }

    /// `target` with a position and a state from `date`.
    fn positioned(exact: &str, start: u64, end: u64, date: &str) -> SpecificResource {
        let mut t = target(exact, "", "");
        t.state = Some(crate::model::OneOrMany::One(State::Time(TimeState::new(
            date.to_string(),
        ))));
        if let Some(crate::model::OneOrMany::Many(selectors)) = &mut t.selector {
            selectors.push(Selector::TextPosition(TextPositionSelector::new(
                start, end,
            )));
        }
        t
    }

    fn found(spans: &[(usize, usize)], method: Method) -> Anchoring {
        Anchoring::Anchored {
            spans: spans.iter().map(|&(s, e)| Span::new(s, e)).collect(),
            method,
        }
    }

    // ------------------------------------------------------- 1. position

    #[test]
    fn a_matching_state_lets_the_position_decide() {
        // Two identical occurrences that no context can tell apart; the
        // position picks the second.
        let p = Projection::new("same same");
        let t = positioned("same", 5, 9, LOADED);
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(5, 9)], Method::Position)
        );
    }

    #[test]
    fn states_are_compared_as_instants() {
        let p = Projection::new("same same");
        let t = positioned("same", 5, 9, "2026-10-10T20:20:00+02:00");
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(5, 9)], Method::Position)
        );
    }

    #[test]
    fn a_position_that_no_longer_holds_the_quote_is_not_trusted() {
        // Same time stamp, different text: the file was edited within the
        // second, or copied over. The quote takes over.
        let p = Projection::new("other text, then same");
        let t = positioned("same", 0, 4, LOADED);
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(17, 21)], Method::Quote)
        );
    }

    #[test]
    fn a_different_state_leaves_the_position_unused() {
        let p = Projection::new("same same");
        let t = positioned("same", 5, 9, "2026-01-01T00:00:00Z");
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(0, 4), (5, 9)], Method::Quote)
        );
        // And so does not knowing when the file was modified.
        assert_eq!(
            anchor(&p, &t, None),
            found(&[(0, 4), (5, 9)], Method::Quote)
        );
    }

    #[test]
    fn a_position_beyond_the_text_is_not_trusted() {
        let p = Projection::new("same");
        let t = positioned("same", 5, 9, LOADED);
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(0, 4)], Method::Quote)
        );
    }

    #[test]
    fn a_position_alone_is_taken_on_the_state_s_word() {
        let p = Projection::new("abcdef");
        let t = SpecificResource::new(
            "urn:example".to_string(),
            Some(State::Time(TimeState::new(LOADED.to_string()))),
            vec![Selector::TextPosition(TextPositionSelector::new(2, 4))],
        );
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(2, 4)], Method::Position)
        );
        assert_eq!(
            anchor(&p, &t, None),
            Anchoring::Unanchored(Unanchored::NoSelector)
        );
    }

    // ---------------------------------------------------------- 2. quote

    #[test]
    fn context_picks_out_the_occurrence() {
        let p = Projection::new("a cat sat; the cat ran");
        assert_eq!(
            anchor(&p, &target("cat", "the ", " ran"), None),
            found(&[(15, 18)], Method::Quote)
        );
    }

    #[test]
    fn when_no_occurrence_agrees_all_are_kept() {
        let p = Projection::new("a cat sat; the cat ran");
        let anchoring = anchor(&p, &target("cat", "my ", " slept"), None);
        assert_eq!(anchoring, found(&[(2, 5), (15, 18)], Method::Quote));
        assert!(anchoring.is_ambiguous());
    }

    #[test]
    fn a_unique_quote_survives_changed_context() {
        let p = Projection::new("the value converges quickly");
        assert_eq!(
            anchor(&p, &target("converges", "the result ", " at rate"), None),
            found(&[(10, 19)], Method::Quote)
        );
    }

    #[test]
    fn spans_are_in_code_points() {
        let p = Projection::new("\u{1D49C} and \u{1D49C}x");
        assert_eq!(
            anchor(&p, &target("\u{1D49C}x", "", ""), None),
            found(&[(6, 8)], Method::Quote)
        );
    }

    #[test]
    fn an_empty_quote_anchors_nowhere() {
        let p = Projection::new("text");
        assert_eq!(
            anchor(&p, &target("", "", ""), None),
            Anchoring::Unanchored(Unanchored::NoSelector)
        );
    }

    // ------------------------------------------------------ 3. whitespace

    #[test]
    fn rewrapped_lines_are_found_by_folding_whitespace() {
        // Pandoc re-wrapped the paragraph: the quote's space is now a
        // newline and an indent, and the span covers them.
        let p = Projection::new("converges at rate\n    O(1/n). This");
        assert_eq!(
            anchor(&p, &target("rate O(1/n)", "converges at ", ". This"), None),
            found(&[(13, 28)], Method::Whitespace)
        );
    }

    #[test]
    fn rewrapped_context_still_picks_out_the_occurrence() {
        // The quote itself is untouched; only the line break before it
        // moved. Exact agreement fails for both occurrences, folded agreement
        // holds for one, and that one is kept rather than both.
        let p = Projection::new("one\nword here, two\n word there");
        assert_eq!(
            anchor(&p, &target("word", "two  ", " there"), None),
            found(&[(20, 24)], Method::Quote)
        );
    }

    #[test]
    fn folded_context_picks_out_a_rewrapped_quote() {
        let p = Projection::new("a rate\nO here; b rate\n  O there");
        assert_eq!(
            anchor(&p, &target("rate O", "b ", " there"), None),
            found(&[(17, 25)], Method::Whitespace)
        );
    }

    #[test]
    fn folded_comparison_needs_whitespace_where_the_pattern_has_it() {
        assert!(ends_with_folded("x two\n ", "two "));
        assert!(ends_with_folded("one  two", " one two"));
        assert!(!ends_with_folded("onetwo", "one two"));
        assert!(!ends_with_folded("one two", "one  twox"));
        assert!(starts_with_folded("\n there it", " there"));
        assert!(starts_with_folded("anything", "  "));
        assert!(!starts_with_folded("the re", "there"));
    }

    // ------------------------------------------------------------ 4. fuzzy

    #[test]
    fn a_fixed_typo_is_found_approximately() {
        let p = Projection::new("We estimate the variance by resampling.");
        assert_eq!(
            anchor(
                &p,
                &target("estimate the varaince by", "We ", " resampling"),
                None
            ),
            found(&[(3, 27)], Method::Fuzzy)
        );
    }

    #[test]
    fn approximate_search_also_folds_whitespace() {
        let p = Projection::new("We estimate the\n    variance by resampling.");
        assert_eq!(
            anchor(&p, &target("estimate the varaince by", "", ""), None),
            // The span covers the line break and indent actually there.
            found(&[(3, 31)], Method::Fuzzy)
        );
    }

    #[test]
    fn more_than_one_edit_in_ten_is_not_found() {
        // Four inserted characters in a quote of 29.
        let p = Projection::new("We say the estimator is unbiased here.");
        assert_eq!(
            anchor(&p, &target("the estimator is not unbiased", "", ""), None),
            Anchoring::Unanchored(Unanchored::NotFound)
        );
    }

    #[test]
    fn a_short_quote_is_not_searched_approximately() {
        let p = Projection::new("the cut sat on the mat");
        assert_eq!(
            anchor(&p, &target("the cat", "", ""), None),
            Anchoring::Unanchored(Unanchored::NotFound)
        );
    }

    #[test]
    fn two_equally_close_places_are_told_apart_by_context_or_not_at_all() {
        let p =
            Projection::new("we estimate the variance today and we estimate the variance tomorrow");
        // Both places are two edits away; the suffix picks the first.
        assert_eq!(
            anchor(&p, &target("estimate the varaince", "we ", " today"), None),
            found(&[(3, 24)], Method::Fuzzy)
        );
        // A suffix neither has: no evidence for either.
        assert_eq!(
            anchor(&p, &target("estimate the varaince", "we ", " never"), None),
            Anchoring::Unanchored(Unanchored::NotFound)
        );
    }

    #[test]
    fn a_quote_that_is_gone_is_unanchored() {
        let p = Projection::new("entirely different");
        assert_eq!(
            anchor(&p, &target("converges", "", ""), None),
            Anchoring::Unanchored(Unanchored::NotFound)
        );
    }

    #[test]
    fn a_target_selected_some_other_way_is_unanchored() {
        let t = SpecificResource::new(
            "http://example.org/page1.html".to_string(),
            None,
            vec![Selector::Other(serde_json::json!({
                "type": "XPathSelector",
                "value": "/html/body/p[2]/table/tr[2]/td[3]/span"
            }))],
        );
        assert_eq!(
            anchor(&Projection::new("text"), &t, None),
            Anchoring::Unanchored(Unanchored::NoSelector)
        );
    }

    // ------------------------------------------------------ round trips

    #[test]
    fn every_selection_anchors_back_to_itself() {
        // Repeats, overlaps and multi-byte clusters, short enough that every
        // span can be tried. Without a state this is the quote path alone,
        // so it checks that `select` makes context that `anchor` agrees with.
        let p = Projection::new("the cat, the hat; the cat é \u{1D49C} the cat!");
        for start in 0..p.len() {
            for end in start + 1..=p.len() {
                let Some(selection) = select(&p, Span::new(start, end)) else {
                    continue;
                };
                let span = selection.span;
                let t = selection.into_target("urn:example".to_string(), None);
                assert_eq!(
                    anchor(&p, &t, None),
                    found(&[(span.start, span.end)], Method::Quote),
                    "span {start}..{end}"
                );
            }
        }
    }

    #[test]
    fn a_selection_on_the_same_file_anchors_by_position() {
        let p = Projection::new("same same");
        let selection = select(&p, Span::new(5, 9)).unwrap();
        let t = selection.into_target("urn:example".to_string(), Some(LOADED.to_string()));
        assert_eq!(
            anchor(&p, &t, Some(LOADED)),
            found(&[(5, 9)], Method::Position)
        );
    }
}
