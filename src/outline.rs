//! Where a document's headings, formulas and blocks lie in its projection.
//!
//! The app reads these from the DOM alongside the projection. They are what
//! the text alone cannot say: which heading an annotation falls under, for
//! the sidebar and the Markdown export; what TeX a quoted formula was
//! written as, for the export to show instead of its rendered tokens; and
//! where paragraphs, lists, tables and code begin and end, for the export
//! for an LLM to write the whole document as Markdown.

use crate::mathml::{self, Node};
use crate::projection::{Projection, Span, fold};

/// The headings, formulas and blocks of a document, in document order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub headings: Vec<Heading>,
    /// Non-empty and non-overlapping, as `Span::widen_over` requires.
    pub formulas: Vec<Formula>,
    /// Its paragraphs, lists, tables and the like, each before the blocks
    /// it holds, and the images and line breaks among their text.
    pub blocks: Vec<Block>,
}

/// An `<h1>` to `<h6>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Where its text lies in the projection.
    pub span: Span,
    pub level: u8,
}

/// A formula: native MathML, KaTeX's or MathJax's rendering of TeX, or TeX
/// that no script rendered.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    /// Where its rendered text lies in the projection.
    pub span: Span,
    /// The TeX its page carries for it, such as MathML's `<annotation
    /// encoding="application/x-tex">`, if any.
    pub tex: Option<String>,
    /// Display math: written as `$$…$$` rather than `$…$`.
    pub display: bool,
    /// The MathML whose text the projection holds, if the formula has some:
    /// what lets part of it be quoted, and written as TeX.
    pub mathml: Option<Node>,
}

/// An element the export for an LLM writes as Markdown: a block, or an
/// image or a line break among a block's text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    /// Where its text lies in the projection: empty for an image, a rule or
    /// a line break, where it stands.
    pub span: Span,
    /// How many blocks hold it. With the order of `Outline::blocks`, which
    /// puts each block before those it holds, this says which holds which.
    pub depth: usize,
    pub kind: BlockKind,
}

/// What a block is, as Markdown sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A block that says nothing more than that it stands apart from the
    /// text around it: a paragraph, a division, a section, a caption.
    Division,
    /// `<h1>` to `<h6>`.
    Heading(u8),
    /// `<ul>`, or `<ol>`, numbered from `start`.
    List {
        ordered: bool,
        start: u32,
    },
    /// `<li>`.
    Item,
    /// `<blockquote>`.
    Quote,
    /// `<pre>`, in the language its classes name, if they name one.
    Code {
        language: Option<String>,
    },
    Table,
    /// `<tr>`.
    Row,
    /// `<td>`, or `<th>` for a header; spanning more than one column or
    /// row when cells are merged.
    Cell {
        header: bool,
        columns: u32,
        rows: u32,
    },
    /// `<hr>`.
    Rule,
    /// `<br>`, a line break among a block's text.
    Break,
    /// `<img>`, among a block's text: its alternative text, and the address
    /// of the image unless that is the image itself, a `data:` URL.
    Image {
        alt: String,
        source: Option<String>,
    },
}

impl BlockKind {
    /// Whether it stands among a block's text rather than apart from it.
    pub fn is_inline(&self) -> bool {
        matches!(self, BlockKind::Break | BlockKind::Image { .. })
    }
}

/// How a formula in a stretch of text is written out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Math {
    /// As the browser renders it: the token text, `x2` for x².
    Rendered,
    /// As TeX: the page's own for a whole formula that carries some, and
    /// otherwise TeX made from the formula's MathML, for all of it or the
    /// part the stretch holds. A formula with neither keeps its rendered
    /// text.
    Tex,
}

/// A stretch of text, cut where formulas begin and end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Text as it reads, whitespace folded. Markdown needs it escaped.
    Prose(String),
    /// A formula's TeX on one line, or a part's. Markdown needs it left
    /// alone.
    Tex { tex: String, display: bool },
}

impl Outline {
    /// The nearest heading at or before code point `at`.
    pub fn heading_before(&self, at: usize) -> Option<&Heading> {
        let i = self
            .headings
            .partition_point(|heading| heading.span.start <= at);
        i.checked_sub(1).map(|i| &self.headings[i])
    }

