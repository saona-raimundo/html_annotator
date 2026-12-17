# Document-to-LLM converters: output formats, Markdown flavours and conventions (December 2026)

Compiled 2026-12-16. Each source's date is given where the page shows one; "n.d." means the page shows no date (read in December 2026). Claims marked *(search summary)* come from a search engine's summary of the linked page, not from reading the page itself, so they are less certain. *[older]* flags material from 2023 to early 2025 that may be out of date.

## 1. What each tool produces, and the rationale it states (including 2025–2026 newcomers and changes)

### Takeaway
Nearly every converter's main output is Markdown. Most pair it with a JSON envelope or tree that carries metadata, page geometry and extracted assets. Where a tool states a rationale, it is token economy and Markdown being "close to plain text" while keeping headings, lists and tables. No tool cites evidence that Markdown improves an LLM's answers. Since 2025 the frontier has moved to small vision-language OCR models (olmOCR 2, PaddleOCR-VL, DeepSeek-OCR, Chandra, MinerU, Granite Docling) that write Markdown with LaTeX math and HTML tables. In 2026 IBM and the LF AI & Data Foundation began standardising an XML-based alternative, DocLang.

### Cited Findings

**Microsoft MarkItDown** (README n.d.; latest release 0.1.10, 2026-12-03)
- It describes itself as "a lightweight Python utility for converting various files to Markdown" for LLM and text-analysis pipelines. Its "Why Markdown?" section says "Markdown is extremely close to plain text, with minimal markup or formatting" but still represents structure, and that Markdown conventions are "highly token-efficient". — [MarkItDown README](https://github.com/microsoft/markitdown)
- The output "is meant to be consumed by text analysis tools" and "may not be the best option for high-fidelity document conversions for human consumption." — [README](https://github.com/microsoft/markitdown)
- Inputs: PDF, PowerPoint, Word, Excel, images (EXIF metadata and captioning), audio (EXIF and speech transcription), HTML, CSV/JSON/XML, ZIP, YouTube URLs and EPUB. Options: LLM image descriptions; a `markitdown-ocr` plugin that "adds OCR support to PDF, DOCX, PPTX, and XLSX converters"; Azure Document Intelligence; and a `markitdown-mcp` package. — [README](https://github.com/microsoft/markitdown)
- Version 0.1.10 was released 2026-12-03. Extras: `pdf`, `docx`, `pptx`, `xlsx`, `xls`, `outlook`, `az-doc-intel`, `az-content-understanding`, `audio-transcription`, `youtube-transcription`. — [PyPI](https://pypi.org/project/markitdown/)

**IBM Docling** (docs n.d.; an LF AI & Data Foundation project)
- Docling parses PDF, DOCX, PPTX, XLSX, HTML, EPUB, email, calendar, audio, video and images into "a unified, expressive DoclingDocument representation format". It exports to "Markdown, HTML, WebVTT, DocLang, DocTags and lossless JSON", supports VLMs such as GraniteDocling, and offers an MCP server. The docs give no rationale for offering several formats. — [Docling docs](https://docling-project.github.io/docling/)
- SmolDocling (submitted 2025-03-14) is a 256M-parameter VLM for end-to-end conversion. It generates "DocTags, a new universal markup format that captures all page elements in their full context with location". — [arXiv 2503.11576](https://arxiv.org/abs/2503.11576)
- Granite Docling V2 (submitted 2026-11-27) is two compact VLMs: 500M (from Granite 4.0 350M) and 2B (from Granite 4.0 1B). They convert page images to DocLang. — [arXiv 2611.37727](https://arxiv.org/abs/2611.37727)

**Jina Reader (r.jina.ai) and ReaderLM** (README with a dated log from 2024-04 to 2026-04)
- Reader's stated purpose: "Convert any URL to an LLM-friendly input with a simple prefix" (`https://r.jina.ai/`), for agent and RAG systems. It uses headless Chrome/Puppeteer, `readability` for the default Markdown path, PDF.js for PDFs and LibreOffice for MS Office files. Since 2025-12, files can be POSTed directly. In 2026-04 the open-source branch was resynced with the SaaS code and made stateless. — [Reader README](https://github.com/jina-ai/reader)
- The `x-respond-with` header selects the output: `markdown`, `html`, `text`, `screenshot`, `pageshot`, `frontmatter` or `markdown+frontmatter`. Other headers include `x-target-selector`, `x-token-budget`, `x-max-tokens`, `x-markdown-chunking`, `x-retain-images`, `x-retain-links`, `x-with-generated-alt`, `x-with-links-summary`, `x-with-images-summary` and `x-md-*` style options. — [README](https://github.com/jina-ai/reader)
- ReaderLM-v2 (2025-01-15) *[older]*:
  - What it is: 1.5B parameters, built on Qwen2.5-1.5B-Instruct, up to 512K tokens of input plus output. It converts HTML to Markdown, and HTML to JSON against a given schema.
  - Approach: v1 (reader-lm-0.5b/1.5b, September 2024) treated conversion as "a 'selective-copy' task", v2 as "a true translation process". Jina says training only on rule-based conversions would "mimic the regex patterns and heuristics used by Jina Reader".
  - Results: in Jina's limited evaluation, "our Reader API still remains the best option for HTML to markdown conversion". Jina claims ReaderLM-v2 beats GPT-4o, which often omits "portions from the beginning and end of the text" on long pages.
  - Licence: CC BY-NC 4.0.
  - Source: [Jina blog](https://jina.ai/news/readerlm-v2-frontier-small-language-model-for-html-to-markdown-and-json/)

**Firecrawl** (docs n.d.; API v2)
- Stated purpose: "Turn any URL into clean Markdown or structured data for AI agents, including JS-heavy pages and dynamic apps." — [Firecrawl scrape docs](https://docs.firecrawl.dev/features/scrape)
- `formats` include `markdown`, `summary`, `html`, `rawHtml`, `rawBase64`, `screenshot`, `links`, `images`, `json`, `branding`, `product`, `parse`, `audio`, `video`, `network` and `query`. `markdown` accepts `includeLinks` and `includeImages` (both default true) and `sourcePreference`. — [Firecrawl scrape docs](https://docs.firecrawl.dev/features/scrape)
- Metadata is returned beside the Markdown, in `data.metadata`:
  - All pages: title, description, language, keywords, robots, og:* fields, sourceURL, statusCode, contentType.
  - HTML pages also: canonicalUrl, author, alternates, headings, jsonLd and `markdownSource`. The page does not explain `markdownSource`.
  - Source: [docs](https://docs.firecrawl.dev/features/scrape)

**Crawl4AI** (docs labelled v0.9.x, but also "Last Updated: 2025-01-01")
- DefaultMarkdownGenerator uses an "HTML-to-Text Conversion (Forked & Modified)" with html2text-style options. Its result fields:
  - `raw_markdown`.
  - `markdown_with_citations`, which "moves links to reference-style footnotes".
  - `references_markdown`.
  - `fit_markdown`, the output after a content filter.
  - `fit_html`.
  - Source: [Crawl4AI docs](https://docs.crawl4ai.com/core/markdown-generation/)
- Content filters: PruningContentFilter (deprecated in favour of PruningContentFilterLXML), BM25ContentFilter (ranks blocks against a query) and LLMContentFilter. — [Crawl4AI docs](https://docs.crawl4ai.com/core/markdown-generation/)

**Marker and Chandra (Datalab)** (READMEs n.d.)
- "Marker converts documents to markdown, JSON, chunks, and HTML quickly and accurately." Inputs: PDF, image, PPTX, DOCX, XLSX, HTML, EPUB. — [Marker README](https://github.com/datalab-to/marker)
- Outputs:
  - JSON is "a tree-like structure, with the leaf nodes being blocks", with keys `id`, `block_type`, `html`, `polygon` and `children`.
  - "Chunks" is a flat list of top-level blocks with their HTML, meant for RAG.
  - Every format carries `table_of_contents` and `page_stats` metadata.
  - Headers and footers are removed by default.
  - Source: [Marker README](https://github.com/datalab-to/marker)
- `--use_llm` uses Gemini by default (`gemini-3.5-flash`), or Vertex, Ollama, Claude, OpenAI-compatible endpoints, Azure OpenAI or OpenRouter. It merges tables across pages, handles inline math, formats tables and extracts form values. — [Marker README](https://github.com/datalab-to/marker)
- The README says the code is Apache 2.0 and the weights use a modified OpenRAIL-M licence. Its benchmark scores (OmniParseBench, olmOCR-bench) are self-reported. — [Marker README](https://github.com/datalab-to/marker)
- Chandra is Datalab's OCR model, released 10/2025; Chandra OCR 2 followed in 3/2026. It "converts images and PDFs into structured HTML/Markdown/JSON", the JSON giving layout blocks with bounding boxes. Chandra 2 scores 85.8 on olmOCR-bench. — [Chandra README](https://github.com/datalab-to/chandra)

**Meta Nougat and Mathpix Markdown** *[older: Nougat dates from 2023]*
- Nougat saves each PDF as `.mmd`, "the lightweight markup language, mostly compatible with Mathpix Markdown". It "understands LaTeX math and tables". Code is MIT, weights CC-BY-NC. The paper is arXiv 2308.13418 (2023). Model tags are 0.1.0-small and 0.1.0-base, and the repository lists no releases. — [Nougat repo](https://github.com/facebookresearch/nougat)
- Mathpix Markdown is "a superset of Markdown that adds helpful syntax for the STEM community", borrowing LaTeX syntax. It adds equations rendered by MathJax, LaTeX `tabular` tables for "complex, nested tables", figure referencing, SMILES chemistry, abstracts and author lists. — [Mathpix Markdown overview](https://mathpix.com/docs/mathpix-markdown/overview)

**Mistral OCR**
- The original model was announced 2025-03-06. It extracts "content in an ordered interleaved text and images" and handles "mathematical expressions, tables, and advanced layouts such as LaTeX formatting". Mistral pitched it for RAG and for "doc-as-prompt" structured JSON. The page now says "Mistral OCR is no longer maintained". — [Mistral announcement](https://mistral.ai/news/mistral-ocr)
- The current API "returns the text of each page as Markdown in a JSON response". Each `pages[]` entry holds `markdown`, `images`, `dimensions`, `tables`, `hyperlinks`, `header`, `footer`, `confidence_scores` and `blocks`. Models are `mistral-ocr-latest`, `mistral-ocr-2512` (OCR 3) and `mistral-ocr-4-1` (OCR 4.1, needed for `blocks`). — [Mistral OCR docs](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
- OCR 3 (`mistral-ocr-2512`): blog post 2025-12-17, API release note 2025-12-18. It added `table_format` (markdown or html) and separate header/footer extraction *(search summary)*. — [release note](https://docs.mistral.ai/resources/release-notes/2025-12-18-ocr-3-and-ocr-api-enhancements), [Mistral blog](https://mistral.ai/news/mistral-ocr-3)
- OCR 4.1: release note dated 2026-07-16, generally available 2026-08-31. It adds paragraph-level bounding boxes, block labels and block confidence scores *(search summary; third-party coverage gives other launch dates)*. — [release note](https://docs.mistral.ai/resources/release-notes/2026-07-16-ocr-4-1-release), [GA note](https://docs.mistral.ai/resources/release-notes/2026-08-31-ocr-4-1-general-availability)

**Unstructured** (docs n.d.)
- Unstructured outputs a list of typed elements, not Markdown. Its rationale: "Instead of treating all documents like a wall of plain text, Unstructured preserves the semantic structure of the documents", so that users can, for example, drop headers and footers. — [Unstructured docs](https://docs.unstructured.io/open-source/concepts/document-elements)
- Element types include Title, NarrativeText, ListItem, Table, Image, Formula, FigureCaption, Header, Footer, PageBreak, CodeSnippet and PageNumber. — [Unstructured docs](https://docs.unstructured.io/open-source/concepts/document-elements)
- Metadata fields include `text_as_html` (tables), `image_base64`, `coordinates`, `page_number`, `parent_id`, `category_depth`, `languages`, `links` and emphasis. — [Unstructured docs](https://docs.unstructured.io/open-source/concepts/document-elements)

**LlamaParse and LiteParse (LlamaIndex)**
- Parse v2 has four tiers: `fast` (no AI model), `cost_effective`, `agentic` and `agentic_plus`. It outputs page Markdown, a typed `items` tree (table items carry `rows`, `csv`, `html` and `md`) and an optional XLSX workbook. — [LlamaParse tables docs](https://developers.llamaindex.ai/llamaparse/parse/features/tables/)
- Parse v1 is deprecated. In v1, the no-AI mode returned only text: "no markdown is returned". The agent modes produced "high-fidelity markdown, including support for LaTeX-formatted equations and Mermaid-formatted diagrams". — [v1 parsing modes](https://developers.llamaindex.ai/llamaparse/parse/v1/presets_and_modes/advance_parsing_modes/index.md)
- LiteParse runs "entirely locally with no models using rule-based heuristics". "Markdown is a first-class output format alongside `text` and `json`". It targets LLM and RAG pipelines, where "clean, structured text matters more than exact visual fidelity". — [LiteParse docs](https://developers.llamaindex.ai/liteparse/guides/markdown/)

**Pandoc and Quarto**
- Pandoc is not built for LLMs, but it is the reference converter. Its Markdown writers:
  - `markdown` (Pandoc's Markdown).
  - `markdown_strict` ("original unextended Markdown").
  - `markdown_mmd` (MultiMarkdown).
  - `markdown_phpextra`.
  - `gfm`, `commonmark` and `commonmark_x` ("with extensions").
  - Also `djot`.
  - Source: [Pandoc manual](https://pandoc.org/MANUAL.html) (copyright 2006–2024; no version number in the parts read).
- Quarto 1.9 (2026-03-24): with `llms-txt: true`, a website gets an `llms.txt` index plus a `.llms.md` file for each HTML page. The docs say "HTML is converted to markdown using Pandoc". — [Quarto docs](https://quarto.org/docs/websites/website-llms.html), [Quarto 1.9 release post](https://opensource.posit.co/blog/2026-03-24_1.9-release/)

**2025–2026 newcomers (VLM OCR), and the benchmark that fixes their output format**
- OmniDocBench scores "the model's Markdown output of the entire PDF page parsing results". Formulas are compared as LaTeX (edit distance and CDM), tables as HTML or LaTeX (TEDS). — [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
- OmniDocBench versions: v1.5 on 2025-09-25, v1.6 on 2026-04-10, v1.7 on 2026-04-30. — [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
- OmniDocBench leaderboard in December 2026:
  - PaddleOCR-VL-1.8 (0.9B): 97.43, added 2026-12-07.
  - Ki-OCR (1.3B): 97.27.
  - Sangfor-OCR (1.2B): 97.12.
  - Best classic pipeline, MinerU-Pipeline: 86.47.
  - Source: [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
- olmOCR 2 (Ai2, October 2025) writes Markdown for structure, HTML for tables and LaTeX for equations. The first olmOCR (February 2025) used Markdown tables *(search summary)*. — [Ai2 blog](https://allenai.org/blog/olmocr-2), [olmOCR paper](https://arxiv.org/pdf/2502.18443)
- PaddleOCR-VL (Baidu, October 2025, 0.9B) post-processes its output into "structured Markdown and JSON" *(search summary)*. — [arXiv 2510.14528](https://arxiv.org/pdf/2510.14528)
- DeepSeek-OCR (paper 2025-10-21; 3B; MIT licence) takes the prompt `<image>\n<|grounding|>Convert the document to markdown.`. Its vLLM example whitelists the `<td>` and `</td>` tokens, which suggests HTML tables. — [DeepSeek-OCR model card](https://huggingface.co/deepseek-ai/DeepSeek-OCR)
- MinerU 4.x (docs © 2024–2026) writes `markdown.md`, `middle_json.json`, `structured_content.json` and an `images/` folder. — [MinerU output docs](https://opendatalab.github.io/MinerU/reference/output_files/)

### Inferences
- The dominant pattern is a Markdown body for the LLM plus a JSON sidecar or envelope for machines: metadata, page geometry, assets and confidence. Firecrawl, Mistral OCR, Marker, MinerU, LlamaParse and Docling all work this way.
- Converters that take HTML input (Jina Reader, Firecrawl, Crawl4AI, MarkItDown's HTML path, Quarto via Pandoc) are rule-based HTML-to-Markdown converters (Readability, Turndown, markdownify, html2text, Pandoc). Even Jina says its rule-based Reader still beats its own small LM on HTML. ML models dominate only where the input is page images (PDF or scans).
- The only rationales stated are token efficiency and keeping structure. None of the tools reviewed cites an evaluation showing that LLMs answer better from Markdown than from other formats (see section 5 for the evidence that does exist).

### Gaps
- Docling's own rationale for its several export formats. Its technical reports (arXiv 2408.09869, 2501.17887) were not read.
- Firecrawl's HTML-to-Markdown library, and how it writes tables, code and math, are not documented in the pages read.
- Version and date information for Unstructured was not found.
- The release date of the first Granite-Docling (258M) model was not verified.
- Other 2025 VLM OCR models (Nanonets-OCR2, dots.ocr and others) were not researched.

## 2. Which Markdown flavour each tool targets

### Takeaway
Almost no converter names a Markdown flavour. In practice they write CommonMark plus GFM pipe tables, then add things the GFM spec does not define: TeX math between dollar signs, raw HTML (for complex tables and for `<sup>`/`<sub>`), and HTML comments as placeholders. Only Pandoc lets the user choose a flavour (CommonMark, GFM, Pandoc Markdown, MultiMarkdown and others). Mathpix defines its own superset, and Nougat targets it. None of the reviewed tools targets MultiMarkdown except Pandoc's writer.

### Cited Findings
- **CommonMark.** The latest spec is 0.31.2 (2024-01-28). The two before it were 0.30 (2021-06-19) and 0.29 (2019-04-06). — [CommonMark spec](https://spec.commonmark.org/)
- **GFM spec, 0.29-gfm (2019-04-06)** *[old, but still the current spec]*:
  - "GFM is a strict superset of CommonMark."
  - Its extensions: tables, task list items, strikethrough, autolinks and disallowed raw HTML.
  - A table has "a single header row, a delimiter row separating the header from the data, and zero or more data rows".
  - "Block-level elements cannot be inserted in a table." The spec does not mention merged cells.
  - Source: [GFM spec](https://github.github.com/gfm/)
- **Math and footnotes are GitHub features documented outside the GFM spec.**
  - Math: `$…$`, `` $`…`$ ``, `$$…$$` and ```` ```math ```` blocks, rendered with MathJax. — [GitHub math docs](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/writing-mathematical-expressions)
  - Footnotes: `[^1]` (not supported in wikis). — [GitHub formatting docs](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)
  - Alerts: `> [!NOTE]`, TIP, IMPORTANT, WARNING, CAUTION. — [GitHub formatting docs](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)
  - Hidden content: content in HTML comments "will not appear in the rendered Markdown". — [GitHub formatting docs](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)
- **Pandoc.** The writer list is in section 1; the manual says to "use `markdown_github` only if you need extensions not supported in `gfm`". Extension lists for `commonmark`, `gfm` and `commonmark_x` "are defined relative to default commonmark". Math extensions:
  - `tex_math_gfm` "Supports two GitHub-specific formats for math".
  - `tex_math_single_backslash` reads `\(…\)`.
  - `tex_math_double_backslash` reads `\\(…\\)`.
  - `tex_math_dollars`: "Anything between two `$` characters will be treated as TeX math."
  - Source: [Pandoc manual](https://pandoc.org/MANUAL.html)
- **MarkItDown.** The README names no flavour. Its HTML converter subclasses `markdownify` and sets ATX (`#`) headings by default. — [README](https://github.com/microsoft/markitdown), [_markdownify.py](https://raw.githubusercontent.com/microsoft/markitdown/main/packages/markitdown/src/markitdown/converters/_markdownify.py)
- **Docling.**
  - Pipe tables come from `tabulate(..., tablefmt="github")`.
  - Single newlines become `"  \n"` (GFM-style hard breaks).
  - HTML comments serve as placeholders.
  - Math uses dollar signs.
  - Source: [Docling Markdown serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
- **Marker.**
  - It subclasses markdownify's `MarkdownConverter`, with `heading_style="ATX"` and `bullets="-"`.
  - Tables are pipe tables.
  - Raw HTML is used for `<sup>`, `<sub>` and `<span id=…>`.
  - Literal dollar signs are escaped as `\$`.
  - Source: [Marker Markdown renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
- **Jina Reader.** The `x-md-*` style headers map to `turndown-tweakable-options.ts`, which implies the Turndown library. No flavour is named. — [Reader README](https://github.com/jina-ai/reader)
- **Crawl4AI, Firecrawl, Mistral OCR and LlamaParse** say only "Markdown". Crawl4AI describes its options as html2text-like. — [Crawl4AI](https://docs.crawl4ai.com/core/markdown-generation/), [Firecrawl](https://docs.firecrawl.dev/features/scrape), [Mistral](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/), [LlamaParse](https://developers.llamaindex.ai/llamaparse/parse/features/tables/)
- **Nougat** writes Mathpix-compatible `.mmd`. Mathpix Markdown is "a superset of Markdown". — [Nougat](https://github.com/facebookresearch/nougat), [Mathpix](https://mathpix.com/docs/mathpix-markdown/overview)
- **Quarto `.llms.md`.** The docs name no flavour. They say tables, code blocks, callouts, tabsets and images become "standard markdown formats". — [Quarto docs](https://quarto.org/docs/websites/website-llms.html)

### Inferences
- The de facto "LLM Markdown" is:
  - the CommonMark core;
  - GFM pipe tables;
  - GitHub-style `$…$`/`$$…$$` math;
  - raw HTML where Markdown runs out (merged-cell tables, `<sup>`);
  - HTML comments for non-content markers.

  That combination is valid GitHub-rendered Markdown, but it is not GFM as specified, since math is outside the spec.
- No converter claims strict conformance to any spec. Being close to what GitHub renders, probably the largest Markdown source in training corpora, seems to matter more than spec purity. This is an inference: no source tested it.

### Gaps
- Whether Jina Reader uses the Turndown GFM plugin (tables, strikethrough) is not stated in the README.
- Firecrawl's converter configuration was not found.
- Which Pandoc writer and extensions Quarto uses to produce `.llms.md` is not documented in the pages read.

## 3. How each tool encodes math, tables, code, images and figures, footnotes, links and front matter

### Takeaway
The consensus encodings are:
- **Math:** TeX between `$…$` (inline) and `$$…$$` (display).
- **Tables:** GFM pipe tables for simple tables; HTML `<table>` with `rowspan`/`colspan` when cells are merged.
- **Code:** fenced blocks with a language tag.
- **Images:** `![alt](src)`, or a placeholder when no image is kept, optionally with a VLM-written description.
- **Metadata:** YAML front matter, or a JSON envelope outside the Markdown.

Footnotes have no consensus. No tool hands MathML to the LLM. Among the HTML-to-Markdown paths examined, only Pandoc documents MathML handling: it uses the `application/x-tex` annotation when present, and otherwise converts MathML to TeX. MarkItDown's custom HTML converter has no math handling.

### Cited Findings

#### Math
- **Docling** writes inline `$…$` and display `$$…$$`. When a formula wasn't decoded it writes `<!-- formula-not-decoded -->`. — [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
- **Marker.**
  - Code: defaults `inline_math_delimiters = ("$", "$")` and `block_math_delimiters = ("$$", "$$")`, both configurable. Display versus inline is decided by `display="block"` on its internal `<math>` element. Literal `$` is escaped as `\$`. — [Marker renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
  - README: Markdown output has "embedded LaTeX equations (fenced with `$$`)", and "Inline math is converted to LaTeX automatically in balanced mode". Marker's HTML output keeps equations in `<math>` tags. — [Marker README](https://github.com/datalab-to/marker)
- **MarkItDown, DOCX input.** Word OMML equations become LaTeX via `oMath2Latex`: `$…$` for inline `oMath`, `$$…$$` for `oMathPara`. This also applies in footnotes and endnotes. — [MarkItDown pre_process.py](https://raw.githubusercontent.com/microsoft/markitdown/main/packages/markitdown/src/markitdown/converter_utils/docx/pre_process.py)
- **MarkItDown, HTML input.** The custom markdownify converter has no math handling. — [_markdownify.py](https://raw.githubusercontent.com/microsoft/markitdown/main/packages/markitdown/src/markitdown/converters/_markdownify.py)
- **Mathpix.** Mathpix Markdown outputs use `\( … \)` and `\[ … \]` by default, while plain `.md` exports use dollar signs. The `math_inline_delimiters` and `math_display_delimiters` API options change this *(search summary)*. — [Mathpix API reference](https://docs.mathpix.com/reference/post-v3-pdf)
- **Mistral OCR.** The 2025 announcement cites LaTeX. The current docs list an `equation` block type but do not say how equations appear in the Markdown. — [announcement](https://mistral.ai/news/mistral-ocr), [docs](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
- **Other tools and the benchmark.**
  - LlamaParse v1 agent modes: LaTeX equations. — [LlamaParse v1](https://developers.llamaindex.ai/llamaparse/parse/v1/presets_and_modes/advance_parsing_modes/index.md)
  - olmOCR 2: LaTeX *(search summary)*. — [Ai2](https://allenai.org/blog/olmocr-2)
  - ReaderLM-v2 claims to handle "LaTex equations". — [Jina](https://jina.ai/news/readerlm-v2-frontier-small-language-model-for-html-to-markdown-and-json/)
  - OmniDocBench's ground truth for formulas is LaTeX. — [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
- **Pandoc's HTML reader, for `<math>` elements:**
  - It first looks for embedded TeX. The source comment reads "KaTeX and others include original TeX in annotation tag". `extractTeXAnnotation` matches `<annotation encoding="application/x-tex">` and uses that TeX directly, skipping MathML conversion.
  - Otherwise it converts the MathML with texmath (`writeTeX <$> readMathML`).
  - If conversion fails, it keeps the inner text in a span with class `math`.
  - Only `display="block"` yields display math.
  - `<script type="math/tex">` is also read.
  - HTML generated by MathJax and KaTeX (`mjx-chtml`, `katex-html`) is skipped.
  - Source: [pandoc Readers/HTML.hs](https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Readers/HTML.hs)
- **texmath alone ignores TeX annotations.** Inside `<semantics>` it uses the first (presentation) child. It falls back only to annotations with presentation-MathML encodings, never `application/x-tex`. — [texmath MathML reader](https://raw.githubusercontent.com/jgm/texmath/master/src/Text/TeXMath/Readers/MathML.hs)
- **Pandoc and MathJax pages.** The `tex_math_*` extensions "can also be used with HTML input", which is "handy for reading web pages formatted using MathJax". — [Pandoc manual](https://pandoc.org/MANUAL.html)
- **TeX annotations in practice.** KaTeX output and Pandoc's MathML output carry the source TeX in an `application/x-tex` annotation, and tools exist that harvest it. Without the annotation, MathML-to-LaTeX conversion is needed and its accuracy varies *(search summary)*. — [MathML with Pandoc, 2025-05](https://leancrew.com/all-this/2025/05/mathml-with-pandoc/), [Html2md](https://laussy.org/Html2md)

#### Tables
- **GFM spec:** one header row, no block-level content in cells, no merged cells. — [GFM spec](https://github.github.com/gfm/)
- **Pandoc manual.** Pipe-table cells "cannot contain block elements like paragraphs and lists, and cannot span multiple lines". Grid tables allow cells to span rows and columns; multiline tables do not. — [Pandoc manual](https://pandoc.org/MANUAL.html)
- **Pandoc's Markdown writer** tries, in order:
  1. a simple table;
  2. a pipe table, if all cells are simple;
  3. a multiline table;
  4. a grid table;
  5. a pipe table with no row or column spans;
  6. raw HTML (`-- HTML fallback`), if `raw_html` is enabled;
  7. an approximate pipe table, for simple cells with spans;
  8. otherwise, the placeholder `[TABLE]`.

  Source: [pandoc Writers/Markdown.hs](https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Writers/Markdown.hs)
- **Docling.**
  - Pipe tables (`tablefmt="github"`).
  - In cells, `|` becomes `&#124;` and newlines become spaces.
  - Stacked headers are joined with `" - "`, and numeric columns are right-aligned.
  - `compact_tables` is optional.
  - Chart data is rendered as a Markdown table (`enable_chart_tables`).
  - Source: [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
- **Marker.** Pipe tables, with positions covered by a span filled with empty cells. The option `html_tables_in_markdown` (default False) will "Return tables formatted as HTML, instead of in markdown". — [Marker renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
- **Mistral OCR.** By default tables stay inline in the Markdown. With `table_format`, each table moves into `tables[]` and a placeholder such as `[tbl-0.html](tbl-0.html)` is left behind. `html` keeps `rowspan`/`colspan`; `markdown` turns merged cells into empty cells in a rectangular grid. — [Mistral OCR docs](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
- **LlamaParse.**
  - `output_tables_as_markdown`: `true` gives pipe tables, `false` keeps HTML `<table>`.
  - The docs explain: "Pipe tables are simpler but cannot represent merged cells; HTML can, with `colspan`." Their default `agentic` example returns HTML.
  - Other options: `merge_continued_tables`, `compact_markdown_tables` and `markdown_table_multiline_separator`.
  - Source: [LlamaParse tables](https://developers.llamaindex.ai/llamaparse/parse/features/tables/)
- **Unstructured.** A Table element keeps raw text in `text` and the HTML in `metadata.text_as_html`. — [Unstructured](https://docs.unstructured.io/open-source/concepts/document-elements)
- **Benchmark and VLM OCR.**
  - OmniDocBench: table ground truth is in HTML and LaTeX; LaTeX predictions are converted to HTML with LaTeXML before TEDS scoring. — [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
  - olmOCR 2: HTML tables *(search summary)*. — [Ai2](https://allenai.org/blog/olmocr-2)
  - DeepSeek-OCR: `<td>` cell tokens. — [model card](https://huggingface.co/deepseek-ai/DeepSeek-OCR)
- **Nougat and Mathpix:** LaTeX `tabular`. — [Nougat](https://github.com/facebookresearch/nougat), [Mathpix](https://mathpix.com/docs/mathpix-markdown/overview)

#### Code
- **Docling.** The fence is at least three backticks, and longer than any backtick run inside the code. The lowercased language follows the fence when known. — [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
- **Marker.** Markdown code is "fenced with triple backticks", and HTML output uses `pre`. The renderer also emits ```` ```chem ```` fences for chemical structures and preserves whitespace inside `pre`. — [Marker README](https://github.com/datalab-to/marker), [renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
- **Crawl4AI** preserves code blocks, with the options `mark_code` and `handle_code_in_pre`. — [Crawl4AI](https://docs.crawl4ai.com/core/markdown-generation/)
- **ReaderLM-v2** claims to handle "code fences". — [Jina](https://jina.ai/news/readerlm-v2-frontier-small-language-model-for-html-to-markdown-and-json/)
- **Pandoc** supports `fenced_code_blocks` (tildes), `backtick_code_blocks` and `fenced_code_attributes`. — [Pandoc manual](https://pandoc.org/MANUAL.html)
- **OpenAI's GPT-4.1 prompting guide:** "Use inline backticks or backtick blocks to precisely wrap code". — [OpenAI cookbook](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)

#### Images and figures
- **Docling.**
  - Default: the placeholder `<!-- image -->`.
  - Embedded mode: `![Image](data:image/png;base64,…)`.
  - Referenced mode: `![Image](uri)`.
  - Picture captions go before the image by default (`standard_after=False`), and picture classification is included.
  - With `mark_annotations`, machine annotations such as descriptions are wrapped as `<!--<annotation kind="…">-->…<!--<annotation/>-->`.
  - Source: [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
- **MarkItDown, HTML input.**
  - Images become `![alt](src)`.
  - Data URIs are cut to their media-type prefix unless `keep_data_uris` is set.
  - Lazy-loaded `data-src` is used when present.
  - Inline images are reduced to their alt text unless the parent element is whitelisted.
  - LLM image descriptions are optional.
  - Source: [_markdownify.py](https://raw.githubusercontent.com/microsoft/markitdown/main/packages/markitdown/src/markitdown/converters/_markdownify.py), [README](https://github.com/microsoft/markitdown)
- **Jina Reader.**
  - Images stay as `![alt](url)` by default.
  - `x-with-generated-alt` has a VLM caption images that lack alt text, written as `![Image [idx]: [VLM_caption]](img_URL)`.
  - `x-retain-images` accepts `all`, `none` or `alt`.
  - `x-with-images-summary` appends a list of the images.
  - Source: [Reader README](https://github.com/jina-ai/reader)
- **Firecrawl.** `includeImages` defaults to true; `false` will "omit Markdown image references". — [Firecrawl](https://docs.firecrawl.dev/features/scrape)
- **Marker.** Images are saved as files and linked from the Markdown, and stored as base64 in the JSON. With LLM mode, images can be replaced by a description. — [Marker README](https://github.com/datalab-to/marker)
- **Mistral OCR.** Placeholders such as `![img-0.jpeg](img-0.jpeg)` match an `id` in `images[]`. Image data is included as base64 only when `include_image_base64` is set. — [Mistral docs](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
- **LiteParse.** "raster images are emitted as Markdown placeholders". Image bytes are extracted only with `--extract-images`. — [LiteParse](https://developers.llamaindex.ai/liteparse/guides/markdown/)
- **Chandra** "Extracts images and diagrams, and adds captions and structured data". — [Chandra](https://github.com/datalab-to/chandra)
- **Unstructured** has an Image element with `image_base64` and a separate FigureCaption element. — [Unstructured](https://docs.unstructured.io/open-source/concepts/document-elements)
- **LlamaParse** writes diagrams as Mermaid in v1 agent modes, and its docs say charts become table data. — [LlamaParse v1](https://developers.llamaindex.ai/llamaparse/parse/v1/presets_and_modes/advance_parsing_modes/index.md), [tables docs](https://developers.llamaindex.ai/llamaparse/parse/features/tables/)
- **Pandoc.** "An image with nonempty alt text, occurring by itself in a paragraph, will be rendered as a figure with a caption" (`implicit_figures`). Otherwise the writer renders a figure as raw HTML, or as a div with class `figure` when raw HTML is off. — [Pandoc manual](https://pandoc.org/MANUAL.html), [Markdown writer](https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Writers/Markdown.hs)
- **Quarto `.llms.md`:** images are converted to "standard markdown formats". — [Quarto docs](https://quarto.org/docs/websites/website-llms.html)

#### Footnotes, links, front matter and page furniture
- **Footnotes.**
  - Marker marks them with superscripts (`<sup>`). — [Marker README](https://github.com/datalab-to/marker), [renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
  - Docling writes each footnote as its own paragraph, with no `[^n]` syntax. — [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
  - Pandoc and GitHub use `[^1]`; Pandoc notes may not appear inside other blocks such as lists or tables. — [Pandoc manual](https://pandoc.org/MANUAL.html), [GitHub docs](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax)
- **Links.**
  - Docling: `[text](url)`. — [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)
  - MarkItDown drops links whose scheme is not http, https or file, keeping the text, and writes `<url>` autolinks when the text equals the URL. — [_markdownify.py](https://raw.githubusercontent.com/microsoft/markitdown/main/packages/markitdown/src/markitdown/converters/_markdownify.py)
  - Marker escapes brackets and parentheses in link text. — [renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
  - Jina Reader: `x-retain-links` accepts `all`, `none`, `text` or `gpt-oss`, and `x-with-links-summary` appends a deduplicated list of links. — [Reader README](https://github.com/jina-ai/reader)
  - Crawl4AI: `markdown_with_citations` moves links to numbered references; `ignore_links` and `skip_internal_links` are options. — [Crawl4AI](https://docs.crawl4ai.com/core/markdown-generation/)
  - Firecrawl: `includeLinks`. — [Firecrawl](https://docs.firecrawl.dev/features/scrape)
  - Mistral OCR returns `hyperlinks` per page in the JSON. — [Mistral](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
  - Quarto rewrites internal links from `.html` to `.llms.md`, anchors included. — [Quarto](https://quarto.org/docs/websites/website-llms.html)
- **Front matter and metadata.**
  - Jina Reader's `frontmatter` mode returns a YAML block (title, description, url) before the Markdown. Its default text response starts with `Title:` and `URL Source:` lines. — [Reader README](https://github.com/jina-ai/reader)
  - MarkItDown: "Models that return structured fields prepend them to the Markdown as YAML front matter." — [MarkItDown README](https://github.com/microsoft/markitdown)
  - The olmOCR 2 prompt asks for "a front matter section on top" with `primary_language`, `is_rotation_valid`, `rotation_correction`, `is_table` and `is_diagram` *(search summary)*. — [olmOCR2 vLLM script](https://huggingface.co/datasets/NealCaren/ocr-scripts/blob/main/olmocr2-vllm.py)
  - Pandoc: a YAML metadata block is "delimited by a line of three hyphens (`---`) at the top". — [Pandoc manual](https://pandoc.org/MANUAL.html)
  - Firecrawl, Mistral OCR and Marker keep metadata in JSON beside the Markdown. — [Firecrawl](https://docs.firecrawl.dev/features/scrape), [Mistral](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/), [Marker](https://github.com/datalab-to/marker)
- **Page furniture.**
  - Marker drops headers and footers by default (`--keep_headers_footers` keeps them). When paginating, it inserts `{page_id}` followed by 48 hyphens between pages. — [Marker README](https://github.com/datalab-to/marker), [renderer](https://raw.githubusercontent.com/datalab-to/marker/master/marker/renderers/markdown.py)
  - Mistral OCR: `extract_header` and `extract_footer` move them into JSON fields. — [Mistral](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
  - Docling: optional `page_break_placeholder`, for example `<!-- page break -->`. — [Docling serializer](https://raw.githubusercontent.com/docling-project/docling-core/main/docling_core/transforms/serializer/markdown.py)

### Inferences
- For HTML that carries MathML with a TeX annotation (KaTeX or Pandoc `--mathml` style), the established practice is the one Pandoc follows: emit the annotation's TeX between `$…$` or `$$…$$`, choosing display from `display="block"`.
  - LLM-oriented tools, benchmarks and GitHub all converge on dollar-delimited TeX. No tool gives MathML to the LLM.
  - Generic HTML-to-Markdown libraries (markdownify, html2text, Turndown) showed no MathML handling in the code and docs read. They would most likely flatten `<math>` to its text, concatenating the rendered-glyph text with the TeX source. This is untested.
- No tool documents what it does with inline SVG figures. Where an image is not carried, the LLM gets only the caption and alt text, unless a description is generated (Jina's `x-with-generated-alt`, MarkItDown's and Marker's LLM descriptions). Placeholders written as HTML comments (Docling) or as links (Mistral) are the established ways to mark that an image was there.
- Pipe tables cost fewer tokens than HTML, which matters at 8k–32k context. Every tool that handles merged cells either switches to HTML (LlamaParse, Mistral, Pandoc, Marker's option) or fills the spans with empty cells (Marker, Mistral's markdown mode), losing the structure.
- Footnote syntax is the least standardised element. `[^n]` is what GitHub and Pandoc render. Converters themselves mostly inline footnotes as paragraphs or superscripts.
- Docling's HTML-comment wrappers for machine annotations (`<!--<annotation kind=…>-->`) are the closest precedent found for marking non-content information inside LLM-bound Markdown. It is a converter convention, not a standard.

### Gaps
- How Jina Reader, Firecrawl, Crawl4AI and Docling's HTML backend handle `<math>`/MathML. The part of Docling's HTML backend that was read showed no `<math>` handling; the rest of the file was not read.
- How Quarto's `.llms.md` renders math, figures and cross-references is not documented.
- The math delimiters in current Mistral OCR output are not documented.
- Whether Docling's Markdown tables duplicate or blank merged cells was not found.
- How Jina Reader and Firecrawl write code-block languages and tables was not found.
- No empirical evidence was found on whether small open-weight models read `$…$` TeX better than Unicode text or MathML.

## 4. The llms.txt proposal and other "Markdown for agents" conventions

### Takeaway
llms.txt was proposed by Jeremy Howard on 2024-09-03 and is now at v2.1 (text modified 2026-11-28). It is widely published, mostly by site builders and documentation platforms. But server-log studies through mid-2026 find that AI systems rarely fetch it, and Google says Search ignores it. The conventions with more traction all reinforce Markdown as the format agents receive:
- per-page Markdown, through `.md` URLs, `rel="alternate" type="text/markdown"`, `Accept: text/markdown` negotiation and "copy page as Markdown" buttons;
- full-content dumps (`llms-full.txt`);
- AGENTS.md, for code repositories.

### Cited Findings

**The proposal**
- Proposed by Jeremy Howard on 2024-09-03. The current text is "v2.1 of the proposal", modified 2026-11-28, and links to a separate "Changes" page for what changed since v1. — [llmstxt.org/index.md](https://llmstxt.org/index.md)
- Rationale: web pages are built for people, so converting them to clean text is "difficult and imprecise"; "Agents are best served by concise, expert-level information gathered in a single, accessible location." — [llmstxt.org](https://llmstxt.org/)
- Structure, at `/llms.txt` or optionally a subpath:
  - an H1 with the project name ("the only required section");
  - a blockquote summary;
  - an optional `Base URL:` line;
  - detail blocks (H1 and H2 reserved);
  - H2 sections holding "file lists" of `[name](url)` links, each optionally followed by `: notes`.

  The current text, as read, gives an "Optional" section no special meaning. — [llmstxt.org](https://llmstxt.org/), [index.md](https://llmstxt.org/index.md)
- Per-page Markdown: sites should provide "a clean markdown version of those pages at the same URL as the original page", by appending `.md` or replacing the extension, with `index.md` for URLs without a file name. Discovery is through `rel="alternate" type="text/markdown"` (the page's Markdown) and `rel="describedby"` (the covering llms.txt), as HTML `<link>` elements or HTTP `Link:` headers. — [index.md](https://llmstxt.org/index.md)
- Relation to other files: "robots.txt and `llms.txt` have different purposes": robots.txt states what automated access is acceptable, while llms.txt is used on demand at inference. llms.txt is not a substitute for sitemap.xml. — [llmstxt.org](https://llmstxt.org/)
- Generators and adopters listed by the spec site:
  - Platforms: Mintlify, GitBook, Yoast SEO, AIOSEO and Wix.
  - Plugins: `vitepress-plugin-llms`, `docusaurus-plugin-llms`, Drupal, PHP and an MCP server.
  - Directories: llmstxt.site, directory.llmstxt.cloud and llmstxthub.com.
  - The site says OpenAI, Anthropic and Gemini publish llms.txt files for their developer docs.
  - Source: [llmstxt.org](https://llmstxt.org/)
- `llms-full.txt` (the whole site as one Markdown file) is not in the spec text read. Mintlify says it developed the file with Anthropic *(search summary)*. Mintlify's own study says Anthropic asked Mintlify to implement both files. — [Mintlify blog](https://mintlify.com/blog/simplifying-docs-with-llms-txt), [Mintlify study](https://www.mintlify.com/blog/how-often-do-llms-visit-llms-txt)
- What Mintlify generates automatically:
  - `/llms.txt` and `/llms-full.txt`, with copies under `/.well-known/`.
  - `.md` versions of pages, linked from llms.txt.
  - `rel="alternate"; type="text/markdown"` on HTML responses.
  - An optional "Agent Instructions" block, with external links in an `Optional` section.
  - Splitting into `/_llms/` files when the index exceeds 100,000 characters.
  - HTTP Link headers pointing to an MCP server card and an agent card.
  - Source: [Mintlify docs](https://www.mintlify.com/docs/ai/llmstxt.md)
- Quarto 1.9 (2026-03-24): `llms-txt: true` produces an `llms.txt` index and a `.llms.md` per page, converted with Pandoc. Navigation, sidebars, footers and scripts are removed. Conditional content with `when-format="llms-txt"` can include or exclude material. Draft pages are excluded. — [Quarto docs](https://quarto.org/docs/websites/website-llms.html), [Quarto 1.9 release post](https://opensource.posit.co/blog/2026-03-24_1.9-release/)
- A Bioconductor book template expects Quarto ≥ 1.11 for book-level output *(search summary)*. — [Bioconductor book](https://bioconductor.org/books/release/BiocBookDemo/pages/Chapter-5.html)

**Adoption, and whether anything reads it**
- **Common Crawl (2026-08-31)** analysed 584,107 llms.txt files from the July 2026 crawl. — [Common Crawl](https://commoncrawl.org/blog/a-content-analysis-of-llms-txt-files-from-the-july-2026-crawl-archive)
  - Structure: 49.90% have the full H1, blockquote and H2 link-list structure. 32.94% of links carry a note, 9.71% of files have an "Optional" section, and 22.56% contain no links at all.
  - Origins: about 68% are templated. Wix produced 41.34%, AIOSEO about 73,000 files, Yoast about 41,000 and Mintlify only 169.
  - Content: 6.59% carry policy language (rate limits, copyright). 10 files were genuine prompt injections, one with a "SYSTEM: Ignore all previous instructions" payload.
  - Conclusions: "What the form is for doesn't travel at all", and llms.txt is not an access-control mechanism.
- **Ahrefs (2026-06-15)** studied 137,210 domains in May 2026. — [Ahrefs](https://ahrefs.com/blog/llmstxt-study/)
  - Adoption: 28% publish llms.txt, which Ahrefs calls an upper bound because its customers skew technical.
  - Readership: 97% of files got zero requests, and 96% of requests came from bots.
  - Request shares by requester:

    | Requester | Share of requests |
    |---|---|
    | SEO audit tools | 21.7% |
    | AI agents (Claude-Code, statespace-indexer) | 10.5% |
    | AI training crawlers (GPTBot 4.51%, ClaudeBot 0.8%) | 5.3% |
    | AI assistants (ChatGPT-User, Claude-User) | 2.5% |
    | AI retrieval bots (OAI-SearchBot 0.74%, PerplexityBot) | 1.1% |
    | All AI categories combined | 19.5% |

  - Google Lighthouse's llms.txt audit made 22 requests.
  - Ahrefs calls llms.txt "largely decoration" for AI search visibility. It cannot see whether fetched content influences answers, and says "Every figure in this study is therefore a ceiling on actual llms.txt consumption."
- **Google Search Central** (no date shown):
  - "You don't need to create new machine readable files, AI text files, markup, or Markdown to appear in Google Search (including its generative AI capabilities), as Google Search itself doesn't use them."
  - Creating llms.txt "will neither harm nor help your site's visibility or rankings in Google Search".
  - Source: [Google Search Central](https://developers.google.com/search/docs/appearance/ai-features)
  - Search Engine Journal reports that guidance differs across Google products, Lighthouse having an experimental llms.txt audit *(search summary)*. — [SEJ](https://www.searchenginejournal.com/googles-llms-txt-guidance-depends-on-which-product-you-ask/546944/)
- **Mintlify with Profound (2025-06-27)** *[vendor-run; older]*: 25 companies over 7 days. Median visits were 14 for llms.txt and 79 for llms-full.txt (means 62 and 248). The post says ChatGPT "accounted for the majority of llms-full.txt traffic", without figures. — [Mintlify](https://www.mintlify.com/blog/how-often-do-llms-visit-llms-txt)
- **Other studies** *(search summaries)*: OtterlyAI saw 84 of more than 62,100 AI-bot visits (about 0.1%) hit `/llms.txt` over 90 days. SE Ranking found 10.13% adoption across about 300,000 domains and no link to AI citations. — [OtterlyAI](https://otterly.ai/blog/the-llms-txt-experiment/), [Optimizely roundup](https://www.optimizely.com/field-notes/articles/does-llms-txt-work)

**Serving Markdown by content negotiation**
- **Cloudflare "Markdown for Agents" (2026-02-12)**
  - How it works: when a request carries `Accept: text/markdown`, Cloudflare converts the origin's HTML to Markdown at the edge. The response includes `x-markdown-tokens` (an estimated token count) and `Content-Signal: ai-train=yes, search=yes, ai-input=yes`.
  - Rationale: Markdown "has quickly become the lingua franca for agents and AI systems as a whole". The post "takes 16,180 tokens in HTML and 3,150 tokens when converted to markdown", about 80% less.
  - Adoption claim: "Claude Code and OpenCode" already send such Accept headers.
  - Workers AI `toMarkdown()` covers non-HTML documents.
  - Source: [Cloudflare blog](https://blog.cloudflare.com/markdown-for-agents/)
  - At launch only HTML was converted, from origin responses up to 2 MB, and quality values are honoured: `text/markdown, text/html;q=0.9` returns Markdown, `*/*` returns HTML *(search summary)*. — [Cloudflare docs](https://developers.cloudflare.com/fundamentals/reference/markdown-for-agents)
- **Vercel (2026-02-03)** says content negotiation "works better than hosting separate `.md` URLs because content negotiation requires no site-specific knowledge". Its example page is about 500KB as HTML and 3KB as Markdown. It recommends `<link rel="alternate" type="text/markdown">` as a fallback discovery path, and publishes Markdown sitemaps such as `/docs/sitemap.md`. — [Vercel blog](https://vercel.com/blog/making-agent-friendly-pages-with-content-negotiation)
- **Checkly (2026-02-19)** tested seven coding agents; "Only 3 out of 7 agents request markdown". — [Checkly](https://www.checklyhq.com/blog/state-of-ai-agent-content-negotation/)
  - Request Markdown: Claude Code (v2.1.38 sends `text/markdown, text/html, */*`), Cursor and OpenCode.
  - Do not: OpenAI Codex, Gemini CLI, GitHub Copilot and Windsurf.

**"Copy page as Markdown" and "Open in ChatGPT/Claude"** *(search summaries)*
- Vercel docs: any page can be copied as Markdown or opened in v0, Claude or ChatGPT, and appending `.md` to a docs URL returns Markdown. — [Vercel changelog](https://vercel.com/changelog/open-vercel-documentation-pages-in-ai-providers), [Vercel docs](https://vercel.com/docs/agent-resources/markdown-access)
- Salesforce developer docs added similar actions (first ones in June 2026; post November 2026). Strapi, dbt, Qlik, PostHog, Coinbase and others offer variants. — [Salesforce](https://developer.salesforce.com/blogs/2026/11/bring-salesforce-developer-docs-into-your-ai-tools)
- MkDocs and Docusaurus plugins add "Copy to LLM" and "Open in ChatGPT/Claude" buttons. There is no shared standard. — [mkdocs-copy-to-llm](https://pypi.org/project/mkdocs-copy-to-llm/), [Docusaurus plugin](https://app.unpkg.com/docusaurus-plugin-copy-page-button@0.2.0/files/README.md)

**AGENTS.md**
- "A simple, open format for guiding coding agents", a "README for agents". "AGENTS.md is just standard Markdown", with no required fields. The nearest file in the directory tree wins, and the user's chat prompt overrides everything. It is "used by over 60k open-source projects" and "stewarded by the Agentic AI Foundation under the Linux Foundation". — [agents.md](https://agents.md/)
- OpenAI released it in August 2025. The Agentic AI Foundation was formed on 2025-12-09 with MCP (Anthropic), goose (Block) and AGENTS.md (OpenAI) as founding projects *(search summary)*. — [Linux Foundation press release](https://www.linuxfoundation.org/press/linux-foundation-announces-the-formation-of-the-agentic-ai-foundation), [TechCrunch](https://techcrunch.com/2025/12/09/openai-anthropic-and-block-join-new-linux-foundation-effort-to-standardize-the-ai-agent-era/)

**Observed while researching**
- Documentation pages written for agents now address them directly. The fetched Mintlify and Unstructured documentation pages contained instructions aimed at AI agents (to send feedback requests, or to use a site search API). These were not acted on. — [Mintlify docs](https://www.mintlify.com/docs/ai/llmstxt.md), [Unstructured docs](https://docs.unstructured.io/open-source/concepts/document-elements)

### Inferences
- What is converging is "a Markdown rendition of each page", not the llms.txt index. The `.md` copy, `rel=alternate`, `Accept: text/markdown` negotiation and copy-as-Markdown buttons all deliver one page's Markdown. llms.txt and llms-full.txt are site-level. For exporting a single report, the closest precedent is the per-page Markdown copy, such as Quarto's `.llms.md`, which Quarto users already get from the same Pandoc pipeline.
- Two signs suggest whole-site dumps are expected to strain context windows: Mintlify splits indexes above 100,000 characters, and Cloudflare reports token counts in a header. Small local models with 8k–32k tokens cannot take full dumps, which argues for exports that are compact or can be split. This is an inference.
- Text written for agents is a known channel for prompt injection: Common Crawl found injections in llms.txt files, and docs pages embed instructions for agents. Reader annotations placed in an LLM's context belong to the same risk class.

### Gaps
- No statement was found from OpenAI, Anthropic or Google that their chat products read llms.txt at inference. The log studies show only fetches.
- What Accept header the web-browsing tools of ChatGPT, Claude.ai and Gemini send was not tested by any source found.
- The llms.txt "Changes" page (v1 to v2/v2.1) was not read. Whether and when the v1 "Optional" section lost its special meaning is unverified.
- Primary sources for the SE Ranking and OtterlyAI studies were not read.

## 5. Is there a standard LLM-ready document format besides Markdown?

### Takeaway
No format besides Markdown has consensus as "the" LLM-ready document format. The alternatives serve other consumers:
- **DocTags and DocLang** are compact markup languages for training and running document VLMs, and they carry page coordinates. DocLang is the only formal standards effort (LF AI & Data working group, June 2026, version 0.x).
- **JSON document trees** (DoclingDocument, Unstructured elements, Marker blocks, LlamaParse items, Mistral pages) serve programmatic pipelines: chunking, provenance, filtering.
- **HTML** survives where Markdown cannot express structure, chiefly tables with merged cells.

For putting documents into prompts, vendor guides recommend Markdown for structure and XML-style tags to delimit documents and their metadata. OpenAI reports JSON performing poorly when many documents are in context. Studies of format effects are mixed and mostly on GPT models.

### Cited Findings
- **DocTags (SmolDocling, 2025-03).**
  - Rationale: "direct conversion to standard formats such as HTML or Markdown is often lossy and ambiguous, lacking explicit structural markup", "failing to preserve page layout context, and increasing total tokens count". "DocTags define a structured vocabulary of unambiguous tags and rules".
  - Block tags: text, caption, footnote, formula, picture, section_header, otsl, code and others.
  - Location: `<loc_x1><loc_y1><loc_x2><loc_y2>` with integers from 0 to 500.
  - Tables: the OTSL tokens `<fcel>`, `<ecel>`, `<lcel>`, `<ucel>`, `<xcel>` and `<nl>`, plus `<ched>`, `<rhed>` and `<srow>`.
  - Code: `<code>` with a separate language tag (57 languages).
  - Pictures: `<picture>` with `<image_class>` (bar_chart, pie_chart, line_chart and others) and a nested `<caption>`.
  - Pages: `<page_break>`.
  - Formulas are transcribed to LaTeX.
  - Source: [SmolDocling paper](https://arxiv.org/html/2503.11576)
- **DocLang, IBM Research blog (2026-08-12).**
  - What it is: "a sub-language of XML", "a constrained dialect of XML". Each semantic token has an explicit open and close form, and the vocabulary is capped at "about 1,000 tokens". DocTags "wasn't XML-compliant or complete".
  - What it encodes: "semantics, layout, bounding boxes, and reading order", full table grids, figure positions, and governance metadata (PII flags, RAG permissions) "in the document head".
  - Status: "version 0.x", and minor versions may be breaking. ABBYY FineReader Engine "can already emit DocLang".
  - The case it makes is against PDF and DOCX: built for rendering, so reading order is ambiguous, tables collapse and captions and metadata disappear. The blog does not compare DocLang with Markdown.
  - Source: [IBM Research blog](https://research.ibm.com/blog/doclang-ai-native-doc-standard)
- **LF AI & Data DocLang Specification Working Group (2026-06-09).**
  - DocLang is "an open, universal, AI-native document format".
  - The group was founded by IBM, NVIDIA and Red Hat, with ABBYY and HumanSignal as contributors.
  - Goals: meaning and geometric layout in one format, embedded governance controls, and optimisation for AI tokenisation.
  - Ambition: "a broadly adopted international standard for AI-ready documents", playing the role PDF played "in the human-centric era".
  - Source: [Linux Foundation press release](https://www.linuxfoundation.org/press/lf-ai-data-foundation-launches-doclang-specification-working-group-to-advance-an-open-standard-for-ai-native-documents)
- **Granite Docling V2 (2026-11-27).** In DocLang, "every element carries its type, its position on the page" and its reading order. Location coordinates map to single tokens, and tables take fewer tokens than in HTML. — [arXiv 2611.37727](https://arxiv.org/abs/2611.37727)
- **DocLang versions are inconsistent.** The format is 0.9 per the V2 report, while the PyPI `doclang` package is at 0.7.3 *(search summary)*. — [PyPI doclang](https://www.pypi.org/project/doclang)
- **JSON trees.**
  - Docling: "lossless JSON". — [Docling docs](https://docling-project.github.io/docling/)
  - Marker: a block tree with polygons and per-block HTML. — [Marker README](https://github.com/datalab-to/marker)
  - Unstructured: elements with coordinates, `parent_id` and `text_as_html`. — [Unstructured docs](https://docs.unstructured.io/open-source/concepts/document-elements)
  - LlamaParse: a typed `items` tree. — [LlamaParse docs](https://developers.llamaindex.ai/llamaparse/parse/features/tables/)
  - Mistral OCR: `pages[]` with blocks and confidence scores. — [Mistral docs](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
  - MinerU: middle JSON and structured content. — [MinerU docs](https://opendatalab.github.io/MinerU/reference/output_files/)
  - Chandra: JSON layout blocks. — [Chandra README](https://github.com/datalab-to/chandra)
- **HTML as an output.**
  - Marker's HTML output uses `<math>`, `img` and `pre`. — [Marker README](https://github.com/datalab-to/marker)
  - LlamaParse and Mistral OCR offer HTML tables. — [LlamaParse](https://developers.llamaindex.ai/llamaparse/parse/features/tables/), [Mistral](https://docs.mistral.ai/capabilities/document_ai/basic_ocr/)
  - OmniDocBench uses HTML tables as ground truth. — [OmniDocBench](https://github.com/opendatalab/OmniDocBench)
- **Anthropic's prompting guide** (n.d.; covers current Claude models). For inputs of 20k+ tokens:
  - "Put long-form data at the top". Queries at the end "can improve response quality by up to 30 percent in tests".
  - Wrap each document in `<document>` tags with `<document_content>` and `<source>` subtags, inside `<documents>`.
  - Ask Claude to quote the relevant parts first.
  - Source: [Claude prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **OpenAI's GPT-4.1 prompting guide** (2025; now archived).
  - Markdown: "We recommend starting here".
  - XML: "These also perform well".
  - JSON: "can be more verbose, and require character escaping".
  - For many documents in context: XML (`<doc id='1' title='The Fox'>…</doc>`) "performed well in our long context testing", and `ID: 1 | TITLE: The Fox | CONTENT: …` (Lee et al.) "also performed well". "JSON performed particularly poorly."
  - Source: [OpenAI cookbook](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **Format sensitivity** *(search summaries)*.
  - He et al. (November 2024) *[older; GPT-3.5/GPT-4 only]* compared plain text, Markdown, JSON and YAML. They found no universally optimal format and large swings, including a 42% accuracy gap between JSON and Markdown on one task. — [arXiv 2411.10541](https://arxiv.org/abs/2411.10541)
  - A 2026 paper summarises prior work as showing that sensitivity shrinks with model capability but does not vanish. — [arXiv 2607.19257](https://arxiv.org/pdf/2607.19257)
- **Table formats** *(search summaries; full methods not verified)*:
  - Sui et al., "Table Meets LLM": HTML or XML were best understood by GPT models, but are verbose; HTML fits about half as many rows into a prompt. — [arXiv 2305.13062](https://arxiv.org/html/2305.13062v5)
  - Singha et al.: JSON and DataFrame-loader formats beat Markdown on structural tasks. — [arXiv 2310.10358](https://arxiv.org/pdf/2310.10358)
  - OfficeQA Pro (2026): HTML slightly ahead of hierarchical Markdown overall, but Claude Opus and Sonnet 4.5 did better with Markdown. — [arXiv 2603.08655](https://arxiv.org/pdf/2603.08655)
  - LTEM (2026) proposes a Markdown extension that encodes cell spans and hierarchical headers. — [arXiv 2610.29188](https://arxiv.org/pdf/2610.29188)
- **Token cost of HTML versus Markdown.** Cloudflare: 16,180 versus 3,150 tokens. Vercel: about 500KB versus 3KB. — [Cloudflare](https://blog.cloudflare.com/markdown-for-agents/), [Vercel](https://vercel.com/blog/making-agent-friendly-pages-with-content-negotiation)

### Inferences
- DocTags and DocLang are meant for models trained on their vocabulary: coordinate tokens, OTSL. General chat LLMs, and especially 1B–30B local models, have little or no exposure to them. As prompt input, Markdown is the safer choice. DocLang may still matter later as a source or interchange format from which Markdown is generated (IBM says it converts readily to Markdown, HTML and JSON).
- JSON trees suit machines, not prompts. OpenAI's long-context result, the verbosity and the escaping all argue against JSON as the main carrier of document text for an LLM. JSON remains the norm for sidecar metadata.
- A hybrid fits the vendor guidance: Markdown for the document body, and XML-style tags to delimit documents, their sources and other metadata (Anthropic, OpenAI). No converter or standard defines how to carry reader annotations on a document inside LLM-bound Markdown. The nearest precedents are Docling's HTML-comment annotation markers and Anthropic's `<document>`/`<source>` wrapping.
- Format sensitivity seems larger for weaker models (He et al.; the 2026 review). That suggests using the most widely-trained syntax for small local models (GitHub-style Markdown with dollar-delimited TeX) and testing on the target models. This is inferred from studies of GPT models, not of small open-weight models.

### Gaps
- No primary evidence was found specific to 1B–30B open-weight models (Llama, Qwen, Mistral, Gemma, Phi) comparing Markdown, HTML, XML and JSON as document input. The studies found mostly test GPT models.
- Meta, Alibaba (Qwen), Mistral and Google (Gemma) guidance on document formats in prompts was not searched.
- The DocLang specification itself was not read, and its version numbers conflict between sources.
- The table-format studies are known only from search summaries. Their methods and exact figures are unverified.
