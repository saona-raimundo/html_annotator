//! W3C Web Annotations on HTML text: the data model, quote and position
//! selectors, and anchoring.
//!
//! This is the core of HTML annotator, pure Rust with no web dependencies, so
//! everything here is tested natively. The app builds a text projection from
//! the rendered document and hands it over as a string; this crate makes
//! selectors for a span of it, finds where a stored target lies in it, and
//! reads and writes the annotation files.
//!
//! * [`model`]: the W3C types themselves, which are also the file format.
//! * [`mod@format`]: how a text is written, plain, in Markdown or in HTML, and
//!   Markdown as this tool reads it.
//! * [`Projection`]: the document text, indexed by code point, as the REC
//!   requires offsets to be counted.
//! * [`select()`]: a span to a `TextQuoteSelector` and a
//!   `TextPositionSelector`.
//! * [`anchor()`]: a target back to spans, in the order the specification
//!   gives.
//! * [`Outline`]: where the headings and formulas are, and quotes written
//!   with formulas as TeX.
//! * [`mathml`]: a formula's MathML, to quote part of a formula and write
//!   that part as TeX.
//! * [`place()`]: every annotation anchored and in reading order, under its
//!   heading, for the sidebar and the Markdown export.
//! * [`collection`]: export as an `AnnotationCollection`, and import of what
//!   other tools write.
//! * [`markdown`]: the human-readable export, formulas as TeX.
//! * [`llm`]: the export for an LLM: the document as Markdown, the
//!   commented passages marked, the threads, and the replies to fill in.
//! * [`embed`]: annotations carried inside the HTML file they annotate.
//! * [`folder`]: the references of a document and its stylesheets, resolved
//!   to the files of the folder it came in.
//! * [`merge()`]: layering annotations onto others by `id`.
//! * [`ni`]: `ni:///sha-256;…` IRIs for documents with no URL of their own.
//! * [`colour`]: an annotation's colour, a hue carried as the REC's styles,
//!   and the shades that show how many annotations overlap.
//!
//! Nothing here reads a clock or mints a UUID. Ids and times come from the
//! caller, which keeps the crate free of platform dependencies and its tests
//! deterministic; [`timestamp`] formats what the caller's clock says.

#![forbid(unsafe_code)]

pub mod model;
pub use model::{
    About, Agent, AgentRef, Annotation, Body, CssSelector, FragmentSelector, OneOrMany, Selector,
    SpecificResource, State, Target, TextPositionSelector, TextQuoteSelector, TextualBody,
    TimeState,
};

pub mod format;
pub use format::{Format, Text};

pub mod region;
pub use region::{MEDIA_FRAGMENTS, Region};

pub mod projection;
pub use projection::{Projection, Span, coverage, coverage_with};

pub mod outline;
pub use outline::{Block, BlockKind, Formula, Heading, Math, Outline, Piece};

pub mod mathml;

pub mod select;
pub use select::{Selection, select};

pub mod anchor;
pub use anchor::{Anchoring, Method, Unanchored, anchor};

pub mod place;
pub use place::{Identity, Placed, anchor_annotation, place, place_with};

pub mod thread;
pub use thread::{Thread, answers, threads};

pub mod markdown;

pub mod llm;

pub mod embed;

pub mod folder;

pub mod collection;
pub use collection::{AnnotationCollection, AnnotationPage, ImportError, Imported, export, import};

pub mod merge;
pub use merge::{Merged, merge};

pub mod colour;
pub mod ni;
pub use colour::{Colour, Paint};

mod time;
pub use time::{date, timestamp};
