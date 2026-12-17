//! The W3C Web Annotation Data Model, as this tool reads and writes it.
//!
//! These types *are* the storage, import and export format; there is no
//! internal model behind them that would need an adapter. They type the parts
//! the tool works with (the textual comment, the specific resource with its
//! quote and position selectors, the time state, the agents) and keep
//! everything else as it arrived. A property the tool does not use lands in
//! `extra`; a body, target, selector or state of a kind it does not use is
//! kept whole as `Other`. An annotation made by another tool therefore
//! survives import and export unchanged, which `tests/w3c.rs` checks against
//! every example in the Recommendation.
//!
//! Field order is the order of the specification's example, because serde
//! writes declared fields in declaration order and `extra` after them.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::format::{Format, Text};
use crate::region::{MEDIA_FRAGMENTS, Region};

/// The JSON-LD context every annotation document names.
pub const CONTEXT: &str = "http://www.w3.org/ns/anno.jsonld";

/// How this tool names itself as the `generator` of what it creates.
pub const GENERATOR: &str = "HTML annotator";

/// `motivation` of an annotation with a comment.
pub const COMMENTING: &str = "commenting";

/// `motivation` of a plain highlight, which has no body.
pub const HIGHLIGHTING: &str = "highlighting";

/// `motivation` of a reply to another annotation (§3.3.5), and `purpose`
/// of its text.
pub const REPLYING: &str = "replying";

/// Declares a unit type that (de)serialises as exactly one `type` string.
///
/// The typed variants of [`Body`], [`Target`], [`Selector`] and [`State`] are
/// told apart from `Other` by their `type`, and an untagged enum only moves on
/// to the next variant when this one fails. So the marker has to *reject*
/// every other string, which a plain `String` field would not.
macro_rules! type_name {
    ($(#[$meta:meta])* $marker:ident = $name:literal) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub struct $marker;

        impl $marker {
            pub const NAME: &'static str = $name;
        }

        impl Serialize for $marker {
            fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
                serializer.serialize_str($name)
            }
        }

        impl<'de> Deserialize<'de> for $marker {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let found = String::deserialize(deserializer)?;
                if found == $name {
                    Ok($marker)
                } else {
                    Err(serde::de::Error::invalid_value(
                        serde::de::Unexpected::Str(&found),
                        &$name,
                    ))
                }
            }
        }
    };
}

pub(crate) use type_name;

type_name!(TextualBodyType = "TextualBody");
type_name!(SpecificResourceType = "SpecificResource");
type_name!(TextQuoteSelectorType = "TextQuoteSelector");
type_name!(TextPositionSelectorType = "TextPositionSelector");
type_name!(CssSelectorType = "CssSelector");
type_name!(FragmentSelectorType = "FragmentSelector");
type_name!(TimeStateType = "TimeState");

/// A property the Recommendation lets carry one value or several.
///
/// Kept in the form it arrived in: `Many` with a single element is still
/// written as an array, so a file from another tool round-trips in shape and
/// not only in meaning.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OneOrMany<T> {
    // `Many` first. Untagged variants are tried in order, and every `T` here
    // with an `Other(Value)` variant would otherwise swallow arrays as `One`.
    Many(Vec<T>),
    One(T),
}

impl<T> OneOrMany<T> {
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        match self {
            OneOrMany::Many(items) => items.iter(),
            OneOrMany::One(item) => std::slice::from_ref(item).iter(),
        }
    }

    pub fn first(&self) -> Option<&T> {
        self.iter().next()
    }
}

impl<'a, T> IntoIterator for &'a OneOrMany<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

// ----------------------------------------------------------------- annotation

