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

Rendering again: `just render` in `quarto/` and `reanchor/` writes new files
named by the installed Quarto's version, beside the old ones.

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
