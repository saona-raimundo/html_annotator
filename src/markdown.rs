//! The human-readable export (F6).
//!
//! In the style of pdf_annotation_extractor's report: annotations grouped
//! under the nearest heading before them, each quote a blockquote with its
//! whitespace folded and its formulas written as TeX, then the comment with
//! its creator and date.
//!
//! ```markdown
//! # Annotations — Document title
//! 12 annotations · exported 2026-10-11
//!
//! ## 3. Convergence
//!
//! > the value converges at rate $O(1/n)$
//!
//! Is this bound tight? The example in §3 suggests otherwise. — Rai, 2026-10-11
//!
//! - It is: the example in §3 has a constant factor. — Ana, 2026-10-12
//! ```
//!
//! The replies to an annotation are a list under it, in the order they were
//! made.
//!
//! A comment in Markdown, as this tool writes them, is written as it was
//! written, but for what would reach past it into the rest of the export:
//! its raw HTML is written as text, as the app shows it, and a code fence it
//! leaves open is closed, where it ends in the app too. A plain comment's
//! lines are paragraphs, their leading block markers escaped.
//!
//! The TeX is read from the loaded document, through the [`Outline`]: an
//! annotation that cannot be anchored has no formulas to look up, and its
//! quote falls back to `exact`.

use std::ops::Range;

use pulldown_cmark::{CodeBlockKind, Event, Tag};

use crate::format::{self, Format, Text};
use crate::model::{About, Annotation};
use crate::outline::{Math, Outline, Piece};
use crate::place::Placed;
use crate::projection::Projection;
use crate::time::date;

/// Render `placed`, in the order given, as the export of a document titled
/// `title`, exported on `exported` (a date, `2026-10-11`).
///
/// Returns a String rather than writing, so the caller decides where it goes
/// and tests can assert on it.
pub fn render(
    placed: &[Placed],
    projection: &Projection,
    outline: &Outline,
    title: &str,
    exported: &str,
) -> String {
    let mut out = String::new();
    let title = escape_inline(title.trim());
    if title.is_empty() {
        out.push_str("# Annotations\n");
    } else {
        out.push_str(&format!("# Annotations — {title}\n"));
    }
    let count = match placed.len() {
        1 => "1 annotation".to_string(),
        n => format!("{n} annotations"),
    };
    let count = match placed.iter().map(|p| p.replies.len()).sum::<usize>() {
        0 => count,
        1 => format!("{count} and 1 reply"),
        n => format!("{count} and {n} replies"),
    };
    out.push_str(&format!("{count} · exported {exported}\n"));

    let mut heading = None;
    let mut unanchored = Vec::new();
    for p in placed {
        let Some(first) = p.anchoring.spans().first().copied() else {
            unanchored.push(p);
            continue;
        };
        if p.heading != heading {
            heading = p.heading;
            if let Some(span) = heading {
                // After `## ` the text is inline only: no line-leading
                // marker can do anything there.
                out.push_str(&format!(
                    "\n## {}\n",
                    inline(&outline.pieces(projection, span, Math::Tex))
                ));
            }
        }
        // An element is quoted by its text, a figure's caption say, or, with
        // none, an image, by its selector; a region of an image by the
        // image's selector and where it lies in it; the whole document is
        // not quoted.
        let quote = match p.annotation.about() {
            About::Element(css) if first.is_empty() => code(css),
            About::Region(css, region) => format!("{}, {}", code(css), region.describe()),
            _ => quoted(&inline(&outline.pieces(projection, first, Math::Tex))),
        };
        out.push_str(&item(&quote, p));
    }

    if !unanchored.is_empty() {
        out.push_str("\n## Unanchored\n");
        for p in unanchored {
            let exact = p
                .annotation
                .specific_targets()
                .find_map(|target| target.quote())
                .map(|quote| quote.exact.split_whitespace().collect::<Vec<_>>().join(" "))
                .unwrap_or_default();
            let quote = match p.annotation.about() {
                About::Element(css) => code(css),
                About::Region(css, region) => format!("{}, {}", code(css), region.describe()),
                // A reply that is not in a thread quotes nothing: it says
                // what it is instead.
                About::Reply(_) => {
                    out.push_str("\n*A reply to an annotation that is not here*\n");
                    String::new()
                }
                _ => quoted(&escape_inline(&exact)),
            };
            out.push_str(&item(&quote, p));
        }
    }
    out
}

