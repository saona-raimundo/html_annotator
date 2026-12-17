# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](http://keepachangelog.com/en/1.0.0/)
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Also, we try to adhere to the [Conventional Commits specification](https://www.conventionalcommits.org/en/v1.0.0/).

## [Unreleased]

- Fixed: the service worker kept the page of its author's site, which
  the app's page links to and which GitHub Pages serves from the same
  origin. It now keeps, and answers, only what lies under the app's own
  path. The offline check serves the app under a path of its own, as
  Pages does, beside a page its page links to.
- CI publishes to GitHub Pages only once every check has passed on a
  push to main: `checks.yml` calls `pages.yml` after its other jobs,
  where `pages.yml` ran on every push, failing checks or not. It still
  runs by hand, from the Actions tab, to publish main again.
- Comments and replies are written in Markdown: a new one is a
  `TextualBody` in `text/markdown` (RFC 7763), and one there already
  keeps its format, so a plain comment from another tool stays plain.
  `html_annotator::format` reads a body's format, and Markdown as this
  tool reads it: CommonMark with tables, strikethrough and formulas
  between dollars, through pulldown-cmark. The Markdown export writes a
  Markdown comment as it was written, but for its raw HTML, written as
  text, and a code fence it leaves open, closed, so that neither runs
  on into the rest of the export.
- The app shows comments and replies as they are written, in the sidebar,
  the popover and the threads: Markdown built into the page node by node,
  never through a string of HTML, with formulas as MathML through
  math-core. Raw HTML shows as text and a line break as typed; links go to
  the web and to mail only, in a new tab; an image is never loaded but
  linked to by its description; a formula that cannot be read shows as its
  TeX, the reason as its tip. Another tool's `text/html` comment is shown
  through allow-lists, and its texts with other purposes, a question or a
  tag, labelled with them. The replies an LLM writes, in Markdown, show
  their formulas. A new browser suite, `app/tests/written.rs`, runs with
  the others in `just test` and in CI.

## [0.1.0] - 2026-12-17

The first version: everything in the specification, its stretch goals,
what the first review asked for, and the features `TODO.md` planned next,
as they were built.

- The core crate (phase 1). Pure Rust, `#![forbid(unsafe_code)]`, five
  dependencies, tested natively:
  - The W3C Web Annotation model as serde types, which are also the file
    format. Every example annotation of the Recommendation, and its example
    collection, round-trips unchanged.
  - A text projection indexed by code point, with grapheme snapping and
    whitespace folding.
  - Selector creation: a `TextQuoteSelector` whose prefix and suffix start at
    32 code points and grow until the quote is unique, up to 256, and a
    `TextPositionSelector` beside it.
  - Anchoring in the specification's order: a `TimeState` that matches lets
    the position decide, then the quote with its context, then the quote with
    whitespace folded. Context agreement is tried exactly and then with
    whitespace folded before every occurrence is kept.
  - Export as an `AnnotationCollection`, and import of a single annotation, an
    array, a collection or a page, which reports what it cannot read rather
    than failing.
  - Merging by `id`, the later change winning.
  - RFC 6920 `ni:///sha-256;` IRIs for documents without a URL.
  - Span operations for atomic formulas: widening a span so that no formula
    is cut, and splitting one around them.
- The DOM layer (phase 2), `app/src/dom.rs`:
  - The projection read from the frame without recursion, with every
    formula's span, TeX and display mode.
  - Conversion between DOM ranges and projection spans, UTF-16 code units to
    code points and back.
  - The frame's selection, widened to whole formulas and grapheme clusters.
  - Highlights on two layers, annotations and focus. A formula a highlight
    touches is marked whole with an attribute instead, since browsers do not
    paint `::highlight()` on its stretchy operators.
  - Hit-testing a point to a character or a whole formula, and scrolling a
    span into view.
  - Listeners that come off with their document, and the canonical URL as
    `target.source` when the document declares an absolute one.
  - `app/tests/dom.rs`: 24 tests under wasm-bindgen-test, run in Chromium 152
    and Firefox 162, and a CI job for Firefox and Chrome.
- The interface (phase 3), `app/src/ui/`:
  - Open a file, drop one, or open the bundled sample (F1).
  - A menu after a selection, *Comment* and *Highlight*, and a comment
    editor; an empty comment saves a plain highlight (F2).
  - A popover over a highlight listing every annotation at that point, with
    edit and a delete that asks once more (F3).
  - A sidebar in document order, grouped under the nearest heading, with the
    quote, the comment, its creator and date, badges for ambiguous quotes
    and annotations made on another version, and an *Unanchored* group (F4).
  - Settings: the reader's name and IRI for `creator`, kept in this browser,
    and an opt-in for the page's scripts that reloads the document.
  - `app/tests/ui.rs`: the app mounted whole and driven as a reader would, in
    Firefox 162 and Chrome 159.
- The core gained `Outline` (headings and formulas, quotes written with
  formulas as TeX), `place` (annotations anchored and in reading order) and
  `date`.
- Import and export (phase 4):
  - `markdown::render` in the core: annotations under their nearest
    heading, quotes as blockquotes with formulas as TeX read from the
    document, comments with creator and date, the unanchored last with
    their `exact`. It reproduces the specification's example byte for byte.
  - In the app: export as `.jsonld` (F5) and Markdown, downloaded or copied
    (F6); import merged by id and anchored again, reporting what was new,
    updated or already there and what could not be read (F7).
  - Each document's annotations kept in this browser by its hash, restored
    when the same file is opened again; can be turned off, or forgotten for
    one document.
- Fixtures and CI (phase 5):
  - A corpus of three families under `tests/`, each rendering checked in
    Firefox and Chrome against an `expected.json` that states what the
    document means: `plain` (hand-written HTML for every projection rule,
    its whole projection derived from the HTML parsing rules), `quarto` (a
    report with inline and display math, characters outside the BMP, a
    combining mark, a family emoji, a repeated phrase) and `reanchor` (two
    versions of one document: shifted, suffix-edited, re-wrapped, removed
    and repeated quotes). `app/build.rs` finds them.
  - `tests/schemas.rs`: every file the core writes, annotations, collection
    and page, validated against the W3C's own conformance schemas, vendored.
    Every MUST holds and every optional feature the specification promises
    is there. The Recommendation's examples pass every MUST but three, which
    the suite predates.
  - The page of an export now describes its collection in `partOf`
    (`id`, `label`, `total`), as in the REC's example, rather than naming it
    by IRI: the conformance schemas require the object.
  - The export, import, export round trip on every fixture.
  - `pages.yml` publishes the app to GitHub Pages. Release builds are
    stripped by wasm-opt: 608 KB, and no more wasm-bindgen warning.
- Stretch goals (phase 6):
  - Fuzzy anchoring, the fourth step of the anchoring order: Sellers'
    approximate search over the whitespace-folded text, for quotes of ten
    code points or more, at most one edit in ten; the closest match only if
    nothing else is as close or its context decides, else unanchored. The
    interface marks such annotations *found approximately* and keeps
    anchorings between placings, so the search runs once per document. The
    `reanchor` fixture gained a typo fixed inside a quote.
  - *HTML with annotations*: the document written back with one
    `<script type="application/ld+json" id="html-annotator">` holding the
    collection (core: `embed`). Opening such a file takes the block out
    before hashing and showing it, so the document is byte for byte what was
    annotated, and merges what it carried with what this browser kept.
  - Pages that change themselves: with the page's scripts on, a
    `MutationObserver` watches the frame's text and structure, and once the
    changes stop for 150 ms the document is read again and every annotation
    anchored again. A menu, popover or comment being written follows its text
    to where it went; a comment whose text is gone is handed back in a
    notice rather than saved on whatever took its place.
  - KaTeX and MathJax, versions 3 and 4. A formula KaTeX or MathJax 3
    typeset is read from the MathML it carries for screen readers, hidden,
    as native MathML is, and not from what it draws for the eye, so that it
    is never quoted twice; MathJax 4, which carries none, from its glyphs.
    It is atomic as MathML is: a selection that starts or ends in what shows
    takes it whole, a click on it hits all of it, and a highlight colours
    the boxes that show it. Its TeX comes from KaTeX's annotation, from
    MathJax 4's `data-latex`, or from MathJax 3's own objects while the
    page's scripts run. TeX that no script typeset, in Pandoc's
    `<span class="math">` as Quarto leaves it, is a formula too, exported
    without its delimiters. Four fixture families: `tex`, `katex`,
    `mathjax3` and `mathjax4`.
  - *Open folder…*: a document with its files beside it, such as a Quarto
    report rendered without `embed-resources`. The frame gets a copy whose
    references to files of the folder, and its stylesheets' `url()` and
    `@import`, are `blob:` URLs of those files (core: `folder`); what was
    read from disk stays what is hashed, annotated and saved. A folder with
    several documents at its top asks which to open.
  - Offline: a service worker, `sw.js`, keeps the app once it has been
    opened online, going to the network first so that a deploy shows at
    once, and dropping old builds' files. `tests/offline.py` checks it over
    WebDriver against a release build (`just offline`, and CI in Firefox
    and Chrome).
- After the first review:
  - Fixed: a document opened again, or saved with its annotations and
    opened over itself, was never read again. Leptos kept the frame and,
    its `srcdoc` unchanged, the frame did not load: the sidebar stayed
    empty and selections offered nothing, while the old highlights still
    showed. Each document shown now gets a frame of its own.
  - Part of a formula can be quoted: a selection inside one native MathML
    formula takes that part of it, by whole tokens, where it took the whole
    formula; one that reaches into prose still takes formulas whole. The
    part is highlighted on the largest elements it covers, a click on a
    formula hits the element under it, and the Markdown export writes the
    part as TeX made from the formula's MathML (core: `mathml`), as it now
    also does a whole formula whose page carries no TeX: hand-written
    MathML, MathJax 3 saved after it ran.
  - The sidebar is resized by dragging its edge, or with the arrow keys,
    between 240 pixels and what leaves the document 320, and hidden or
    shown from the bar. Both are kept in this browser.
  - The interface tests let the app of the test before finish what it had
    scheduled before they clear what this browser keeps.
  - Where annotations overlap, their highlights show darker, in four
    shades: one, two, three, four or more annotations. The core counts them
    (`coverage`); prose is painted with one highlight per shade, and a
    formula's marks carry their shade, down to the largest MathML elements
    covered alike.
  - The bar ends in three icons, inline SVG in one style: a panel that
    hides or shows the sidebar, a gear for the settings (the page's
    scripts, what this browser keeps), and a person for who you are (name
    and identifier), which had shared one menu with the settings. A menu
    closes on a press outside it, the document included, when the focus
    leaves it, and on Escape.
  - The shades of overlapping annotations stand out more: yellow, amber,
    orange and deep orange, each step a contrast of 1.3 or more, where the
    first step was 1.17. What is in focus is rose rather than orange, which
    had looked like several annotations. And a space inside a shaded
    formula is shaded too: it was marked but drawn without height, which
    left a gap.
  - *Open…*, *Open folder…*, *Sample* and *Import…* are one menu under
    **+**, and *Export* a download icon beside it. *Files…* takes HTML
    documents and annotation files at once: a document opens, with any
    other files as its folder, several documents are asked between, and
    annotation files go into the document they came with, or alone into
    the one open. Files or a folder can be dropped anywhere, on the
    document too, where the app heard no drop before.
  - Colours: yellow, aqua, blue and pink, a square tetrad on the OKLCH
    colour wheel, or any hue, chosen under who you are, between your name
    and your identifier, and kept in this browser: your annotations are
    made in it. An annotation's own is changed in its editor, with its
    text, one step to undo. A colour is the Recommendation's styles (§4.4): the
    annotation's own embedded `CssStylesheet` and a `styleClass` on its
    target; yellow is no style, as before. How dark a colour shows still
    says how many annotations overlap, in every hue alike, by a contrast
    of 1.3 or more each step, and where colours overlap, the shortest
    annotation's shows. What is in focus is white on a dark band, since no
    hue is left that no annotation could have.
  - Undo and redo, as curved arrows between **+** and the download icon,
    and on Ctrl+Z and Ctrl+Shift+Z (⌘Z and ⇧⌘Z on a Mac, and Ctrl+Y): each
    comment, highlight, edit, deletion and import into the open document
    is a step, which keeps only the annotations it touched. Each document
    opened has a history of its own, and text fields keep their own undo.
    A comment saved unchanged is left as it was, its date included.
- Then the features `TODO.md` planned (F10 to F13), and what came with
  them:
  - `TODO.md`: the features to come, with a draft plan each.
  - Keyboard navigation and touch. The sidebar's entries are a list the
    keyboard moves through: one stop for Tab, ↑ and ↓, Home and End, each
    brought into view as it takes the focus; Enter edits and Delete deletes,
    the focus coming back to the list. `j` and `k` move to the next and
    previous annotation from the app or the document, and with the sidebar
    hidden open its popover; with text selected, `c` comments and `h`
    highlights. A selection made by touch, which no pointer is lifted to end,
    is offered the menu once it rests; an entry's *Edit* and *Delete* show
    where there is no hover; and controls are 44 pixels where the pointer is
    coarse.
  - Fixed: the welcome could not be scrolled, so on a phone, or zoomed in, its
    end could not be read; it now scrolls on its own where it does not fit,
    with less room around it on narrow screens.
  - The menu after a selection is two icons in a pill, a speech bubble to
    comment and a highlighter to highlight, each with a tip saying which,
    where it was two worded buttons.
  - Fixed: after a deploy, the service worker forgot the old build's script
    and WebAssembly only when trunk had named them by a hash of sixteen
    digits. Trunk writes it without leading zeros, so one build in sixteen has
    fewer, and its files were kept for good. The offline check now starts from
    such a build every time.
  - Comments on an element, and notes on the whole document. An element is
    picked as the browsers' developer tools pick one: from the bar or with
    `e`, the element under the pointer is outlined and named, ↑ and ↓ climb to
    its parent and back, a click or a tap takes it, Escape gives up; a drawing
    or a formula is taken whole. The comment targets it by a `CssSelector`
    (§4.2.2), its id or a path from the nearest ancestor with one, and shows
    as a margin round it in the comment's colour, which a click opens. It
    stands where the element's text begins, in the sidebar, labelled with what
    the element is, and in the exports, quoted by its text or else its
    selector. A note on the whole document, from the top of the sidebar, has a
    target with no selector and comes first, in the sidebar and in the
    Markdown. The core reads both kinds of target as such: `CssSelector` is
    typed, and `Annotation::about` says whether an annotation is on text, an
    element or the whole document.
  - The sample has a figure: section 3 plots the estimator's error against the
    sample size, an SVG image as Quarto embeds one, to try comments on an
    element with. Its source, `tests/quarto/source.qmd`, has the figure too,
    and the corpus's counts for it grew by the figure's caption.
  - Comments on a region of an image. While picking, a drag on an image, a
    drawing, a canvas or a video draws a rectangle, and takes that region of
    it; a click still takes the whole element, and the label says that a
    region can be drawn. The comment targets the image's `CssSelector` refined
    (§4.2.9) by a `FragmentSelector` that conforms to Media Fragments,
    `xywh=percent:x,y,w,h` (§4.2.1), in whole percents of what the image
    shows, so it holds however large the image is shown. It shows as a box
    over the region in the comment's colour, in focus when read; a click in it
    reads it. The sidebar lists it as a region of its image, and the Markdown
    export quotes it by the image's selector and where it lies. The core types
    `FragmentSelector` and `refinedBy`, reads a region as `About::Region`, and
    makes one with `SpecificResource::region`; a refinement it cannot follow
    leaves an annotation unanchored rather than on the whole element.
  - Replies. A comment, or a highlight, is replied to from its popover or its
    entry in the sidebar, in an editor that quotes what it answers; its
    replies are listed under it in both, in the order they were made, each
    edited and deleted as a comment is. Deleting a comment deletes its replies
    with it, in one step to undo, and its Delete button says how many once
    pressed. A reply is an annotation of its own, `replying` (§3.3.5) to the
    other by its IRI, as in the Vocabulary's example (§2.3.12), with a
    `TextualBody` whose purpose is `replying`: it travels in the same files
    and merges by id, so that a collaborator's replies join their threads.
    Threads are flat: a reply to a reply joins the thread its chain began
    from. A reply whose annotation is not here is listed under *Unanchored*.
    The W3C export and *Save with annotations* write each thread after its
    annotation, and the Markdown export lists the replies under it. The
    sidebar's heading and the Markdown export count the replies apart, *1
    annotation and 2 replies*. The core makes a reply with
    `Annotation::reply`, reads one as `About::Reply`, threads annotations with
    `threads` and `answers`, and `place` gives each placed annotation its
    `replies`.
  - An export for an LLM. *For an LLM (.md)* and *Copy for an LLM*, in the
    export menu, write the document and its comments as one text for a chat
    model: the document as Markdown, formulas as TeX between dollar signs,
    each passage commented on marked where it stands, `<mark id="q1">`; then
    the threads, each with its passage, its comments oldest first, and whether
    it awaits a reply; then the instructions, and a W3C reply to fill in for
    each open thread, its id, target, date and creator already written, the
    creator an agent of type `Software` (§3.3.2), its text a `TextualBody`
    whose `format` is `text/markdown` (§3.2.1). The model's answer, pasted
    into the app outside a text field, is imported as a file would be, in one
    step to undo, from the first code block it has. The instructions are in
    English, and are rewritten, in any language, in the settings behind the
    gear. On import, a reply under the id of another annotation, or to itself,
    is refused, a blank reply is left out, and a reply whose TeX lost its
    backslashes to JSON is pointed out. The reader now records the document's
    blocks for it: headings, lists, code with its language, tables, quotes,
    rules, breaks and images. The core writes the export with `llm::render`,
    reads an answer with `llm::unfence`, and spots damaged TeX with
    `llm::mangled`.
  - `tests/llm`: questions on the sample for a chat model, their export, and
    the answer Claude Haiku 4.5 gave, which `tests/schemas.rs` imports: each
    reply passes the W3C's MUSTs and joins the thread it answers. Its README
    says how to put the questions to a local model.
  - CI runs the Node 24 versions of GitHub's own actions, `checkout` v7,
    `upload-pages-artifact` v5 and `deploy-pages` v5: GitHub took Node 20 off
    its runners in September 2026.
  - The browser tests have two minutes for each suite, in CI and with
    `just test`, where wasm-bindgen's runner gave twenty seconds: the
    interface tests had come to take sixteen in Firefox.
  - Fixed: an interface test failed in Chrome under WebDriver, where a page is
    780 pixels wide: it dragged the sidebar to 500 pixels, more than such a
    window leaves it. It now drags halfway to the widest the window allows.
  - Fixed: the offline check made the WebAssembly's name from the
    script's, as trunk 0.21 names them, so with trunk 0.22, which names
    each by a hash of its own, it failed in CI. It now finds each by its
    own name, and on GitHub a failure of it shows on the run's summary.
  - Fixed: the documentation of `Colour::shades` linked two private
    constants, which docs.rs cannot show. CI now builds the documentation
    with rustdoc's warnings as errors.
- The phase 0 spike in `app/`, with its findings in `app/README.md`. The
  interface replaced it in phase 3.
- The first fixture family, `tests/quarto`, from phase 0.
- An escalation, `escalations/mathml-highlight`: neither Chromium nor Firefox
  styles stretchy MathML operators with `::highlight()`.

[Unreleased]: https://github.com/saona-raimundo/html_annotator/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/saona-raimundo/html_annotator/releases/tag/v0.1.0
