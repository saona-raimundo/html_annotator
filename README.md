# html_annotator

*Working name.* Annotate HTML documents the way you annotate PDFs: open a
local HTML file (a compiled Quarto report from a collaborator, say), highlight
passages, attach comments, and export them, either as a standard W3C Web
Annotation file or as a Markdown list. Nothing leaves the browser: no server,
no account, no network requests.

The HTML sibling of
[pdf_annotation_extractor](https://github.com/saona-raimundo/pdf_annotation_extractor).
That tool extracts annotations someone already made in a PDF; this one makes
them on HTML and extracts them in the same spirit.

The design is in [Specification and plan.md](Specification%20and%20plan.md).

## Status

- **Phase 0, the spike: done.** The four checks it gates the DOM layer on, and
  what else turned up, are in [app/README.md](app/README.md#phase-0-findings).
  In short: the sandboxed iframe works as planned, and formulas are
  highlighted by styling the whole `<math>` element, because neither Chromium
  nor Firefox paints `::highlight()` on stretchy MathML operators correctly.
- **Phase 1, the core crate: done.** The W3C model types, selectors, anchoring,
  import and export, merging by id, `ni:` hashing. Every example annotation of
  the Recommendation round-trips through the model unchanged.
- **Phase 2, the DOM layer: done.** `app/src/dom.rs`: the projection read
  from the frame with its formulas, conversion between DOM ranges and spans,
  selections widened to whole formulas and grapheme clusters, highlights with
  the math fallback, hit-testing, scrolling. 24 tests in `app/tests/dom.rs`
  pass in Chromium and Firefox; its decisions are in
  [app/README.md](app/README.md#the-dom-layers-decisions).
- **Phase 3, the interface: done.** Open a file (F1), select to comment or
  highlight (F2), click a highlight to read, edit or delete (F3), and a
  sidebar in document order with an *Unanchored* group (F4); a name and IRI
  for `creator`, and an opt-in for page scripts. `app/tests/ui.rs` drives it
  whole in Firefox and Chrome.
- **Phase 4, import and export: done.** The W3C `AnnotationCollection`
  export (F5), the Markdown export with formulas as TeX, to download or copy
  (F6), and import merged by id with a report of what could not be read
  (F7); each document's annotations are also kept in this browser, by its
  hash.
- **Phase 5, fixtures and CI: done.** A corpus of three families (plain
  HTML, a Quarto report, two versions of one for re-anchoring) checked in
  Firefox and Chrome against what each document says ([tests/](tests/README.md));
  every file the core writes validated against the W3C's own conformance
  schemas; the export, import, export round trip; and a GitHub Pages deploy.
- **Phase 6, the stretch goals: done.**
  - *Fuzzy anchoring*: a quote whose text changed a little (a typo fixed, a
    number corrected) is found approximately, at most one edit in ten, and
    only where nothing else is as close; the sidebar says so.
  - *Annotations inside the HTML*: the document saved with its annotations
    in a `<script type="application/ld+json">`, still pure W3C data; opening
    it takes them out again and leaves the document byte for byte as it
    was, hash and all.
  - *Pages that change themselves*: with the page's scripts on, the document
    is read again whenever its scripts change its text, and every annotation
    anchored again in what it now says.
  - *KaTeX and MathJax*: formulas typeset by KaTeX or by MathJax 3 or 4,
    with the page's scripts on or saved after they ran, are atomic,
    highlighted and exported as TeX, as MathML formulas are; so is the TeX
    Quarto leaves for MathJax, which a reader sees with scripts off.
  - *Open folder*: a report whose figures, styles and fonts lie beside it,
    as Quarto leaves them without `embed-resources`, opens whole, and is
    annotated as the same document it is when opened alone.
  - *Offline*: once opened online, the app opens without a network, from
    what its service worker kept.
- **After the first review.**
  - A document opened again, or saved with its annotations and opened over
    itself, is read again: its annotations are listed, and selecting text
    offers to comment.
  - Part of a MathML formula can be quoted, the summand of a sum say, and
    the Markdown export writes it as TeX made from the formula's MathML.
  - The sidebar is resized by dragging its edge, and hidden or shown with
    the panel icon in the bar.
  - The bar ends in three icons: the sidebar, the settings behind a gear,
    and who you are behind a person. A menu closes when you click
    elsewhere, the document included.
  - Where annotations overlap, their highlights show darker: a word
    annotated inside an annotated paragraph, or a summand inside an
    annotated formula, can be seen.
  - Everything comes in under one **+**: documents and annotation files
    together, a folder, or the sample; and anything can be dropped on the
    page, a folder too. Export is a download icon beside it.

## Layout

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
  - `embed.rs` and `folder.rs`: annotations carried inside the HTML, and a
    document's references resolved to the files of its folder.
- `app/`: the web app (Leptos and trunk), a crate and workspace of its own.
  `src/dom.rs` is the DOM layer and `src/ui/` the interface, tested in real
  browsers by `tests/dom.rs` and `tests/ui.rs`.
- `tests/`: the fixture corpus (`plain`, `quarto`, `reanchor`, and `tex`,
  `katex`, `mathjax3`, `mathjax4` for math drawn by scripts), checked in
  browsers by `app/tests/fixtures.rs`; and `w3c/`, the Recommendation's
  examples (`tests/w3c.rs`) and the W3C's conformance schemas
  (`tests/schemas.rs`). See [tests/README.md](tests/README.md).
- `escalations/`: upstream bugs found along the way, each with a minimal
  reproduction.

## Development

```sh
cargo test                  # the core
cargo clippy --all-targets -- -D warnings
cd app && just serve        # the app, at http://localhost:8080
cd app && just test         # the browser tests, in Firefox and Chrome
cd app && just offline      # the service worker, against a release build
```

See [app/README.md](app/README.md) for the app.