    pub fn formula_spans(&self) -> impl Iterator<Item = Span> + '_ {
        self.formulas.iter().map(|formula| formula.span)
    }

    /// `span` as a selection is quoted. Inside one formula with MathML, it
    /// quotes that part of it, by whole tokens ([`Node::snap`]). Otherwise
    /// it takes whole every formula it reaches into ([`Span::widen_over`]):
    /// a quote holds whole formulas or a part of one, never prose and half
    /// a formula.
    pub fn widen(&self, span: Span) -> Span {
        let inside = self
            .formulas
            .iter()
            .find(|formula| formula.span.start <= span.start && span.end <= formula.span.end);
        match inside.and_then(|formula| formula.mathml.as_ref()) {
            Some(mathml) => mathml.snap(span),
            None => span.widen_over(self.formula_spans()),
        }
    }

    /// `span` of `projection` for reading, in pieces: every whitespace run
    /// folded to one space, the ends trimmed, and each formula written as
    /// `math` says.
    ///
    /// The part of a formula that a span covers, as a selection inside it
    /// does, is written inline whatever the formula is: as TeX made from its
    /// MathML, since half of the page's TeX would mean nothing, or as its
    /// rendered text when it has no MathML.
    pub fn pieces(&self, projection: &Projection, span: Span, math: Math) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut prose = String::new();
        let mut at = span.start;
        let take = |from: usize, to: usize| projection.get(Span::new(from, to)).unwrap_or("");

        for formula in self.formulas.iter().filter(|f| f.span.overlaps(span)) {
            let whole = span.start <= formula.span.start && formula.span.end <= span.end;
            let covered = Span::new(
                span.start.max(formula.span.start),
                span.end.min(formula.span.end),
            );
            let tex = match math {
                Math::Rendered => None,
                Math::Tex => formula.tex(projection, covered),
            };
            if let Some(tex) = tex {
                prose.push_str(take(at, covered.start));
                push_prose(&mut pieces, &mut prose);
                pieces.push(Piece::Tex {
                    tex,
                    display: formula.display && whole,
                });
                at = covered.end;
            }
        }
        prose.push_str(take(at, span.end));
        push_prose(&mut pieces, &mut prose);

        // Trim the outer ends only: the spaces between a formula and the
        // words around it are part of the reading.
        if let Some(Piece::Prose(first)) = pieces.first_mut() {
            *first = first.trim_start().to_string();
        }
        if let Some(Piece::Prose(last)) = pieces.last_mut() {
            *last = last.trim_end().to_string();
        }
        pieces.retain(|piece| !matches!(piece, Piece::Prose(text) if text.is_empty()));
        pieces
    }

    /// `pieces` as one string, TeX between dollars.
    pub fn text(&self, projection: &Projection, span: Span, math: Math) -> String {
        self.pieces(projection, span, math)
            .into_iter()
            .map(|piece| match piece {
                Piece::Prose(text) => text,
                Piece::Tex {
                    tex,
                    display: false,
                } => format!("${tex}$"),
                Piece::Tex { tex, display: true } => format!("$${tex}$$"),
            })
            .collect()
    }
}

impl Formula {
    /// The part `covered` of it as TeX, on one line: the page's own TeX
    /// when that is all of it and the page carries some, else TeX made from
    /// its MathML. `None` when it has neither.
    pub fn tex(&self, projection: &Projection, covered: Span) -> Option<String> {
        let made = |part: Span| {
            self.mathml
                .as_ref()
                .map(|mathml| mathml::tex(mathml, projection, part))
        };
        let tex = if covered.start <= self.span.start && self.span.end <= covered.end {
            self.tex
                .as_deref()
                .map(flatten_tex)
                .or_else(|| made(self.span))
        } else {
            made(covered)
        };
        tex.filter(|tex| !tex.is_empty())
    }
}

fn push_prose(pieces: &mut Vec<Piece>, prose: &mut String) {
    if !prose.is_empty() {
        pieces.push(Piece::Prose(fold(prose)));
        prose.clear();
    }
}

