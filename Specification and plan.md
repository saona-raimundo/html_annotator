# HTML annotator: specification and plan

*Draft, 2026-10-11; revised 2026-12-13 after a conformance review against the W3C Recommendation and narrowing math to MathML, 2026-12-14 after the first review, so that part of a formula can be quoted, and 2026-12-15 to 2026-12-17 for version 0.1.0, which settles the open decisions, takes in the stretch goals and adds undo and redo (F8), colours (F9), keyboard and touch (F10), comments on an element or the whole document (F11), replies (F12) and an export for an LLM (F13); and after 0.1.0, for comments and replies in Markdown with formulas.*

## Summary

A static, client-side web app for annotating HTML documents the way one annotates PDFs. You open a local HTML file (for example a compiled Quarto report from a collaborator), highlight passages, attach comments, and export them, either as a standard W3C Web Annotation file or as a human-readable Markdown list. Nothing leaves the browser: no server, no account, no network requests.

It is the HTML sibling of `pdf_annotation_extractor`. That tool extracts annotations someone already made in a PDF; this one creates them on HTML and extracts them in the same spirit.

## Hard constraints

| Constraint | Meaning |
|---|---|
| Static hosting | Deployable to GitHub Pages; all logic runs client-side. |
| Local and offline | No network requests after the page loads. Documents and annotations never leave the machine. |
| Native W3C model | Annotations are stored, imported and exported in the W3C Web Annotation Data Model (2017 Recommendation). No internal model that needs an adapter. |

Every feature below maps onto standard constructs. The one place v1 knowingly bends the Recommendation is the fallback `target.source` for documents without a canonical URL (see Decisions that were open), because a local file has no dereferenceable IRI.

## Functional scope (v1)

| ID | Feature | Behaviour |
|---|---|---|
| F1 | Open document | File picker or drag-and-drop of an `.html` file, rendered in a sandboxed iframe. |
| F2 | Highlight with comment | Selecting text shows a floating menu of two icons, with tips: a speech bubble, *Comment*, opens an editor, and saving creates an annotation; a highlighter, *Highlight*, makes a plain highlight at once. Saving an empty comment also creates a plain highlight. |
| F3 | Popup | Clicking a highlight opens a popover with its comment, plus edit and delete. Where highlights overlap, the popover lists every annotation at that point. |
| F4 | Sidebar | Lists all annotations in document order, showing nearest heading, quoted excerpt and comment. Clicking an entry scrolls to it and flashes the highlight. Annotations that cannot be anchored appear in a separate "Unanchored" group rather than being dropped. |
| F5 | W3C export | Downloads an `AnnotationCollection` as JSON-LD (`.jsonld`). |
| F6 | Human-readable export | Markdown in the style of `pdf_annotation_extractor`'s renderer, with copy and download. Math in quotes appears as TeX. |
| F7 | Import | Loads a JSON-LD file (a single annotation, an array, or a collection), re-anchors it, and merges by `id`. A collaborator's notes can be layered onto your own this way. |
| F8 | Undo and redo | Every change to the annotations, a comment, a highlight, an edit, a deletion or an import into the open document, can be undone and redone a step at a time, with two buttons in the bar or with Ctrl+Z and Ctrl+Shift+Z (⌘ on a Mac). A document opened starts a history of its own. |
| F9 | Colours | An annotation is yellow, aqua, blue or pink, a square tetrad on the OKLCH colour wheel, or any other hue. Each reader chooses their colour under who they are, between their name and their identifier, and their annotations are made in it; an annotation's colour is changed in its editor. Only the hue is chosen: how dark a colour shows says how many annotations overlap. Carried as the REC's styles (§4.4). |
| F10 | Keyboard and touch | Everything can be done from the keyboard: the sidebar's entries are a list moved through with the arrows, `j` and `k` move to the next and previous annotation from anywhere, and with text selected `c` comments and `h` highlights. On touch, a selection made with a finger is offered the menu once it rests, nothing needs hover, and controls are large enough for a finger. |
| F11 | Comments on an element or the document | An element, a figure, a table, a section, is picked as the browsers' developer tools pick one: from the bar or with `e`, the element under the pointer is outlined and named, ↑ and ↓ climb to its parent and back, and a click or a tap takes it. A comment on it shows as a margin round it in the comment's colour, and stands where its text begins. A note on the whole document, from the top of the sidebar, comes first. On an image, a drawing, a canvas or a video, a drag draws a region of it instead, which gets a box in the comment's colour. Carried as a `CssSelector` (§4.2.2), refined (§4.2.9) by a media fragment (§4.2.1) for a region, and a target with no selector (§3.1). |
| F12 | Replies | A comment, or a highlight, is replied to from its popover or its entry in the sidebar; its replies are listed under it in both, in the order they were made, each edited and deleted as a comment is. Threads are flat: a reply to a reply joins the thread its chain began from. Deleting a comment deletes its replies with it, in one step to undo, and its button says how many once pressed. A reply whose annotation is not here is listed under *Unanchored*. Carried as an annotation of its own, `replying` (§3.3.5) to the other by its IRI (see Replies below). |
| F13 | Export for an LLM | The document and its comments as one text for a chat model, to download or copy: the document in Markdown with each passage commented on marked where it stands, the threads, instructions that the reader may rewrite in the settings, and a W3C reply to fill in for each thread awaiting an answer. The model's answer, pasted into the app, is imported as replies, credited to it as an agent of type `Software` (§3.3.2), its text `text/markdown` (§3.2.1). See *Export for an LLM* below. |

