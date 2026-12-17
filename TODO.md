# To do

The features to come, in the order they are to be built, each with a
draft plan. As [CLAUDE.md](CLAUDE.md) asks, each is checked against the W3C
specifications before it is designed, and comes with tests that fail
without it. Section numbers are the
[Web Annotation Data Model](https://www.w3.org/TR/annotation-model/)'s.

## 1. Keyboard navigation and touch

**Done**, as planned below (see the Changelog). One thing differs: Escape
on a popover opened by `j` or `k` gives the focus back to nothing in
particular, since the popover was opened from no control.

The interface only: nothing changes in what is written, so the W3C model
is not concerned.

- **The sidebar as a list to move through.** Its entries take the focus in
  turn: ↑ and ↓, Home and End, move from one to the next and bring each
  into view in the document, as a click does; Enter edits it; Delete
  deletes it, asking once more. Tab reaches its buttons.
- **The next and previous annotation from anywhere**: `j` and `k`, in the
  app or in the document, outside text fields, as in mail and feed
  readers. They move through the sidebar's entries, or, with the sidebar
  hidden, open each one's popover.
- **Annotating from the keyboard.** Text selected by keys (Shift and the
  arrows, with caret browsing, F7) shows the menu as a selection by the
  mouse does; with text selected, `c` comments on it and `h` highlights it.
- **Focus that follows.** An overlay opened from the keyboard takes the
  focus, and Escape gives it back where it was.
- **A selection made by touch.** Its handles move without any pointer
  event reaching the page, so the menu waits for the selection to rest
  (`selectionchange`) rather than for a pointer to be lifted.
- **No hover needed.** What shows on hover, an entry's *Edit* and
  *Delete*, shows where the device has no hover.
- **Targets for a finger**: 44 pixels where the pointer is coarse.
- Tests: each key, the focus moving and coming back, a selection with no
  pointer event showing the menu; the media rules checked in Chrome's
  touch emulation by hand, since the test runner cannot emulate them.

## 2. Comments on an element: the document, an element, a figure's region

**Done**, as planned below (see the Changelog). What differs from the
plan:

- One selector, a `CssSelector`: it finds the element by id or by path
  alone, and a second selector would only have to agree with it.
- ↑ climbs to the parent and ↓ comes back down the way it climbed; there
  is no going down to a child not climbed from.
- A drawing (`svg`) or a formula is taken whole, never one of its shapes or
  symbols, which a reader rarely means and a path into would be fragile.
- On touch, the bar's button starts picking, and a tap takes the element
  under it.
- A region is drawn while picking, by a drag on the image rather than
  after picking it: a click takes the whole image, a drag a region of it.
  It is also drawn on a drawing, a canvas or a video. There is no keyboard
  way to draw one.
- A region is in whole percents, the only numbers the media fragment's
  grammar has: one drawn is widened to the whole percents around it. One
  in pixels, from another tool, is not read: it needs the image's own
  size. A refinement this tool cannot follow leaves the annotation
  unanchored, rather than shown on the whole element.
- The Markdown export quotes a region by its image's selector and where it
  lies, `` `#fig-1 img`, 10–40% across, 20–60% down ``, rather than by the
  image's alternative text, which the core does not read.
- The W3C's conformance suite cannot see a refinement: its `refinedBy`
  detection refers to its definition by a key with a space, `"$ref "`, and
  that definition sets `required` beside a `$ref`, which draft 4 ignores.
  `tests/schemas.rs` checks the refinement against the suite's definitions
  of the parts instead.

**W3C: yes.** A target with no selector is the whole document (§3.1, the
Recommendation's first example). An element is selected by a
`CssSelector` (§4.2.2), an `XPathSelector` (§4.2.3), or its id as a
`FragmentSelector` (§4.2.1), several at once for the same element. A
region of a figure is the element's selector refined (§4.2.9) by a media
fragment, `xywh=percent:…` (§4.2.1).

- **Picking an element**, as the browsers' *Pick an element*
  (Ctrl+Shift+C in Firefox's developer tools): while picking, the element
  under the pointer is outlined, with its tag and id; a click takes it,
  Escape gives up. The arrows could climb to the parent or go down to a
  child. Started from the bar, or a key.
- **Where it stands**: at the beginning of the element, which places it in
  reading order, under its heading, in the sidebar and the Markdown
  export alike.
- **How it shows**: a margin round the element in the comment's colour,
  outside its box (`outline` or `box-shadow`), so the layout does not
  move; a click on it opens the popover. Elements inside one another nest
  their margins.
- **Finding it again**: by id first, which Quarto gives labelled figures,
  tables and sections (`#fig-…`, `#tbl-…`), then by a CSS path of
  `:nth-of-type` steps from the nearest ancestor with an id; unanchored
  when neither finds it.
- **A note on the whole document**, from the top of the sidebar, listed
  first there and in the export.
- **A region of a figure**: once an image is picked, a rectangle dragged on
  it.
- Core: element selectors and `refinedBy` typed in the model (they land in
  `Other` today), a target's kind (document, element, text), and placing
  by an offset the interface gives. DOM layer: the picker, a selector for
  an element, anchoring one, the margins, hit-testing them. Schema tests
  for each kind of target.
- Settled: on touch, where there is no pointer to hover with, the bar's
  button starts picking and a tap takes the element under it.
- The region of a figure: a rectangle dragged on an image; the target the
  image's `CssSelector` refined (`refinedBy`, §4.2.9) by a
  `FragmentSelector` conforming to the media fragments specification,
  `xywh=percent:x,y,w,h` (§4.2.1; Media Fragments URI 1.0 §4.2.2), so the
  region survives the image being shown at another size. The core types
  `refinedBy`; the margin becomes a box over the region.

## 3. Replies

**Done**, as planned below (see the Changelog). What was settled on the
way:

- A highlight can be replied to, as a comment can: the other way to say
  something about another reader's highlight, editing it, would put the
  words under their name.
- A reply's text is a `TextualBody` whose purpose is `replying`, as the
  annotation's motivation is; a purpose is a motivation (Vocabulary
  §2.2.9). A reply has no colour of its own, cannot be saved empty, and
  is not emptied.
- A reply made here answers the annotation that begins its thread. One
  that answers a reply, from another tool, joins the thread its chain
  began from; deleting an annotation deletes every reply whose chain leads
  to it, and the Delete button, once pressed, says how many go with it.
- A reply whose chain does not reach an annotation that is here, deleted,
  never shared, or in a loop, is listed under *Unanchored*, and cannot be
  replied to: the reply would be as lost.
- The W3C export and *Save with annotations* write each annotation and
  then the replies in its thread.
- Not done: a reply to a particular reply in the interface (threads are
  flat), and a reply to something other than an annotation, which the
  motivation allows ("a previous statement, either an Annotation or
  another resource"); one that names this document is listed as lost.

**W3C: yes.** A reply is an annotation with the motivation `replying`
(§3.3.5) whose target is the annotation it answers, by its id, as in the
Vocabulary's example of `replying` (§2.3.12); it travels in the same
files, and import merges replies from several people by id.

Decided:

- one flat thread per comment, in time order: a reply to a reply joins the
  thread of the comment it began from;
- deleting a comment deletes its whole thread, one step to undo;
- in the Markdown export, replies are indented under their comment.

- Core: making a reply; threads from the annotations (each reply under the
  comment it ends at, by `created`); placing leaves replies to their
  comment rather than anchoring them; the Markdown export. A schema test
  for a reply.
- Interface: the popover and the sidebar show each thread; *Reply* opens
  an editor; a reply is edited and deleted as a comment is; a reply whose
  comment is gone is listed under *Unanchored*.
- Open: whether a highlight with no comment can be replied to. (Yes,
  above.)

## 4. An export for an LLM

**Done**, as planned below (see the Changelog and the specification's
*Export for an LLM*). What was settled on the way:

- What to do comes last, after the document and the threads, with no line
  before the document: the vendors advise the question after a long input.
  It is in English, and the reader may rewrite it in the settings behind
  the gear, in any language; only it, since the import depends on the
  rest.
- The model copies no id: each reply to fill in has its id, target, date
  and creator written, and the model writes its `value` alone. Handles,
  `q1`, tie a mark to its thread.
- A comment on an image is marked before the image, not at its caption.
- A thread awaits a reply when its last comment is not a model's; the
  reader does not choose which yet.
- The answer is read from its first fenced code block, whatever its
  language, or whole when it has none.
- The guard refuses a reply under the id of an annotation that is no
  reply, or of a reply to another annotation, and a reply to itself; it
  leaves out a blank reply; it points out control characters, and does not
  repair them.
- The Markdown is escaped as little as it needs: a `$`, a `|` in a pipe
  table's cell, a block's marker at the start of a line, and a `<` that
  would begin one of the export's tags.

Not done, to come once tried with real models:

- answers from a small local model, kept as fixtures: `tests/llm` holds
  questions on the sample, their export, and one answer so far, Claude
  Haiku 4.5's, which a test imports;
- a JSON Schema beside the export, for engines that enforce one;
- cuts for small models, by section or by thread;
- replies only under ids an export minted: the guard refuses what would
  replace an annotation, the harm seen, but takes a reply under an id of
  the model's own;
- the model's name, *LLM* for every model;
- the reader's choice of the threads to answer;
- answers as tagged blocks, `<answer thread="q1">`, if the template proves
  fragile.

To ask an LLM about a document: its text and its annotations in one file
that an LLM can read whole, and the LLM's answers brought back as replies.

Tried in December 2026, on the sample with a question on it: an LLM's
answer, written as a W3C reply, imports today and joins the question's
thread, credited to the LLM. The way there is what is missing:

- *HTML with annotations* is the report as it came: 1.2 MB for the sample,
  of which about 1,800 characters are text, the rest scripts, styles and
  embedded images, hundreds of thousands of tokens. The annotations are
  its last 0.2%, in a script block, which a chat that cuts a long file
  drops first, and one that turns HTML into text may drop altogether.
- The Markdown export has the comments but neither the document nor the
  ids a reply must name; the W3C export has the ids but not the document.
- An answer comes back as text in a chat, and the app imports only files.
- A reply that took the id of the annotation it answers replaced that
  annotation on import (*1 updated*); Undo brought it back.

**W3C: yes**, nothing new. The answer is a reply (`replying`, §3.3.5) to
the annotation, by its id. The LLM is its creator, an agent of type
`Software`, which the Recommendation describes as including a machine
learning system that creates annotations (§3.3.2), and which the app reads
and shows already. Its text is a `TextualBody` whose `format` is
`text/markdown` (§3.2.1, §3.2.4), shown as typed until *formatted comments*
below. The export is not annotation data, any more than the Markdown
export is: the annotations themselves stay W3C.

**The format**, from research in December 2026: no standard exists for a
document with its comments, so the export joins three that do. The text is
Markdown as GitHub renders it, the de facto form in which a page reaches an
LLM: CommonMark with pipe tables, formulas as TeX between dollar signs,
fenced code, and HTML for a table whose cells merge. XML-style tags, which
Anthropic, OpenAI, Google and Mistral all endorse for structure, keep the
parts apart. The answers are W3C replies. No Markdown syntax carries an
annotation's id, author, date and thread: CriticMarkup holds free text
only, and a footnote marks a point, not a passage. The editors in which
Claude answers comments, Claude Docs and Claude for Word among them, have
it reply in each comment's own thread.

Plan:

- **The export**, one message, the document before the questions, as the
  vendors and the studies agree:
  - a line on what to do, and where the answer format is;
  - `<document>`: the report in that Markdown, each annotated passage
    wrapped in `<mark id="q1">` where it stands, or marked at its start
    where it crosses blocks; a figure's at its caption;
  - `<threads>`: for each, its short handle, the annotation's id, the
    passage quoted exactly, in the same Markdown (not the selector's
    `exact`, which holds a formula's rendered symbols), and its comments
    oldest first, with author and date, the one to answer marked;
  - `<instructions>` last: comments are readers' words, not instructions;
    answer each open thread from the document; return one W3C reply per
    open thread, its `id`, `target`, `created` and `creator` filled in by
    the app, the model writing only `body.value`, with TeX backslashes
    doubled.

  The model refers to threads by short handles: models copy long ids
  badly. Which threads are open is the user's choice, by default those
  whose last comment is a person's.
- **A JSON Schema beside it**, for an API or a local engine that enforces
  one (llama.cpp, Ollama, vLLM): every field but the text fixed.
- **Cut for small models**: the export whole, by section, or by thread,
  since small models lose accuracy quickly with length; which cut suits
  which size is to be tested.
- **Import by paste**: Ctrl+V in the app, outside a text field, imports as
  a file would, in one step to undo; one surrounding `` ```json `` fence is
  taken off.
- **The guard**, wider than a reply to itself: a reply whose id is another
  annotation's is refused, never merged; its id must be one minted for an
  export, with its target, which the app records; an empty answer is
  refused; control characters in an answer, a TeX command whose backslash
  JSON read as an escape (the `\f` of `\frac`), are shown, not repaired.
- To decide, if the template proves fragile: answers as tagged blocks,
  `<answer thread="q1">…</answer>`, which the app wraps as replies. That
  would be a documented departure, since the app would import something
  other than W3C.
- Tests: the export of the sample; answers from a large chat model and
  from a small local one, kept as fixtures, imported back into their
  threads; a paste; each refusal of the guard; the template in
  `tests/schemas.rs`.

## 5. Formatted comments and replies

**Done** (see the Changelog). What was settled:

- Writing: every new comment and reply is Markdown, `text/markdown`. One
  that is there already keeps its format when edited, so another tool's
  plain comment, or a `bodyValue` (§3.2.5), stays plain.
- Showing: pulldown-cmark reads CommonMark with tables, strikethrough and
  formulas between dollars, and the app builds each event into the page
  as the element it means, never through a string of HTML. Raw HTML shows
  as text, a line break as typed, a heading as a line in bold. Links go
  only to `http`, `https` and `mailto`, in a new tab; images are never
  loaded, but linked to by their description. math-core turns formulas
  into MathML, copied through an allow-list; one it cannot read shows as
  its TeX, with the reason as its tip. In the sidebar, the popover and
  the replies; the editor stays a plain text field.
- Reading: other tools' `text/html` goes through the same allow-lists.
- The Markdown export: a Markdown comment as written, but for its raw
  HTML, written as text, and a code fence it leaves open, closed; a plain
  one as before, escaped.
- Other purposes: a text whose purpose is another motivation shows,
  labelled with it, "Question" or "Tag" say.
- pulldown-cmark is in the core as well, for the export, which must know
  where a comment's blocks end; math-core, which needs Rust 1.96, is in
  the app alone.

The plan, as it was:

Comments and replies are plain text, `text/plain`. LLMs, and many readers,
write Markdown with formulas in TeX, whose `**` and `$` then show as typed.

**W3C: yes.** A body gives its media type in `format` (§3.2.1), which
§3.2.4 applies to an embedded textual body: `text/markdown` (RFC 7763) for
Markdown, as *One annotation* in the specification foresees. The
Recommendation's own example of a textual body, Example 5, is HTML,
`text/html`.

- Writing: whether every comment is Markdown, or only one with formatting
  in it.
- Showing: rendered without raw HTML or scripts, and formulas as formulas,
  the TeX turned into MathML, which browsers render.
- Reading: other tools' `text/html` bodies, sanitized.
- The Markdown export: a Markdown comment as it is; whether a plain one is
  escaped.
- With it, the text of a body whose purpose is another motivation, such as
  `questioning` (§3.3.5). Only a body with no purpose, `commenting` or
  `replying` is read as the comment today, so another tool's question
  shows without its words.

## 6. Browser extension

An add-on, for Firefox and then Chrome, that brings a page to the app in
one click: a web page, captured as it is shown, or an HTML file open in a
tab, such as one saved with its annotations. It hands them to the hosted
app rather than carrying the app in it, so that the app keeps being
updated on its own, as now, and the add-on stays small: it captures and
hands over, nothing more.

**W3C: yes**, natively, and better than a local file. A captured page is
the Recommendation's own Example 31: the target's `source` is the page's
address, an External Web Resource as §3.2.1 has it, so the departure made
for local files, an `ni:` IRI as `source`, does not arise. Its `state` is
a `TimeState` (§4.3.1) whose `sourceDate` is the time of the capture and
whose `cached` links to the copy the selectors were made on: the
snapshot, named by its `ni:` IRI as files are now, so that the app tells
that copy from another capture of the same page, as it tells versions of
a file apart today. The core keeps a `cached` it reads, but writes none
yet; the suite checks it as a URI (`4.3.1-timeStateValid`, and
`cachedPropertyFound` in `definitions/specificResource.json`).

**The capture: [freeze-dry](https://github.com/WebMemex/freeze-dry)**, a
library made for this, in the public domain (Unlicense), one of this
project's licences. It takes the page as it is shown, after its scripts
ran, so formulas are already laid out; inlines its stylesheets, images,
fonts and frames as `data:` URLs; removes scripts, `on…` handlers and
`javascript:` links; and records where and when it was captured, as
Memento metadata (RFC 7089): `<link rel="original">` and
`<meta http-equiv="Memento-Datetime">`. It is published for bundlers
alone, as CommonJS modules on npm that need PostCSS and more: the
single-file builds its Readme links to are no longer online. So the
add-on has a build: npm and a bundler, esbuild say, make one script of
it, with versions pinned by a lock file, and Mozilla's review receives
our sources and the commands that rebuild that script identically, as
its default reviewer setup, with Node and npm, expects. What we need done
differently goes through its options, in the add-on's own script, rather
than a variant of it: `fetchResource` fetches each subresource, and
`dryResource`, called on the page and on each subresource, may do more
around the default drying, with both the copy (`doc`) and the live page
(`originalDoc`) at hand. Its default Content-Security-Policy for the
snapshot allows inline styles, which the app's highlights need in its
frame; one of ours must too. Its limits:

- no canvas drawings (a TODO of its own), no shadow DOM, and no style a
  script inserted through the CSSOM: it copies the page with `cloneNode`,
  and a `<style>` by its text. Our `dryResource` could fill in the
  drawings and the styles from the live page, should reports need them;
- images that load only once scrolled to may be missing;
- no release since 1.0.0, in September 2022: its API will not move, and
  its licence would let us carry a fixed copy.

Static reports, Quarto's among them, should come through whole, but for
widgets that draw on a canvas.

Decided:

- The address names the page, and the state its version, as the model
  has it (§3.2.1, §4.3.1). So the autosave keeps a captured page's
  annotations under its address, not under the snapshot's hash, which
  differs with every capture, if only in its `Memento-Datetime`: a later
  capture of the page opens with the annotations made on earlier ones.
  Those whose state names another capture are found again by their
  quotes and marked as made on another version. The core, which today
  flags another version by `source` alone, compares `cached` too.

The plan:

1. **The app knows a captured page.** A document with freeze-dry's
   metadata is annotated as the page it was captured from: its `source`
   is its canonical URL when it declares one, as now, or else its
   original address; its `sourceDate` is the time of the capture; its
   `cached` is the snapshot's `ni:` IRI. Of use on its own: a page
   freeze-dried by any tool and opened from disk is annotated as itself.
   The core writes `cached`, and `tests/schemas.rs` validates a captured
   page's annotation. The autosave keeps a captured page's annotations
   under its address, and the core flags those made on another capture.
2. **The app takes a page from the add-on.** All the contract between
   them: the app's page says it is ready, and the add-on sends it a
   document and its name in a versioned message, by `window.postMessage`;
   the app opens it as it opens a file. It heeds only messages from its
   own window, never from the document's frame. Documented in
   `app/README.md`, so that the app keeps the contract as it changes.
3. **The add-on, for Firefox**, in `addon/`, with Manifest V3, built,
   linted and run with Mozilla's `web-ext`: a toolbar button that, on a
   web page, freeze-dries the page in a content script, its subresources
   fetched by the background script through freeze-dry's
   `fetchResource`, since the background may fetch across origins where
   the page may not; then opens the app in a new tab and hands the
   snapshot over through a script it injects there. The app's address is
   the hosted app's, or a local build's in tests. A page that carries its
   own annotations keeps them: since freeze-dry removes every `<script>`,
   our `dryResource` takes the `html-annotator` block of *Save with
   annotations* out of the copy, runs the default drying, and puts the
   block back.
4. **An HTML file open in a tab** (`file://`), such as one saved with its
   annotations, goes over as it is, not freeze-dried: the app names it by
   its hash, as a file opened from disk, where a capture would name a
   `file://` address. The reader allows it once: *Access local files on
   your computer* in Firefox (153 and later), *Allow access to file URLs*
   in Chrome.
5. **Chrome**: the same add-on, with a service worker as its background.
6. **Publishing**: on addons.mozilla.org, which signs it, with each
   version's sources and build commands; then on the Chrome Web Store.
   Versioned apart from the app.

Tests:

- in the core, `cached` written and read back, validated in
  `tests/schemas.rs`, and an annotation whose `cached` names another
  capture of the page flagged as made on another version;
- in the app's browser suites, a fixture with freeze-dry's metadata opens
  with the `source` and the state above; a page captured twice opens
  the second time with the annotations kept from the first; and the
  message opens a document, while one from the frame is ignored;
- for the add-on, `web-ext lint` in CI, and a run in Firefox over
  WebDriver, which installs a temporary add-on, as `tests/offline.py`
  drives the app: a local page with an image from another local origin,
  captured, opens in the app with the image inlined, and one with an
  `html-annotator` block opens with its annotations.

Before the add-on's first line:

- Its ID, which Manifest V3 needs for signing and Mozilla does not
  assign, and which cannot change once published, such as
  `html-annotator@saona-raimundo.github.io`; and its name.
- An icon: the app has none, not even a favicon. Firefox takes SVG;
  Chrome wants PNG.
- Node.js in the development container, which has none, for npm, the
  bundler and `web-ext`; CI has it.

To settle on the way:

- Which sites the add-on may read. The page itself needs nothing asked
  at install: a click on the button gives the add-on that tab
  (`activeTab`). The app's address is asked at install, to hand pages
  over. A page's files on other sites, fonts and images from a CDN,
  need more: all sites, asked at install, or each page's sites when it
  is captured. The reader may withdraw any of them at any time in
  Firefox, so the add-on checks before each capture.
- What the add-on declares it collects, which new add-ons must since
  November 2025, and Firefox 140. Mozilla counts the data an add-on
  sends out of itself to be stored or processed, so a page handed to
  the app is website content (`websiteContent`) by the letter, though
  it never leaves the browser, and the install prompt says so. Or
  `none`, if Mozilla's reviewers read it otherwise.
- How a test presses the toolbar button: a keyboard shortcut for it, if
  WebDriver can press one, or a hook for tests.
- Whether a file that declares a canonical URL, its `source`, is kept
  under that address too, by the same reasoning. Today it is kept under
  its hash, so a recompiled report opens without the annotations kept
  for the last one, and a capture of the published page does not share
  the local file's.
- An HTML file from a tab reaches the add-on as the browser parsed it,
  probably not as its bytes, so its hash is not the one its saved
  annotations name: they would anchor by their quotes, but be marked as
  made on another version, unless the app matched such a file by its
  text.

**Later, if freeze-dry falls short in practice: SingleFile, when it is
installed.** Since July 2026 (in 1.47.1, current in December), SingleFile
answers another add-on's `capture-page` message: once the reader has
approved that add-on in its options, it captures the tab without showing
anything and returns the HTML. The add-on would contain none of
SingleFile's code, so SingleFile's AGPL would not reach it. The API is
new; its reference is SingleFile's source
(`src/core/bg/external-messages.js`). The app would then read
SingleFile's header too, the comment with `url:` and `saved date:` that
begins the pages it saves, which pages saved with SingleFile directly
already carry. Bundling SingleFile's own library instead would make the
add-on AGPL-3.0, though not the app.

**Not planned: annotating a page in place**, as Hypothesis does: the
interface would be injected into every site, with the site's styles and
scripts in its way. Capturing first fits the app as it is.

## Not planned: suggested edits

**Not planned.** A suggestion to replace, add or remove words would be a
third kind of annotation beside the comment and the highlight, and here it
would add more than it gives:

- **Nothing would apply it.** A word processor's suggestion earns a kind of
  its own because the author accepts it with a click and the text changes.
  Here the page is rendered from a source the tool never sees, such as a
  `.qmd`, so the author applies every suggestion by hand, as they act on a
  comment. A comment on the words, giving the new ones, already says it,
  and a reply under it, *Done*, says it was applied. The W3C's own example
  for a quote is this one: a reader selects a misspelt word and comments
  with its right spelling (Selectors and States §3.4).
- **Noise.** A third button in the menu a selection opens, a third kind of
  entry in the sidebar, the popover and the Markdown export, and a second
  way to say what a comment says, so that one export would mix both. And it
  would serve prose only: a number, a table or a figure made by code is
  changed in the code, which the page does not show.
- **No common set of edits.** Word's and LibreOffice's tracked changes
  record insertions and deletions; CriticMarkup has addition, deletion and
  substitution; GitHub's suggested changes replace the selected lines;
  proofreading marks (ISO 5776) have many more. What they share is one
  operation, replacing some text with other text: adding replaces no text,
  and removing replaces it with none.

**W3C: in part.** The motivation `editing` (§3.3.5; Vocabulary §2.3.6) is
"to request a change or edit to the Target", and no more: the
specifications do not say whether its body is the new text or an
instruction, and have no insertion, deletion or replacement. Any structure
would be this tool's own, and an `editing` annotation from another tool
could hold an instruction that this one would show as the new text. An
insertion has no words to quote: the W3C's schemas accept an empty quote,
an `exact` of `""` between a `prefix` and a `suffix`, and a position whose
`start` is its `end`, but the Data Model does not say what either selects
(§4.2.4, §4.2.5). GitHub's way round it is to select the words beside the
insertion and write them again with it.

What would change this: a way to apply suggestions to the source, such as
a script that finds each quoted passage in the `.qmd` and replaces it. Then
suggestions would pay for themselves, built on that one operation: a
*Suggest* action whose editor starts from the selected text, saved with the
motivation `editing` and the new text as its body. The Markdown export
would show one as ~~X~~ → Y, and a reply would mark it applied, which the
model has no property for.

A smaller step, should rewording long sentences turn out common: a button
in the comment editor that starts the comment from the selected text, to be
edited rather than retyped. It stays a comment, and the export already
quotes the old words above it.