/// One annotation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Annotation {
    /// Absent on the items of a page, which take the collection's.
    #[serde(rename = "@context", default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,
    pub id: String,
    /// One or more types, `Annotation` among them. A `OneOrMany` rather than a
    /// marker because an annotation may carry further types, and dropping
    /// them would not be a round trip; [`Annotation::is_annotation`] checks.
    #[serde(rename = "type")]
    pub kind: OneOrMany<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivation: Option<OneOrMany<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator: Option<OneOrMany<AgentRef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator: Option<OneOrMany<AgentRef>>,
    /// The REC's styles (§4.4): this tool's colours as an embedded
    /// `CssStylesheet`, or another tool's stylesheet as it came. Read with
    /// the targets' `styleClass` by [`Annotation::colour`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stylesheet: Option<Value>,
    /// The REC's shorthand for a plain-text body. Read, never written.
    #[serde(rename = "bodyValue", default, skip_serializing_if = "Option::is_none")]
    pub body_value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<OneOrMany<Body>>,
    pub target: OneOrMany<Target>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Annotation {
    /// A new annotation by `creator` on `target`, made at `created`.
    ///
    /// A comment that is empty once trimmed makes a plain highlight: no body,
    /// and the motivation `highlighting`. Otherwise the body is one
    /// `TextualBody` in `text/markdown`, and it repeats the annotation's creator
    /// and creation time, because the REC says the Annotation and the Body
    /// SHOULD each have exactly one of both.
    ///
    /// `id` and `created` come from the caller: generating a UUID or reading
    /// the clock would tie this crate to a platform, and the browser has both.
    pub fn new(
        id: String,
        created: String,
        creator: Option<Agent>,
        target: SpecificResource,
        comment: &str,
    ) -> Self {
        let mut annotation = Annotation {
            context: Some(Value::String(CONTEXT.to_string())),
            id,
            kind: OneOrMany::One("Annotation".to_string()),
            motivation: None,
            created: Some(created.clone()),
            modified: None,
            creator: creator.map(|agent| OneOrMany::One(AgentRef::Agent(agent))),
            generator: Some(OneOrMany::One(AgentRef::Agent(Agent::software(GENERATOR)))),
            stylesheet: None,
            body_value: None,
            body: None,
            target: OneOrMany::One(Target::Specific(target)),
            extra: Map::new(),
        };
        annotation.write_comment(comment, created);
        annotation
    }

    /// A reply by `creator` to the annotation `to`, made at `created`:
    /// `None` when `text` is empty once trimmed, since a reply that says
    /// nothing is no reply.
    ///
    /// The motivation is `replying` (§3.3.5), and the target the annotation
    /// answered, by its IRI alone, as in the Vocabulary's example of
    /// `replying` (§2.3.12). Its text is a `TextualBody` in Markdown whose
    /// purpose is `replying` too, with its creator and creation time, as a
    /// comment's is. It has no colour: it is shown in its thread's.
    pub fn reply(
        id: String,
        created: String,
        creator: Option<Agent>,
        to: &str,
        text: &str,
    ) -> Option<Self> {
        if text.trim().is_empty() {
            return None;
        }
        let mut reply = Annotation {
            context: Some(Value::String(CONTEXT.to_string())),
            id,
            kind: OneOrMany::One("Annotation".to_string()),
            motivation: Some(OneOrMany::One(REPLYING.to_string())),
            created: Some(created.clone()),
            modified: None,
            creator: creator.map(|agent| OneOrMany::One(AgentRef::Agent(agent))),
            generator: Some(OneOrMany::One(AgentRef::Agent(Agent::software(GENERATOR)))),
            stylesheet: None,
            body_value: None,
            body: None,
            target: OneOrMany::One(Target::Other(Value::String(to.to_string()))),
            extra: Map::new(),
        };
        reply.write_comment(text, created);
        Some(reply)
    }

    /// Replace the comment, recording the change at `now`.
    ///
    /// An empty comment turns a commented annotation into a highlight, and a
    /// non-empty one turns a highlight into a commented annotation. The
    /// motivation follows only when it is one this tool sets: a `tagging`
    /// annotation made elsewhere keeps its motivation whatever happens to its
    /// comment.
    ///
    /// A new comment is a `TextualBody` in Markdown (§3.2.4). One that is
    /// there already keeps its format: a plain comment made elsewhere, or a
    /// `bodyValue`, stays plain text, as its writer meant it to be read.
    pub fn set_comment(&mut self, comment: &str, now: String) {
        self.write_comment(comment, now.clone());
        self.modified = Some(now);
    }

    fn write_comment(&mut self, comment: &str, now: String) {
        let comment = comment.trim();

        // The REC's shorthand stands in for the body, so an annotation that
        // arrived with one is edited in place rather than given a second
        // comment beside it.
        if self.body_value.is_some() {
            self.body_value = (!comment.is_empty()).then(|| comment.to_string());
        } else {
            self.write_comment_body(comment, now);
        }

        let ours = match &self.motivation {
            None => true,
            Some(OneOrMany::One(m)) => m == COMMENTING || m == HIGHLIGHTING,
            Some(OneOrMany::Many(_)) => false,
        };
        if ours {
            let motivation = if self.comment().is_some() {
                COMMENTING
            } else {
                HIGHLIGHTING
            };
            self.motivation = Some(OneOrMany::One(motivation.to_string()));
        }
    }

    fn write_comment_body(&mut self, comment: &str, now: String) {
        let (mut bodies, was_many) = match self.body.take() {
            Some(OneOrMany::Many(bodies)) => (bodies, true),
            Some(OneOrMany::One(body)) => (vec![body], false),
            None => (Vec::new(), false),
        };

        match (bodies.iter().position(Body::is_comment), comment.is_empty()) {
            (Some(i), true) => {
                bodies.remove(i);
            }
            (Some(i), false) => {
                if let Body::Textual(body) = &mut bodies[i] {
                    body.value = comment.to_string();
                }
            }
            (None, true) => {}
            (None, false) => {
                // A reply's text is there to reply, as the annotation is.
                let purpose = if self.motivated_by(REPLYING) {
                    REPLYING
                } else {
                    COMMENTING
                };
                // The body names the annotation's creator by IRI, as in the
                // specification's example, rather than repeating the whole
                // description.
                let creator = self
                    .creator
                    .as_ref()
                    .and_then(OneOrMany::first)
                    .map(|agent| {
                        OneOrMany::One(match agent {
                            AgentRef::Agent(Agent { id: Some(id), .. }) => {
                                AgentRef::Iri(id.clone())
                            }
                            other => other.clone(),
                        })
                    });
                bodies.push(Body::Textual(TextualBody {
                    creator,
                    created: Some(now),
                    purpose: Some(OneOrMany::One(purpose.to_string())),
                    ..TextualBody::markdown(comment)
                }));
            }
        }

        // An array stays an array even with one body left, so editing a
        // comment does not change the shape of someone else's file.
        self.body = match (bodies.len(), was_many) {
            (0, _) => None,
            (1, false) => bodies.pop().map(OneOrMany::One),
            _ => Some(OneOrMany::Many(bodies)),
        };
    }

    /// Whether `Annotation` is among its types.
    pub fn is_annotation(&self) -> bool {
        self.kind.iter().any(|t| t == "Annotation")
    }

    /// Whether `motivation` is among its motivations.
    pub fn motivated_by(&self, motivation: &str) -> bool {
        self.motivation.iter().flatten().any(|m| m == motivation)
    }

    /// The IRI of the annotation it replies to, when it is a reply.
    pub fn replies_to(&self) -> Option<&str> {
        match self.about() {
            About::Reply(iri) => Some(iri),
            _ => None,
        }
    }

    /// The comment: the first textual body meant as one, or `bodyValue`.
    pub fn comment(&self) -> Option<&str> {
        self.comment_text().map(|text| text.value)
    }

    /// The comment and how it is written: the first textual body meant as
    /// one, in its format, or `bodyValue`, which is plain text (§3.2.5).
    pub fn comment_text(&self) -> Option<Text<'_>> {
        self.body
            .iter()
            .flatten()
            .find(|body| body.is_comment())
            .and_then(|body| match body {
                Body::Textual(body) => Some(body.text()),
                Body::Other(_) => None,
            })
            .or(self.body_value.as_deref().map(|value| Text {
                value,
                format: Format::Plain,
            }))
    }

    /// Its texts meant as something else than a comment, a tag or a
    /// question say, each with its purposes (§3.3.5), in the order they
    /// come.
    pub fn purposed_texts(&self) -> impl Iterator<Item = (Vec<&str>, Text<'_>)> {
        self.body
            .iter()
            .flatten()
            .filter(|body| !body.is_comment())
            .filter_map(|body| match body {
                Body::Textual(body) => Some((
                    body.purpose.iter().flatten().map(String::as_str).collect(),
                    body.text(),
                )),
                Body::Other(_) => None,
            })
    }

    /// Whether it carries text and all of it is blank: a comment or a reply
    /// left empty. One with no text at all is not blank, only wordless.
    pub fn is_blank(&self) -> bool {
        let value = self.body_value.as_deref();
        let mut bodies = self.body.iter().flatten().peekable();
        if value.is_none() && bodies.peek().is_none() {
            return false;
        }
        value.is_none_or(|value| value.trim().is_empty())
            && bodies
                .all(|body| matches!(body, Body::Textual(body) if body.value.trim().is_empty()))
    }

    /// The first name of the first creator that has one.
    pub fn creator_name(&self) -> Option<&str> {
        self.creator.iter().flatten().find_map(AgentRef::name)
    }

    /// The targets this tool can anchor: specific resources.
    pub fn specific_targets(&self) -> impl Iterator<Item = &SpecificResource> {
        self.target.iter().filter_map(|target| match target {
            Target::Specific(resource) => Some(resource),
            Target::Other(_) => None,
        })
    }

    /// When it last changed: `modified`, or else `created`.
    pub fn last_change(&self) -> Option<&str> {
        self.modified.as_deref().or(self.created.as_deref())
    }

    /// What it is about, as its targets select it: text, by a quote or a
    /// position, before an element, before the whole document.
    pub fn about(&self) -> About<'_> {
        if self
            .specific_targets()
            .any(|target| target.quote().is_some() || target.position().is_some())
        {
            return About::Text;
        }
        if let Some(css) = self.specific_targets().find_map(SpecificResource::css) {
            return match css.refined_by.as_deref() {
                None => About::Element(&css.value),
                // Refinements given together are alternatives for the same
                // selection (§4.2.9): the first this tool can follow. None
                // it can, and the annotation is about a part of the element
                // it cannot show, rather than the whole of it.
                Some(refinements) => refinements
                    .iter()
                    .find_map(|refinement| match refinement {
                        Selector::Fragment(fragment) => fragment.region(),
                        _ => None,
                    })
                    .map_or(About::Other, |region| About::Region(&css.value, region)),
            };
        }
        // A reply names what it answers by its IRI alone (§3.3.5): a
        // statement, which this tool takes to be another annotation.
        if self.motivated_by(REPLYING) {
            if let Some(iri) = self.target.iter().find_map(Target::whole) {
                return About::Reply(iri);
            }
        }
        if self.target.iter().any(|target| target.whole().is_some()) {
            About::Document
        } else {
            About::Other
        }
    }
}