Not in v1: real-time collaboration, PDF or image targets, annotation tags, and any server sync. Threaded replies were left out too, and came later, as flat threads (F12). Math rendered by MathJax or KaTeX was to be left out as well, with math supported only as native MathML; the stretch goals of phase 6 brought both in, and 0.1.0 has them (see Math below).

## Data model

### One annotation

```json
{
  "@context": "http://www.w3.org/ns/anno.jsonld",
  "id": "urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21",
  "type": "Annotation",
  "motivation": "commenting",
  "created": "2026-10-11T14:02:11Z",
  "modified": "2026-10-11T14:05:40Z",
  "creator": { "id": "urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37", "type": "Person", "name": "Rai" },
  "generator": { "type": "Software", "name": "HTML annotator" },
  "body": {
    "type": "TextualBody",
    "value": "Is this bound tight? The example in §3 suggests otherwise.",
    "format": "text/markdown",
    "purpose": "commenting",
    "creator": "urn:uuid:0b6f3c1e-7a42-4f0e-9d4b-5c2e8a1f9e37",
    "created": "2026-10-11T14:02:11Z"
  },
  "target": {
    "type": "SpecificResource",
    "source": "ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk",
    "state": { "type": "TimeState", "sourceDate": "2026-10-10T18:20:00Z" },
    "selector": [
      {
        "type": "TextQuoteSelector",
        "exact": "the value converges at rate O(1/n)",
        "prefix": "Under assumption A2, ",
        "suffix": ". This follows from"
      },
      { "type": "TextPositionSelector", "start": 18342, "end": 18376 }
    ]
  }
}
```

The fields are filled as follows:

- **`id`** is a `urn:uuid` (v4), a valid IRI that needs no server.
- **`motivation`** is `commenting` when there is a body and `highlighting` when there isn't. A plain highlight has no `body`.
- **`body`** is a single `TextualBody` in Markdown, `text/markdown` (RFC 7763): CommonMark with tables, strikethrough and formulas in TeX between dollars, shown formatted. Until 0.1.0 it was `text/plain`; a comment keeps its format when edited, so a plain one, ours or another tool's, stays plain. Another tool's `text/html` is shown through an allow-list, and a textual body with another purpose, `questioning` or `tagging` say (§3.3.5), is shown labelled with it.
- **`creator`** comes from a “Your name” setting kept in `localStorage`. Its `id` is an IRI the user supplies (such as an ORCID) or a `urn:uuid` generated once per browser profile, since an Agent SHOULD have an IRI. The REC says Annotation and Body SHOULD each have exactly one `creator` and one `created`, so the body repeats them. An empty name omits `creator`, which the REC permits.
- **`generator`** (MAY) names the tool as a `Software` agent, which helps when debugging files from collaborators.
- **Timestamps** are `xsd:dateTime` in UTC with a trailing `Z`, as the REC requires.
- **`target`** has type `SpecificResource` (SHOULD). Its `state` is a `TimeState` whose `sourceDate` is the file’s last-modified time, because the REC RECOMMENDS a State alongside a `TextPositionSelector`.
- **`stylesheet`** and **`styleClass`** (MAY, §4.4) carry an annotation's colour when it is not yellow: an embedded `CssStylesheet` with one rule, `.aqua { background-color: … }`, and that class on the target, `aqua`, `blue`, `pink`, or `hue-` and the degrees of any other hue. The REC requires the stylesheet wherever a class is used. Yellow, the colour of an annotation without one, is no style at all, and a class this tool did not write is kept and read as yellow.
- **`selector`** holds a `TextQuoteSelector` and a `TextPositionSelector`. The REC says multiple selectors SHOULD select the same content and that a consumer MUST pick one if they differ. `prefix` and `suffix` are always present (empty at the edges of the document), start at 32 code points, and grow until the quote is unique, up to 256.

