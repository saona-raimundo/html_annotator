# HTML annotator app

Open a local HTML file, highlight passages, attach comments, export them. The
document never leaves the browser: it is rendered in a sandboxed iframe whose
own scripts do not run, and everything else happens in WebAssembly on this
page.

- **Open** with **+** in the bar: *Files…* takes HTML documents and
  annotation files, several at once; *Folder…* a document with its figures
  and styles beside it; *Sample* the bundled example. Or drop any of them,
  a folder too, anywhere on the page (F1).
- **Select** text: a small menu offers two icons, a speech bubble to
  comment, which opens an editor, and a highlighter for a plain highlight;
  their tips say which. An empty comment saves a plain highlight too (F2).
- **Write in Markdown**, with formulas in TeX between dollars, `$…$` in a
  line and `$$…$$` displayed: comments and replies are shown formatted,
  their formulas as formulas. Another tool's comments in HTML are shown
  too, safely, and their tags and questions labelled as such.
- **Click** a highlight: a popover lists every annotation at that point, each
  with *Edit*, which changes its comment and its colour, and *Delete*.
  Delete asks once more before it deletes (F3). Where annotations overlap,
  the highlight is darker.
- **The sidebar** lists every annotation in document order under its
  nearest heading, with the quote and the comment. Clicking one brings it
  into view and puts it in focus; an annotation whose text is gone is listed
  under *Unanchored* rather than dropped (F4). Drag its edge to make it
  wider or narrower, and hide or show it with the panel icon in the bar.
- **Export**, behind the download icon, the annotations as a W3C
  `AnnotationCollection` (`.jsonld`, F5) or as Markdown, with formulas as
  TeX, to download or copy (F6).
- **Add annotations**, a collaborator's `.jsonld` file say, the same ways:
  with the document, or into the one open. They are merged with yours by
  id, anchored again, and what could not be read is reported (F7).
- **Undo and redo** with the curved arrows between **+** and the download
  icon, or with Ctrl+Z and Ctrl+Shift+Z (⌘Z and ⇧⌘Z on a Mac; Ctrl+Y
  redoes too): every comment, highlight, edit, deletion and import into the
  open document, a step at a time (F8).
- **The keyboard** (F10): in the sidebar, ↑ and ↓, Home and End move from
  one annotation to the next and bring each into view, Enter edits it and
  Delete deletes it; `j` and `k`, anywhere outside a text field, move to
  the next and previous; with text selected, by Shift and the arrows say,
  `c` comments on it and `h` highlights it.
- **Touch** (F10): a selection made with a finger is offered the menu once
  it rests; an entry's *Edit* and *Delete* show without hovering; and
  controls are large enough for a finger, 44 pixels.
- **Save the HTML with its annotations** inside, as JSON-LD: one file to
  send. Opening it brings them back.
- **Kept in this browser**: each document's annotations are remembered by
  the hash of the file, and come back when the same file is opened again.
  It can be turned off, or forgotten for one document, in the settings.
- **Who you are**, behind the person at the right of the bar: your name,
  which becomes the annotations' `creator`; your colour, yellow, aqua, blue
  or pink or any hue with the slider, which they are made in (F9); and an
  optional IRI such as an ORCID iD.
- **Settings**, behind the gear: whether the page's scripts may run (off by
  default; for trusted files only), and whether this browser remembers the
  annotations, or forgets a document's.

The findings of phase 0 are at the end.

## Development

```sh
just setup      # once: wasm32 target, trunk, leptosfmt, wasm-bindgen-test-runner
just serve      # http://localhost:8080, reloads on change
just check      # fmt and clippy, on the wasm target
just test       # the browser tests, headless in Firefox and Chrome
just test-here  # the same, served at http://127.0.0.1:8000 for any browser
just offline    # the service worker, against a release build, in Firefox
just build      # release bundle into ../docs, as CI will publish it
```

