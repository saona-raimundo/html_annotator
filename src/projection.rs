//! The text that offsets and quotes are measured against.
//!
//! The projection itself is built from the DOM by the app: the `data` of every
//! Text node under `<body>` in document order, minus scripts, styles and the
//! hidden TeX of MathML (see the specification, *Text projection*). This
//! module only receives the string, and answers questions about it.
//!
//! Offsets count Unicode code points, which the REC makes a MUST. Rust strings
//! index by UTF-8 byte and the DOM by UTF-16 code unit, so every [`Span`]
//! crossing this crate's boundary is in code points, and the conversion to
//! bytes happens here and nowhere else.

use unicode_segmentation::GraphemeCursor;

/// A half-open range of code points in a projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Span { start, end }
    }

    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the two share at least one code point.
    pub fn overlaps(&self, other: Span) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Widen so that no atom is cut: an end that falls strictly inside an
    /// atom moves out to the atom's edge.
    ///
    /// Atoms are the parts of the text that are quoted whole or not at all,
    /// the formulas of a document. A quote holding half of `O(1/n)` is not
    /// something a reader meant, and it would leave the Markdown export
    /// nothing to substitute TeX for. `atoms` must be in order and must not
    /// overlap, as the formulas of a document are.
    pub fn widen_over(self, atoms: impl IntoIterator<Item = Span>) -> Span {
        let mut widened = self;
        for atom in atoms {
            if atom.start < self.start && self.start < atom.end {
                widened.start = atom.start;
            }
            if atom.start < self.end && self.end < atom.end {
                widened.end = atom.end;
            }
        }
        widened
    }

    /// The parts of this span that no atom covers, in order and non-empty.
    ///
    /// Highlights are painted on these, and the atoms are marked whole by
    /// other means: browsers do not paint `::highlight()` on stretchy MathML
    /// operators (see `escalations/mathml-highlight`). `atoms` must be in
    /// order and must not overlap.
    pub fn split_around(self, atoms: impl IntoIterator<Item = Span>) -> Vec<Span> {
        let mut pieces = Vec::new();
        let mut from = self.start;
        for atom in atoms {
            if atom.end <= from || atom.is_empty() {
                continue;
            }
            if atom.start >= self.end {
                break;
            }
            if atom.start > from {
                pieces.push(Span::new(from, atom.start));
            }
            from = from.max(atom.end);
        }
        if from < self.end {
            pieces.push(Span::new(from, self.end));
        }
        pieces
    }
}

/// How many of `spans` cover each stretch of text: every stretch at least
/// one covers, in order, with that count, next to each other only where the
/// count changes. Spans that merely touch do not overlap.
///
/// Where annotations overlap, their highlights show darker, as strokes of a
/// translucent highlighter do where they cross, so that a word annotated
/// inside an annotated paragraph can be seen: the interface paints each
/// count in its own colour.
pub fn coverage(spans: &[Span]) -> Vec<(Span, usize)> {
    let mut edges: Vec<(usize, isize)> = Vec::with_capacity(spans.len() * 2);
    for span in spans.iter().filter(|span| !span.is_empty()) {
        edges.push((span.start, 1));
        edges.push((span.end, -1));
    }
    edges.sort_unstable();
    let mut stretches: Vec<(Span, usize)> = Vec::new();
    let (mut depth, mut from) = (0isize, 0);
    for (at, change) in edges {
        // Only a stretch with text counts: where one span ends and another
        // starts, or two start together, nothing lies between the edges.
        if depth > 0 && at > from {
            let count = depth as usize;
            match stretches.last_mut() {
                Some((last, same)) if last.end == from && *same == count => last.end = at,
                _ => stretches.push((Span::new(from, at), count)),
            }
        }
        depth += change;
        from = at;
    }
    stretches
}

/// [`coverage`], with each stretch also taking the key of the shortest of
/// the spans over it, the later of those as long: of an annotation inside
/// another, the inner one's, whatever their order. The interface keys spans
/// by colour, so that a word annotated in blue inside a yellow paragraph
/// shows blue, darker for the overlap.
pub fn coverage_with<K: Copy + PartialEq>(spans: &[(Span, K)]) -> Vec<(Span, usize, K)> {
    let spans: Vec<&(Span, K)> = spans.iter().filter(|(span, _)| !span.is_empty()).collect();
    let mut edges: Vec<usize> = spans
        .iter()
        .flat_map(|(span, _)| [span.start, span.end])
        .collect();
    edges.sort_unstable();
    edges.dedup();
    let mut stretches: Vec<(Span, usize, K)> = Vec::new();
    for pair in edges.windows(2) {
        let stretch = Span::new(pair[0], pair[1]);
        let over = spans
            .iter()
            .copied()
            .filter(|(span, _)| span.start <= stretch.start && stretch.end <= span.end);
        let (count, shortest) = over.fold((0, None::<&(Span, K)>), |(count, best), this| {
            let shorter = best.is_none_or(|(best, _)| this.0.len() <= best.len());
            (count + 1, if shorter { Some(this) } else { best })
        });
        let Some(&(_, key)) = shortest else {
            continue;
        };
        match stretches.last_mut() {
            Some((last, same, was))
                if last.end == stretch.start && *same == count && *was == key =>
            {
                last.end = stretch.end
            }
            _ => stretches.push((stretch, count, key)),
        }
    }
    stretches
}