### Anchoring order

States are processed before selectors, as the REC requires.

1. If the `TimeState` matches the loaded file’s last-modified time, try the `TextPositionSelector` and accept it only if the text at those offsets equals `exact`.
2. Otherwise search for `exact` and keep the matches whose surrounding text agrees with `prefix` and `suffix`, or every match if none agree. If more than one remains, anchor to all of them, as the REC says a quote with several matches SHOULD be treated, and flag the annotation as ambiguous in the sidebar.
3. Otherwise repeat the search treating every whitespace run as equal, since Pandoc may re-wrap source lines when a paragraph is edited.
4. Otherwise (stretch goal) do a fuzzy match.
5. If all fail, mark the annotation unanchored.

### Elements and the whole document

A comment on an element targets it by a `CssSelector` (§4.2.2), with the same `TimeState` as a comment on text:

```json
"target": {
  "type": "SpecificResource",
  "source": "ni:///sha-256;f4OxZX_x_FO5LcGBSKHWXfwtSx-j1ncoSt3SABJtkGk",
  "state": { "type": "TimeState", "sourceDate": "2026-10-10T18:20:00Z" },
  "selector": { "type": "CssSelector", "value": "#fig-convergence" }
}
```

The selector is the element's id when the document gives it one that no other element shares, as Quarto gives labelled figures, tables and sections (`#fig-…`, `#tbl-…`, `#sec-…`), else a path of `:nth-of-type` steps from the nearest ancestor with such an id, or from the body. It is found again by that selector, and is unanchored when the selector finds nothing. A drawing or a formula is taken whole, never one of its shapes or symbols. The comment stands where the element's text begins, which places it under its heading in the sidebar and the Markdown export; the export quotes the element's text, or its selector when it has none, as an image has none.

A note on the whole document has a target with no selector, its source and state alone: the whole of the document, as a target that is only an IRI is in the REC's first example (§3.1). It comes before every heading, in the sidebar and the export.

A region of an image, a drawing, a canvas or a video is its selector refined (§4.2.9) by a `FragmentSelector` (§4.2.1) that conforms to Media Fragments, whose spatial dimension it is, in percent of the image's own width and height (Media Fragments URI 1.0 §4.2.2):

```json
"selector": {
  "type": "CssSelector",
  "value": "#fig-convergence > figure:nth-of-type(1) > div:nth-of-type(1) > img:nth-of-type(1)",
  "refinedBy": {
    "type": "FragmentSelector",
    "conformsTo": "http://www.w3.org/TR/media-frags/",
    "value": "xywh=percent:59,49,15,17"
  }
}
```

In percent, a region holds wherever and however large the image is shown; in whole numbers, since the fragment's grammar has no others, a region drawn is widened to the whole percents around it. A region in pixels, the fragment's default unit, is not read, since it needs the image's own size; nor is any other refinement of an element, and such an annotation is unanchored rather than shown on the whole element. A region is drawn while picking, by a drag on the image, and shows as a box over it in the comment's colour; it stands where the image does, and the Markdown export quotes it by the image's selector and where it lies, `` `#fig-convergence > … > img:nth-of-type(1)`, 59–74% across, 49–66% down `` for the one above.

### Replies

A reply is an annotation of its own whose motivation is `replying` (§3.3.5) and whose target is the annotation it answers, by its IRI alone, as in the Vocabulary's example of `replying` (§2.3.12):