/// TeX on one line: comments removed, whitespace runs folded, ends trimmed.
///
/// A display formula's TeX spans lines, and a quote is one line of Markdown.
/// Joining lines is harmless in TeX except after a `%`, which comments out
/// the rest of its line and would comment out the rest of the formula once
/// the line is joined to the next. An escaped `\%` is a percent sign, not a
/// comment.
pub fn flatten_tex(tex: &str) -> String {
    let mut out = String::with_capacity(tex.len());
    let mut chars = tex.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                out.push(c);
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
            }
            '%' => {
                for skipped in chars.by_ref() {
                    if skipped == '\n' {
                        out.push('\n');
                        break;
                    }
                }
            }
            _ => out.push(c),
        }
    }
    fold(&out).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Let 𝒜 be finite. Rate O(1/n) holds." with its two formulas, 𝒜 and
    /// O(1/n), and a heading over all of it.
    fn sample() -> (Projection, Outline) {
        let projection = Projection::new("Intro\nLet \u{1D49C} be finite.\n Rate O(1/n)  holds.");
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![Heading {
                span: Span::new(0, 5),
                level: 2,
            }],
            formulas: vec![
                Formula {
                    span: Span::new(10, 11),
                    tex: Some("\\mathcal{A}".to_string()),
                    display: false,
                    mathml: None,
                },
                Formula {
                    span: Span::new(29, 35),
                    tex: Some("\nO(1/n)\n".to_string()),
                    display: true,
                    mathml: None,
                },
            ],
        };
        assert_eq!(projection.get(Span::new(10, 11)), Some("\u{1D49C}"));
        assert_eq!(projection.get(Span::new(29, 35)), Some("O(1/n)"));
        (projection, outline)
    }

    #[test]
    fn the_nearest_heading_is_the_last_one_starting_at_or_before() {
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![
                Heading {
                    span: Span::new(0, 5),
                    level: 1,
                },
                Heading {
                    span: Span::new(20, 30),
                    level: 2,
                },
            ],
            formulas: vec![],
        };
        assert_eq!(outline.heading_before(0).map(|h| h.level), Some(1));
        assert_eq!(outline.heading_before(19).map(|h| h.level), Some(1));
        // A quote of the heading itself falls under it.
        assert_eq!(outline.heading_before(20).map(|h| h.level), Some(2));
        assert_eq!(outline.heading_before(99).map(|h| h.level), Some(2));
        assert_eq!(Outline::default().heading_before(5), None);
    }

    #[test]
    fn rendered_text_folds_whitespace_and_keeps_formula_tokens() {
        let (projection, outline) = sample();
        assert_eq!(
            outline.text(&projection, Span::new(6, 43), Math::Rendered),
            "Let \u{1D49C} be finite. Rate O(1/n) holds."
        );
    }

    #[test]
    fn tex_replaces_whole_formulas() {
        let (projection, outline) = sample();
        assert_eq!(
            outline.text(&projection, Span::new(6, 43), Math::Tex),
            "Let $\\mathcal{A}$ be finite. Rate $$O(1/n)$$ holds."
        );
        assert_eq!(
            outline.pieces(&projection, Span::new(24, 35), Math::Tex),
            vec![
                // The space before the formula is part of the reading.
                Piece::Prose("Rate ".to_string()),
                Piece::Tex {
                    tex: "O(1/n)".to_string(),
                    display: true
                },
            ]
        );
    }

    #[test]
    fn a_formula_without_mathml_cut_by_the_span_keeps_its_rendered_text() {
        let (projection, outline) = sample();
        assert_eq!(
            outline.text(&projection, Span::new(24, 32), Math::Tex),
            "Rate O(1"
        );
    }

    #[test]
    fn a_formula_without_tex_or_mathml_keeps_its_rendered_text() {
        let (projection, mut outline) = sample();
        outline.formulas[0].tex = None;
        assert_eq!(
            outline.text(&projection, Span::new(6, 18), Math::Tex),
            "Let \u{1D49C} be fin"
        );
    }

    /// "Rate O(1/n) holds.", with O(1/n) as MathML that carries no TeX,
    /// one token per character.
    fn with_mathml() -> (Projection, Outline) {
        let projection = Projection::new("Rate O(1/n) holds.");
        let token = |name: &str, at: usize| Node {
            name: name.to_string(),
            span: Span::new(at, at + 1),
            attributes: Vec::new(),
            children: Vec::new(),
        };
        let math = Node {
            name: "math".to_string(),
            span: Span::new(5, 11),
            attributes: Vec::new(),
            children: vec![
                token("mi", 5),
                token("mo", 6),
                token("mn", 7),
                token("mo", 8),
                token("mi", 9),
                token("mo", 10),
            ],
        };
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![],
            formulas: vec![Formula {
                span: Span::new(5, 11),
                tex: None,
                display: false,
                mathml: Some(math),
            }],
        };
        assert_eq!(projection.get(Span::new(5, 11)), Some("O(1/n)"));
        (projection, outline)
    }

    #[test]
    fn a_selection_inside_a_formula_with_mathml_quotes_part_of_it() {
        let (_, outline) = with_mathml();
        assert_eq!(outline.widen(Span::new(7, 10)), Span::new(7, 10));
        // Reaching outside, it takes the formula whole, from either side.
        assert_eq!(outline.widen(Span::new(0, 8)), Span::new(0, 11));
        assert_eq!(outline.widen(Span::new(9, 14)), Span::new(5, 14));
        // A formula without MathML is taken whole even from inside.
        let (_, without) = sample();
        assert_eq!(without.widen(Span::new(31, 33)), Span::new(29, 35));
    }

    #[test]
    fn a_part_of_a_formula_is_tex_made_from_its_mathml() {
        let (projection, outline) = with_mathml();
        assert_eq!(
            outline.text(&projection, Span::new(7, 10), Math::Tex),
            "$1/n$"
        );
        // Next to prose, as a quote made elsewhere may have it.
        assert_eq!(
            outline.text(&projection, Span::new(0, 8), Math::Tex),
            "Rate $O(1$"
        );
        // A whole formula whose page carries no TeX: made the same way.
        assert_eq!(
            outline.text(&projection, Span::new(0, 18), Math::Tex),
            "Rate $O(1/n)$ holds."
        );
        assert_eq!(
            outline.text(&projection, Span::new(7, 10), Math::Rendered),
            "1/n"
        );
    }

    #[test]
    fn flattened_tex_drops_comments_but_not_escaped_percents() {
        assert_eq!(
            flatten_tex("\\begin{aligned}\n  a &= b % first\n  c &= 50\\% \\\\\n\\end{aligned}\n"),
            "\\begin{aligned} a &= b c &= 50\\% \\\\ \\end{aligned}"
        );
    }
}
