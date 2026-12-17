//! How a text is written, by its media type, and Markdown as this tool
//! reads it.
//!
//! A textual body names its media type in `format` (§3.2.1 of the Web
//! Annotation Data Model), which SHOULD be the value an HTTP `Content-Type`
//! header would have. This tool writes comments and replies in Markdown,
//! `text/markdown` (RFC 7763), and shows what other tools write in plain
//! text, in Markdown or in HTML: [`Format`]. `bodyValue` is plain text
//! (§3.2.5).
//!
//! [`markdown()`] is the dialect, one for the app, which shows Markdown, and
//! for the export, which writes it: CommonMark, with GitHub's tables and
//! strikethrough, and formulas in TeX between dollars.

use pulldown_cmark::{Options, Parser};

pub use pulldown_cmark;

/// How a text is written, as far as this tool shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    /// `text/plain`, or a media type this tool does not show otherwise, or
    /// none: shown as it is written.
    Plain,
    /// `text/markdown` (RFC 7763), or its older name `text/x-markdown`.
    Markdown,
    /// `text/html`.
    Html,
}

impl Format {
    /// The format of a body whose `format` is `media_type`: by its type and
    /// subtype, in any case and whatever its parameters, so that
    /// `text/markdown; variant=GFM` is Markdown.
    pub fn of(media_type: Option<&str>) -> Format {
        let essence = media_type
            .and_then(|media_type| media_type.split(';').next())
            .unwrap_or("")
            .trim();
        let is = |name: &str| essence.eq_ignore_ascii_case(name);
        if is("text/markdown") || is("text/x-markdown") {
            Format::Markdown
        } else if is("text/html") {
            Format::Html
        } else {
            Format::Plain
        }
    }

    /// Its media type, as this tool writes it in `format`.
    pub fn media_type(self) -> &'static str {
        match self {
            Format::Plain => "text/plain",
            Format::Markdown => "text/markdown",
            Format::Html => "text/html",
        }
    }
}

/// A text an annotation carries, a textual body's or `bodyValue`, and how it
/// is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Text<'a> {
    /// As written.
    pub value: &'a str,
    pub format: Format,
}

/// The extensions to CommonMark this tool reads.
const EXTENSIONS: Options = Options::ENABLE_TABLES
    .union(Options::ENABLE_STRIKETHROUGH)
    .union(Options::ENABLE_MATH);

/// `text` read as Markdown, as this tool reads it: CommonMark, with GitHub's
/// tables and strikethrough, and formulas in TeX, `$…$` in a line and
/// `$$…$$` displayed. A dollar amount is not a formula: `$5 and $10` is
/// text.
pub fn markdown(text: &str) -> Parser<'_> {
    Parser::new_ext(text, EXTENSIONS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::Event;

    #[test]
    fn a_format_is_known_by_its_type_and_subtype_alone() {
        for (media_type, format) in [
            (Some("text/markdown"), Format::Markdown),
            (Some("text/markdown; variant=GFM"), Format::Markdown),
            (Some(" Text/Markdown ;charset=UTF-8"), Format::Markdown),
            (Some("text/x-markdown"), Format::Markdown),
            (Some("text/html"), Format::Html),
            (Some("TEXT/HTML; charset=utf-8"), Format::Html),
            (Some("text/plain"), Format::Plain),
            (Some("application/json"), Format::Plain),
            (Some("text/markdownish"), Format::Plain),
            (Some(""), Format::Plain),
            (None, Format::Plain),
        ] {
            assert_eq!(Format::of(media_type), format, "{media_type:?}");
        }
    }

    #[test]
    fn this_tool_writes_the_media_types_it_reads() {
        for format in [Format::Plain, Format::Markdown, Format::Html] {
            assert_eq!(Format::of(Some(format.media_type())), format);
        }
    }

    #[test]
    fn the_dialect_has_tables_strikethrough_and_formulas_but_not_dollar_amounts() {
        let events = |text| markdown(text).collect::<Vec<_>>();
        let has = |text, wanted: &dyn Fn(&Event) -> bool| events(text).iter().any(wanted);
        assert!(has("| a |\n|---|\n| 1 |", &|e| matches!(
            e,
            Event::Start(pulldown_cmark::Tag::Table(_))
        )));
        assert!(has("~~gone~~", &|e| matches!(
            e,
            Event::Start(pulldown_cmark::Tag::Strikethrough)
        )));
        assert!(has(
            "so $x^2$ is",
            &|e| matches!(e, Event::InlineMath(tex) if &**tex == "x^2")
        ));
        assert!(has("$$\\int$$", &|e| matches!(e, Event::DisplayMath(_))));
        assert!(!has("It costs $5 and $10.", &|e| matches!(
            e,
            Event::InlineMath(_) | Event::DisplayMath(_)
        )));
    }
}