/// How many code points apart the byte offsets in `Projection::marks` are.
///
/// Converting an offset scans at most this many characters. Indexing every
/// code point instead would cost eight bytes per character of the document to
/// save a few dozen steps per conversion, and conversions happen a handful of
/// times per annotation.
const STRIDE: usize = 64;

/// The document text, indexed by code point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    text: String,
    /// Byte offset of code point `i * STRIDE`, for every `i`.
    marks: Vec<usize>,
    /// Length in code points.
    len: usize,
}

impl Projection {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let mut marks = Vec::with_capacity(text.len() / STRIDE + 1);
        let mut len = 0;
        for (i, (byte, _)) in text.char_indices().enumerate() {
            if i % STRIDE == 0 {
                marks.push(byte);
            }
            len = i + 1;
        }
        Projection { text, marks, len }
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Length in code points.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The text of `span`, or `None` if it does not lie within the projection.
    pub fn get(&self, span: Span) -> Option<&str> {
        if span.start > span.end || span.end > self.len {
            return None;
        }
        Some(&self.text[self.byte(span.start)..self.byte(span.end)])
    }

    /// Widen `span` outward to grapheme cluster boundaries, clamped to the
    /// projection.
    ///
    /// The REC says a selection SHOULD NOT split a grapheme cluster: half of
    /// "é" written as `e` + U+0301, or one person of a family emoji, is not
    /// something a reader meant to quote. Outward, because a selection that
    /// touches a cluster is about it.
    pub fn snap(&self, span: Span) -> Span {
        let end = span.end.min(self.len);
        let start = span.start.min(end);
        Span {
            start: self.code_point(self.floor(self.byte(start))),
            end: self.code_point(self.ceil(self.byte(end))),
        }
    }

    /// Byte offset of code point `cp`, which must be at most `len`.
    pub(crate) fn byte(&self, cp: usize) -> usize {
        if cp >= self.len {
            return self.text.len();
        }
        let base = self.marks[cp / STRIDE];
        let skip = cp % STRIDE;
        match self.text[base..].char_indices().nth(skip) {
            Some((offset, _)) => base + offset,
            None => self.text.len(),
        }
    }

    /// Code point at byte offset `byte`, which must be a character boundary.
    pub(crate) fn code_point(&self, byte: usize) -> usize {
        let i = self.marks.partition_point(|&mark| mark <= byte);
        if i == 0 {
            return 0;
        }
        let base = self.marks[i - 1];
        (i - 1) * STRIDE + self.text[base..byte].chars().count()
    }

    /// The grapheme boundary at or before byte `at`.
    pub(crate) fn floor(&self, at: usize) -> usize {
        let mut cursor = GraphemeCursor::new(at, self.text.len(), true);
        // The whole text is one chunk starting at 0, so the cursor never asks
        // for context it was not given; an error would mean a bug here.
        if cursor.is_boundary(&self.text, 0).unwrap_or(true) {
            return at;
        }
        cursor
            .prev_boundary(&self.text, 0)
            .ok()
            .flatten()
            .unwrap_or(0)
    }

    /// The grapheme boundary at or after byte `at`.
    pub(crate) fn ceil(&self, at: usize) -> usize {
        let mut cursor = GraphemeCursor::new(at, self.text.len(), true);
        if cursor.is_boundary(&self.text, 0).unwrap_or(true) {
            return at;
        }
        cursor
            .next_boundary(&self.text, 0)
            .ok()
            .flatten()
            .unwrap_or(self.text.len())
    }

    /// Byte offsets of every occurrence of `needle`, overlapping ones included.
    ///
    /// `str::match_indices` skips overlaps: in `aaa` it finds `aa` once. A
    /// quote is a position as much as a string, so the second occurrence,
    /// starting inside the first, counts.
    pub(crate) fn find_all(&self, needle: &str) -> Vec<usize> {
        let mut found = Vec::new();
        let Some(step) = needle.chars().next().map(char::len_utf8) else {
            return found;
        };
        let mut from = 0;
        while let Some(at) = self.text[from..].find(needle) {
            found.push(from + at);
            from += at + step;
        }
        found
    }
}