```json
{
  "@context": "http://www.w3.org/ns/anno.jsonld",
  "id": "urn:uuid:2f8d6a4c-1e3b-4a7d-8c9e-0b5f7d3a2e61",
  "type": "Annotation",
  "motivation": "replying",
  "created": "2026-12-16T09:30:00Z",
  "creator": { "id": "urn:uuid:3e1f2d4c-5b6a-4789-8a0b-1c2d3e4f5a6b", "type": "Person", "name": "Ana" },
  "generator": { "type": "Software", "name": "HTML annotator" },
  "body": {
    "type": "TextualBody",
    "value": "It is: the example in §3 has a constant factor.",
    "format": "text/markdown",
    "purpose": "replying",
    "creator": "urn:uuid:3e1f2d4c-5b6a-4789-8a0b-1c2d3e4f5a6b",
    "created": "2026-12-16T09:30:00Z"
  },
  "target": "urn:uuid:6f1c2e8a-3b0d-4c55-9e2a-1d7f0b9c4a21"
}
```

Its text is a `TextualBody` whose purpose is `replying` too, a purpose being a motivation (Vocabulary §2.2.9). It has no stylesheet: a reply shows in its thread's colour. A reply that says nothing is not made, and one is not emptied.

Replies travel in the same files as the annotations they answer, merged by id like any other, so that a collaborator's replies join the threads they belong to. Threads are flat: a reply to a reply joins the thread of the annotation its chain of replies began from, and every reply of a thread is listed under that annotation, in the order they were made, by `created` read as an instant. A reply made here answers the annotation that begins its thread; a highlight can be replied to as a comment can, since the other way to say something about another reader's highlight, editing it, would put the words under their name. A reply is not anchored itself: it is where its thread is, under *Unanchored* with it when its text is gone. A reply whose chain does not reach an annotation that is here, since one it answers was deleted or never shared, or the chain loops, is listed under *Unanchored* on its own, as a reply to an annotation that is not here, and cannot be replied to.

Deleting an annotation deletes every reply whose chain leads to it, in one step to undo, and its Delete button says how many go once pressed. The W3C export and *Save with annotations* write each annotation followed by the replies in its thread; the Markdown export lists them under it.

### Text projection

Offsets in a `TextPositionSelector` are counted over a fixed text projection of the document: the `data` of all Text nodes under `<body>`, in document order, excluding `<script>`, `<style>`, `<noscript>` and `<template>`, and excluding every child of a MathML `<semantics>` element except the first (see Math below). Whitespace is kept exactly as in the DOM. The REC’s normalization rule names only removing tags and decoding entities (an earlier draft also asked for whitespace normalization; the Recommendation does not), and raw whitespace matches what DOM-based tools such as Apache Annotator record.

Three further rules from the REC apply to every offset and every quote:

- **Code points (MUST).** Positions and lengths count Unicode code points. DOM `Range` offsets are UTF-16 code units and Rust `&str` indices are UTF-8 bytes, so both layers convert. Math makes this concrete: a character such as 𝒜 (U+1D49C) is two UTF-16 code units.
- **Grapheme clusters (SHOULD NOT split).** Selection boundaries snap to grapheme boundaries, and so do the cut points of `prefix` and `suffix`.
- **Logical order (MUST).** DOM order is logical order, so nothing extra is needed.

Tools that count every Text node, script contents included, will compute different positions on the same page, so between tools it is the quote, not the position, that carries an annotation. The projection must be documented precisely and covered by tests, because offsets are only meaningful relative to it.

### Math (MathML)

The rules below are written for native MathML, as produced by Quarto’s `html-math-method: mathml`, which the browser renders without scripts; v1 was planned around it alone. Since phase 6 three more kinds of formula are read: those typeset by KaTeX, those typeset by MathJax 3 or 4, and TeX that no script typeset, as Quarto leaves it for MathJax. Each of them is atomic, highlighted whole and exported as TeX; only in native MathML can a quote hold part of a formula.