- Framework: [leptos](https://leptos.dev/) (client-side rendering)
- Bundler: [trunk](https://trunkrs.dev/)
- Runner: [just](https://github.com/casey/just)

### Folders

- `src/dom.rs`: the DOM layer of the specification, everything that touches
  the rendered document. It reads the projection with its Text-node map and
  formulas, converts between DOM ranges and projection spans (UTF-16 code
  units and code points), reads the selection widened as quotes are (whole
  formulas or whole tokens of one, and grapheme clusters), paints
  highlights, hit-tests points and scrolls. A library (`src/lib.rs`) so its
  tests can link it.
- `src/ui/`: the interface, in Leptos. `mod.rs` holds the state: the W3C
  annotations themselves, and what is derived from them through the core's
  `place`. `overlays.rs` is the menu, the popover and the editor;
  `sidebar.rs` the list; `files.rs` export, import and what this browser
  keeps; `incoming.rs` what comes in, files picked or dropped and dropped
  folders; `settings.rs` the bar's two menus, who you are and the
  settings; `icons.rs` the bar's icons; `written.rs` comments and replies
  as they are written, Markdown with formulas, HTML or plain text.
- `src/main.rs`: starts the interface.
- `tests/dom.rs`: the DOM layer in a real browser, under wasm-bindgen-test.
- `tests/ui.rs`: the interface, mounted whole and driven as a reader would:
  a file through the file input, a selection in the frame, the app's own
  buttons.
- `tests/fixtures.rs`: the corpus of `../tests`, every rendering against its
  `expected.json`; `build.rs` lists it.
- `tests/written.rs`: comments as they are written, rendered in a real
  browser: Markdown, formulas, and HTML through the allow-lists.
- `assets/`: the stylesheet.
- `../docs`: build output, git-ignored.

### Testing in browsers

`tests/dom.rs`, `tests/ui.rs`, `tests/fixtures.rs` and `tests/written.rs` run in a browser, through `wasm-bindgen-test-runner`, which
`.cargo/config.toml` names as the runner for the wasm target. It has to be
the version of wasm-bindgen in `Cargo.lock`, which `just setup` installs.
`just test` needs `geckodriver` and `chromedriver` on the PATH. Without them,
`just test-here` serves the tests at a local address; opening it in any
browser runs them and shows the result. During development they ran headless
in Firefox 162 through geckodriver, and in Chrome 159 by loading that address
with `--headless --dump-dom`; CI runs them headless in Firefox and Chrome.

`tests/offline.py` checks the service worker against a release build, over
WebDriver and with nothing but Python's standard library: `just offline`
builds and runs it in Firefox. It opens the app online, stops serving it
and opens it again, then serves the same build under new names, as the next
deploy would be, and checks that the old build is forgotten. The browser
pane of the Claude desktop app refuses to fetch a service worker's script,
so it cannot be checked there.

## The DOM layer's decisions

- **Formulas are marked, not highlighted.** Browsers do not paint
  `::highlight()` on stretchy MathML operators (phase 0, below), so a formula
  that a highlight touches gets an attribute (`data-html-annotator`, and
  `data-html-annotator-focus` for the focus layer), and the highlight ranges
  skip it. A formula covered whole is marked on its element, and the style
  goes on its children, not on `<math>`, whose block box for display math is
  as wide as the page. Checked in Chromium and Firefox: one box around the
  formula, operators included. A part of one is marked on the largest of its
  elements the part covers, `<msub>` rather than its base and script, so
  that the part is a few boxes of colour, not one per glyph.
- **Where annotations overlap, they show darker.** A word annotated inside
  an annotated paragraph would otherwise not show, since one highlight paints
  the union of its ranges. The core's `coverage` counts the annotations over
  each stretch, and each count has its shade: a translucent stroke of the
  annotation's colour for one, and for two, three, and four or more the
  same hue darker, as highlighter strokes are where they cross. Each step
  is a contrast of 1.3 or more, by WCAG's measure, to be seen at a glance:
  the first shades had 1.17 between one annotation and two, and an overlap
  was easy to miss. Where annotations of different colours overlap, the
  stretch is in the colour of the shortest, so that a word annotated
  inside an annotated paragraph shows in its own, whichever was made
  first (`coverage_with`). Each shade is a highlight of its own, so that the shades never stack
  on the browser's terms, and a formula's mark carries its shade as its
  value; inside native MathML the largest elements covered alike are
  marked. A space takes the shade it stands inside, leaving no gap: MathML
  lays a space out without height, so it casts its shade as a band the
  height of a line, clipped to its width, which changes nothing of the
  layout, as padding would in Chrome. What is in focus is white on a dark
  band, in no hue, since an annotation may be in any: in focus it is taken
  neither for another colour nor for several annotations, and its own
  colour tints the band. Its rules come last in the stylesheet, so that
  they win on a formula marked both ways.
- **A colour is a hue, carried as the REC's styles.** The Data Model has
  styles (§4.4): an annotation's own `stylesheet`, an embedded
  `CssStylesheet`, and a `styleClass` on its target naming a rule of it,
  which the W3C's conformance suite checks. So a colour is that and
  nothing of the tool's own, `.aqua { background-color: … }` and
  `"styleClass": "aqua"`, or `hue-217` for another hue, and a tool that
  renders styles shows it. Yellow, the colour of the first highlights, is
  no style at all, so that yellow annotations are written as they were.
  Only the hue is the reader's: lightness, chroma and opacity show how
  many annotations overlap (`html_annotator::colour`). The four named are
  a square tetrad, a quarter turn apart from yellow on the OKLCH wheel,
  which is perceptually even: as far apart as four hues can be. A hue
  too pale to show at yellow's lightness, as blue and pink are, starts
  darker, and every hue steps by the same contrast, checked for all 360 in
  the core's tests. The colour is chosen under who you are, between your
  name and your identifier, and kept in this browser as they are: an
  annotation is made in its maker's colour, as it is made under their
  name, and keeps both when they change. An annotation's colour is changed
  in its editor, with its text, on *Save*, one step to undo; *Cancel*
  forgets what was picked. The menu after a selection offers no colour,
  since what it makes is in its maker's, nor does the editor of a new
  comment; the popover shows what was made.
- **A selection inside one MathML formula quotes that part of it.** The
  specification made formulas atomic until the first review, when a reader
  wanted to comment on the summand of a display formula alone. It now says
  that a selection that starts and ends inside one native MathML formula
  keeps its extent, by whole tokens (`<mi>`, `<mn>`, `<mo>`, `<mtext>`,
  `<ms>`): never half of `sin`. A selection that reaches into the prose around still takes each
  formula whole, so that a quote holds whole formulas or a part of one,
  never prose and half a formula. KaTeX, MathJax and TeX that no script
  typeset stay atomic: what shows of the first two has no text of the
  projection's to select a part of, and parts of TeX source rarely mean
  anything.
- **Selections widen in projection space.** The selection becomes a span,
  which is widened by the core's `Outline::widen` (whole formulas, or whole
  tokens inside one) and then to grapheme clusters. Both are pure span
  operations in the core, tested natively.
- **Hit-testing measures both neighbours of the caret.**
  `caretPositionFromPoint` returns the gap nearest the point, even in a
  margin, so the characters on either side are measured and the point must
  fall in one of their boxes. A point on a MathML formula hits the
  innermost of its elements there, so that a click on a highlighted part
  finds the annotation on it; on KaTeX or MathJax, all of the formula.
- **Nothing from the frame is cast with `dyn_into`.** Its nodes come from the
  frame's own `Element` and `Text`, and `instanceof` against the app's fails
  for every one of them. Nodes are told apart by `node_type()`.
- **`<noscript>` text is shown but cannot be annotated.** The frame displays
  it, since scripts are off, but the projection excludes it as the
  specification says. With scripts on it is one raw Text node no tool counts,
  and excluding it keeps offsets the same either way.
- **KaTeX and MathJax are read from the MathML they hide.** Both write a
  formula twice. KaTeX writes MathML with its TeX for screen readers,
  clipped out of sight, and HTML for the eye. MathJax 3 writes assistive
  MathML, hidden likewise, and glyphs that CSS draws, with no text at all.
  The projection reads the MathML, as for native MathML, so that a quote
  holds a formula once, in the same characters whichever library drew it.
  Three things then go by what shows:
  - A selection boundary in what shows maps to the formula's edge. The
    hidden MathML lies before KaTeX's HTML and after MathJax's glyphs, so
    the plain mapping would drop the formula from a selection that starts
    or ends inside it.
  - Hit-testing asks which formula holds the element under the point.
  - Rects and the highlight use the boxes that show it (`Formula::boxes`
    and `STYLE`, with the same selectors).

  MathJax 4 carries no MathML, and its glyphs are text now: they are read
  in the order it lays them out, an accent before its base. Its TeX is in
  `data-latex`. MathJax 3 writes no TeX into the page and keeps it in
  `MathJax.startup.document.math`, documented API, which the DOM layer
  reads while the page's scripts run. So the Markdown export writes the
  page's TeX whichever library drew the formula, except for a page saved
  after MathJax 3 ran: there it writes TeX made from the assistive MathML.
- **TeX that no script typeset is a formula too.** Quarto leaves TeX in
  Pandoc's `<span class="math">` for MathJax or KaTeX to typeset in the
  browser. With the page's scripts off, as by default, the reader sees the
  TeX. It is projected as it is, delimiters and all, and is atomic; the
  export writes it without the delimiters.
- **What a formula reads as depends on whether the page's scripts ran.**
  The same Quarto document reads `\(O(1/n)\)` with them off and `O(1/n)`
  once MathJax typeset it. An annotation made one way finds its quote the
  other way only where fuzzy matching bridges the difference, which a
  short quote's TeX delimiters are too much for.
- **No `<mark>` fallback for browsers without the Highlight API.** The
  specification lists one, but every target browser has the API, and
  wrapping ranges in elements would split the Text nodes the projection is
  mapped to. Such a browser gets an error message instead.

- **An element is found again by a CSS selector made of its id, or a path
  from the nearest id.** `dom::css_path` gives `#id` when that id is the
  element's alone and needs no escaping, as Quarto's `#fig-…` and
  `#tbl-…`; else `tag:nth-of-type(n)` steps from the nearest ancestor with
  one, or from the body. An id survives edits around the element, and a
  path from a near id survives edits elsewhere; a path from the root
  would not. `dom::find` gives the element back, or nothing, the selector
  being invalid included.
- **An element commented on gets a margin: an `outline`, outside its box**,
  so the layout does not move, in the first shade of the comment's colour,
  darker with each further comment on it, and in the focus's colour while
  it is in focus. It is marked by an attribute whose value names its
  colour and count, `hue184-1`, with one rule per pair, as the
  highlights' are; no style of the page's own is changed.

- **The reader records the document's blocks**, for the export for an LLM:
  headings, lists with their start, items, quotes, code with its language,
  tables, rows, cells, rules, breaks and images, each a span of the
  projection with its depth, so that the Markdown is written from the very
  text the annotations are anchored in. Other block elements, `p`, `div`,
  `section`, `figure` and their kind, are divisions, which part paragraphs.
  A code block's language is its `language-` class or, as Pandoc writes
  it, its first class that is not one of Pandoc's own (`sourceCode`,
  `code-with-copy`, …). A cell's
  spans are its `colSpan` and `rowSpan` properties, which apply the table's
  rules, `colspan="0"` being one column, and need no class of the frame's
  realm. An image's source is left out when it is a `data:` URL, the image
  itself, which no model reads as text.

- **A region is in percent of what the image shows**: its box within its
  border and padding (`dom::content_rect`), which is what a media fragment
  is in percent of. A region drawn is widened to the whole percents around
  it (`Region::around`), the only numbers the fragment's grammar has.

### It is its own workspace

`app/Cargo.toml` carries an empty `[workspace]` table, as the playground of
pdf_annotation_extractor does. Folded into the parent instead, the root
`Cargo.lock` would gain leptos and wasm-bindgen, `cargo clippy --all-targets`
at the root would lint the interface, and the MSRV job would start measuring
the app's floor rather than the core's.

## The interface's decisions

- **The annotations are the state.** The interface holds the W3C
  annotations exactly as they will be exported; the sidebar, the popover
  and the highlights are derived from them through the core's `place`, so
  nothing on screen can disagree with the file.
- **The menu offers *Highlight* beside *Comment*, as two icons.** The
  specification asks for a *Comment* button whose empty comment saves a
  highlight; the second button saves that step. They are a speech bubble
  with three dots and a highlighter over its line, in a pill under the
  selection, as chat and reading apps show them: small enough to leave
  the text around readable. A tip says what each does, and the same word
  names it for assistive technology.
- **An element is picked as the browsers' developer tools pick one**
  (Ctrl+Shift+C in Firefox's, Ctrl+Shift+C in Chrome's): the element
  under the pointer is outlined, dashed, with its tag and id or first class
  above it; ↑ climbs to the parent and ↓ comes back; a click takes it, and
  Escape, or the button again, gives up. While picking, a press selects no
  text and a click follows no link. A tap takes what is under it, which
  is how it works on touch, where nothing hovers. A drawing or a formula
  is taken whole: a reader means the plot, not one of its lines.
- **What a comment on an element quotes is its text**, as the sidebar and
  the export show it, where an annotation on text quotes its words: a
  figure its caption, a table its cells. An element without text, an
  image, is quoted by its selector in the export, and the sidebar labels
  every such entry with what the element is, `figure #fig-plot`.
- **A note on the whole document is under the count, at the top of the
  sidebar**, the place it is listed in, first.
- **A thread's replies are under its annotation**, in the popover and in
  the sidebar alike, indented by a rule in the thread's colour. Each has
  its Edit and Delete at the end of its byline, rather than a row of its
  own; the annotation's Reply is with its Edit and Delete, after the
  replies. In the sidebar an entry shows its own buttons on hover and a
  reply its own, and the keyboard, in the entry, all of them: what is
  hidden cannot take the focus.
- **A reply is written in the comment editor**, which quotes what it
  answers, the comment or else what the highlight is on, and has no
  colour (a reply is in its thread's) and no Save while it says nothing.
  Saving closes it, as saving a comment does.
- **Deleting a comment deletes its thread**, in one step to undo. The
  Delete button, once pressed, says what will go, *Delete with its 2
  replies*, rather than *Confirm delete*.
- **A region is drawn while picking**, by a drag on an image, a drawing, a
  canvas or a video: a click takes the whole element, and a press that
  moves more than four pixels draws instead, so that a tap's wobble is
  still a tap. The image keeps the pointer until it is lifted, even past
  the frame's edge; a finger draws rather than scrolls, and the pointer
  does not drag the image away (`touch-action` and `-webkit-user-drag`
  while picking). The click that ends a drawing is cancelled, so that a
  link round the image is not followed.
- **The regions commented on are boxes over the frame, drawn by the app**,
  since nothing in CSS outlines part of an image. They are clipped to the
  frame, follow its scrolling, and let the pointer through: the frame
  hit-tests its own clicks, a region before the image it is of. A box is
  in the deepest shade of the comment's colour, over a light fill of its
  first, with a white ring for dark images; in focus, in the focus's
  dark.
- **Delete asks once more, and can be undone.** The second press is the
  confirmation, and *Undo* brings back a deletion regretted later.
- **A click elsewhere closes the menu and the popover, not the editor**,
  which holds a draft. *Cancel* or Escape closes it.
- **Ids are minted from `crypto.getRandomValues`**, not
  `crypto.randomUUID`, which browsers only offer on secure origins: served
  over plain HTTP from another machine, the app could otherwise make no
  annotation.
- **One + for what comes in, one icon for what goes out.** *Open…*, *Open
  folder…*, *Sample* and *Import…* were four buttons for one act, bringing
  something in. They are one menu under **+**, beside the document's name,
  with *Export* behind a download icon next to it and the arrows of undo
  and redo between the two; the app's own controls are at the other end. The browser's file dialog picks files or a folder,
  never both, so **+** has *Files…* and *Folder…*. Files are each taken for
  what they are: one HTML document opens; with other files, or other
  documents, they open as a folder of those files, so that a figure picked
  beside its report shows and several documents are asked between; and
  annotation files are added to the document they came with, once it is
  shown, or, alone, to the one open, or else a notice asks for it. A drop
  anywhere does the same, on the app or on the document, whose frame hears
  its own drops; a dropped folder is read whole through the file system's
  entries, which give no `webkitRelativePath`. A drop that carries no
  files, text into the editor say, is left alone.
- **The bar ends in three icons, one question each.** Until the first
  review, the reader's name was the label of a button that also opened
  every setting, and a labelled button toggled the sidebar: who you are and
  how the app works were mixed in one menu. Now each has its own icon, as
  editors have them: a panel for the sidebar, filled while it shows; a gear
  for how the app treats documents, its scripts and what this browser
  keeps; and a person for who you are, name, colour and identifier, its
  tooltip saying the name. The icons are inline SVG in one style
  (`icons.rs`): 20 units square, outlined in the text's colour, rounded at
  the ends. Each control is named for assistive technology by its label,
  not its picture.
- **Undo and redo walk the reader's changes, a document at a time.** Each
  change to the annotations is a step: a comment, a highlight, a change to
  a comment, a deletion, and an import into the open document, however many
  files it takes. A step keeps only the annotations it touched, before and
  after, each with its place in the list, so a long history of small
  changes costs little: undoing puts the before back where it was, and
  redoing the after. A comment saved as it was is no change, and keeps its
  date. Opening a document starts its history afresh, from what it came
  with, kept in this browser, carried in the file or chosen beside it; the
  settings and the sidebar are not part of it. The keys are the editors',
  Ctrl+Z and Ctrl+Shift+Z, ⌘ on a Mac, and Ctrl+Y; they work in the
  document as in the app, but not in a field with text, which has an undo
  of its own. What showed an annotation that an undo takes away closes, as
  after a deletion, and a comment being written on it is handed back in a
  notice. The buttons' tips say what they would undo or redo.
- **The sidebar is the keyboard's list.** Its entries are one stop for
  Tab, the current one's, and take the arrows, Home and End among
  themselves, as a list box does; an entry that takes the focus, however,
  becomes the current annotation and is brought into view, as a click
  does. Enter edits, and closing the editor gives the focus back to the
  entry; Delete asks once more, as the button does, and the entry that
  takes its place takes the focus. `j` and `k`, as mail and feed readers
  have them, reach the list from anywhere, the document included: they
  work outside text fields and with no Ctrl, Alt or ⌘, which are other
  shortcuts'. With the sidebar hidden, they open each annotation's popover
  instead, which takes the focus, and Escape closes. With text selected,
  `c` and `h` are the menu's two buttons.
- **A selection is offered the menu once it rests.** Lifting the mouse or a
  key says a selection is done, but touch handles move it without any
  event reaching the page but `selectionchange`; so a selection that has
  not changed for 400 ms is offered the menu too, and the menu of one
  that is gone is taken back. A pointer still down is still selecting,
  and lifting it decides; an open editor holds a draft and is left alone.
- **Touch is the same app, sized for a finger.** Where the device has no
  hover (`hover: none`), what hover shows shows anyway, an entry's *Edit*
  and *Delete*; where the pointer is coarse, controls are 44 pixels, as
  touch guidelines ask. The test runner cannot emulate either media
  feature, so the tests check the rules are there, and they were seen at
  work in Firefox made to report a coarse pointer and no hover
  (`ui.primaryPointerCapabilities`).
- **A menu closes when the reader goes elsewhere**: on a press anywhere
  outside it, in the bar, the sidebar or the document, when the focus moves
  out of it, and on Escape. A press in the document is heard in the frame,
  since the app's own window never hears it: a name typed in the menu is
  kept, and the menu put away, by clicking back in the text.
- **An ORCID iD typed bare becomes `https://orcid.org/…`**, and anything
  else must parse as an absolute IRI; otherwise the id made for this browser
  is used, and the settings say so.
- **Exports come in reading order**, as the sidebar lists them, so that two
  exports of the same document diff along the document. Each export mints
  fresh ids for its collection and its page.
- **What this browser keeps is keyed by the hash of the file**, as the
  specification says, not by its canonical URL: a recompiled report is
  another file, whose annotations come over by export and import, where
  re-anchoring is visible. Kept on by default, since a closed tab should not
  cost an afternoon's comments; it never stands in for an export.
- **Import says what it did**: how many annotations were new, updated or
  already there, and up to three of the items it could not read, by their
  place in the file.
- **Anchorings are kept between placings.** The sidebar places every
  annotation again whenever one changes, and an annotation that cannot be
  found costs an approximate search over the whole document; its anchoring
  is kept until the document or its target changes.
- **Every document shown gets a frame of its own.** With one frame for all,
  Leptos updated it in place and left `srcdoc` alone when it had not
  changed, so a document opened twice, or saved with its annotations and
  opened over itself (the same text once the block is out), never loaded
  again: nothing read it, the sidebar stayed empty, and selections offered
  nothing, while the old highlights still showed. The frame is now keyed by
  a number each showing takes, which also makes a change of sandbox a fresh
  frame rather than a navigation of the old one.
- **The sidebar's width is the reader's, within limits.** Its edge is a
  separator to drag, or to move with the arrow keys, between 240 pixels and
  what leaves the document 320; the stylesheet holds the same limits when
  the window narrows, and below 720 pixels the sidebar goes under the
  document at full width. The panel icon in the bar hides it and shows it
  again, its tooltip counting the annotations while it is hidden. Both are
  kept in this browser, as the settings are. While the edge is dragged the pointer is captured and
  the frame ignores it, which would otherwise take the moves over it.
- **A folder's document is shown as a copy, and annotated as itself.**
  A frame cannot reach the files beside a document on disk, so the copy it
  shows names them by `blob:` URLs. Every element attribute that loads a
  file is rewritten, `srcset` included, as are `url()` and `@import` in
  `<style>`, in `style` attributes, and in the stylesheets themselves,
  recursively. A canonical `<link>` is left alone, since it names the
  document. The copy is made by DOMParser and serialized again with its
  doctype as it was, so its Text nodes, and its projection, are the
  original's. What was read from disk stays what is hashed, kept and saved.
  What the copy cannot give: a script's own requests for files at run time,
  such as module imports, and links to the folder's other documents.
- **Offline by a service worker that goes to the network first.** Online,
  every request of the app's origin goes to the network, as without a
  worker, so a deploy or a rebuild shows at once, and the worker keeps
  every good response. Offline, the kept copy answers. The shell (the page,
  its script, WebAssembly and stylesheet) is kept on install, read from the
  page, since trunk names the script and WebAssembly by their hash and the
  first visit's own requests come before the worker controls the page.
  Each fresh page drops the script and WebAssembly of builds it no longer
  loads. Other origins pass untouched and are never kept, and so do other
  paths of the app's own origin, which on GitHub Pages every other site of
  its owner shares. Documents never pass through at all: they arrive by
  `srcdoc` and `blob:` URLs.
- **A model's answer is pasted, not opened.** It comes back as text in a
  chat, so Ctrl+V outside a text field, in the app or in the document,
  imports it as a file would be, in one step to undo, from the first fenced
  code block in it. With no document open, the app says to open one first.
  A paste in a text field is the field's.
- **Comments and replies are Markdown, built into the page node by node.**
  A new one is `text/markdown`, and is shown formatted in the sidebar, the
  popover and the replies, as the core reads Markdown: CommonMark with
  tables, strikethrough and formulas in TeX between dollars. The editor
  stays a plain text field, which shows what was typed. Nothing goes
  through a string of HTML: each event of the parser becomes the element
  it means, made by the app. Raw HTML in a comment shows as text; a line
  break shows as typed, as in a chat; a heading is a line in bold, so that
  the page's own headings stay the page's. Links go only to `http`,
  `https` and `mailto` addresses, and open in a new tab, telling it
  nothing of the app; an image is never loaded, but linked to by its
  description. Formulas become MathML Core through math-core, which
  browsers lay out themselves; one it cannot read shows as its TeX, the
  reason as its tip.
- **What is written in HTML passes through allow-lists.** math-core's
  MathML, and another tool's `text/html` body, are read by DOMParser into
  a document of their own, which runs no script and loads nothing, and
  only the elements and attributes the lists name are copied out of it:
  no handlers, ids, classes or `style` on HTML, no link but to the web or
  to mail, scripts, styles, frames and the like dropped whole, and what
  else is unknown giving its text. On MathML, `style` keeps the alignment,
  padding, lines and colour math-core writes for tables and `\color`,
  with no parenthesis, and so no `url()`. A plain comment, another
  tool's or a `bodyValue`, keeps its lines as typed, and stays plain when
  edited. A text with another purpose than a comment, a tag or a
  question, is shown labelled with it. The texts are put in by a Leptos
  directive, which runs again when Leptos rebuilds an entry in place: it
  replaces what was there.
- **Only the instructions for an LLM are the reader's to rewrite.** The
  document, the threads and the replies to fill in are written around them
  as they are, since the import depends on them. The default, in English,
  is not kept in the browser, so that a better one reaches whoever never
  changed it; *Restore the default instructions* empties the field.
- **Turning page scripts on reloads the document.** A sandbox only applies
  from the frame's next navigation, and Leptos updates the frame in place, so
  the change sets the sandbox and then the frame's `srcdoc` again.
- **A page that changes itself is read again once it is quiet.** With its
  scripts on, a `MutationObserver` on `<body>` watches text and structure,
  not attributes, so that painting (which marks formulas with attributes)
  does not set it off; 150 ms after the last change the projection is read
  again and every annotation anchored again. What floats over the page
  follows its text by quote and context, the nearest occurrence where that
  leaves several; with scripts off nothing can change the page, and nothing
  watches it.

## Phase 0 findings

Checked on 2026-12-13 in Chromium 152 (the browser pane of the Claude desktop
app, by hand), and headless in Chrome 159 and Firefox 162. Firefox was driven
through Marionette, including a real pointer drag through its input pipeline.
The gate is passed: nothing found calls for a different rendering approach,
and the Rust DOM layer was not painful enough to reconsider TypeScript.

| Check | Result |
|---|---|
| 1. Listeners and highlights driven from the parent while the iframe's scripts are disabled | **Works** in all three. `selectionchange` and `pointerup` registered on the iframe document from the app fire for a real drag. The page's own scripts never run (Quarto's Bootstrap never defines `window.bootstrap`), and ranges registered in the iframe's `CSS.highlights` paint. |
| 2. `::highlight()` paints MathML text | **Partly.** Identifiers, numbers and most operators take the highlight in both engines. Stretchy and large operators do not: Chromium leaves them unpainted, Firefox paints them in the selection colour. A browser bug, reproduced without the app in [`escalations/mathml-highlight`](../escalations/mathml-highlight/). The specification's fallback applies in phase 2: style the whole `<math>` element, and keep MathML out of the highlight ranges. A shadow-DOM container would hit the same painting code, so this is no reason to leave the iframe. |
| 3. Quarto's MathML carries `<annotation encoding="application/x-tex">` | **Yes**, for 16 of 16 formulas in `tests/quarto`, rendered by Quarto 1.8.27. Display math has `display="block"`. Its TeX starts and ends with a newline, which the Markdown export will trim. |
| 4. Which `web-sys` bindings the Highlight API needs | **None usable as they are.** `Highlight` and `HighlightRegistry` exist only behind `--cfg=web_sys_unstable_apis`, and `web_sys::css::highlights()` is the app's own registry, not the iframe's. A small `wasm_bindgen` extern block in `dom.rs` reaches the iframe's `CSS.highlights` and constructs `Highlight` with the iframe's constructor, with no unstable cfg. `caretPositionFromPoint`, for hit-testing, is stable in `web-sys` (feature `CaretPosition`). |

Further findings:

- **The projection agrees across engines.** The same selections give the same
  code-point offsets in Chromium and Firefox: 1466 code points from 231 Text
  nodes for the Quarto sample.
- **"Every child of `<semantics>` except the first" means the first element.**
  Pretty-printed MathML puts a whitespace Text node first, and taken literally
  the rule would keep that and drop the formula.
- **A grapheme cluster can span elements.** Pandoc writes `\hat{p}` as
  `<mover><mi>p</mi><mo accent="true">̂</mo></mover>`: U+0302 alone in its own
  element. Snapping to graphemes over the projection rather than per Text node
  handles it.
- **Selections widen as designed.** A selection ending inside `O(1/n)` takes
  the whole formula, and one across a display formula takes all of it. The
  quote of the first is the specification's own example, "the value converges
  at rate O(1/n)". Since the first review, one inside a formula takes that
  part of it instead.
- **Two snags in the Rust DOM layer, both small.** Methods cannot be added to
  `web_sys::Window` (orphan rule), so the iframe's window is viewed through a
  local extern type. And objects from the iframe's realm fail `instanceof`,
  which `dyn_into` relies on, so they are cast with `unchecked_into` after a
  `typeof` check.
- **Quarto's self-contained output is mostly head.** The sample is 1.2 MB, of
  which 24 KB is `<body>`; nine scripts and three style sheets are inlined,
  which is what the projection's exclusions are for.