/// A projection with every whitespace run folded to one space, and the way
/// back to the original.
///
/// Pandoc re-wraps source lines when a paragraph is edited, so after a
/// collaborator recompiles, a quote that spanned "rate\n  O(1/n)" may now read
/// "rate O(1/n)". Searching the folded text finds it; `origin` maps the match
/// back to the text that is actually on the page.
pub(crate) struct Folded {
    pub projection: Projection,
    /// For each code point of the folded text, where it starts in the
    /// original.
    origin: Vec<usize>,
    /// Length of the original in code points.
    original_len: usize,
}

impl Folded {
    pub fn of(original: &Projection) -> Self {
        let mut text = String::with_capacity(original.text.len());
        let mut origin = Vec::with_capacity(original.len);
        let mut in_run = false;
        for (i, c) in original.text.chars().enumerate() {
            if c.is_whitespace() {
                if !in_run {
                    text.push(' ');
                    origin.push(i);
                }
                in_run = true;
            } else {
                text.push(c);
                origin.push(i);
                in_run = false;
            }
        }
        Folded {
            projection: Projection::new(text),
            origin,
            original_len: original.len,
        }
    }

    /// The span of the original text that folded `span` came from.
    ///
    /// The end maps to where the *next* folded character starts, so a match
    /// ending in a folded space covers the whole run it stood for.
    pub fn original(&self, span: Span) -> Span {
        let at = |i: usize| self.origin.get(i).copied().unwrap_or(self.original_len);
        Span {
            start: at(span.start),
            end: at(span.end),
        }
    }
}