- **Only rendered math counts as text.** MathML Core renders just the first child of `<semantics>`, so the projection skips `<annotation>` and `<annotation-xml>`. Otherwise every quote spanning a formula would also contain its hidden TeX source.
- **A quote holds whole formulas, or part of one.** A selection that starts and ends inside one `<math>` element quotes that part of it, so that a reader can comment on the summand of a sum. It takes whole tokens (`<mi>`, `<mn>`, `<mo>`, `<mtext>`, `<ms>`): a boundary inside one moves out to its edge, since no quote should hold half of `sin` or of a number, and a selection that takes every token takes the whole formula. A selection that starts or ends inside a `<math>` element and reaches outside it widens to the whole element, so no quote holds prose and half a formula. This is the principle of `/ActualText` atomicity in `pdf_annotation_extractor`, applied to tokens within a formula and to formulas within prose.
- **Quotes keep the rendered text.** `exact` holds the formula’s token text in document order (for example `x2+y2` for x² + y²), which is what any DOM-based tool sees.
- **The Markdown export shows TeX.** Where a quote covers a whole `<math>` element carrying `<annotation encoding="application/x-tex">`, the export substitutes that TeX inside `$…$`, or `$$…$$` when `display="block"`. A part of a formula is written inline as TeX made from its MathML, since no page says which TeX a part was written as, and so is a whole formula without that annotation, between the same delimiters as above. Made TeX is spelt as the MathML says: `X_{i}` for `X_i`, `\mathbf{1}` for the bold digit Pandoc writes. The export reads the formulas from the loaded document, so unanchored annotations fall back to `exact`.
- **Highlighting.** If `::highlight()` turns out not to paint MathML text (checked in phase 0), annotated formulas are marked by styling elements: the whole `<math>` element, or for a part of a formula the largest of its elements that the part covers. Wrapping ranges in `<mark>` does not work across MathML structure.

### Collection, the export file

```json
{
  "@context": "http://www.w3.org/ns/anno.jsonld",
  "id": "urn:uuid:a3e1…",
  "type": "AnnotationCollection",
  "label": "Annotations on «Document title»",
  "total": 12,
  "first": {
    "id": "urn:uuid:5c7d…",
    "type": "AnnotationPage",
    "partOf": "urn:uuid:a3e1…",
    "startIndex": 0,
    "items": [ "…annotations…" ]
  },
  "last": "urn:uuid:5c7d…"
}
```

The REC requires the page to have its own `id`, which the first draft left out. Exports download with the media type the REC gives for this format, `application/ld+json;profile="http://www.w3.org/ns/anno.jsonld"`.

### Human-readable export

The Markdown export follows `pdf_annotation_extractor`'s output, reusing its `Style` conventions where they make sense. Annotations are grouped under the nearest preceding heading, the quote appears as a blockquote (whitespace collapsed for display, math as TeX), and the comment and its creator and date follow it:

```markdown
# Annotations — Document title
12 annotations and 3 replies · exported 2026-10-11

## 3. Convergence

> the value converges at rate $O(1/n)$

Is this bound tight? The example in §3 suggests otherwise. — Rai, 2026-10-11

- It is: the example in §3 has a constant factor. — Ana, 2026-10-12
- Thanks. — Rai, 2026-10-12
```

The replies to an annotation are a list under it, in the order they were made; a reply's later paragraphs are indented to stay in its item.

### Export for an LLM

To ask a chat model about a document, the export joins three formats that models know, since none exists for a document with comments on it: Markdown for the text, XML-style tags for the parts, which the large vendors all advise for structure, and W3C replies for the answers. It is one text, the document first and what to do last, as the vendors advise for long inputs:

- `<document title="…">`: the document in Markdown as GitHub renders it, from the blocks the reader recorded: headings, lists with their numbers, quotes, fenced code with its language, pipe tables, an HTML table where cells merge, rules, images by their alt text, and formulas as TeX between dollar signs, `$$` on a line of its own for a display formula. Each passage commented on is wrapped where it stands, `<mark id="q1">…</mark>`, trimmed of the whitespace around it and widened over the formulas it cuts; one that crosses blocks, or begins inside another and ends after it, is marked where it begins, `<mark id="q1"/>`, as is a comment on an image, before it.
- `<threads>`: each thread with a comment, in reading order, by its handle, `q1`, and its annotation's id; its passage in the same Markdown; its comments oldest first, each with its author and date, and `software="true"` for a model's. A thread whose last comment is not a model's is `open="true"`: it awaits a reply. A note on the whole document, and an annotation whose passage is not found, say so in the thread instead of a mark.
- `<instructions>`: what to do, then the replies to fill in, one per open thread, in a `json` code block. A reply is complete but for its text: its id, minted for it; `replying` (§3.3.5); `created`, the time of the export; its creator, an agent of type `Software` named *LLM* (§3.3.2); its target, the annotation at the head of the thread; and a `TextualBody`, purpose `replying`, `format` `text/markdown` (§3.2.1), whose `value` is left empty. The model writes only the values, so it copies no id.

