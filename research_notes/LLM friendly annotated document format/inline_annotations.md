# Marking highlighted passages, comments and reply threads in a document given to an LLM

These notes cover the ways to put reader annotations inside or beside a document's text so that an LLM can find each passage and answer each open comment by its id. Each annotation is a highlighted span, a comment, earlier replies, authors, dates and a stable id. The notes also cover how converters handle comments, how vendors design citations, research on batched QA and on ids, and existing tools.

The research was done on 2026-12-16. "Undated" means the page shows no date; such pages were read on 2026-12-16. "Search excerpt" marks a claim taken from a search-engine summary of a page that was not opened; those claims are weaker. Documented facts are under *Cited Findings*. My own judgements are under *Inferences* and are labelled **(assessment)**. All search queries used only general topic terms.

## 1. Which syntaxes exist, and how does each work?

### Takeaway
Six families exist: CriticMarkup; Markdown footnotes; Pandoc/djot attributed spans, including Pandoc's `comment-start`/`comment-end` milestones; raw HTML `<mark>`/`<span data-…>`; custom XML-style tags; and short markers with a list of comments after the text. Only attributed spans, HTML/XML tags and a separate list can carry an id, author and date as structured fields. CriticMarkup and footnotes carry only free text. Footnotes and bare markers mark a point, not a span. Wrapping syntaxes cannot cross block boundaries, but start/end milestone pairs can. No source measures how often these syntaxes appear in LLM training data, and no source compares them on small models.

### Cited Findings