/// What an annotation is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum About<'a> {
    /// Text of the document, by its quote and position.
    Text,
    /// An element of it, a figure or a table say, by a CSS selector
    /// (§4.2.2).
    Element(&'a str),
    /// A region of an image, by the image's CSS selector refined (§4.2.9)
    /// by a media fragment (§4.2.1).
    Region(&'a str, Region),
    /// The whole document: a target that selects no part of it, or names it
    /// by its IRI alone (§3.2.1).
    Document,
    /// A reply to another annotation, by that annotation's IRI: the
    /// motivation `replying`, and a target that names a whole resource
    /// (§3.3.5).
    Reply(&'a str),
    /// Something this tool does not show: a part selected by XPath, by a
    /// range, by a fragment of the document's IRI, a part of an element
    /// other than a region…
    Other,
}

// ----------------------------------------------------------------------- body

/// A body: the comment, or anything else an annotation may say.
// The textual variant is some 250 bytes larger than `Other`, and clippy would
// box it. An annotation has one or two bodies and a document a few hundred
// annotations, so the space saved is noise, while a `Box` would show up in
// every construction and every match on the type the app uses most.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Body {
    Textual(TextualBody),
    /// An IRI, an external resource, a `Choice`, a `SpecificResource`… kept as
    /// it arrived.
    Other(Value),
}

impl Body {
    /// A textual body with no purpose, or with `commenting` or `replying`
    /// among its purposes. A `tagging` body is a tag, not a comment.
    fn is_comment(&self) -> bool {
        match self {
            Body::Textual(body) => match &body.purpose {
                None => true,
                Some(purposes) => purposes.iter().any(|p| p == COMMENTING || p == REPLYING),
            },
            Body::Other(_) => false,
        }
    }
}

/// An embedded textual body.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextualBody {
    #[serde(rename = "type")]
    kind: TextualBodyType,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub format: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purpose: Option<OneOrMany<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub creator: Option<OneOrMany<AgentRef>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl TextualBody {
    /// A `text/plain` comment.
    pub fn plain(value: &str) -> Self {
        Self::comment(value, Format::Plain)
    }

    /// A comment in Markdown, `text/markdown`: as this tool writes them.
    pub fn markdown(value: &str) -> Self {
        Self::comment(value, Format::Markdown)
    }

    fn comment(value: &str, format: Format) -> Self {
        TextualBody {
            kind: TextualBodyType,
            value: value.to_string(),
            format: Some(format.media_type().to_string()),
            purpose: Some(OneOrMany::One(COMMENTING.to_string())),
            creator: None,
            created: None,
            modified: None,
            extra: Map::new(),
        }
    }

    /// Its value, and how it is written, by its format.
    pub fn text(&self) -> Text<'_> {
        Text {
            value: &self.value,
            format: Format::of(self.format.as_deref()),
        }
    }
}

// --------------------------------------------------------------------- target

/// A target: the part of a document an annotation is about.
// Larger than `Other` by its selectors and classes; not boxed, for the
// reasons given on `Body`.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Target {
    Specific(SpecificResource),
    /// A whole resource by IRI, an external resource, a `Composite`… kept as
    /// it arrived.
    Other(Value),
}

impl Target {
    /// The IRI of the resource it names whole, no part of it: an IRI on its
    /// own (§3.2.6), or a specific resource that selects nothing of its
    /// source. An external resource described by an object is not taken
    /// for one: its `id` may be a fragment, an image's region say.
    pub fn whole(&self) -> Option<&str> {
        match self {
            Target::Specific(resource) if resource.selectors().next().is_none() => {
                // Its source by IRI; one this tool cannot name is still the
                // whole of something.
                Some(resource.source_iri().unwrap_or_default())
            }
            Target::Specific(_) => None,
            Target::Other(Value::String(iri)) => Some(iri),
            Target::Other(_) => None,
        }
    }
}