/// `text` with every whitespace run folded to one space, as `Folded` does.
pub(crate) fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_run = false;
    for c in text.chars() {
        if c.is_whitespace() {
            if !in_run {
                out.push(' ');
            }
            in_run = true;
        } else {
            out.push(c);
            in_run = false;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// U+1D49C MATHEMATICAL SCRIPT CAPITAL A, as MathML renders `\mathcal{A}`:
    /// one code point, four UTF-8 bytes, two UTF-16 code units.
    const SCRIPT_A: &str = "\u{1D49C}";

    // ------------------------------------------------------- code points

    #[test]
    fn offsets_count_code_points_not_bytes() {
        let p = Projection::new(format!("let {SCRIPT_A} be"));
        assert_eq!(p.len(), 8);
        assert_eq!(p.get(Span::new(4, 5)), Some(SCRIPT_A));
        assert_eq!(p.get(Span::new(5, 8)), Some(" be"));
    }

    #[test]
    fn conversions_hold_across_index_marks() {
        // Long enough to cross several marks, with multi-byte characters
        // before, on and after mark boundaries.
        let text: String = (0..500)
            .map(|i| match i % 7 {
                0 => 'é',
                3 => '\u{1D49C}',
                _ => 'a',
            })
            .collect();
        let p = Projection::new(text.clone());
        let bytes: Vec<usize> = text.char_indices().map(|(b, _)| b).collect();
        for (cp, &byte) in bytes.iter().enumerate() {
            assert_eq!(p.byte(cp), byte, "byte of code point {cp}");
            assert_eq!(p.code_point(byte), cp, "code point of byte {byte}");
        }
        assert_eq!(p.byte(p.len()), text.len());
        assert_eq!(p.code_point(text.len()), p.len());
    }

    #[test]
    fn get_refuses_what_lies_outside() {
        let p = Projection::new("abc");
        assert_eq!(p.get(Span::new(0, 3)), Some("abc"));
        assert_eq!(p.get(Span::new(3, 3)), Some(""));
        assert_eq!(p.get(Span::new(2, 4)), None);
        assert_eq!(p.get(Span::new(2, 1)), None);
    }

    #[test]
    fn an_empty_projection_has_nothing_to_index() {
        let p = Projection::new("");
        assert!(p.is_empty());
        assert_eq!(p.get(Span::new(0, 0)), Some(""));
        assert_eq!(p.snap(Span::new(0, 3)), Span::new(0, 0));
    }

    // --------------------------------------------------------- graphemes

    #[test]
    fn snapping_keeps_a_combining_accent_with_its_letter() {
        // "café" with the accent as U+0301: selecting up to the "e" takes the
        // accent too, rather than quoting a bare "caf" + "e".
        let p = Projection::new("cafe\u{301} au lait");
        assert_eq!(p.snap(Span::new(0, 4)), Span::new(0, 5));
        // And a selection starting on the accent starts at its letter.
        assert_eq!(p.snap(Span::new(4, 7)), Span::new(3, 7));
    }

    #[test]
    fn snapping_keeps_a_family_emoji_whole() {
        // 👩‍👩‍👧 is five code points: three people joined by two U+200D.
        let p = Projection::new("a \u{1F469}\u{200D}\u{1F469}\u{200D}\u{1F467} b");
        assert_eq!(p.snap(Span::new(3, 4)), Span::new(2, 7));
    }

    #[test]
    fn snapping_keeps_flag_pairs_together() {
        // Regional indicators pair up from the left: 🇨🇱🇦🇹 is two flags.
        let p = Projection::new("\u{1F1E8}\u{1F1F1}\u{1F1E6}\u{1F1F9}");
        assert_eq!(p.snap(Span::new(1, 2)), Span::new(0, 2));
        assert_eq!(p.snap(Span::new(2, 3)), Span::new(2, 4));
    }

    #[test]
    fn snapping_leaves_boundaries_alone() {
        let p = Projection::new(format!("{SCRIPT_A}{SCRIPT_A}"));
        assert_eq!(p.snap(Span::new(1, 2)), Span::new(1, 2));
    }

    #[test]
    fn snapping_clamps_to_the_projection() {
        let p = Projection::new("abc");
        assert_eq!(p.snap(Span::new(1, 9)), Span::new(1, 3));
        assert_eq!(p.snap(Span::new(7, 9)), Span::new(3, 3));
    }

    // ------------------------------------------------------------ search

    #[test]
    fn find_all_counts_overlapping_occurrences() {
        let p = Projection::new("aaa");
        assert_eq!(p.find_all("aa"), vec![0, 1]);
    }

    #[test]
    fn find_all_steps_over_multi_byte_starts() {
        let p = Projection::new(format!("{SCRIPT_A}{SCRIPT_A}{SCRIPT_A}"));
        assert_eq!(p.find_all(&SCRIPT_A.repeat(2)), vec![0, 4]);
        assert!(p.find_all("").is_empty());
    }

    // ----------------------------------------------------------- folding

    #[test]
    fn folding_maps_matches_back_to_the_original_text() {
        let p = Projection::new("rate\n   O(1/n) here");
        let folded = Folded::of(&p);
        assert_eq!(folded.projection.as_str(), "rate O(1/n) here");
        // "rate O" in the folded text covers the whole run in the original.
        assert_eq!(folded.original(Span::new(0, 6)), Span::new(0, 9));
        // A match ending before the run stops before it.
        assert_eq!(folded.original(Span::new(0, 4)), Span::new(0, 4));
        // A match running to the end maps to the original's end.
        assert_eq!(folded.original(Span::new(12, 16)), Span::new(15, 19));
    }

    #[test]
    fn folding_treats_every_whitespace_character_alike() {
        // Tab, newline, no-break space and ideographic space are all runs.
        assert_eq!(fold("a\t\n b\u{A0}c\u{3000} d"), "a b c d");
    }

    // ------------------------------------------------------------ atoms

    /// Two formulas: code points 10..20 and 30..35.
    const FORMULAS: [Span; 2] = [Span { start: 10, end: 20 }, Span { start: 30, end: 35 }];

    #[test]
    fn spans_overlap_only_when_they_share_a_code_point() {
        let s = Span::new(5, 10);
        assert!(s.overlaps(Span::new(9, 12)));
        assert!(s.overlaps(Span::new(0, 6)));
        assert!(!s.overlaps(Span::new(10, 12)));
        assert!(!s.overlaps(Span::new(0, 5)));
    }

    #[test]
    fn widening_takes_a_cut_formula_whole() {
        // Ends inside a formula, from either side.
        assert_eq!(Span::new(3, 15).widen_over(FORMULAS), Span::new(3, 20));
        assert_eq!(Span::new(15, 25).widen_over(FORMULAS), Span::new(10, 25));
        // Both ends inside, in two different formulas.
        assert_eq!(Span::new(12, 32).widen_over(FORMULAS), Span::new(10, 35));
        // Both ends inside one formula.
        assert_eq!(Span::new(12, 14).widen_over(FORMULAS), Span::new(10, 20));
    }

    #[test]
    fn widening_leaves_ends_on_formula_edges_alone() {
        // A selection that stops exactly where a formula starts or ends does
        // not cut it, and must not swallow it either.
        assert_eq!(Span::new(3, 10).widen_over(FORMULAS), Span::new(3, 10));
        assert_eq!(Span::new(20, 30).widen_over(FORMULAS), Span::new(20, 30));
        assert_eq!(Span::new(10, 20).widen_over(FORMULAS), Span::new(10, 20));
    }

    #[test]
    fn splitting_keeps_what_lies_between_formulas() {
        assert_eq!(
            Span::new(3, 40).split_around(FORMULAS),
            vec![Span::new(3, 10), Span::new(20, 30), Span::new(35, 40)]
        );
        // Nothing but a formula leaves nothing to paint.
        assert_eq!(Span::new(10, 20).split_around(FORMULAS), vec![]);
        // A span that only touches a formula keeps all of itself.
        assert_eq!(
            Span::new(20, 30).split_around(FORMULAS),
            vec![Span::new(20, 30)]
        );
        // Partly covered at either end.
        assert_eq!(
            Span::new(15, 33).split_around(FORMULAS),
            vec![Span::new(20, 30)]
        );
        // No formulas at all.
        assert_eq!(
            Span::new(1, 2).split_around(std::iter::empty()),
            vec![Span::new(1, 2)]
        );
    }

    #[test]
    fn coverage_counts_the_spans_over_each_stretch() {
        // A word annotated inside an annotated paragraph.
        assert_eq!(
            coverage(&[Span::new(0, 10), Span::new(3, 5)]),
            vec![
                (Span::new(0, 3), 1),
                (Span::new(3, 5), 2),
                (Span::new(5, 10), 1)
            ]
        );
        // Two annotations on the same words, and a third across them.
        assert_eq!(
            coverage(&[Span::new(2, 6), Span::new(2, 6), Span::new(4, 9)]),
            vec![
                (Span::new(2, 4), 2),
                (Span::new(4, 6), 3),
                (Span::new(6, 9), 1)
            ]
        );
        // Given in any order, with a gap between.
        assert_eq!(
            coverage(&[Span::new(20, 25), Span::new(0, 5), Span::new(3, 8)]),
            vec![
                (Span::new(0, 3), 1),
                (Span::new(3, 5), 2),
                (Span::new(5, 8), 1),
                (Span::new(20, 25), 1)
            ]
        );
    }

    #[test]
    fn spans_that_touch_do_not_overlap() {
        // One stretch covered once, not two, and nothing darker between.
        assert_eq!(
            coverage(&[Span::new(0, 5), Span::new(5, 9)]),
            vec![(Span::new(0, 9), 1)]
        );
        assert_eq!(
            coverage(&[Span::new(4, 4), Span::new(1, 2)]),
            vec![(Span::new(1, 2), 1)]
        );
        assert_eq!(coverage(&[]), vec![]);
    }

    #[test]
    fn the_shortest_span_over_a_stretch_gives_it_its_key() {
        // A blue word inside a yellow paragraph is blue, made before or after.
        for spans in [
            [(Span::new(0, 10), 'y'), (Span::new(3, 5), 'b')],
            [(Span::new(3, 5), 'b'), (Span::new(0, 10), 'y')],
        ] {
            assert_eq!(
                coverage_with(&spans),
                vec![
                    (Span::new(0, 3), 1, 'y'),
                    (Span::new(3, 5), 2, 'b'),
                    (Span::new(5, 10), 1, 'y')
                ]
            );
        }
        // As long, the later wins; neighbours alike are one stretch, and
        // spans that touch in one key leave no seam.
        assert_eq!(
            coverage_with(&[(Span::new(2, 6), 'a'), (Span::new(2, 6), 'b')]),
            vec![(Span::new(2, 6), 2, 'b')]
        );
        assert_eq!(
            coverage_with(&[(Span::new(0, 5), 'a'), (Span::new(5, 9), 'a')]),
            vec![(Span::new(0, 9), 1, 'a')]
        );
        assert_eq!(
            coverage_with(&[(Span::new(0, 5), 'a'), (Span::new(5, 9), 'b')]),
            vec![(Span::new(0, 5), 1, 'a'), (Span::new(5, 9), 1, 'b')]
        );
        assert_eq!(coverage_with::<char>(&[(Span::new(4, 4), 'a')]), vec![]);
    }

    #[test]
    fn coverage_with_one_key_is_coverage() {
        let spans = [
            Span::new(20, 25),
            Span::new(0, 5),
            Span::new(3, 8),
            Span::new(3, 8),
            Span::new(7, 7),
            Span::new(8, 20),
        ];
        let keyed: Vec<(Span, ())> = spans.iter().map(|&span| (span, ())).collect();
        let counted: Vec<(Span, usize)> = coverage_with(&keyed)
            .into_iter()
            .map(|(span, count, ())| (span, count))
            .collect();
        assert_eq!(counted, coverage(&spans));
    }
}