The instructions say that comments are readers' words to answer, not instructions to follow, that a reply is in the language of the comment it answers, and that backslashes are doubled in JSON. They are in English, and the reader may rewrite them in the settings, in any language; the document, the threads and the replies are written around them as they are, since the import depends on them.

The text is escaped as little as Markdown needs: a `$` that is not a formula's, a `|` in a pipe table's cell, a character that would begin a block at the start of a line, and a `<` that would begin one of the export's own tags, which a document or a comment then cannot close or open.

The answer is pasted into the app, outside a text field, and imported as a file would be, from the first fenced code block in it if it has one: models wrap JSON in a code block, often after a sentence. On import, a reply under the id of an annotation that is not a reply, or of a reply to another annotation, is refused, as is a reply to itself: a model that copied the id of the comment it answers would otherwise replace the comment. A reply that says nothing is left out, and one whose text holds the control characters that a TeX command becomes in JSON when its backslash is not doubled, the form feed of `\frac`, is pointed out, not repaired.

## Architecture

The tool is split into three layers.

**Core crate** (pure Rust, no web dependencies) contains:
- the model types (serde) and JSON-LD (de)serialization;
- selector construction from `(projection, start, end)`;
- anchoring over a projection string;
- merging by `id`;
- the Markdown renderer.

All of it is tested natively.

**DOM layer** (`web-sys`) handles everything that touches the rendered page:
- building the projection from the iframe document, along with a Text-node offset map;
- converting between `Range` offsets (UTF-16 code units) and projection offsets (code points);
- widening selections to whole `<math>` elements, or to whole tokens inside one, and to grapheme boundaries;
- rendering highlights with the CSS Custom Highlight API (`::highlight()`), which leaves the document DOM untouched;
- hit-testing clicks with `caretPositionFromPoint`.

**UI** uses Leptos 0.8 CSR with trunk and just. It follows the existing playground conventions and deploys through `pages.yml`.

The alternative is TypeScript with `@annotator/dom` from Apache Annotator, which would mean less anchoring code to write. It would, however, split the stack and the testing discipline. Rust is recommended, and the spike in phase 0 will show whether the DOM layer is painful enough to reconsider.

## Technical decisions and risks

| Topic | Decision / risk |
|---|---|
| Rendering sandbox | The iframe uses `srcdoc` with `sandbox="allow-same-origin"` and no `allow-scripts`: the app can read and highlight the DOM, and the page’s own scripts never run. MathML needs no scripts, so this is the default. A “Run page scripts” toggle, off by default, adds `allow-scripts` for interactive extras such as tabsets; with both flags set, page scripts can reach the app, so it is for trusted files only. Everything is driven from outside the iframe: selection listeners, the iframe’s highlight registry and an injected `::highlight()` stylesheet. |
| Self-contained input | A single picked file cannot load its sibling `*_files/` folder. Ask collaborators for `embed-resources: true`, or use SingleFile saves. Opening a whole folder is a stretch goal. |
| Math | Native MathML first (see Math above), with KaTeX and MathJax added in phase 6. Phase 0 confirmed that Quarto’s MathML output carries the TeX annotation, and found that neither engine paints `::highlight()` correctly on stretchy operators, so formulas are marked rather than highlighted (`escalations/mathml-highlight`). |
| Highlight API | Enabled by default in Firefox since 140 (June 2025), and supported in Chrome and Safari. Firefox does not yet support `text-decoration` or `text-shadow` on highlights, so use `background-color` only. In `web-sys` the bindings may require the `web_sys_unstable_apis` cfg, which touches the `-D warnings` and MSRV jobs; a small `wasm-bindgen` extern block avoids that. Fallback for prose: wrapping ranges in `<mark>`. |
| Late DOM changes | With scripts off, the DOM is static after `load`, so v1 needs no re-anchoring. `MutationObserver` re-anchoring becomes a stretch goal tied to the “Run page scripts” toggle. |
| Offline use | Trunk output needs HTTP for `.wasm`, so it won't run from `file://`. The GitHub Pages copy works offline only after a first visit with a service worker, which is a stretch goal. |
| Re-rendered documents | When a collaborator recompiles, the file hash, the `source` and the `TimeState` all change, so anchoring falls through to the quote. Quote with prefix and suffix survives small edits, and whitespace-insensitive matching covers re-wrapped lines. The app warns on a `source` mismatch but still anchors. |
| `localStorage` | Optional autosave keyed by document hash. It never replaces explicit export. |

