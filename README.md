# html_annotator

HTML annotator lets you annotate an HTML document the way you would a PDF.
Open an HTML file from your disk, such as a report a collaborator compiled
with Quarto, highlight passages, comment on them, and send the comments
back: as a standard W3C Web Annotation file, as Markdown to paste into a
message, or inside the HTML file itself.

**[Use it in your browser](https://saona-raimundo.github.io/html_annotator/).**
Nothing is uploaded: the app runs as WebAssembly on your machine, needs no
server and no account, and once opened works offline too.

**⚠ Notice:** This is an AI-coder project, i.e.: the AI is the main coder, while I am the tester and guide the development direction.

## What you can do

- **Open** a document with **+** in the bar. *Files…* takes HTML documents
  and annotation files, several at once; *Folder…* takes a report together
  with the figures, styles and fonts beside it, as Quarto leaves them
  without `embed-resources`; *Sample* opens an example. Files and folders
  can also be dropped anywhere on the page.
- **Select** text: a small menu offers a speech bubble to write a comment,
  and a highlighter for a plain highlight.
- **Write in Markdown**, with formulas in TeX between dollars, `$…$` and
  `$$…$$`: comments and replies are shown formatted, their formulas as
  formulas. Another tool's comments in HTML show too, safely, and its
  tags and questions labelled as such.
- **Click** a highlight to read what was said there, and to edit it, its
  colour included, or delete it. Where annotations overlap, the highlight
  is darker, so that a word annotated inside an annotated paragraph still
  shows.
- **Reply** to a comment or a highlight, from its popover or the sidebar:
  the replies are listed under it, in the order they were made, and go
  with it when it is deleted.
- **Comment on an element**, a figure, a table, a section, with the
  picker in the bar or `e`: the element under the pointer is outlined, ↑
  and ↓ climb to its parent and back, and a click takes it. It gets a
  margin in the comment's colour. On a plot or any image, **drag a
  rectangle** to comment on that region of it. A **note on the whole
  document**, from the top of the sidebar, comes first.
- **Colours**: yellow, aqua, blue or pink, or any hue. Your annotations
  are made in the colour chosen under who you are, and an annotation's
  colour is changed by editing it. Where annotations overlap, their colours
  show darker.
- **The sidebar** lists every annotation in reading order, under its
  nearest heading, with the quote, the comment, its author and date.
  Clicking one brings it into view. An annotation whose text can no longer
  be found is listed under *Unanchored*, never dropped. Drag the sidebar's
  edge to resize it, or hide it with the panel icon.
- **Export**, behind the download icon: the annotations as W3C Web
  Annotations (`.jsonld`); as Markdown, with formulas as TeX, to download
  or copy; or the HTML with its annotations inside, one file to send that
  opens with them.
- **Ask an LLM** about the document: *For an LLM*, behind the download
  icon, writes the document, with the passages commented on marked in it,
  the comments, and a reply to fill in for each question, as one text to
  give a chat model. Paste its answer into the app, and the replies join
  their threads, credited to the model.
- **Add someone's annotations** by opening their `.jsonld` file with the
  document, or into the document already open. They are merged with yours,
  and whatever could not be read is reported.
- **Keyboard and touch**: `j` and `k` move through the annotations, the
  arrows within the sidebar, and with text selected `c` comments and `h`
  highlights; on a tablet, a selection made with a finger is offered the
  same menu, and every control is large enough to tap.
- **Undo and redo** any change to the annotations with the curved arrows
  beside **+**, or with Ctrl+Z and Ctrl+Shift+Z (⌘Z and ⇧⌘Z on a Mac).
- **Who you are**, behind the person icon: your name, recorded as the
  author of your annotations; your colour, which they are made in; and if
  you like an identifier such as an ORCID iD.
- **Settings**, behind the gear: whether the document's own scripts may
  run, whether this browser keeps your annotations between visits, and
  what the export for an LLM asks of the model, in your words and your
  language.

## What comes out

The Markdown export puts each annotation under the nearest heading, quotes
the passage, with formulas as TeX, and follows it with the comment, its
author and date:

```markdown
# Annotations — Document title
12 annotations · exported 2026-10-11

## 3. Convergence

> the value converges at rate $O(1/n)$

Is this bound tight? The example in §3 suggests otherwise. — Rai, 2026-10-11
```

The `.jsonld` export is an `AnnotationCollection` in the W3C Web Annotation
Data Model, the Recommendation of 2017, which other tools can read. Each
annotation names its passage twice: by its exact text, with some of what
comes before and after it, and by its position in the document's text.
[The specification](Specification%20and%20plan.md#one-annotation) shows a
whole one. A colour besides yellow is written as the Recommendation's
styles: a stylesheet of the annotation's own, and a class on its target.

The export for an LLM is the document in the same Markdown, each passage
commented on marked where it stands, then the threads, then what to do,
which ends with the replies to fill in, as W3C annotations:

````markdown
<document title="Convergence of a toy estimator">
…
Under assumption A2, <mark id="q1">the value converges at rate</mark> $O(1/n)$.
…
</document>

<threads>
<thread id="q1" annotation="urn:uuid:5bcfec6c-…" open="true">
<quote>the value converges at rate</quote>
<comment author="Ana" date="2026-12-16">Why $O(1/n)$ and not $O(1/\sqrt{n})$?</comment>
</thread>
</threads>

<instructions>
Readers left comments on the document above; the threads after it hold them. …

```json
[
  {
    …
    "motivation": "replying",
    "creator": {"type": "Software", "name": "LLM"},
    "target": "urn:uuid:5bcfec6c-…",
    "body": {"type": "TextualBody", "purpose": "replying", "format": "text/markdown", "value": ""}
  }
]
```
</instructions>
````

## When the document changes

Reports get recompiled after edits, and annotations find their passages
again: by position in the very file they were made on; elsewhere by the
quote and its context, then with whitespace ignored, and last
approximately, allowing a small edit such as a fixed typo. The sidebar
marks the annotations found approximately or made on another version, and
those it cannot place stay under *Unanchored*.

## Math

Formulas are part of the text. HTML annotator reads MathML, as Quarto
writes it with `html-math-method: mathml`; formulas typeset by KaTeX or by
MathJax 3 or 4; and TeX that no script has typeset, as Quarto leaves it for
MathJax. A selection that reaches a formula from the text around it takes
the formula whole. Inside a MathML formula, a selection can take part of
it, the summand of a sum say. Either way, the Markdown export writes
formulas as TeX.

## Your documents stay yours

- The app sends nothing anywhere: documents and annotations stay on your
  machine. A document that links to files online, such as a stylesheet,
  still loads them, as it would in any browser.
- The document is shown in a sandboxed frame, where its own scripts do not
  run. Some documents need them, for tabs say: a setting lets them run, for
  files you trust, and the annotations follow whatever the scripts change.
- This browser keeps each document's annotations, under a hash of the
  file, so that closing the tab loses nothing. This can be turned off, or
  forgotten for one document; it never replaces an export.

## Documents it reads best

For whoever produces the HTML with Quarto:

- `embed-resources: true` makes one file that opens whole. Without it,
  open the folder.
- `html-math-method: mathml` gives formulas that need no scripts and can
  be quoted in part.
- `canonical-url`, set to where the report is published, gives the
  annotations that address as their source, the same for every version.
  Otherwise a file is named by a hash of its bytes.

## Browsers

Tested in Firefox 162 and Chrome 159. Safari has not been tried.

## Development

The design and its reasons are in
[Specification and plan.md](Specification%20and%20plan.md), the app's
decisions in [app/README.md](app/README.md), and the changes in
[Changelog.md](Changelog.md).

```sh
cargo test                  # the core
cargo clippy --all-targets -- -D warnings
cd app && just serve        # the app, at http://localhost:8080
cd app && just test         # the browser tests, in Firefox and Chrome
cd app && just offline      # the service worker, against a release build
```

What is where:

- `src/`: the core crate. Pure Rust with no web dependencies, tested natively:
  - `model.rs`: the W3C types, which are also the file format. What the tool
    does not use is kept as it arrived, so another tool's annotations survive
    a round trip.
  - `projection.rs`: the document text, indexed by code point, with grapheme
    snapping and whitespace folding.
  - `select.rs` and `anchor.rs`: a span to selectors, and selectors back to
    spans, in the specification's anchoring order.
  - `outline.rs` and `place.rs`: headings and formulas, and every annotation
    anchored, in reading order, under its heading.
  - `mathml.rs`: a formula's MathML, to quote part of a formula and write
    that part as TeX.
  - `collection.rs`, `merge.rs`, `ni.rs`, `time.rs`: export and import,
    merging by `id`, `ni:///sha-256;` IRIs, timestamps.
  - `markdown.rs`: the human-readable export.
  - `llm.rs`: the export for an LLM, and its answer read back.
  - `embed.rs` and `folder.rs`: annotations carried inside the HTML, and a
    document's references resolved to the files of its folder.
- `app/`: the web app (Leptos and trunk), a crate and workspace of its own.
  `src/dom.rs` is the DOM layer and `src/ui/` the interface, tested in real
  browsers by `tests/dom.rs` and `tests/ui.rs`.
- `tests/`: the fixture corpus (`plain`, `quarto`, `reanchor`, and `tex`,
  `katex`, `mathjax3`, `mathjax4` for math drawn by scripts), checked in
  browsers by `app/tests/fixtures.rs`; and `w3c/`, the Recommendation's
  examples (`tests/w3c.rs`) and the W3C's conformance schemas
  (`tests/schemas.rs`); and `llm/`, questions put to real models and the
  answers they gave. See [tests/README.md](tests/README.md).
- `escalations/`: upstream bugs found along the way, each with a minimal
  reproduction.

## Licence

Any of MIT, Apache-2.0, CC0-1.0 or the Unlicense, at your option.

## Related

HTML annotator is the HTML counterpart of
[pdf_annotation_extractor](https://github.com/saona-raimundo/pdf_annotation_extractor),
which extracts the highlights and comments already made in a PDF as
Markdown or JSON. The Markdown export here follows its style, so that
feedback on a PDF and on an HTML report reads the same.