/// One annotation: its quote, then its comment and attribution, then the
/// replies to it, a list.
fn item(quote: &str, placed: &Placed) -> String {
    let mut out = String::new();
    if !quote.is_empty() {
        out.push_str(&format!("\n> {quote}\n"));
    }
    for paragraph in paragraphs(placed.annotation) {
        out.push_str(&format!("\n{paragraph}\n"));
    }
    if !placed.replies.is_empty() {
        out.push('\n');
    }
    for reply in &placed.replies {
        // A reply's later lines are indented to stay in its item.
        for (i, paragraph) in paragraphs(reply).into_iter().enumerate() {
            let paragraph = nested(&paragraph);
            match i {
                0 => out.push_str(&format!("- {paragraph}\n")),
                _ => out.push_str(&format!("\n  {paragraph}\n")),
            }
        }
    }
    out
}

/// `paragraph` with its lines after the first indented by two spaces, as a
/// list item's take them; blank lines stay blank.
fn nested(paragraph: &str) -> String {
    paragraph
        .split('\n')
        .enumerate()
        .map(|(i, line)| match i {
            0 => line.to_string(),
            _ if line.is_empty() => String::new(),
            _ => format!("  {line}"),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// What an annotation says, as paragraphs: a comment's lines, the
/// attribution closing the last, or a comment in Markdown as written,
/// followed by the attribution. A plain highlight has the attribution
/// alone.
fn paragraphs(annotation: &Annotation) -> Vec<String> {
    let attribution = [
        annotation.creator_name().map(escape_inline),
        annotation.last_change().and_then(date),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(", ");

    if let Some(Text {
        value,
        format: Format::Markdown,
    }) = annotation.comment_text()
    {
        if !value.trim().is_empty() {
            return as_written(value, &attribution);
        }
    }

    let mut paragraphs: Vec<String> = annotation
        .comment()
        .unwrap_or("")
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(escape_block)
        .collect();
    if !attribution.is_empty() {
        match paragraphs.last_mut() {
            Some(last) => last.push_str(&format!(" — {attribution}")),
            None => paragraphs.push(format!("— {attribution}")),
        }
    }
    paragraphs
}

/// A comment in Markdown, as written but made safe to stand in the export,
/// then its attribution: closing its last paragraph, as a plain comment's
/// does, or a paragraph of its own when the comment ends otherwise, or when
/// closing it would turn its last line into something else.
fn as_written(comment: &str, attribution: &str) -> Vec<String> {
    let text = fence_closed(&html_as_text(comment.replace("\r\n", "\n").trim()));
    if attribution.is_empty() {
        return vec![text];
    }
    let attributed = format!("{text} — {attribution}");
    let ends_in_paragraph = matches!(blocks(&text).last(), Some((Some(Tag::Paragraph), _)));
    if ends_in_paragraph && alike(&blocks(&attributed), &blocks(&text)) {
        vec![attributed]
    } else {
        vec![text, format!("— {attribution}")]
    }
}

/// Whether `one` and `other` are the same kinds of blocks, in the same order.
fn alike(one: &[(Option<Tag>, Range<usize>)], other: &[(Option<Tag>, Range<usize>)]) -> bool {
    one.len() == other.len()
        && one
            .iter()
            .zip(other)
            .all(|((one, _), (other, _))| match (one, other) {
                (Some(one), Some(other)) => {
                    std::mem::discriminant(one) == std::mem::discriminant(other)
                }
                (None, None) => true,
                _ => false,
            })
}

/// The outermost blocks of `text`, in order, each with where it lies: its
/// tag, or none for a thematic break.
fn blocks(text: &str) -> Vec<(Option<Tag<'_>>, Range<usize>)> {
    let mut depth = 0usize;
    let mut found = Vec::new();
    for (event, range) in format::markdown(text).into_offset_iter() {
        match event {
            Event::Start(tag) => {
                if depth == 0 {
                    found.push((Some(tag), range));
                }
                depth += 1;
            }
            Event::End(_) => depth -= 1,
            Event::Rule if depth == 0 => found.push((None, range)),
            _ => {}
        }
    }
    found
}

/// `text` with a backslash before each `<` that opens raw HTML, until none
/// is left. The app shows raw HTML as text; and some, an HTML comment say,
/// would otherwise run on to the end of the export. A block of HTML, once
/// escaped, can leave HTML in its lines, hence the rounds; each escapes at
/// least one `<`, so they end.
fn html_as_text(text: &str) -> String {
    let mut text = text.to_string();
    loop {
        let mut opening: Vec<usize> = format::markdown(&text)
            .into_offset_iter()
            .filter(|(event, _)| matches!(event, Event::Html(_) | Event::InlineHtml(_)))
            .filter_map(|(_, range)| {
                let piece = &text[range.clone()];
                let lead = piece.len() - piece.trim_start().len();
                piece[lead..].starts_with('<').then_some(range.start + lead)
            })
            .collect();
        if opening.is_empty() {
            return text;
        }
        opening.sort_unstable();
        opening.dedup();
        for at in opening.into_iter().rev() {
            text.insert(at, '\\');
        }
    }
}

/// `text`, closed if its last block is a code fence left open. In the app,
/// such a fence ends with the comment; here, what follows would be taken
/// into its code. Fences inside a list or a quote end with it.
fn fence_closed(text: &str) -> String {
    if let Some((Some(Tag::CodeBlock(CodeBlockKind::Fenced(_))), range)) = blocks(text).last() {
        let mut lines = text[range.clone()].lines();
        let opening = lines.next().unwrap_or_default().trim_start();
        let mark = opening.chars().next().unwrap_or('`');
        let length = opening.chars().take_while(|&c| c == mark).count();
        // A closing fence: as long as the opening one or longer, of the same
        // character, indented by three spaces at most.
        let closed = lines.last().is_some_and(|line| {
            let indent = line.len() - line.trim_start_matches(' ').len();
            let fence = line[indent..].trim_end();
            indent <= 3 && fence.len() >= length && fence.chars().all(|c| c == mark)
        });
        if !closed {
            return format!("{text}\n{}", mark.to_string().repeat(length));
        }
    }
    text.to_string()
}

/// Pieces of text as one line of Markdown: prose escaped, TeX between
/// dollars and left alone.
fn inline(pieces: &[Piece]) -> String {
    pieces
        .iter()
        .map(|piece| match piece {
            Piece::Prose(text) => escape_inline(text),
            Piece::Tex {
                tex,
                display: false,
            } => format!("${tex}$"),
            Piece::Tex { tex, display: true } => format!("$${tex}$$"),
        })
        .collect()
}

// ----------------------------------------------------------------- escaping
//
// From pdf_annotation_extractor's `markdown` module, whose levels were each
// checked against a CommonMark parser. Text quoted from a document carries no
// authorial intent and gets everything escaped: a report containing `[1](r)`
// must not inject a link. A comment was typed by a person, who probably meant
// their `*emphasis*`, and only gets the line-leading markers that would
// restructure the export.

/// Backslash the inline markers, and `$`, which would otherwise open a
/// formula in Markdown that has them.
fn escape_inline(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(
            c,
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '&' | '~' | '|' | '$'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Inline-escaped text, made safe at the start of a blockquote: what follows
/// `> ` is parsed as blocks, and `# `, `- ` or `1. ` there would make it one.
/// The inline pass already took care of `>`, `*`, `_`, backtick and `~`.
/// `text` as inline code, which Markdown takes as it is but for backticks.
fn code(text: &str) -> String {
    format!("`{}`", text.replace('`', "'"))
}

fn quoted(escaped: &str) -> String {
    escape_leading(escaped, &['#', '-', '+', '='])
}

/// Backslash a line-leading block marker only.
pub(crate) fn escape_block(text: &str) -> String {
    escape_leading(text, &['#', '>', '-', '+', '*', '=', '`', '~', '_'])
}

/// Backslash a line-leading marker from `markers`, and `12.` or `12)`,
/// which start an ordered list and take the backslash after the digits.
fn escape_leading(text: &str, markers: &[char]) -> String {
    let trimmed = text.trim_start();
    let lead = &text[..text.len() - trimmed.len()];
    let digits: String = trimmed.chars().take_while(char::is_ascii_digit).collect();
    if !digits.is_empty() {
        let rest = &trimmed[digits.len()..];
        if rest.starts_with('.') || rest.starts_with(')') {
            return format!("{lead}{digits}\\{rest}");
        }
    }
    if trimmed.starts_with(|c: char| markers.contains(&c)) {
        format!("{lead}\\{trimmed}")
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::anchor::{Anchoring, Method, Unanchored};
    use crate::model::{
        Agent, Annotation, Body, OneOrMany, Selector, SpecificResource, TextQuoteSelector,
    };
    use crate::outline::{Formula, Heading};
    use crate::place::{Identity, place};
    use crate::projection::Span;

    const HERE: &str = "ni:///sha-256;here";

    /// A document with a heading, a formula with TeX, and a second heading.
    fn document() -> (Projection, Outline) {
        let projection = Projection::new(
            "3. Convergence\nUnder assumption A2, the value converges at rate O(1/n). This follows.\nNotes\nPlain words here.",
        );
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![
                Heading {
                    span: Span::new(0, 14),
                    level: 2,
                },
                Heading {
                    span: Span::new(86, 91),
                    level: 2,
                },
            ],
            formulas: vec![Formula {
                span: Span::new(64, 70),
                tex: Some("O(1/n)".to_string()),
                display: false,
                mathml: None,
            }],
        };
        assert_eq!(projection.get(Span::new(64, 70)), Some("O(1/n)"));
        assert_eq!(projection.get(Span::new(86, 91)), Some("Notes"));
        (projection, outline)
    }

    fn annotation(exact: &str, comment: &str, creator: Option<&str>) -> Annotation {
        let target = SpecificResource::new(
            HERE.to_string(),
            None,
            vec![Selector::TextQuote(TextQuoteSelector::new(
                exact.to_string(),
                String::new(),
                String::new(),
            ))],
        );
        Annotation::new(
            format!("urn:{exact}"),
            "2026-10-11T14:02:11Z".to_string(),
            creator.map(|name| Agent::person("urn:uuid:me".to_string(), name.to_string())),
            target,
            comment,
        )
    }

    /// `annotation` with its comment in plain text, as other tools write
    /// them.
    fn plain(mut annotation: Annotation) -> Annotation {
        match &mut annotation.body {
            Some(OneOrMany::One(Body::Textual(body))) => {
                body.format = Some("text/plain".to_string());
            }
            _ => panic!("a comment of one body"),
        }
        annotation
    }

    /// The outermost blocks of `markdown`, by kind, as a reader of the
    /// export sees them: `Heading`, `BlockQuote`, `Paragraph`…
    fn outline_of(markdown: &str) -> Vec<String> {
        blocks(markdown)
            .into_iter()
            .map(|(tag, _)| match tag {
                Some(tag) => format!("{tag:?}")
                    .split(|c: char| !c.is_alphanumeric())
                    .next()
                    .unwrap_or_default()
                    .to_string(),
                None => "Rule".to_string(),
            })
            .collect()
    }

    fn rendered(annotations: &[Annotation]) -> String {
        let (projection, outline) = document();
        let identity = Identity {
            iris: vec![HERE.to_string()],
            modified: None,
        };
        let placed = place(annotations, &projection, &outline, &identity);
        render(
            &placed,
            &projection,
            &outline,
            "Document title",
            "2026-10-11",
        )
    }

    #[test]
    fn reproduces_the_specification_example() {
        assert_eq!(
            rendered(&[annotation(
                "the value converges at rate O(1/n)",
                "Is this bound tight? The example in §3 suggests otherwise.",
                Some("Rai"),
            )]),
            "# Annotations — Document title\n\
             1 annotation · exported 2026-10-11\n\
             \n\
             ## 3. Convergence\n\
             \n\
             > the value converges at rate $O(1/n)$\n\
             \n\
             Is this bound tight? The example in §3 suggests otherwise. — Rai, 2026-10-11\n"
        );
    }

    #[test]
    fn annotations_are_grouped_under_their_heading_in_reading_order() {
        let out = rendered(&[
            annotation("Plain words", "", None),
            annotation("assumption A2", "first", None),
        ]);
        let first = out.find("> assumption A2").unwrap();
        let notes = out.find("## Notes").unwrap();
        let plain = out.find("> Plain words").unwrap();
        assert!(first < notes && notes < plain, "{out}");
        assert!(out.contains("2 annotations · exported"));
    }

    #[test]
    fn a_highlight_has_its_attribution_alone() {
        let out = rendered(&[annotation("Plain words", "", Some("Rai"))]);
        assert!(
            out.ends_with("> Plain words\n\n— Rai, 2026-10-11\n"),
            "{out}"
        );
    }

    #[test]
    fn a_plain_comment_s_lines_become_paragraphs_and_the_last_takes_the_attribution() {
        let out = rendered(&[plain(annotation(
            "Plain words",
            "one\n\n two \nthree",
            None,
        ))]);
        assert!(
            out.ends_with("\none\n\ntwo\n\nthree — 2026-10-11\n"),
            "{out}"
        );
    }

    fn reply(id: &str, to: &str, text: &str, name: &str, created: &str) -> Annotation {
        Annotation::reply(
            id.to_string(),
            created.to_string(),
            Some(Agent::person(format!("urn:uuid:{name}"), name.to_string())),
            to,
            text,
        )
        .unwrap()
    }

    #[test]
    fn replies_are_a_list_under_their_annotation() {
        let out = rendered(&[
            reply(
                "urn:second",
                "urn:the value converges at rate O(1/n)",
                "Thanks.",
                "Rai",
                "2026-10-13T09:00:00Z",
            ),
            annotation(
                "the value converges at rate O(1/n)",
                "Is this bound tight?",
                Some("Rai"),
            ),
            plain(reply(
                "urn:first",
                "urn:the value converges at rate O(1/n)",
                "It is.\n- Lemma 2 shows it.",
                "Ana",
                "2026-10-12T09:00:00Z",
            )),
            annotation("Plain words", "", None),
            reply(
                "urn:on-a-highlight",
                "urn:Plain words",
                "Why this?",
                "Ana",
                "2026-10-12T10:00:00Z",
            ),
            reply(
                "urn:lost",
                "urn:deleted",
                "Agreed.",
                "Ana",
                "2026-10-12T11:00:00Z",
            ),
        ]);
        assert_eq!(
            out,
            "# Annotations — Document title\n\
             3 annotations and 3 replies · exported 2026-10-11\n\
             \n\
             ## 3. Convergence\n\
             \n\
             > the value converges at rate $O(1/n)$\n\
             \n\
             Is this bound tight? — Rai, 2026-10-11\n\
             \n\
             - It is.\n\
             \n  \\- Lemma 2 shows it. — Ana, 2026-10-12\n\
             - Thanks. — Rai, 2026-10-13\n\
             \n\
             ## Notes\n\
             \n\
             > Plain words\n\
             \n\
             — 2026-10-11\n\
             \n\
             - Why this? — Ana, 2026-10-12\n\
             \n\
             ## Unanchored\n\
             \n\
             *A reply to an annotation that is not here*\n\
             \n\
             Agreed. — Ana, 2026-10-12\n"
        );
    }

    #[test]
    fn one_reply_is_counted_as_one() {
        let out = rendered(&[
            annotation("Plain words", "", None),
            reply(
                "urn:r",
                "urn:Plain words",
                "Why?",
                "Ana",
                "2026-10-12T10:00:00Z",
            ),
        ]);
        assert!(
            out.contains("\n1 annotation and 1 reply · exported"),
            "{out}"
        );
    }

    #[test]
    fn unanchored_annotations_close_the_export_with_their_exact() {
        let out = rendered(&[
            annotation("gone   from\nthe text", "still says something", None),
            annotation("Plain words", "", None),
        ]);
        let unanchored = out.find("## Unanchored").unwrap();
        assert!(out.find("> Plain words").unwrap() < unanchored);
        assert!(out[unanchored..].contains("> gone from the text\n\nstill says something"));
    }

    #[test]
    fn quoted_text_is_escaped_and_tex_is_not() {
        let projection = Projection::new("see [1](r) and *x* for $5 a_b");
        let outline = Outline {
            blocks: Vec::new(),
            headings: vec![],
            formulas: vec![Formula {
                span: Span::new(26, 29),
                tex: Some("a_b".to_string()),
                display: true,
                mathml: None,
            }],
        };
        let identity = Identity {
            iris: vec![HERE.to_string()],
            modified: None,
        };
        let annotations = [annotation("see [1](r) and *x* for $5 a_b", "", None)];
        let placed = place(&annotations, &projection, &outline, &identity);
        let out = render(&placed, &projection, &outline, "", "2026-10-11");
        assert!(out.starts_with("# Annotations\n"));
        assert!(
            out.contains("> see \\[1\\](r) and \\*x\\* for \\$5 $$a_b$$\n"),
            "{out}"
        );
    }

    #[test]
    fn a_plain_comment_keeps_its_emphasis_but_not_a_heading() {
        // A marker that starts a line is escaped whatever follows it, as in
        // pdf_annotation_extractor; emphasis inside a line is the writer's.
        let out = rendered(&[plain(annotation(
            "Plain words",
            "# not a heading\nkeep *this*",
            None,
        ))]);
        assert!(
            out.contains("\n\\# not a heading\n\nkeep *this* — 2026-10-11\n"),
            "{out}"
        );
    }

    #[test]
    fn a_markdown_comment_is_written_as_it_was_written() {
        // Ending otherwise than in a paragraph, here in a list, it is
        // followed by its attribution, a paragraph of its own.
        let out = rendered(&[annotation(
            "the value converges at rate O(1/n)",
            "Two points:\n\n- *first*, see $x^2$\n- second",
            Some("Rai"),
        )]);
        assert!(
            out.contains(
                "\n> the value converges at rate $O(1/n)$\n\n\
                 Two points:\n\n- *first*, see $x^2$\n- second\n\n— Rai, 2026-10-11\n"
            ),
            "{out}"
        );
        // Ending in a paragraph, it takes the attribution, as a plain
        // comment does.
        let out = rendered(&[annotation(
            "Plain words",
            "One.\n\nTwo, *really*.",
            Some("Rai"),
        )]);
        assert!(
            out.ends_with("\nOne.\n\nTwo, *really*. — Rai, 2026-10-11\n"),
            "{out}"
        );
    }

    #[test]
    fn the_attribution_does_not_turn_a_last_line_into_a_list() {
        // `1.` alone cannot interrupt a paragraph, but `1. — Rai` can.
        let out = rendered(&[annotation("Plain words", "See\n1.", Some("Rai"))]);
        assert!(out.ends_with("\nSee\n1.\n\n— Rai, 2026-10-11\n"), "{out}");
    }

    #[test]
    fn nothing_in_a_markdown_comment_runs_on_into_what_follows() {
        // A code fence left open, and an HTML comment, would each take the
        // rest of the export: the fence is closed, and raw HTML is written
        // as text, as the app shows it.
        let out = rendered(&[
            annotation("Under assumption A2", "```\nopen code", Some("Rai")),
            annotation(
                "the value converges at rate O(1/n)",
                "<!-- an HTML comment, open\n\nand <b>this</b>",
                Some("Rai"),
            ),
            annotation("Plain words", "After.", Some("Rai")),
        ]);
        assert_eq!(
            outline_of(&out),
            [
                "Heading",
                "Paragraph",
                "Heading",
                "BlockQuote",
                "CodeBlock",
                "Paragraph",
                "BlockQuote",
                "Paragraph",
                "Paragraph",
                "Heading",
                "BlockQuote",
                "Paragraph",
            ],
            "{out}"
        );
        assert!(
            out.contains("\n```\nopen code\n```\n\n— Rai, 2026-10-11\n"),
            "{out}"
        );
        assert!(
            out.contains(
                "\n\\<!-- an HTML comment, open\n\nand \\<b>this\\</b> — Rai, 2026-10-11\n"
            ),
            "{out}"
        );
    }

    #[test]
    fn a_markdown_reply_stays_in_its_item() {
        let out = rendered(&[
            annotation(
                "the value converges at rate O(1/n)",
                "Is this bound tight?",
                Some("Rai"),
            ),
            reply(
                "urn:first",
                "urn:the value converges at rate O(1/n)",
                "It is:\n\n```\nx\n```\n\nsee *Lemma 2*.",
                "Ana",
                "2026-10-12T09:00:00Z",
            ),
            reply(
                "urn:second",
                "urn:the value converges at rate O(1/n)",
                "- Thanks.",
                "Rai",
                "2026-10-13T09:00:00Z",
            ),
        ]);
        assert!(
            out.ends_with(
                "\n- It is:\n\n  ```\n  x\n  ```\n\n  see *Lemma 2*. — Ana, 2026-10-12\n\
                 - - Thanks.\n\n  — Rai, 2026-10-13\n"
            ),
            "{out}"
        );
        // One list, the replies, after the comment.
        assert_eq!(
            outline_of(&out)[3..],
            ["BlockQuote", "Paragraph", "List"],
            "{out}"
        );
    }

    #[test]
    fn ordered_list_markers_are_escaped_after_their_digits() {
        assert_eq!(escape_block("12. not a list"), "12\\. not a list");
        assert_eq!(quoted("3) neither"), "3\\) neither");
        assert_eq!(quoted("x 3. fine mid-line"), "x 3. fine mid-line");
    }

    #[test]
    fn an_empty_body_is_not_an_error() {
        let mut highlight = annotation("Plain words", "", None);
        highlight.body = None;
        highlight.motivation = Some(OneOrMany::One("highlighting".to_string()));
        assert!(rendered(&[highlight]).contains("> Plain words\n\n— 2026-10-11\n"));
    }

    #[test]
    fn a_note_on_the_document_leads_and_an_element_is_quoted_by_its_text_or_selector() {
        let (projection, outline) = document();
        let made = |id: &str, target: SpecificResource, comment: &str| {
            Annotation::new(
                id.to_string(),
                "2026-10-11T14:02:11Z".to_string(),
                None,
                target,
                comment,
            )
        };
        let note = made(
            "urn:note",
            SpecificResource::whole(HERE.to_string(), None),
            "Clear overall.",
        );
        let figure = made(
            "urn:figure",
            SpecificResource::element(HERE.to_string(), None, "#fig-1".to_string()),
            "Log scale?",
        );
        let image = made(
            "urn:image",
            SpecificResource::element(HERE.to_string(), None, "#fig-2 > img".to_string()),
            "Too small.",
        );
        let lost = made(
            "urn:lost",
            SpecificResource::element(HERE.to_string(), None, "#fig-9".to_string()),
            "Gone.",
        );
        let point = made(
            "urn:point",
            SpecificResource::region(
                HERE.to_string(),
                None,
                "#fig-2 > img".to_string(),
                crate::Region::new(70, 10, 20, 30).unwrap(),
            ),
            "An outlier?",
        );
        let lost_point = made(
            "urn:lost-point",
            SpecificResource::region(
                HERE.to_string(),
                None,
                "#fig-9 > img".to_string(),
                crate::Region::new(0, 0, 50, 50).unwrap(),
            ),
            "Gone too.",
        );
        let at = |annotation, spans: Vec<Span>, method| Placed {
            annotation,
            anchoring: Anchoring::Anchored { spans, method },
            heading: None,
            on_this_document: true,
            replies: Vec::new(),
        };
        let mut placed = vec![
            at(&note, vec![Span::new(0, 0)], Method::Document),
            // "Plain words here." as the figure's caption.
            at(&figure, vec![Span::new(92, 109)], Method::Element),
            at(&image, vec![Span::new(109, 109)], Method::Element),
            at(&point, vec![Span::new(109, 109)], Method::Element),
        ];
        placed[1].heading = Some(Span::new(86, 91));
        placed[2].heading = Some(Span::new(86, 91));
        placed[3].heading = Some(Span::new(86, 91));
        for lost in [&lost, &lost_point] {
            placed.push(Placed {
                annotation: lost,
                anchoring: Anchoring::Unanchored(Unanchored::NotFound),
                heading: None,
                on_this_document: true,
                replies: Vec::new(),
            });
        }
        let out = render(&placed, &projection, &outline, "Title", "2026-10-11");
        // The note on the document right under the title, with no quote.
        let note_at = out.find("Clear overall.").unwrap();
        assert!(note_at < out.find("## Notes").unwrap());
        assert!(!out[..note_at].contains("\n> "));
        assert!(out.contains("> Plain words here.\n\nLog scale?"));
        assert!(out.contains("> `#fig-2 > img`\n\nToo small."));
        assert!(out.contains("## Unanchored\n\n> `#fig-9`\n\nGone."));
        // A region by its image and where it lies in it, found or not.
        assert!(out.contains("> `#fig-2 > img`, 70–90% across, 10–40% down\n\nAn outlier?"));
        assert!(out.contains("> `#fig-9 > img`, 0–50% across, 0–50% down\n\nGone too."));
    }
}