/// A part of a source document, picked out by selectors.
///
/// `type` is optional on the wire: most of the REC's examples leave it out
/// and let `source` say what the object is. A `SpecificResource` made here
/// always carries it, as the REC says it SHOULD.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpecificResource {
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    kind: Option<SpecificResourceType>,
    /// The document's IRI, or an embedded description of it.
    pub source: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<OneOrMany<State>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selector: Option<OneOrMany<Selector>>,
    /// The classes of the annotation's stylesheet that style this part.
    #[serde(
        rename = "styleClass",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub style_class: Option<OneOrMany<String>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl SpecificResource {
    /// The element of `source` that the CSS selector `css` selects, as the
    /// file last modified at `modified` had it.
    pub fn element(source: String, modified: Option<String>, css: String) -> Self {
        SpecificResource::new(
            source,
            modified.map(|date| State::Time(TimeState::new(date))),
            vec![Selector::Css(CssSelector::new(css))],
        )
    }

    /// The region `region` of the image that the CSS selector `css` selects
    /// in `source`: the selector refined (§4.2.9) by a media fragment
    /// (§4.2.1), as the file last modified at `modified` had it.
    pub fn region(source: String, modified: Option<String>, css: String, region: Region) -> Self {
        SpecificResource::new(
            source,
            modified.map(|date| State::Time(TimeState::new(date))),
            vec![Selector::Css(CssSelector::new(css).with_region(region))],
        )
    }

    /// The whole of `source`, no part of it: what a note on the whole
    /// document is about.
    pub fn whole(source: String, modified: Option<String>) -> Self {
        SpecificResource {
            selector: None,
            ..SpecificResource::element(source, modified, String::new())
        }
    }

    pub fn new(source: String, state: Option<State>, selectors: Vec<Selector>) -> Self {
        SpecificResource {
            kind: Some(SpecificResourceType),
            source: Value::String(source),
            state: state.map(OneOrMany::One),
            selector: Some(OneOrMany::Many(selectors)),
            style_class: None,
            extra: Map::new(),
        }
    }

    /// The source's IRI: `source` itself, or the `id` of an embedded one.
    pub fn source_iri(&self) -> Option<&str> {
        match &self.source {
            Value::String(iri) => Some(iri),
            Value::Object(object) => object.get("id").and_then(Value::as_str),
            _ => None,
        }
    }

    pub fn selectors(&self) -> impl Iterator<Item = &Selector> {
        self.selector.iter().flatten()
    }

    pub fn quote(&self) -> Option<&TextQuoteSelector> {
        self.selectors().find_map(|selector| match selector {
            Selector::TextQuote(quote) => Some(quote),
            _ => None,
        })
    }

    /// The first CSS selector.
    pub fn css(&self) -> Option<&CssSelector> {
        self.selectors().find_map(|selector| match selector {
            Selector::Css(css) => Some(css),
            _ => None,
        })
    }

    pub fn position(&self) -> Option<&TextPositionSelector> {
        self.selectors().find_map(|selector| match selector {
            Selector::TextPosition(position) => Some(position),
            _ => None,
        })
    }

    /// Every `sourceDate` of every `TimeState`.
    pub fn source_dates(&self) -> impl Iterator<Item = &str> {
        self.state
            .iter()
            .flatten()
            .filter_map(|state| match state {
                State::Time(time) => time.source_date.as_ref(),
                State::Other(_) => None,
            })
            .flatten()
            .map(String::as_str)
    }
}

// ------------------------------------------------------------------ selectors

/// A selector.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Selector {
    TextQuote(TextQuoteSelector),
    TextPosition(TextPositionSelector),
    Css(CssSelector),
    Fragment(FragmentSelector),
    /// An XPath, Range or any other selector, or a reference to one, kept as
    /// it arrived.
    Other(Value),
}

/// An element, by a CSS selector (§4.2.2): what a comment on a figure or a
/// table made here selects. Whatever else another tool gives it is kept as
/// it came.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CssSelector {
    #[serde(rename = "type")]
    kind: CssSelectorType,
    pub value: String,
    /// What narrows it, applied to the element it selects (§4.2.9): here a
    /// region of an image. Several are alternatives for the same selection.
    #[serde(rename = "refinedBy", default, skip_serializing_if = "Option::is_none")]
    pub refined_by: Option<Box<OneOrMany<Selector>>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl CssSelector {
    pub fn new(value: String) -> Self {
        CssSelector {
            kind: CssSelectorType,
            value,
            refined_by: None,
            extra: Map::new(),
        }
    }

    /// Narrowed to `region` of the image it selects.
    pub fn with_region(mut self, region: Region) -> Self {
        self.refined_by = Some(Box::new(OneOrMany::One(Selector::Fragment(
            FragmentSelector::from_region(region),
        ))));
        self
    }
}

/// A part of a resource by a fragment of its IRI, in the syntax that
/// `conformsTo` names (§4.2.1): here a region of an image, by a media
/// fragment refining the image's CSS selector. Whatever else another tool
/// gives it, a `refinedBy` of its own included, is kept as it came.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FragmentSelector {
    #[serde(rename = "type")]
    kind: FragmentSelectorType,
    pub value: String,
    /// The specification of the fragment's syntax, which a Fragment
    /// Selector SHOULD name (§4.2.1).
    #[serde(
        rename = "conformsTo",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub conforms_to: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl FragmentSelector {
    /// `region` of an image, as a media fragment.
    pub fn from_region(region: Region) -> Self {
        FragmentSelector {
            kind: FragmentSelectorType,
            value: region.fragment(),
            conforms_to: Some(MEDIA_FRAGMENTS.to_string()),
            extra: Map::new(),
        }
    }

    /// The region of an image it selects: when it is a media fragment in
    /// percent, and says it conforms to Media Fragments or says nothing of
    /// what it conforms to.
    pub fn region(&self) -> Option<Region> {
        match self.conforms_to.as_deref() {
            None | Some(MEDIA_FRAGMENTS) => Region::parse(&self.value),
            Some(_) => None,
        }
    }
}

/// The quoted text with the text around it.
///
/// `prefix` and `suffix` are optional on the wire. The ones made here are
/// always present, empty at the edges of the document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextQuoteSelector {
    #[serde(rename = "type")]
    kind: TextQuoteSelectorType,
    pub exact: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl TextQuoteSelector {
    pub fn new(exact: String, prefix: String, suffix: String) -> Self {
        TextQuoteSelector {
            kind: TextQuoteSelectorType,
            exact,
            prefix: Some(prefix),
            suffix: Some(suffix),
            extra: Map::new(),
        }
    }
}

