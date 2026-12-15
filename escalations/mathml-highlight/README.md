# `::highlight()` does not style MathML operators

Found in phase 0 while checking whether the CSS Custom Highlight API paints
MathML text. It does, for identifiers and numbers. Operators that the engine
draws as stretchy or large glyphs are another matter, and the two engines get
them wrong in different ways.

`repro.html` is the whole reproduction: no iframe, no sandbox, no app. It puts
everything in `<body>` into one highlight styled with a yellow background.
Serve it over HTTP (`python3 -m http.server` in this folder) and open it.

## Expected

Every glyph has the highlight's background, operators included, as with a
native selection.

## Observed

| Browser | Identifiers, numbers | Operators |
|---|---|---|
| Chrome 159, Chromium 152 | highlight style | Stretchy and large operators unpainted: the stretchy `(` `)` `{` `}` and `∑`. Non-stretchy fences are painted. |
| Firefox 162 | highlight style | Painted in the native selection colour (blue), not the highlight style: fences, even non-stretchy ones, the accent `^`, `=`, `/`, `∑`. |

Screenshots at 3× of `repro.html`: [`chrome-159.png`](chrome-159.png),
[`firefox-162.png`](firefox-162.png). Linux, headless, 2026-12-13.

In Firefox the frame holds no native selection while this happens (checked:
`getSelection().rangeCount === 0`), so the blue is the highlight being painted
with selection colours, not a leftover selection.

## What HTML annotator does about it

Nothing upstream can be waited for. The specification's fallback applies, and
since phase 2 it is what `Painter::paint` in `app/src/dom.rs` does: a formula
that a highlight covers gets an attribute that styles its children, and the
highlight ranges skip it. Checked in Chromium 152 and Firefox 162: one box
around each formula, operators included. Since the first review a quote can
hold part of a MathML formula, the summand of a sum say; then the largest
elements the part covers get the attribute, `<msub>` rather than its base and
script, so that the part shows as a few boxes rather than one per glyph.

If both engines are fixed, the attribute can go, and formulas can be
highlighted like the prose around them.

## TODO

- Search Bugzilla (Core :: MathML, Core :: Layout: Text and Fonts) and the
  Chromium tracker (Blink>MathML, Blink>Editing>Highlight) for existing reports.
- Report to each, with `repro.html` and the screenshots.
