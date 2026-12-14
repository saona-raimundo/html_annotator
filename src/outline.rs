//! Where a document's headings and formulas lie in its projection.
//!
//! The app reads these from the DOM alongside the projection. They are what
//! the text alone cannot say: which heading an annotation falls under, for
//! the sidebar and the Markdown export, and what TeX a quoted formula was
//! written as, for the export to show instead of its rendered tokens.

use crate::projection::{Projection, Span, fold};

/// The headings and formulas of a document, in document order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub headings: Vec<Heading>,
    /// Non-empty and non-overlapping, as `Span::widen_over` requires.
    pub formulas: Vec<Formula>,
}

/// An `<h1>` to `<h6>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    /// Where its text lies in the projection.
    pub span: Span,
    pub level: u8,
}

/// A `<math>` element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    /// Where its rendered text lies in the projection.
    pub span: Span,
    /// Its `<annotation encoding="application/x-tex">`, if it has one.
    pub tex: Option<String>,
    /// `display="block"`: written as `$$…$$` rather than `$…$`.
    pub display: bool,
}

/// How a formula in a stretch of text is written out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Math {
    /// As the browser renders it: the token text, `x2` for x².
    Rendered,
    /// As its TeX, when it has some and the stretch holds all of it.
    Tex,
}

/// A stretch of text, cut where formulas begin and end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    /// Text as it reads, whitespace folded. Markdown needs it escaped.
    Prose(String),
    /// A whole formula's TeX on one line. Markdown needs it left alone.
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

    /// `span` of `projection` for reading, in pieces: every whitespace run
    /// folded to one space, the ends trimmed, and each formula written as
    /// `math` says.
    ///
    /// A formula the span only partly covers, which a quote made elsewhere
    /// may do, keeps its rendered text: half of its TeX would mean nothing.
    pub fn pieces(&self, projection: &Projection, span: Span, math: Math) -> Vec<Piece> {
        let mut pieces = Vec::new();
        let mut prose = String::new();
        let mut at = span.start;
        let take = |from: usize, to: usize| projection.get(Span::new(from, to)).unwrap_or("");

        for formula in self.formulas.iter().filter(|f| f.span.overlaps(span)) {
            let whole = span.start <= formula.span.start && formula.span.end <= span.end;
            if let (Some(tex), Math::Tex, true) = (&formula.tex, math, whole) {
                prose.push_str(take(at, formula.span.start));
                push_prose(&mut pieces, &mut prose);
                pieces.push(Piece::Tex {
                    tex: flatten_tex(tex),
                    display: formula.display,
                });
                at = formula.span.end;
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
            headings: vec![Heading {
                span: Span::new(0, 5),
                level: 2,
            }],
            formulas: vec![
                Formula {
                    span: Span::new(10, 11),
                    tex: Some("\\mathcal{A}".to_string()),
                    display: false,
                },
                Formula {
                    span: Span::new(29, 35),
                    tex: Some("\nO(1/n)\n".to_string()),
                    display: true,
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
    fn a_formula_cut_by_the_span_keeps_its_rendered_text() {
        let (projection, outline) = sample();
        assert_eq!(
            outline.text(&projection, Span::new(24, 32), Math::Tex),
            "Rate O(1"
        );
    }

    #[test]
    fn a_formula_without_tex_keeps_its_rendered_text() {
        let (projection, mut outline) = sample();
        outline.formulas[0].tex = None;
        assert_eq!(
            outline.text(&projection, Span::new(6, 18), Math::Tex),
            "Let \u{1D49C} be fin"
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