/// Start and end, in code points of the text projection.
///
/// `u64` on the wire rather than `usize`, so a file reads the same on a
/// 32-bit WebAssembly target as on the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextPositionSelector {
    #[serde(rename = "type")]
    kind: TextPositionSelectorType,
    pub start: u64,
    pub end: u64,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl TextPositionSelector {
    pub fn new(start: u64, end: u64) -> Self {
        TextPositionSelector {
            kind: TextPositionSelectorType,
            start,
            end,
            extra: Map::new(),
        }
    }
}

// --------------------------------------------------------------------- states

/// A state: which representation of the source the selectors apply to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum State {
    Time(TimeState),
    /// An `HttpRequestState`, a reference to a state… kept as it arrived.
    Other(Value),
}

/// The source as it was at a time.
///
/// `sourceDate` may be given more than once, each an alternative time at
/// which the source can be interpreted; `sourceDateStart` and
/// `sourceDateEnd` describe an interval instead and are kept in `extra`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TimeState {
    #[serde(rename = "type")]
    kind: TimeStateType,
    #[serde(
        rename = "sourceDate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_date: Option<OneOrMany<String>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl TimeState {
    pub fn new(source_date: String) -> Self {
        TimeState {
            kind: TimeStateType,
            source_date: Some(OneOrMany::One(source_date)),
            extra: Map::new(),
        }
    }
}

// --------------------------------------------------------------------- agents

/// A creator or generator: an IRI, or a description.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AgentRef {
    Iri(String),
    Agent(Agent),
    /// Anything else, such as a name given as a JSON-LD value object.
    Other(Value),
}

impl AgentRef {
    pub fn name(&self) -> Option<&str> {
        match self {
            AgentRef::Agent(agent) => agent.name.as_ref()?.first().map(String::as_str),
            AgentRef::Iri(_) | AgentRef::Other(_) => None,
        }
    }
}