#### CriticMarkup
- Five markups: addition `{++ ++}`, deletion `{-- --}`, substitution `{~~ ~> ~~}`, comment `{>> <<}`, and highlight written as `{== ==}{>> <<}`, a highlight followed by its comment. — [CriticMarkup toolkit README, GitHub, undated](https://github.com/CriticMarkup/CriticMarkup-toolkit)
- "Newlines should be avoided as much as possible within CriticMarkup tags." The HTML conversion uses `<span>`, which is inline only, "so all newlines will be stripped". — [CriticMarkup toolkit README, undated](https://github.com/CriticMarkup/CriticMarkup-toolkit)
- There are no fields for author, date or id. Multiple authors are handled "through the use of comments", and "A comment may include a note, time stamp, author initial or similar annotation", that is, free text. — [CriticMarkup toolkit README, undated](https://github.com/CriticMarkup/CriticMarkup-toolkit)
- The official spec page did not respond on 2026-12-16, so the original spec text and its date were not checked. — [criticmarkup.com/spec.php](https://criticmarkup.com/spec.php)
- Tools in the toolkit repository: BBEdit, Sublime Text (two packages), TextMate, Marked (preprocessor and processor), PopClip, Keyboard Maestro, TextExpander, a CLI, and a link to PanDiff, "a diff generator with CriticMarkup output support". — [CriticMarkup toolkit README, undated](https://github.com/CriticMarkup/CriticMarkup-toolkit)
- **MultiMarkdown 6** supports all five markups and processes CriticMarkup before any other MultiMarkdown syntax.
  - `-a/--accept` accepts all changes and `-r/--reject` rejects them; "Comments and highlighting are ignored" with either.
  - Without these options, MMD shows the changes as highlights, which "will not _always_ result in a valid output document".
  - "CriticMarkup must be contained within a single block (e.g. paragraph, list item, etc.)", and markup that crosses MultiMarkdown spans, such as bold, does not apply correctly.
  - [MultiMarkdown 6 documentation, CriticMarkup, undated](https://fletcher.github.io/MultiMarkdown-6/syntax/critic.html)
- **Python-Markdown (PyMdown `critic` extension)** has view, accept and reject modes. Every edit gets the class `critic`, and the CSS styles highlights as `mark.critic`. The page warns that the preview may produce invalid HTML, especially with lists or when Markdown syntax is broken up. — [PyMdown Extensions, Critic, undated](https://facelessuser.github.io/pymdown-extensions/extensions/critic/)
- **Pandoc** has no built-in CriticMarkup support that I found.
  - The Pandoc User's Guide does not mention CriticMarkup in the roughly 300,000 characters read; only the last ~10,000 characters, after the extensions, were not read. — [Pandoc User's Guide, "© 2006–2024", read 2026-12-16](https://pandoc.org/MANUAL.html)
  - Third-party routes exist:
    - pancritic, a pandoc wrapper and preprocessor whose README warns that nesting may behave unexpectedly, especially in LaTeX output — [ickc/pancritic, undated, search excerpt](https://github.com/ickc/pancritic)
    - a Quarto extension that targets HTML — [mloubout/critic-markup, undated, search excerpt](https://github.com/mloubout/critic-markup)
    - a Lua filter that turns Word tracked changes into CriticMarkup — [noamross gist, undated, search excerpt](https://gist.github.com/noamross/12e67a8d8d1fb71c4669cd1ceb9bbcf9)
- **Obsidian "Commentator" plugin**: its roadmap lists "Extend CriticMarkup syntax to allow for authorship and timestamp annotation" and "Extend `Comment` markup to support comment threads", with "No timeline". — [Fevol/obsidian-criticmarkup README, undated](https://github.com/Fevol/obsidian-criticmarkup)

#### Markdown footnotes
- **GitHub** footnotes use `[^1]` references and `[^1]: …` definitions. They render as numbered superscripts, with the notes at the bottom wherever the definitions sit in the source. "Footnotes are not supported in wikis." — [GitHub Docs, Basic writing and formatting syntax, undated](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)
- **The GFM spec** (version 0.29-gfm, 2019-04-06) defines no footnote syntax. Its extensions are tables, task list items, strikethrough, autolinks and disallowed raw HTML. — [GFM spec](https://github.github.com/gfm/)
- **Pandoc's `footnotes` extension** uses the same reference and definition syntax.
  - Definitions "may appear anywhere except inside other block elements (lists, block quotes, tables, etc.)".
  - `inline_notes` allows `^[…]` notes, which "cannot contain multiple paragraphs".
  - [Pandoc User's Guide](https://pandoc.org/MANUAL.html)

#### Pandoc bracketed spans, highlighting, and djot
- `bracketed_spans`: a bracketed run of inlines "will be treated as a `Span` with attributes if it is followed immediately by attributes", for example `[text]{#id .class key="val"}`. — [Pandoc User's Guide](https://pandoc.org/MANUAL.html)
- Highlighting: "To highlight text, use the `mark` class", as in `[text]{.mark}`. The `mark` extension: "To highlight a section of text, begin and end it with `==`." I did not determine whether `mark` is on by default. — [Pandoc User's Guide](https://pandoc.org/MANUAL.html)
- `native_spans` turns the content of HTML `<span>` tags into native pandoc `Span` elements. — [Pandoc User's Guide](https://pandoc.org/MANUAL.html)
- djot "derives most of its features from commonmark". It has a "highlight" inline, "attributes that can be applied to any element", and footnotes. Its stated origin is the ideas in "Beyond Markdown" on johnmacfarlane.net. The page does not show the exact syntax. — [djot.net, undated](https://djot.net/)
- Pandoc's own Markdown convention for Word comments uses spans with the classes `comment-start` and `comment-end`; see question 2.

#### HTML `<mark>` and `<span data-…>` inside Markdown
- **CommonMark 0.31.2** (2024-01-28), §6.6 *Raw HTML*:
  - Text between `<` and `>` that looks like a tag is raw HTML, rendered without escaping.
  - "Tag and attribute names are not limited to current HTML tags, so custom tags (and even, say, DocBook tags) may be used."
  - A tag name is an ASCII letter followed by letters, digits or hyphens.
  - An attribute name is an ASCII letter, `_` or `:` followed by letters, digits, `_`, `.`, `:` or `-`, so `data-annotation-id` is valid.
  - [CommonMark spec 0.31.2](https://spec.commonmark.org/0.31.2/)
- **HTML blocks** in CommonMark:
  - A line that begins with a complete open or closing tag of any name (other than pre, script, style and textarea) starts a type 7 HTML block, and "Blocks of type 7 may not interrupt a paragraph".
  - The block passes through as raw HTML. To get Markdown inside HTML, "simply separate the Markdown from the HTML using blank lines". Example 189 shows `*Emphasized* text.` inside a `<div>` passing through unparsed.
  - [CommonMark spec 0.31.2](https://spec.commonmark.org/0.31.2/)
- **GFM's `tagfilter`** filters only nine tags: title, textarea, style, xmp, iframe, noembed, noframes, script and plaintext. It does so by replacing the leading `<` with `&lt;`, and all other tags pass through. — [GFM spec 0.29-gfm](https://github.github.com/gfm/)
- **Pandoc `raw_html`**: "Markdown allows you to insert raw HTML (or DocBook) anywhere in a document". — [Pandoc User's Guide](https://pandoc.org/MANUAL.html)

#### XML-style tags
- In CommonMark, custom tags such as `<annotation id="…">` are valid raw HTML; see above. — [CommonMark spec 0.31.2](https://spec.commonmark.org/0.31.2/)
- **Anthropic**:
  - "XML tags help Claude parse complex prompts unambiguously." Use consistent, descriptive tag names, and nest them for hierarchy, for example "documents inside `<documents>`, each inside `<document index="n">`".
  - For several documents, wrap each in `<document>` with `<document_content>` and `<source>` subtags.
  - [Claude Docs, Prompting best practices, undated, read 2026-12-16](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **OpenAI**:
  - "XML performed well in our long context testing", for example `<doc id='1' title='The Fox'>The quick brown fox jumps over the lazy dog</doc>`.
  - The Lee et al. format `ID: 1 | TITLE: The Fox | CONTENT: …` "also performed well", while "JSON performed particularly poorly".
  - [OpenAI Cookbook, GPT-4.1 Prompting Guide, 2025 (model gpt-4.1-2025-04-14); page undated and now marked archived](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **Google**'s Gemini prompt-design page says structure helps the model parse information, and that ordering, labelling and delimiters can affect response quality. I found no Google page that recommends XML tags specifically. — [Gemini API, Prompt design strategies, undated, search excerpt](https://ai.google.dev/gemini-api/docs/prompting-strategies)

#### Markers with a list of comments after the text or after each section
- In ALCE, models cite numbered passages, and "even the best models lack complete citation support 50% of the time" on ELI5. — [Gao et al., ALCE, arXiv 2305.14627, May 2023, EMNLP 2023](https://arxiv.org/abs/2305.14627)
- Fine-tuned open models of 8B and 9B parameters (LongCite-8B/9B) give answers with sentence-level citations in one pass, "surpassing advanced proprietary models including GPT-4o" on LongBench-Cite. — [Zhang et al., LongCite, arXiv 2409.02897, Sept 2024](https://arxiv.org/abs/2409.02897)
- Position matters. Performance is "often highest when relevant information occurs at the beginning or end of the input context" and drops when it is in the middle. — [Liu et al., Lost in the Middle, arXiv 2307.03172, July 2023, TACL](https://arxiv.org/abs/2307.03172)
- **Anthropic**: put long documents at the top and the query at the end. "Queries at the end can improve response quality by up to 30 percent in tests, especially with complex, multidocument inputs." — [Claude Docs, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **OpenAI**: place instructions "at both the beginning and end of the provided context". If they are given once, above the context works better than below. — [GPT-4.1 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **Reprompting**, repeating the instructions at intervals through a long document, together with in-context retrieval of passage numbers, gave "a 16-point boost in QA accuracy on average". The tests used GPT-4 Turbo and Claude 2.1 on documents up to 80k tokens, and the gain is attributed to shorter distance between the relevant context and the instructions. — [Agrawal et al., R&R, arXiv 2403.05004, Mar 2024](https://arxiv.org/abs/2403.05004)
- Tools that use this layout are anytomd, which appends a "# Comments" list with the anchored text, and pdfannots, which lists annotations with page numbers; see questions 2 and 5.

### Inferences
All of this subsection is **(assessment)**.

#### Illustrative encodings
I constructed these examples for these notes; no source gives them. The example is one annotation, `Q1` (the importer maps it to `urn:uuid:…`), on the passage "revenue grew 12% in Q3", with a question and one earlier reply.

````text
CriticMarkup (metadata only as free text inside the comment):
… {==revenue grew 12% in Q3==}{>>Q1 · A. Reader, 2026-11-02: Year-on-year or quarter-on-quarter? · B. Analyst, 2026-11-03: Year-on-year, I think.<<} …

Footnote (marks a point, not a span):
… revenue grew 12% in Q3[^Q1] …
[^Q1]: A. Reader (2026-11-02): Year-on-year or quarter-on-quarter? — B. Analyst (2026-11-03): Year-on-year, I think.

Pandoc bracketed span (span + id; thread listed elsewhere):
… [revenue grew 12% in Q3]{#Q1 .annotation} …

Pandoc DOCX-comment milestones (modelled on the structure of pandoc's test 6959; exact ordering not verified):
[Year-on-year or quarter-on-quarter?]{.comment-start id="1" author="A. Reader" date="2026-11-02T09:00:00Z"}[Year-on-year, I think.]{.comment-start id="2" author="B. Analyst" date="2026-11-03T10:00:00Z"}revenue grew 12% in Q3[]{.comment-end id="2"}[]{.comment-end id="1"}

HTML:
… <mark data-annotation="Q1">revenue grew 12% in Q3</mark> …

XML-style, with a thread block after the document:
… <annotation id="Q1">revenue grew 12% in Q3</annotation> …
<thread id="Q1" status="open">
  <passage>revenue grew 12% in Q3</passage>
  <comment author="A. Reader" date="2026-11-02">Year-on-year or quarter-on-quarter?</comment>
  <comment author="B. Analyst" date="2026-11-03">Year-on-year, I think.</comment>
</thread>

Marker + list (after the text or after each section):
… revenue grew 12% in Q3 ⟦Q1⟧ …
[heading in the export: "Reader questions"]
⟦Q1⟧ on "revenue grew 12% in Q3" (before: "In the third quarter, "; after: ", driven by")
  - A. Reader, 2026-11-02: Year-on-year or quarter-on-quarter?
  - B. Analyst, 2026-11-03: Year-on-year, I think.
````

#### Comparison
The span, metadata and support columns rest on the findings above. The collision, familiarity and small-model columns are judgement only.

| Option | Marks a span? | Structured id, author, date? | Markdown parser and renderer support | Collision with the document | Familiarity to LLMs | Small models (1B–30B) vs large proprietary |
|---|---|---|---|---|---|---|
| CriticMarkup `{==…==}{>>…<<}` | Yes, within one block (MMD6) | No; free text in the comment | MMD6, PyMdown, Marked, editor packages; no Pandoc core support; CommonMark and GFM show it as literal text | Low: `{==` and `{>>` are rare in prose. High if the document already uses CriticMarkup, and `<<}` inside a comment ends it | Probably low (niche) | Uncertain. The model must parse unusual delimiters and free-text metadata; small models are likely weaker |
| Footnotes `[^Q1]` | No, a point only | No; free text in the definition | Pandoc, GitHub (not in the GFM spec), most renderers | High when the report has its own footnotes; namespaced labels help | High | The definitions sit away from the passage, so the model must link them across distance; moderate |
| Pandoc span `[…]{#Q1 key=val}` | Yes, inline only | Yes (`#id`, `key="val"`) | Pandoc, djot-style attributes; literal text elsewhere | Moderate in Pandoc or Quarto sources that already use spans; low otherwise | Moderate | Compact, but the attribute syntax is less common than HTML; unknown |
| Pandoc `comment-start`/`comment-end` milestones | Yes, and pairs can cross paragraphs and overlap | Yes (id, author, date) | Pandoc only, but it round-trips to DOCX comments (question 2) | Low | Low to moderate | The comment text comes before the passage and replies nest, so the structure is hard to read; probably weak for small models |
| HTML `<mark>`/`<span data-…>` | Yes, inline only | Yes, as attributes | Any CommonMark renderer passes it as raw HTML; Pandoc reads spans natively; GitHub's sanitiser not checked | Moderate: reports converted from HTML may already contain `<span>` or `<mark>` | High (HTML is everywhere) | Likely good |
| Custom XML tags `<annotation id>` | Yes inline; as blocks only with blank lines around Markdown | Yes, as attributes or child elements | Valid raw HTML in CommonMark; unknown tags are usually shown as text or stripped by sanitisers | Low with a distinctive name. Code samples, or a comment containing `</thread>`, need escaping | High for prompting (Anthropic and OpenAI guidance) | Likely good, and close to RAG templates; the closest documented practice |
| Marker plus a list with quotes | The marker is a point; the quote, prefix and suffix in the list recover the span | Yes, in the list | Plain text, renders anywhere | Bracketed numbers like `[1]` collide with citations; use a distinct marker | High (citation and footnote style) | Questions sit together at the end, which matches the vendors' "query last" advice. Finding a passage across a long document is hard for small models; per-section lists shorten the distance |

#### Notes on the criteria
- **Span versus point.** Footnotes and bare markers lose the extent of the highlight unless the list repeats the quote. Start/end milestone pairs, as in Pandoc's convention, are the only form here that can mark spans crossing paragraphs or overlapping each other. An XML or HTML export could use empty start and end tags the same way. MultiMarkdown and CriticMarkup limit their markup to one block.
- **Where the passage comes from.** The W3C `exact`, `prefix` and `suffix` are taken from rendered text. Inserting inline markers into Markdown source therefore means mapping rendered-text offsets back to source offsets. The marker must also avoid splitting `**bold**`, links or code spans; MultiMarkdown documents exactly this failure. A list that only quotes the passage avoids the problem.
- **Inline marker plus a closing list** is likely the most robust hybrid. A short marker at the passage puts the comment in context. A list at the end puts all open questions where the vendors say queries work best. The quote in the list allows literal matching, which NoLiMa shows is much easier for models than inference (question 4).

### Gaps
- No source measures how often CriticMarkup, Pandoc spans, footnotes or custom XML tags appear in pretraining corpora, so the familiarity column is judgement only.
- No study compares these syntaxes, or inline versus list placement, for annotated-document QA, on small or large models.
- GitHub's HTML sanitiser allowlist, that is, whether `<mark>` and `data-*` attributes survive on github.com, was not checked.
- The CriticMarkup spec site was unreachable, so the spec's own date and wording were not checked.
- I did not determine whether Pandoc's `mark` extension is on by default, or djot's exact highlight and attribute syntax.

## 2. How do document converters write Word or Google Docs comments when converting to Markdown?

### Takeaway
Pandoc is the only converter found with a documented Markdown convention for comments that round-trips. With `--track-changes=all`, it writes `comment-start`/`comment-end` spans that carry the id, author and date, and a reply is its own `comment-start` span. Other converters differ:
- MarkItDown relies on mammoth and, judging from its code, drops comments by default.
- Docling extracts them into a separate layer whose Markdown form is undocumented.
- Smaller tools append a list of comments at the end.

No convention is shared across tools.

### Cited Findings
- **Pandoc `--track-changes`** handles "insertions, deletions, and comments produced by the MS Word 'Track Changes' feature".
  - `accept`, the default, and `reject` both ignore comments.
  - `all` includes "all insertions, deletions, and comments, wrapped in spans with `insertion`, `deletion`, `comment-start`, and `comment-end` classes, respectively", and records the author and time of each change.
  - Paragraph insertions and deletions get their own marker spans.
  - The option affects only the docx reader.
  - [Pandoc User's Guide](https://pandoc.org/MANUAL.html)
- **Pandoc test `6959.md`** round-trips Markdown to DOCX and back with `--track-changes=all`.
  - Comment 1 is a `comment-start` span with id "1", author "Mike", date "2020-12-17T16:53:00Z" and the comment text.
  - The reply is a second `comment-start` span with its own id "2", author and date.
  - The reply's `comment-end` is nested inside comment 1's range.
  - The output equals the input. That implies pandoc's DOCX writer turns these spans back into Word comments.
  - [pandoc 3.8.3 source, test/command/6959.md](https://hackage-content.haskell.org/package/pandoc-3.8.3/src/test/command/6959.md)
- **Pandoc issue #9833** (opened 2024-06-01, closed 2024-06-02): comments on text inside an unaccepted tracked insertion were dropped with `--track-changes=all`, though stray `comment-end` spans remained. The cause was that `w:commentRangeStart` sat inside a `w:ins` element, and it was fixed for the next release. — [jgm/pandoc#9833](https://github.com/jgm/pandoc/issues/9833)
- **Anthropic's docx skill** reads documents with `pandoc -t markdown file.docx`.
  - It creates comments with a helper script that writes `comments.xml`, `commentsExtended.xml`, `commentsIds.xml` and `commentsExtensible.xml`.
  - Replies use `--parent <comment-id>`.
  - Anchoring needs `w:commentRangeStart`, `w:commentRangeEnd` and `w:commentReference` markers in `document.xml`.
  - [anthropics/skills, skills/docx/SKILL.md, main branch, read 2026-12-16](https://github.com/anthropics/skills/blob/main/skills/docx/SKILL.md)
- **MarkItDown** converts DOCX to HTML with mammoth (`mammoth.convert_to_html(… style_map=…)`), then to Markdown. The converter code does not mention comments or tracked changes. — [microsoft/markitdown, `_docx_converter.py`, main branch, read 2026-12-16](https://github.com/microsoft/markitdown/blob/main/packages/markitdown/src/markitdown/converters/_docx_converter.py)
- **mammoth**: "By default, comments are ignored." A `comment-reference` style mapping such as `comment-reference => sup` includes them, and "Comments will be appended to the end of the document, with links to the comments wrapped using the specified style mapping." — [python-mammoth README, undated](https://github.com/mwilliamson/python-mammoth)
- **Docling**:
  - Issue #2119, opened 2025-08-22, asked for comments and reply threads from .docx, .pptx and .xlsx, linked to their passages and embedded in Markdown or HTML as footnotes, side notes or blockquotes. The requester proposed `{{COMMENT_START:thread_id}}` markers and a "Comments" section. This was a proposal, not an implementation.
  - On 2026-04-21 a maintainer wrote: "This functionality is already supported in `docx` backend parser."
  - Commits titled "feat(xlsx,pptx): extract user comments into NOTES content layer" followed, and the issue was closed as completed on 2026-06-23. The issue page does not show how comments appear in Markdown.
  - [docling-project/docling#2119](https://github.com/docling-project/docling/issues/2119)
- **Docling layers**: sources conflict about where Docling puts comments, and whether its Markdown export includes them.
  - A `docling-core` source on docs.rs describes a non-body "notes (docx comments)" layer and says that Markdown and JSON omit non-body layers by default. This is a Rust crate, and its relation to the Python package was not checked. — [docs.rs, docling-core 0.52.3 `document.rs`, undated, search excerpt](https://docs.rs/docling-core/0.52.3/src/docling_core/document.rs.html)
  - A third-party guide says comments go to the FURNITURE layer. — [ittrip.xyz guide, undated, search excerpt](https://en.ittrip.xyz/?p=64117)
- **anytomd** (Rust) 1.3.0:
  - With opt-in comment extraction, it appends a `# Comments` section to the Markdown.
  - Each comment gets a numbered heading (`## 1`, …) and three bullets: `**author**` (the date in parentheses when present), `**comment**`, and `**source**`, the anchored text, capped at 200 characters.
  - A reply gets a `(reply)` prefix.
  - No comment id is shown, and no markers are placed in the body.
  - [docs.rs, anytomd 1.3.0 `converter/comments.rs`, undated](https://docs.rs/crate/anytomd/1.3.0/source/src/converter/comments.rs)
- **commentary** (PyPI 0.2) is a "comment-preserving docx ↔ markdown converter". Comments that "highlight areas spanning multiple paragraphs may fail". The page did not load, so its syntax was not seen. — [PyPI commentary 0.2, undated, search excerpt](https://pypi.org/project/commentary/0.2/)
- **Google Docs** can export a document as Markdown (File › Download › Markdown) since July 2024. Neither the announcement nor the help page says whether comments are included. — [Google Workspace Updates, July 2024](https://workspaceupdates.googleblog.com/2024/07/import-and-export-markdown-in-google-docs.html); [Google Docs Help, undated](https://support.google.com/docs/answer/12014036)

### Inferences
- **(assessment)** The closest thing to a de-facto convention is Pandoc's `comment-start`/`comment-end` spans. It is the only one that carries ids, authors and dates, models replies, and round-trips to Word. It is verbose, though, and puts the comment text before the passage.
- **(assessment)** The other converters use either "ignore comments" (MarkItDown by default, and `pandoc -t markdown` without `--track-changes=all`, which includes the Anthropic skill's read command, since `accept` ignores comments) or "append a list after the text" (mammoth with a style map, anytomd).
- **(assessment)** If the export uses Pandoc's span convention, Pandoc could turn the same file into a DOCX with real comments. If it uses a list after the text, it follows the more common practice of the smaller tools. Either way, the export is defining its own convention, not adopting an established one.

### Gaps
- How Docling's current Markdown export shows comments, if at all, and which content layer holds them; the sources conflict.
- Whether MarkItDown's `pre_process_docx` touches comments; its code was not read. Whether passing `style_map="comment-reference => sup"` through MarkItDown works was not tested.
- Whether Google Docs' Markdown export or the "Docs to Markdown" add-on keep comments; nothing documents it, and it was not tested.
- LibreOffice's Markdown export and the Microsoft Graph/Word API comment formats were not researched.

## 3. How do the vendors' citation features represent source spans, and what does this imply for marking spans with ids?

### Takeaway
All three vendors keep pointer resolution outside the model's free text. The API splits sources into indexed units, the model emits compact references, and the API returns structured locations: character, page or block indices (Anthropic), file ids and indices (OpenAI), or byte offsets and chunk indices (Gemini). None asks the model to copy long opaque identifiers. This points to short, system-assigned handles that the importer maps to `urn:uuid` ids and checks, rather than asking the model to reproduce UUIDs.

### Cited Findings
- **Anthropic Citations API** — [Claude Docs, Citations, undated, read 2026-12-16](https://platform.claude.com/docs/en/build-with-claude/citations)
  - **Chunking.** Document contents are "chunked" to define the minimum granularity of citations.
    - Plain text and PDFs are split into sentences.
    - For custom content documents, "the API uses your content blocks as they are and does no further chunking"; each text block is "the smallest unit that Claude can cite".
    - The page recommends custom content "for bullet points or transcripts".
  - **Citation fields.** Every citation carries `cited_text`, a document index and the document title.
    - Plain text gives `char_location` with `start_char_index` and `end_char_index`, 0-indexed with an exclusive end.
    - PDFs give `page_location` with 1-indexed pages.
    - Custom content gives `content_block_location` with `start_block_index` and `end_block_index`, 0-indexed with an exclusive end.
  - **Mechanism.** "Internally, the model outputs citations in a standardized format, and those citations are then parsed into cited text and document location indices. The `cited_text` field is provided for convenience and does not count toward output tokens."
  - **Reliability.** Citations "are guaranteed to contain valid pointers to the provided documents". In Anthropic's evaluations, the feature was "significantly more likely to cite the most relevant quotes" than prompt-based approaches.
  - **Metadata fields.** `title` and `context` are "passed to the model but not used toward cited content", and `context` suits "document metadata as text or stringified JSON".
  - **Limits.** Citations cannot be combined with structured outputs; doing so returns a 400 error. Prompts that ask for "only JSON" may get "few or no citations".
  - **Keyed answers.** For structured data, the page recommends asking for "one line per field in the form 'field: value'" and then parsing the lines. It warns: "Check that each field has a value and at least one citation. The API doesn't guarantee either."
- **OpenAI file search** (Responses API):
  - The output text carries `annotations` of `"type": "file_citation"` with `file_id`, `filename` and `index`, for example `"index": 992`. The guide does not define `index`. — [OpenAI API docs, File search, undated](https://developers.openai.com/api/docs/guides/tools-file-search)
  - Developers on the forum report that annotations point to a file but not to a chunk. — [OpenAI Community, "File Search Annotations reference a file rather than a chunk", date not checked, search excerpt](https://community.openai.com/t/file-search-annotations-reference-a-file-rather-than-a-chunk/1367438)
- **OpenAI Structured Outputs**:
  - With Structured Outputs, `gpt-4o-2024-08-06` "scores a perfect 100%" on complex JSON-schema following, against "less than 40%" for `gpt-4-0613`.
  - It works by constrained decoding: the JSON Schema is turned into a context-free grammar.
  - Only "a subset of JSON Schema" is supported, and it does not prevent errors inside values.
  - [OpenAI, "Introducing Structured Outputs in the API", 2024-08-06](https://openai.com/index/introducing-structured-outputs-in-the-api/)
- **Gemini / Vertex AI grounding**:
  - `groundingMetadata` has `groundingChunks`, `groundingSupports` and `webSearchQueries`.
  - Each support pairs a `segment` with `groundingChunkIndices` and `confidenceScores`.
  - The `Segment` has `partIndex`, plus `startIndex` and `endIndex` "measured in bytes", and `text`.
  - [Google Cloud, Vertex AI REST reference, GroundingMetadata, undated](https://docs.cloud.google.com/vertex-ai/generative-ai/docs/reference/rest/v1/GroundingMetadata)
- **Gemini Interactions API**: text carries `url_citation` annotations with `url`, `title`, `start_index` and `end_index`. The units are not stated. — [Google AI Studio docs, Grounding with Google Search, undated](https://aistudio.google.com/docs/google-search)
- **Open-weight equivalents**:
  - IBM's RAG "intrinsics" include citation adapters for Granite 3.3 2B and 8B. They return a JSON array that links each response span (text, begin, end) to a document id and a document span (begin, end). — [IBM Research, "A Library of LLM Intrinsics for RAG", arXiv 2504.11704, Apr 2025, search excerpt](https://arxiv.org/html/2504.11704v2)
  - The earlier Granite 3.0 RAG LoRA takes documents as `{doc_id, text}` and cites with `{snippet, doc_id}`. — [ibm-granite/granite-rag-3.0-8b-lora README, undated, search excerpt](https://huggingface.co/ibm-granite/granite-rag-3.0-8b-lora)
  - Cohere's Command R7B (7B, CC-BY-NC) takes documents as `{"heading", "body"}` dicts through its chat template. Its card says that putting documents directly in a user message "may work as well or better" than the RAG template, and it does not describe the citation output. — [Hugging Face, CohereLabs/c4ai-command-r7b-12-2024, undated](https://huggingface.co/CohereLabs/c4ai-command-r7b-12-2024)
- **Citing numbered units**: prompting alone leaves citation support incomplete, even for the best models (ALCE). Fine-tuned 8B/9B models can cite numbered sentences better than GPT-4o (LongCite). — [ALCE, arXiv 2305.14627, 2023](https://arxiv.org/abs/2305.14627); [LongCite, arXiv 2409.02897, 2024](https://arxiv.org/abs/2409.02897)

### Inferences
- **(assessment)** The vendor pattern has three steps:
  1. The system assigns addressable units.
  2. The model refers to them compactly.
  3. Code resolves and checks the references.

  For the export, give each open thread a short handle (`Q1`…`Qn`, or `a1`…), keep the `urn:uuid` out of the text the model must copy, and map the handles back on import. If the round trip must survive a chat UI, embed the handle→UUID table where the importer can read it, such as front matter or a final machine-readable block that the model is told to ignore. Alternatively, derive the handles deterministically from the annotation order.
- **(assessment)** Anthropic's custom content documents suggest a Claude-specific variant. Put each section, or each annotated passage, in its own content block, so that a citation's block index identifies the passage with a guaranteed-valid pointer. Because citations and structured outputs exclude each other, answers would then follow Anthropic's own "one line per key" pattern rather than JSON.
- **(assessment)** Offsets differ by vendor: characters for Anthropic, bytes for Gemini, and undefined for OpenAI's `index`. An import keyed by offsets would be fragile. Keying by handle, and if needed checking the passage by its quote (the W3C `exact`/`prefix`/`suffix`), avoids units entirely.
- **(assessment)** For small open-weight models, the documented citation mechanisms are either model-specific templates (Granite, Command R7B) or fine-tuning (LongCite). A plain prompted format cannot rely on any built-in citation machinery and must validate the output.

### Gaps
- Anthropic's internal citation format is not public; the docs say only that it is "standardized".
- OpenAI does not document what `index` means in `file_citation`.
- I did not find a Gemini API (not Vertex) page with the `groundingSupports` field definitions; the Gemini search page now documents the Interactions API instead.
- Granite 3.3's exact chat-template "controls" for citations were not confirmed from an IBM page.

## 4. How should threads be presented, and how should the model be asked for exactly one answer per open question, keyed by id?

### Takeaway
Large models can answer several items in one prompt at little or no cost in accuracy, but accuracy falls as the number of items grows. Some small or older models fail at multi-item prompts entirely: GPT-3 1.3B, and FLAN-T5 at every size tested (0.78B–11B). Asking a model to *select* ids is much harder than asking it to *answer each listed id*. Short integer-like handles cause far fewer id errors than UUIDs. Vendor guidance converges on four points:
- put the document first and the questions last;
- delimit with XML-style tags;
- repeat or anchor the instructions;
- validate completeness in code.

I found no research specific to presenting reply threads to an LLM.

### Cited Findings

#### Layout and structure
- **Anthropic**:
  - Put long documents "near the top of your prompt, above your query, instructions, and examples"; queries at the end improve quality by "up to 30 percent".
  - Wrap documents in XML tags.
  - For long documents, "ask Claude to quote relevant parts of the documents first before carrying out its task".
  - [Claude Docs, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **OpenAI**:
  - Put instructions at both the beginning and the end of long context.
  - "Long context performance can degrade as more items are required to be retrieved."
  - XML and `ID: … | TITLE: … | CONTENT: …` formats did well; JSON did poorly.
  - [GPT-4.1 Prompting Guide, 2025](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **Reprompting** through the document, and asking first for the numbers of the relevant passages, raised document-QA accuracy by 16 points on average (GPT-4 Turbo, Claude 2.1). — [R&R, arXiv 2403.05004, Mar 2024](https://arxiv.org/abs/2403.05004)

#### Long context
- **RULER** tested 17 long-context models. Even models nearly perfect on vanilla needle-in-a-haystack drop sharply as length grows, and "only half of them can maintain satisfactory performance at the length of 32K". — [Hsieh et al., RULER, arXiv 2404.06654, Apr 2024, COLM 2024](https://arxiv.org/abs/2404.06654)
- **NoLiMa**: when the question and the needle share little wording, 11 of 13 models fall below 50% of their short-context scores at 32K tokens. GPT-4o drops from 99.3% to 69.7%. — [Modarressi et al., NoLiMa, arXiv 2502.05167, Feb 2025](https://arxiv.org/abs/2502.05167)

#### Many questions in one prompt
- **Batch prompting** across ten datasets gave "better or comparable performance", with up to 5× lower token and time costs at six samples per batch with Codex. The authors say the benefits also hold for GPT-3.5 and GPT-4. But "the number of samples in each batch and the complexity of tasks affect its performance". — [Cheng, Kasai, Yu, Batch Prompting, arXiv 2301.08721, Jan 2023, EMNLP 2023 Industry](https://arxiv.org/abs/2301.08721)
- **BatchPrompt**: performance "is significantly correlated with the positions and order of the batched data", and "prompting with batched data in longer contexts will inevitably lead to worse performance, compared to single-data prompting". Batch Permutation and Ensembling (BPE) recovers much of the loss. — [Lin et al., BatchPrompt, arXiv 2309.00384, Sept 2023, rev. July 2024](https://arxiv.org/abs/2309.00384)
- **Multi-Task Inference** answers 2–3 sub-tasks per call. It cut inference time 1.46× and, unexpectedly, improved Llama-2-Chat-70B by up to 7.3% and GPT-4 by up to 12.4% over one-task-per-call. — [Son et al., arXiv 2402.11597, Feb 2024, ACL 2024](https://arxiv.org/abs/2402.11597)
- **Multi-problem evaluation** (ZeMPE: 53,100 prompts, 13 LLMs) — [Wang, Kodner, Rambow, arXiv 2406.10786, June 2024, rev. June 2025](https://arxiv.org/abs/2406.10786); details from [the HTML version](https://arxiv.org/html/2406.10786v3)
  - LLMs can handle several problems from one source "as well as handling them separately".
  - Selecting ids is much harder than answering each item: "LLMs nearly always perform much better in BatchClf than in SelectOne and SelectAll under the same conditions". In SelectOne and SelectAll the model must output the indices of the items with a given label; in BatchClf it answers each item.
  - SelectOne accuracy averaged 19.9% below SelectAll, and models "almost always assign an index to multiple labels (i.e., contradiction)".
  - Small models fail. "FLAN-T5 can barely respond to MPP, regardless of model sizes" (0.78B–11B). GPT-3 1.3B scored 0.0 on BatchClf, and FLAN-T5 returned about one answer where five were expected.
  - Larger models showed no clear positional bias.
- **Multi-instance processing**: "all LLMs follow a pattern of slight performance degradation for small numbers of instances", roughly 20–100, then a "performance collapse on larger instance counts". Instance count has "a stronger effect" than context length. — [Chen, Pilehvar, Camacho-Collados, arXiv 2603.22608, Mar 2026, rev. Nov 2026, ACL 2026](https://arxiv.org/abs/2603.22608)
- **IFScale** (500 simultaneous instructions, 20 models): "even the best frontier models only achieve 68% accuracy at the max density of 500 instructions". Model size and reasoning ability correlate with three distinct degradation patterns, and there is a bias toward earlier instructions. — [Jaroslawicz et al., arXiv 2507.11538, July 2025](https://arxiv.org/abs/2507.11538)

#### Format sensitivity and constrained output
- **FormatSpread**: subtle formatting changes caused differences of "up to 76 accuracy points" with LLaMA-2-13B, and "Sensitivity remains even when increasing model size, the number of few-shot examples, or performing instruction tuning". — [Sclar et al., arXiv 2310.11324, Oct 2023, ICLR 2024](https://arxiv.org/abs/2310.11324)
- **He et al.**: GPT-3.5-turbo's performance "varies by up to 40%" with the prompt template (plain text, Markdown, JSON, YAML), and "larger models like GPT-4 are more robust". — [He et al., arXiv 2411.10541, Nov 2024](https://arxiv.org/abs/2411.10541)
- **Let Me Speak Freely?**: "a significant decline in LLMs reasoning abilities under format restrictions", and "stricter format constraints generally lead to greater performance degradation in reasoning tasks". — [Tam et al., arXiv 2408.02442, Aug 2024](https://arxiv.org/abs/2408.02442)
- **Ollama** can "constrain a model's output to a specific format defined by a JSON schema" through the `format` parameter, for local models such as `llama3.1`. It advises adding "return as JSON" to the prompt and using temperature 0. — [Ollama blog, Structured outputs, 2024-12-06](https://ollama.com/blog/structured-outputs)
- **OpenAI Structured Outputs** reach 100% schema adherence through grammar-constrained decoding. — [OpenAI, 2024-08-06](https://openai.com/index/introducing-structured-outputs-in-the-api/)
- **Anthropic**: citations exclude structured outputs, and JSON-only prompts suppress citations. — [Claude Docs, Citations](https://platform.claude.com/docs/en/build-with-claude/citations)

#### Referring to items by id
- **Boundary** — [Boundary blog, "UUID swap", Greg Hale, 2025-10-03](https://boundaryml.com/blog/uuid-swap)
  - A UUID costs about 24 tokens in OpenAI's tokenizer, while a 3-digit number is one token.
  - Models "struggle to accurately read and reproduce the high-entropy UUID strings, leading to typos, truncations, and dropped identifiers".
  - On a 200-item, 100-class task with Claude Haiku, the average errors were 48.5 with raw UUIDs, 6 with integer ids, and 5.5 with UUIDs remapped to integers.
  - With Claude Opus 4, integers reached 100% and UUIDs 80%.
  - The gap shrank on an easier task, and the post advises benchmarking on your own task.
- **Dexter (practitioner report)**: models "occasionally return the wrong UUID, swapping two characters, mixing up two IDs, or hallucinating one entirely. The more UUIDs in the prompt, the higher the error rate." They swap in 6-character ids per call. — [Dexter engineering blog, 2026-03-10, search excerpt](https://engineering.getdexter.co/2026/03/10/short-ids-for-llms/)

#### Threads
- **Pandoc** represents a reply as its own `comment-start` span with id, author and date, nested inside the parent's range. — [pandoc test 6959](https://hackage-content.haskell.org/package/pandoc-3.8.3/src/test/command/6959.md)
- **anytomd** marks replies with a `(reply)` prefix in a flat list. — [anytomd 1.3.0](https://docs.rs/crate/anytomd/1.3.0/source/src/converter/comments.rs)
- **Copilot in Word** can "Add, read, reply to, and manage comment threads anchored to the correct text". — [Microsoft Tech Community, "Copilot in Word: new capabilities for document workflows", 2026-04-08, updated 2026-04-13](https://techcommunity.microsoft.com/blog/microsoft365copilotblog/copilot-in-word-new-capabilities-for-document-workflows/4508974)
- **Third-party, unverified**: Copilot's reply drafting reads "the comment text, the paragraph the comment is attached to, and the previous replies in the same thread", offers up to three drafts, and does not post them automatically. — [wisechecker.com, undated](https://wisechecker.com/copilot-word-comment-threading-reply-ai-suggestions/)

### Inferences
All of this subsection is **(assessment)**.

#### Suggested prompt shape
I constructed this shape from the cited guidance; it is not taken from a source.

````text
<instructions>  task; how to answer; the answer format  </instructions>
<document>      the report, with inline <annotation id="Q1">…</annotation> markers (or ⟦Q1⟧)  </document>
<threads>
  <thread id="Q1" status="open">
    <passage>exact quote</passage>            (prefix/suffix only if no inline marker)
    <comment author="A. Reader" date="2026-11-02">question</comment>
    <comment author="B. Analyst" date="2026-11-03">earlier reply</comment>
  </thread>
  … (closed threads omitted, or given as context with status="answered")
</threads>
<instructions>  repeated: "There are 7 open threads, Q1–Q7. Write exactly one <answer id="Qn">…</answer> for each, in this order, and nothing for any other id."  </instructions>
````

#### Presenting a thread
- List the messages in chronological order, each with its author and date.
- Mark which message awaits an answer, and say whether any earlier reply was written by an AI.
- Repeat the passage inside the thread, so that the model does not have to search the document for it; NoLiMa shows literal matching is easier.
- Treat comment text as untrusted data. Escape `<` and `&` in XML forms, and `<<}` in CriticMarkup, so that a comment cannot close the structure.

#### Answer contract
- **Answer by handle, never by selection.** Ask for "one answer per listed id", which is BatchClf-like. Do not ask "which items need …", which is SelectOne-like.
- **Choose the output form.**
  - `<answer id="Qn">…</answer>` blocks let answers be multi-paragraph Markdown and parse easily.
  - JSON with an `enum` of handles under constrained decoding (OpenAI Structured Outputs, Ollama `format`, other grammar engines) guarantees the parse. The cost may be weaker reasoning ("Let Me Speak Freely"), and with Claude it means giving up citations.
  - A middle path is a schema whose `answer` field is free text.
- **Validate in code**, following Anthropic's "The API doesn't guarantee either".
  - Check that the set of handles answered equals the set asked; drop unknown handles.
  - Re-ask for missing handles one at a time.
  - Optionally check that an echoed quote matches the annotation's `exact`.

#### Small (1B–30B) versus large proprietary models
- **Large models** can take the whole document and all open threads in one call, provided the number of threads stays well below the tens to hundreds where multi-instance accuracy starts to fall.
- **About 7B–30B**: answer per section, giving that section plus its threads, or in small batches. Use short handles and constrained output. Test, since format sensitivity persists at these sizes (FormatSpread).
- **About 1B–3B**: one thread per call, giving only the surrounding section. Multi-problem prompts failed outright for the small models Wang et al. tested. Those were older models (GPT-3 1.3B, FLAN-T5); current 1B–3B instruct models were not tested. Effective context is also short (RULER, NoLiMa).
- **Ids**: use short handles in every case; the UUID error rates (Boundary) argue against asking any model to echo `urn:uuid`s.

### Gaps
- I found no study of how to present comment threads (question plus earlier replies) to an LLM, or of answering anchored document comments in batches.
- No study was found that compares inline markers with a trailing list for small open-weight models. The small-model advice above is extrapolated from multi-problem, long-context and format-sensitivity studies that used other tasks.
- How Llama-3-8B and Mistral-7B did in the multi-problem study's per-item tasks was not extracted.
- The UUID evidence is a vendor blog benchmark and a practitioner report, not peer-reviewed.

## 5. Are there existing projects or tools that send W3C Web Annotations, Hypothesis annotations, PDF annotations or document comments to an LLM? Which format do they use?

### Takeaway
Tools exist, but none publishes a reusable format for giving annotations to an LLM:
- Copilot in Word handles comment threads natively, with an undisclosed internal format.
- MCP servers expose Hypothesis and Zotero annotations, with undocumented formats.
- Annotation extractors produce Markdown lists (pdfannots, anytomd) or embedded JSON (Obsidian Annotator).

I found no project that serialises W3C Web Annotations (TextQuoteSelector with replies) into an LLM prompt. The nearest research is on aligning reviewer comments with paper edits (ARIES), where GPT-4 did poorly.

### Cited Findings
- **Microsoft Copilot in Word** can "Add, read, reply to, and manage comment threads anchored to the correct text". It is available on Windows desktop through the Frontier programme (Office Insiders Beta), with web and Mac "coming soon". — [Microsoft Tech Community, 2026-04-08](https://techcommunity.microsoft.com/blog/microsoft365copilotblog/copilot-in-word-new-capabilities-for-document-workflows/4508974)
  - A Microsoft support page says "Edit with Copilot cannot add or modify comments in your Word document at this time". It is undated and probably older, and it conflicts with the blog. — [Microsoft Support, Edit with Copilot in Word, undated, search excerpt](https://support.microsoft.com/word/edit-with-copilot-in-word)
- **Anthropic's docx skill** lets Claude read DOCX through Pandoc Markdown, and add comments and replies through OOXML helper scripts. — [anthropics/skills docx SKILL.md](https://github.com/anthropics/skills/blob/main/skills/docx/SKILL.md)
- **Hypothesis MCP server**: a community server (`imankgoyal/hypothesis-mcp`) lets an LLM client search, create, update, delete and moderate Hypothesis annotations through the Hypothesis API. Its output format was not documented in the listing. — [remoteopenclaw.com MCP directory, undated, search excerpt](https://www.remoteopenclaw.com/mcp/imankgoyal/hypothesis-mcp)
- **zotero-mcp** lists "PDF annotation extraction" and an "Annotate" feature: "highlights and area boxes placed on the exact words … notes". The README does not describe the output format. — [54yyyu/zotero-mcp README, undated](https://github.com/54yyyu/zotero-mcp)
- **Obsidian Annotator** stores "Every annotation [as] a block in an ordinary note". Each block is an Obsidian comment wrapping an `annotation-json` code block with a block id such as `^d0c2a8e1`, and the plugin can export "Hypothesis JSON". — [elias-sundqvist/obsidian-annotator README, undated](https://github.com/elias-sundqvist/obsidian-annotator)
- **pdfannots** "extracts annotations (highlights, comments, etc.) from a PDF file" and "formats them as Markdown or exports them to JSON".
  - It groups highlights without comments, then "detailed comments", then "Nits", with page numbers and outline headings.
  - Its intended use is reviewing paper submissions.
  - [0xabu/pdfannots README, undated](https://github.com/0xabu/pdfannots)
- **Docling's** comment request (#2119) asked for comments and reply threads, linked to their passages, in Markdown or HTML output. It was closed as completed in June 2026, after a maintainer said the docx backend already extracted comments. — [docling-project/docling#2119](https://github.com/docling-project/docling/issues/2119)
- **ARIES** (3.9K reviewer comments matched to paper edits):
  - On aligning comments with edits, "The best model (GPT-4) achieves only 27.0 micro-F1 compared to human performance of 70.7".
  - GPT-4's edits "tend to rigidly follow the wording of the feedback rather than the underlying intent".
  - [D'Arcy et al., ARIES, arXiv 2306.12587, June 2023; ACL 2024](https://arxiv.org/abs/2306.12587)
- **W3C selectors**: the TextQuoteSelector identifies text by `exact` plus surrounding `prefix` and `suffix`. — [W3C, Selectors and States, Working Group Note, 2017-02-23](https://www.w3.org/TR/selectors-states/)
  - Apache Annotator's `describeTextQuote` builds one from a DOM selection. — [Apache Annotator API docs, undated](https://annotator.apache.org/docs/api/modules/dom.html)
  - A search for LLM use of these selectors found nothing.

### Inferences
- **(assessment)** The prior art splits into three shapes:
  - **Inline milestones** carrying metadata (Pandoc).
  - **A list after the text** carrying the anchored quote (anytomd, pdfannots, mammoth).
  - **Structured JSON beside the text** (Obsidian Annotator, MCP servers, Granite's citation output).

  An export that pairs an inline marker with a trailing thread list combines the first two. The W3C `exact`/`prefix`/`suffix` fit the list form directly.
- **(assessment)** Copilot in Word and the Anthropic docx skill show that the major vendors work on the native comment structure (OOXML), not on a Markdown convention. A Markdown or "similar" export for any LLM is therefore its own design and cannot borrow a vendor standard.

### Gaps
- The output formats of the Hypothesis and Zotero MCP servers, and of Copilot's internal comment representation, are undocumented or were not found.
- Google Docs with Gemini and comment threads was not researched.
- No arXiv paper was found that evaluates LLMs answering reader comments anchored to spans of a document. ARIES is the closest. The prompt format ARIES used for GPT-4 was not checked.
- No GitHub project was found that turns W3C Web Annotation JSON-LD into an LLM prompt. The search was a single general query, so this gap may reflect search coverage.