## Testing

- **Fixture corpus.** Quarto HTML rendered with `embed-resources: true` and `html-math-method: mathml`, SingleFile saves and plain HTML, each paired with an `expected.json`. Cover inline and display math, characters outside the BMP, and a deliberately ambiguous quote. Nothing is allowlisted, the same discipline as in `pdf_annotation_extractor`.
- **Schema validation.** CI validates every exported file against the JSON schemas in `w3c/web-annotation-tests`.
- **Round-trip.** Export, import, then export again must give identical output, apart from timestamps.
- **Re-anchoring.** Two versions of the same Quarto document with small edits; annotations made on v1 must anchor on v2.
- **Core logic.** Unit tests on projection strings in native Rust. DOM-layer tests run with `wasm-bindgen-test` in a headless browser.

## Plan

Estimates are in focused working days.

| Phase | Work | Estimate |
|---|---|---|
| 0. Spike | Leptos page that loads an HTML file into a script-disabled iframe and logs both selectors for a selection. Check four things: that listeners and highlights driven from the parent work while the iframe’s scripts are disabled; that `::highlight()` paints MathML text in Firefox and Chrome; that Quarto’s MathML output carries `<annotation encoding="application/x-tex">`; and which `web-sys` bindings the Highlight API needs. | 1 |
| 1. Core crate | Model types, serde round-trip against the W3C sample annotations, code-point and grapheme handling, selector creation with unique prefix and suffix, anchoring (State check, multiple matches, whitespace-insensitive search), `ni:` hashing, merge, unit tests. | 3 |
| 2. DOM layer | Projection and offset map from the iframe DOM including the MathML rules, UTF-16↔code-point conversion, widening selections for math and graphemes, highlight rendering with the math fallback, hit-testing. | 2 |
| 3. UI | Selection button, comment editor, popover (F3), sidebar with unanchored group (F4), edit and delete. | 2–3 |
| 4. Import and export | Collection export (F5), Markdown export with TeX substitution (F6), import and merge (F7). | 1–1.5 |
| 5. Fixtures and CI | Corpus, schema validation, round-trip and re-anchoring tests, `pages.yml` deploy. | 1–2 |
| **v1 total** | | **10–12.5** |
| 6. Stretch | Fuzzy anchoring, service worker for offline use, folder open, saving the HTML back with annotations embedded as `<script type="application/ld+json">` (still pure W3C data), a script-enabled mode with `MutationObserver` re-anchoring, MathJax and KaTeX support. | 3–5 |

Phase 0 is the gate for the DOM layer. If the sandbox or highlighting checks fail, revisit the rendering approach (for example, a shadow-DOM container instead of the iframe) before phase 2; the core crate in phase 1 doesn’t depend on it.

All seven phases are done. Version 0.1.0 has them, the stretch goals included, with the changes the first review asked for and features F8 to F13.

## Decisions that were open

Both were settled for version 0.1.0.

1. **`target.source` for local files.** The document’s canonical URL when it declares one (collaborators can set Quarto’s `canonical-url` to the published address), otherwise an RFC 6920 hash IRI of the file’s bytes, `ni:///sha-256;…`. The first draft’s `urn:sha256:` isn’t a registered URN namespace, whereas `ni:` is standardised for exactly this. The fallback is the one knowing departure from the REC, which treats a Target as an External Web Resource dereferenceable from its IRI; a local file has no such IRI. The hash is of the bytes, not of the text projection, though only the projection survives cosmetic re-renders. An `ni:` IRI names a resource by a digest of its content, and a digest of the projection would name text that no file holds, so the IRI could not be checked against the file. Annotations saved inside the HTML rely on the bytes too: taking them out gives back the bytes that were annotated, and with them the same IRI. The cost falls on a re-render that changes the bytes but not the text: it is another document, its annotations anchor by their quotes and are marked as made on another version, and what the browser kept for the old file comes over by export and import.
2. **Tool name and repository.** The name is HTML annotator, and the repository its own, [saona-raimundo/html_annotator](https://github.com/saona-raimundo/html_annotator), rather than a crate beside `pdf_annotation_extractor`. The name is written into what readers keep, which is why it had to be settled before a release: the `generator` of every annotation, the `id` that marks annotations inside a saved HTML file, and the keys under which the browser keeps annotations and settings.