/// A person, organization or piece of software.
///
/// `nickname`, `email`, `email_sha1` and `homepage` live in `extra`: nothing
/// here reads them, and they come back out exactly as they went in.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Agent {
    /// The REC says an Agent SHOULD have an IRI: an ORCID, or a `urn:uuid`
    /// minted once per browser profile.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<OneOrMany<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<OneOrMany<String>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Agent {
    /// A person with an IRI and a name.
    pub fn person(id: String, name: String) -> Self {
        Agent {
            id: Some(id),
            kind: Some(OneOrMany::One("Person".to_string())),
            name: Some(OneOrMany::One(name)),
            extra: Map::new(),
        }
    }

    pub fn software(name: &str) -> Self {
        Agent {
            id: None,
            kind: Some(OneOrMany::One("Software".to_string())),
            name: Some(OneOrMany::One(name.to_string())),
            extra: Map::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ME: &str = "urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37";

    fn target() -> SpecificResource {
        SpecificResource::new(
            "ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk".to_string(),
            Some(State::Time(TimeState::new(
                "2026-10-10T18:20:00Z".to_string(),
            ))),
            vec![
                Selector::TextQuote(TextQuoteSelector::new(
                    "the value converges at rate O(1/n)".to_string(),
                    "Under assumption A2, ".to_string(),
                    ". This follows from".to_string(),
                )),
                Selector::TextPosition(TextPositionSelector::new(18342, 18376)),
            ],
        )
    }

    fn mine(comment: &str) -> Annotation {
        Annotation::new(
            "urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21".to_string(),
            "2026-10-11T14:02:11Z".to_string(),
            Some(Agent::person(ME.to_string(), "Rai".to_string())),
            target(),
            comment,
        )
    }

    #[test]
    fn reproduces_the_specification_example() {
        // Byte for byte, key order included: the example in *Data model* is
        // the wire format, and a reordering or a renamed field fails here
        // rather than in a collaborator's tool.
        let mut annotation = mine("Is this bound tight?");
        annotation.set_comment(
            "Is this bound tight? The example in §3 suggests otherwise.",
            "2026-10-11T14:05:40Z".to_string(),
        );
        assert_eq!(
            serde_json::to_string(&annotation).unwrap(),
            concat!(
                r#"{"@context":"http://www.w3.org/ns/anno.jsonld","#,
                r#""id":"urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21","type":"Annotation","#,
                r#""motivation":"commenting","created":"2026-10-11T14:02:11Z","#,
                r#""modified":"2026-10-11T14:05:40Z","#,
                r#""creator":{"id":"urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37","type":"Person","name":"Rai"},"#,
                r#""generator":{"type":"Software","name":"HTML annotator"},"#,
                r#""body":{"type":"TextualBody","#,
                r#""value":"Is this bound tight? The example in §3 suggests otherwise.","#,
                r#""format":"text/markdown","purpose":"commenting","#,
                r#""creator":"urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37","#,
                r#""created":"2026-10-11T14:02:11Z"},"#,
                r#""target":{"type":"SpecificResource","#,
                r#""source":"ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk","#,
                r#""state":{"type":"TimeState","sourceDate":"2026-10-10T18:20:00Z"},"#,
                r#""selector":[{"type":"TextQuoteSelector","#,
                r#""exact":"the value converges at rate O(1/n)","#,
                r#""prefix":"Under assumption A2, ","suffix":". This follows from"},"#,
                r#"{"type":"TextPositionSelector","start":18342,"end":18376}]}}"#,
            )
        );
    }

    // ------------------------------------------------------------ comments

    #[test]
    fn an_empty_comment_makes_a_plain_highlight() {
        for empty in ["", "  \n\t "] {
            let annotation = mine(empty);
            assert_eq!(
                annotation.motivation,
                Some(OneOrMany::One(HIGHLIGHTING.to_string()))
            );
            assert_eq!(annotation.body, None);
            assert!(
                serde_json::to_value(&annotation)
                    .unwrap()
                    .get("body")
                    .is_none()
            );
        }
    }

    #[test]
    fn comments_are_trimmed() {
        assert_eq!(mine("\n  spaced out \n").comment(), Some("spaced out"));
    }

    #[test]
    fn a_highlight_gains_and_loses_a_comment() {
        let mut annotation = mine("");
        annotation.set_comment("now commented", "2026-10-12T09:00:00Z".to_string());
        assert_eq!(annotation.comment(), Some("now commented"));
        assert_eq!(
            annotation.motivation,
            Some(OneOrMany::One(COMMENTING.to_string()))
        );
        assert_eq!(annotation.modified.as_deref(), Some("2026-10-12T09:00:00Z"));
        // The new body repeats the creator by IRI, and its own creation time.
        let Some(OneOrMany::One(Body::Textual(body))) = &annotation.body else {
            panic!("expected one textual body, got {:?}", annotation.body);
        };
        assert_eq!(
            body.creator,
            Some(OneOrMany::One(AgentRef::Iri(ME.to_string())))
        );
        assert_eq!(body.created.as_deref(), Some("2026-10-12T09:00:00Z"));

        annotation.set_comment("", "2026-10-13T09:00:00Z".to_string());
        assert_eq!(annotation.comment(), None);
        assert_eq!(annotation.body, None);
        assert_eq!(
            annotation.motivation,
            Some(OneOrMany::One(HIGHLIGHTING.to_string()))
        );
    }

    #[test]
    fn an_anonymous_annotation_has_no_creator_anywhere() {
        // An empty name omits `creator`, which the REC permits.
        let annotation = Annotation::new(
            "urn:uuid:x".to_string(),
            "2026-10-11T14:02:11Z".to_string(),
            None,
            target(),
            "comment",
        );
        let value = serde_json::to_value(&annotation).unwrap();
        assert!(value.get("creator").is_none());
        assert!(value["body"].get("creator").is_none());
    }

    #[test]
    fn someone_else_s_motivation_is_left_alone() {
        let mut annotation = mine("x");
        annotation.motivation = Some(OneOrMany::One("questioning".to_string()));
        annotation.set_comment("", "2026-10-12T09:00:00Z".to_string());
        assert_eq!(
            annotation.motivation,
            Some(OneOrMany::One("questioning".to_string()))
        );
    }

    #[test]
    fn editing_keeps_other_bodies_and_the_array_shape() {
        let mut annotation: Annotation = serde_json::from_value(json!({
            "id": "urn:x",
            "type": "Annotation",
            "body": [
                {"type": "TextualBody", "value": "love", "purpose": "tagging"},
                {"type": "TextualBody", "value": "nice", "purpose": "commenting"}
            ],
            "target": "http://example.org/page1"
        }))
        .unwrap();
        annotation.set_comment("", "2026-10-12T09:00:00Z".to_string());
        let value = serde_json::to_value(&annotation).unwrap();
        assert_eq!(
            value["body"],
            json!([{"type": "TextualBody", "value": "love", "purpose": "tagging"}])
        );
    }

    #[test]
    fn a_body_value_is_edited_in_place() {
        let mut annotation: Annotation = serde_json::from_value(json!({
            "id": "urn:x",
            "type": "Annotation",
            "bodyValue": "Comment text",
            "target": "http://example.org/target1"
        }))
        .unwrap();
        annotation.set_comment("Edited", "2026-10-12T09:00:00Z".to_string());
        assert_eq!(annotation.comment(), Some("Edited"));
        assert_eq!(annotation.body, None);
        annotation.set_comment("", "2026-10-12T10:00:00Z".to_string());
        assert_eq!(annotation.body_value, None);
    }

    #[test]
    fn a_comment_is_written_in_markdown_and_edited_in_the_format_it_has() {
        // Ours, new: Markdown.
        let made = mine("*Tight?*");
        assert_eq!(
            made.comment_text(),
            Some(Text {
                value: "*Tight?*",
                format: Format::Markdown
            })
        );
        // Another tool's, plain: edited, it stays plain, as its writer
        // meant it to be read.
        let mut plain: Annotation = serde_json::from_value(json!({
            "id": "urn:x",
            "type": "Annotation",
            "body": {"type": "TextualBody", "value": "a*b*c", "format": "text/plain"},
            "target": "http://example.org/page1"
        }))
        .unwrap();
        plain.set_comment("a*b*c, edited", "2026-10-12T09:00:00Z".to_string());
        let value = serde_json::to_value(&plain).unwrap();
        assert_eq!(value["body"]["format"], "text/plain");
        assert_eq!(
            plain.comment_text().map(|text| text.format),
            Some(Format::Plain)
        );
    }

    #[test]
    fn a_comment_is_read_in_its_format() {
        let read = |annotation: serde_json::Value| {
            let annotation: Annotation = serde_json::from_value(annotation).unwrap();
            annotation
                .comment_text()
                .map(|text| (text.value.to_string(), text.format))
        };
        let with = |format: serde_json::Value| {
            read(json!({
                "id": "urn:x",
                "type": "Annotation",
                "body": {"type": "TextualBody", "value": "Text", "format": format},
                "target": "http://example.org/page1"
            }))
        };
        assert_eq!(
            with(json!("text/markdown")),
            Some(("Text".into(), Format::Markdown))
        );
        assert_eq!(
            with(json!("text/html")),
            Some(("Text".into(), Format::Html))
        );
        assert_eq!(
            with(json!("text/plain")),
            Some(("Text".into(), Format::Plain))
        );
        // No format, or one this tool cannot show: as it is written.
        assert_eq!(with(json!(null)), Some(("Text".into(), Format::Plain)));
        assert_eq!(
            with(json!("image/png")),
            Some(("Text".into(), Format::Plain))
        );
        // `bodyValue` is plain text (§3.2.5).
        assert_eq!(
            read(json!({
                "id": "urn:x",
                "type": "Annotation",
                "bodyValue": "**Text**",
                "target": "http://example.org/page1"
            })),
            Some(("**Text**".into(), Format::Plain))
        );
    }

    #[test]
    fn texts_with_other_purposes_are_found_with_them() {
        let annotation: Annotation = serde_json::from_value(json!({
            "id": "urn:x",
            "type": "Annotation",
            "body": [
                {"type": "TextualBody", "value": "love", "purpose": "tagging"},
                {"type": "TextualBody", "value": "nice", "purpose": "commenting"},
                {"type": "TextualBody", "value": "Why *here*?", "format": "text/markdown",
                 "purpose": "questioning"},
                {"type": "TextualBody", "value": "both", "purpose": ["describing", "classifying"]},
                "http://example.org/description1",
                {"type": "TextualBody", "value": "no purpose"}
            ],
            "target": "http://example.org/page1"
        }))
        .unwrap();
        // The comment is not among them, nor what is not a text.
        assert_eq!(annotation.comment(), Some("nice"));
        let found: Vec<(Vec<&str>, Text)> = annotation.purposed_texts().collect();
        assert_eq!(
            found,
            vec![
                (
                    vec!["tagging"],
                    Text {
                        value: "love",
                        format: Format::Plain
                    }
                ),
                (
                    vec!["questioning"],
                    Text {
                        value: "Why *here*?",
                        format: Format::Markdown
                    }
                ),
                (
                    vec!["describing", "classifying"],
                    Text {
                        value: "both",
                        format: Format::Plain
                    }
                ),
            ]
        );
    }

    // -------------------------------------------------------- shapes on wire

    #[test]
    fn an_array_of_bodies_is_not_swallowed_as_one_body() {
        // `OneOrMany` tries `Many` first. The other way round, `Body::Other`
        // would take the whole array as a single opaque body.
        let bodies: OneOrMany<Body> = serde_json::from_value(json!([
            "http://example.org/description1",
            {"type": "TextualBody", "value": "tag1"}
        ]))
        .unwrap();
        let OneOrMany::Many(bodies) = bodies else {
            panic!("expected an array");
        };
        assert!(matches!(bodies[0], Body::Other(_)));
        assert!(matches!(bodies[1], Body::Textual(_)));
    }

    #[test]
    fn typed_variants_require_their_type_and_fields() {
        let read = |v: Value| serde_json::from_value::<Selector>(v).unwrap();
        assert!(matches!(
            read(json!({"type": "TextPositionSelector", "start": 1, "end": 2})),
            Selector::TextPosition(_)
        ));
        // The right fields under another type name are not a quote selector.
        assert!(matches!(
            read(json!({"type": "XPathSelector", "exact": "x"})),
            Selector::Other(_)
        ));
        // Nor is the right type name with a field of the wrong kind.
        assert!(matches!(
            read(json!({"type": "TextQuoteSelector", "exact": 5})),
            Selector::Other(_)
        ));
    }

    #[test]
    fn unknown_properties_ride_along() {
        let value = json!({
            "type": "TextQuoteSelector",
            "exact": "x",
            "refinedBy": {"type": "TextPositionSelector", "start": 0, "end": 1}
        });
        let selector: Selector = serde_json::from_value(value.clone()).unwrap();
        let Selector::TextQuote(quote) = &selector else {
            panic!("expected a quote selector");
        };
        assert!(quote.extra.contains_key("refinedBy"));
        assert_eq!(serde_json::to_value(&selector).unwrap(), value);
    }

    #[test]
    fn what_an_annotation_is_about() {
        let made = |target: SpecificResource| {
            Annotation::new(
                "urn:uuid:1".to_string(),
                "2026-12-15T10:00:00Z".to_string(),
                None,
                target,
                "",
            )
        };
        let source = || "ni:///sha-256;here".to_string();
        assert_eq!(made(target()).about(), About::Text);
        let figure = made(SpecificResource::element(
            source(),
            Some("2026-12-15T09:00:00Z".to_string()),
            "#fig-convergence".to_string(),
        ));
        assert_eq!(figure.about(), About::Element("#fig-convergence"));
        let json = serde_json::to_value(&figure).unwrap();
        assert_eq!(
            json["target"]["selector"],
            serde_json::json!([{"type": "CssSelector", "value": "#fig-convergence"}])
        );
        assert_eq!(
            json["target"]["state"]["sourceDate"],
            "2026-12-15T09:00:00Z"
        );
        let note = made(SpecificResource::whole(source(), None));
        assert_eq!(note.about(), About::Document);
        assert!(
            serde_json::to_value(&note).unwrap()["target"]
                .get("selector")
                .is_none()
        );
        let xpath = made(SpecificResource::new(
            source(),
            None,
            vec![Selector::Other(serde_json::json!({
                "type": "XPathSelector", "value": "/html/body/p[2]"
            }))],
        ));
        assert_eq!(xpath.about(), About::Other);
    }

    // ------------------------------------------------------------- replies

    fn answer(text: &str) -> Option<Annotation> {
        Annotation::reply(
            "urn:uuid:2f8d6a4c-1e3b-4a7d-8c9e-0b5f7d3a2e61".to_string(),
            "2026-12-16T09:30:00Z".to_string(),
            Some(Agent::person(ME.to_string(), "Rai".to_string())),
            "urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21",
            text,
        )
    }

    #[test]
    fn a_reply_answers_another_annotation_by_its_iri() {
        // As the Vocabulary's example of `replying` has it (§2.3.12): the
        // annotation answered as the target, by its IRI alone.
        let reply = answer("  It is tight: see Lemma 2. ").unwrap();
        let written = serde_json::to_string(&reply).unwrap();
        assert_eq!(
            written,
            concat!(
                r#"{"@context":"http://www.w3.org/ns/anno.jsonld","#,
                r#""id":"urn:uuid:2f8d6a4c-1e3b-4a7d-8c9e-0b5f7d3a2e61","type":"Annotation","#,
                r#""motivation":"replying","created":"2026-12-16T09:30:00Z","#,
                r#""creator":{"id":"urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37","type":"Person","name":"Rai"},"#,
                r#""generator":{"type":"Software","name":"HTML annotator"},"#,
                r#""body":{"type":"TextualBody","value":"It is tight: see Lemma 2.","#,
                r#""format":"text/markdown","purpose":"replying","#,
                r#""creator":"urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37","#,
                r#""created":"2026-12-16T09:30:00Z"},"#,
                r#""target":"urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21"}"#,
            )
        );
        let read: Annotation = serde_json::from_str(&written).unwrap();
        assert_eq!(read, reply);
        assert_eq!(
            read.about(),
            About::Reply("urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21")
        );
        assert_eq!(
            read.replies_to(),
            Some("urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21")
        );
        assert_eq!(read.comment(), Some("It is tight: see Lemma 2."));
        assert_eq!(read.colour(), crate::Colour::default());
        // A comment is no reply.
        assert_eq!(mine("A comment.").replies_to(), None);
    }

    #[test]
    fn a_reply_that_says_nothing_is_not_made() {
        assert_eq!(answer(""), None);
        assert_eq!(answer(" \n\t "), None);
    }

    #[test]
    fn a_reply_stays_a_reply_when_edited() {
        let mut reply = answer("First thoughts.").unwrap();
        reply.set_comment("Second thoughts.", "2026-12-16T10:00:00Z".to_string());
        assert_eq!(reply.comment(), Some("Second thoughts."));
        assert!(reply.motivated_by(REPLYING));
        assert_eq!(reply.modified.as_deref(), Some("2026-12-16T10:00:00Z"));
        // Emptied, then written again, its text is still there to reply.
        reply.set_comment("", "2026-12-16T10:01:00Z".to_string());
        assert_eq!(reply.body, None);
        assert!(reply.motivated_by(REPLYING));
        reply.set_comment("Third thoughts.", "2026-12-16T10:02:00Z".to_string());
        let json = serde_json::to_value(&reply).unwrap();
        assert_eq!(json["body"]["purpose"], "replying");
        assert_eq!(json["motivation"], "replying");
        assert!(reply.replies_to().is_some());
    }

    #[test]
    fn what_replies_is_the_motivation_with_a_whole_resource() {
        let source = || "urn:uuid:answered".to_string();
        let replying = |target: Target| Annotation {
            motivation: Some(OneOrMany::One(REPLYING.to_string())),
            target: OneOrMany::One(target),
            ..mine("Text.")
        };
        // By a specific resource that selects nothing of the annotation.
        assert_eq!(
            replying(Target::Specific(SpecificResource::whole(source(), None))).about(),
            About::Reply("urn:uuid:answered")
        );
        // Replying to a passage of the document is about the passage.
        assert_eq!(replying(Target::Specific(target())).about(), About::Text);
        // An external resource described by an object is not one.
        assert_eq!(
            replying(Target::Other(
                json!({"id": "urn:uuid:answered", "type": "Text"})
            ))
            .about(),
            About::Other
        );
        // Among other motivations, `replying` still makes a reply.
        let mut both = replying(Target::Other(Value::String(source())));
        both.motivation = Some(OneOrMany::Many(vec![
            "questioning".to_string(),
            REPLYING.to_string(),
        ]));
        assert_eq!(both.replies_to(), Some("urn:uuid:answered"));
        // An IRI alone without it is the whole document, as before.
        let commenting = Annotation {
            target: OneOrMany::One(Target::Other(Value::String(source()))),
            ..mine("Text.")
        };
        assert_eq!(commenting.about(), About::Document);
        assert_eq!(commenting.replies_to(), None);
    }

    #[test]
    fn a_region_is_the_image_s_selector_refined_by_a_media_fragment() {
        let region = Region::new(10, 20, 30, 40).unwrap();
        let plot = Annotation::new(
            "urn:uuid:2".to_string(),
            "2026-12-15T10:00:00Z".to_string(),
            None,
            SpecificResource::region(
                "ni:///sha-256;here".to_string(),
                Some("2026-12-15T09:00:00Z".to_string()),
                "#fig-convergence img".to_string(),
                region,
            ),
            "This point is off the line.",
        );
        assert_eq!(plot.about(), About::Region("#fig-convergence img", region));
        let json = serde_json::to_value(&plot).unwrap();
        assert_eq!(
            json["target"]["selector"],
            serde_json::json!([{
                "type": "CssSelector",
                "value": "#fig-convergence img",
                "refinedBy": {
                    "type": "FragmentSelector",
                    "conformsTo": "http://www.w3.org/TR/media-frags/",
                    "value": "xywh=percent:10,20,30,40"
                }
            }])
        );
        // Read back, it is the same region.
        let read: Annotation = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(read.about(), About::Region("#fig-convergence img", region));
        assert_eq!(serde_json::to_value(&read).unwrap(), json);
    }

    #[test]
    fn a_refinement_this_tool_cannot_follow_is_not_the_whole_element() {
        let about = |refined_by: Value| {
            let annotation: Annotation = serde_json::from_value(serde_json::json!({
                "id": "urn:uuid:3",
                "type": "Annotation",
                "target": {
                    "source": "ni:///sha-256;here",
                    "selector": {"type": "CssSelector", "value": "#fig-1 img", "refinedBy": refined_by}
                }
            }))
            .unwrap();
            match annotation.about() {
                About::Region(css, region) => format!("{css} {}", region.fragment()),
                About::Element(css) => format!("element {css}"),
                other => format!("{other:?}"),
            }
        };
        let media = |value: &str| serde_json::json!({"type": "FragmentSelector", "conformsTo": MEDIA_FRAGMENTS, "value": value});
        assert_eq!(
            about(media("xywh=percent:1,2,3,4")),
            "#fig-1 img xywh=percent:1,2,3,4"
        );
        // Without `conformsTo`, a media fragment is still one.
        assert_eq!(
            about(serde_json::json!({"type": "FragmentSelector", "value": "xywh=percent:1,2,3,4"})),
            "#fig-1 img xywh=percent:1,2,3,4"
        );
        // Alternatives: the first this tool can follow.
        let quote = serde_json::json!({"type": "TextQuoteSelector", "exact": "Figure"});
        assert_eq!(
            about(serde_json::json!([quote, media("xywh=percent:5,5,10,10")])),
            "#fig-1 img xywh=percent:5,5,10,10"
        );
        // Text within the element, pixels, a fragment of another syntax:
        // a part of the element, which is not shown as the whole of it.
        assert_eq!(about(quote), "Other");
        assert_eq!(about(media("xywh=pixel:10,10,50,50")), "Other");
        assert_eq!(
            about(serde_json::json!({
                "type": "FragmentSelector",
                "conformsTo": "http://tools.ietf.org/rfc/rfc3236",
                "value": "xywh=percent:1,2,3,4"
            })),
            "Other"
        );
    }

    #[test]
    fn a_reply_is_blank_when_all_its_text_is() {
        let blank = |extra: Value| {
            let mut json = json!({
                "id": "urn:uuid:4",
                "type": "Annotation",
                "motivation": "replying",
                "target": "urn:uuid:1"
            });
            json.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            serde_json::from_value::<Annotation>(json)
                .unwrap()
                .is_blank()
        };
        let textual = |value: &str| json!({"type": "TextualBody", "value": value});
        assert!(blank(json!({"bodyValue": " \n"})));
        assert!(blank(json!({"body": textual("")})));
        assert!(blank(json!({"body": [textual(" "), textual("\t")]})));
        assert!(!blank(json!({"bodyValue": "Yes."})));
        assert!(!blank(json!({"body": [textual(" "), textual("Yes.")]})));
        // Something said that is not text, and nothing at all, are not blank:
        // only a reply that says nothing in words is.
        assert!(!blank(
            json!({"body": [textual(""), "https://example.org/answer.mp3"]})
        ));
        assert!(!blank(json!({})));
    }
}
