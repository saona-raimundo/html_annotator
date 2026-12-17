# Test corpus

## Fixture families

Each directory with an `expected.json` is a fixture family: one document, or
two versions of one, rendered by one or more producers into `producers/`.
`app/tests/fixtures.rs` checks every rendering against the family's
`expected.json` in a real browser; `app/build.rs` finds them, so adding a
rendering or a whole family needs no change to the test.

| Family | What it is | Producers |
|---|---|---|
| `plain` | HTML written by hand to exercise every rule of the text projection: entities, comments, `<script>`, `<style>`, `<noscript>`, `<template>`, `<pre>`, `<br>`, a table, right-to-left text, pretty-printed MathML, MathML without TeX, a repeated phrase. Its whole projection is stated, derived from the HTML parsing rules. | `handwritten.html` |
| `quarto` | A Quarto report with inline and display math, characters outside the BMP, a combining mark, a family emoji and a phrase repeated four times, rendered with `embed-resources: true` and `html-math-method: mathml`. | Quarto 1.8.27 |
| `reanchor` | Two versions of one Quarto document: version 2 inserts a sentence, changes a word after a quote, re-wraps a quote, deletes one, and rewrites the opening of a repeated phrase. Annotations made on version 1 must land as stated on version 2. | Quarto 1.8.27, minimal |
| `tex` | A Quarto document with inline and display math, an accent and a function name, left as Quarto writes it for MathJax, its default: TeX in Pandoc's `<span class="math">`, which is what a reader sees with the page's scripts off. | Quarto 1.8.27, minimal |
| `katex` | The same document typeset by KaTeX: each formula as hidden MathML, with its TeX, and as HTML for the eye. | Quarto 1.8.27, KaTeX 0.19.1, DOM saved from Chrome 159 |
| `mathjax3` | Typeset by MathJax 3: hidden assistive MathML, glyphs drawn by CSS with no text, no TeX in the page. | Quarto 1.8.27, MathJax 3.2.2, DOM saved from Chrome 159 |
| `mathjax4` | Typeset by MathJax 4: glyphs written as text in the order they are laid out, no MathML, TeX in `data-latex`. | Quarto 1.8.27, MathJax 4.1.3, DOM saved from Chrome 159 |

`expected.json` states what the document means, read from its source: what
each selection quotes once widened, the heading it falls under, its Markdown
with formulas as TeX, where it lands after an edit. It is never adjusted to
match a producer or this implementation, and nothing is allowlisted, as in
pdf_annotation_extractor: what does not come out as stated fails, and the
suite is red until it is fixed.

Two kinds, by `kind`:

- `projection`: `projection` (the whole `text`, or `code_points` and
  `text_nodes`, and the formulas), `headings`, and `quotes`, each selected
  from the `occurrence`-th `from` to the end of the first `to` after it.
  Every quote must also anchor back to itself, by position on the same file
  and by its quote on another, and survive export, import and export.
- `reanchor`: `versions` names the prefixes of the two renderings, and each
  quote says where it lands `after`: its `text`, the `method` that finds it,
  which `occurrence` it is, or why it is `unanchored`.

Rendering again: `just render` in `quarto/`, `reanchor/` and `tex/` writes
new files named by the installed Quarto's version, beside the old ones. In
`katex/`, `mathjax3/` and `mathjax4/` it also lets the library typeset the
rendering in headless Chrome, and saves the DOM it leaves: what a reader
sees with the page's scripts on, and what a page saved after they ran holds.
Those files are named by the versions of Quarto, of the library (pinned by
its URL in `source.qmd`) and of Chrome; `CHROME` names another browser
command, such as a flatpak's. Typesetting fetches the library from
jsDelivr. Reading the renderings needs no network, though a browser that
has it fetches KaTeX's stylesheet and MathJax's fonts for them.

### Not yet

The specification also asks for **SingleFile saves**. None is here: making
one needs the SingleFile extension in a browser, which this corpus has not
been near. A `singlefile/` family with `producers/*.html` and an
`expected.json` will be picked up as soon as it exists.

## W3C files

`w3c/` holds the Recommendation's example annotations, round-tripped through
the model by `tests/w3c.rs`, and `w3c/annotation-tests/`, the W3C's
conformance schemas, against which `tests/schemas.rs` validates every file
this crate writes. Both are unmodified copies; their READMEs say where from
and under which licence.

## Questions for an LLM

`llm/` holds questions on the Quarto sample, written as W3C annotations,
the app's export of them for an LLM, and the answers real models gave.
`tests/schemas.rs` checks the questions against the W3C's schemas, and
imports each answer back as replies under the threads it was asked about.
[llm/README.md](llm/README.md) says how to run a model, what each question
tries, and how each model did.
