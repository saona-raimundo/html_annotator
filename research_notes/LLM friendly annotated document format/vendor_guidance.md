# Vendor guidance on giving an LLM long documents together with questions

Pages were retrieved on 2026-12-16. Several vendors have moved their documentation since 2025. Anthropic's separate prompt-engineering pages now redirect to one page. OpenAI's cookbook moved to developers.openai.com, Google's Gemini guides to aistudio.google.com, Gemma's to gemma.ai and Llama's to dev.meta.ai. The links below point to the current locations. To respect copyright, direct quotation is limited to one short phrase; everything else is a close paraphrase. Tag names, special tokens and format templates appear in `code` because they are functional identifiers, not prose. "Older" marks guidance written for a superseded model generation.

## Anthropic (Claude): what the prompt-engineering docs recommend

### Takeaway
Anthropic's current consolidated guide covers Claude Haiku 4.5 and Opus 4.6 through Fable 5.2, Opus 5.5, Sonnet 5.5 and Haiku 5.5. Its advice for documents:

- Separate instructions, context and inputs with XML tags.
- For inputs of 20k+ tokens, put the documents near the top and the query at the end. In Anthropic's tests this improved quality by up to 30%.
- Use a `<documents>` / `<document index="n">` / `<source>` / `<document_content>` structure.
- Ask for the relevant quotes before the task.

Output format is steered three ways: by positive instructions, by XML "format indicators", and by matching the prompt's own style. At the API level, structured outputs or the Citations API do the same job. Prefill no longer works from Claude 4.6 onward.

### Cited Findings
- **Source status.** The old pages now redirect (HTTP) to a single "Prompting best practices" page: `use-xml-tags`, `long-context-tips` and `claude-4-best-practices`. That page names the models it covers: Fable 5.2, Mythos 5.2, Fable 5.1, Mythos 5.1, Fable 5, Mythos 5, Opus 5.5, Opus 5, Opus 4.8, Opus 4.7, Opus 4.6, Sonnet 5.5, Sonnet 5, Sonnet 4.6, Haiku 5.5 and Haiku 4.5. It shows no publication date. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Scope of the advice.** The general techniques apply to all current Claude models unless a technique names a model. A technique that names a model was measured on that model, and should be tested before being applied to another. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **XML tags.**
  - Tags help Claude parse prompts that mix instructions, context, examples and variable inputs. Wrapping each kind of content in its own tag (examples given: `<instructions>`, `<context>`, `<input>`) reduces misinterpretation.
  - Use consistent, descriptive tag names.
  - Nest tags for natural hierarchies: documents go inside `<documents>`, each in a `<document index="n">`.
  — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Long-context placement (inputs of 20k+ tokens).** Put long documents and inputs near the top of the prompt, above the query, instructions and examples. Anthropic says this helps on all its models. In its tests, putting queries at the end improved response quality by up to 30%, especially with complex, multi-document inputs. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **"Near the top" is not literally first.** In Anthropic's own quote-extraction example, a one-line role statement comes before the `<documents>` block, and the task comes after it. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Per-document metadata.**
  - With several documents, wrap each in `<document>`, with a `<document_content>` subtag, a `<source>` subtag, and further subtags for other metadata.
  - The example nests `<document index="1">` inside `<documents>`. It contains `<source>` (a file name) and `<document_content>` (a template variable).
  - The task sentence comes after `</documents>`.
  — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Quotes first.** For long-document tasks, ask Claude to quote the relevant parts of the documents before carrying out the task, so that it focuses on them and ignores the rest. The example asks for the quotes in `<quotes>` tags, then for the answer, based on those quotes, in `<info>` tags. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Be explicit.** Be clear and specific about the output format and constraints. Give steps as numbered or bulleted lists when their order or completeness matters. The guide's analogy: Claude is like a capable new employee who lacks context on your norms. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Four ways to control output format.**
  1. Say what to do rather than what not to do. For example, ask for flowing prose paragraphs instead of forbidding Markdown.
  2. Use XML format indicators, that is, ask for parts of the response inside named tags.
  3. Match the prompt's style to the output you want. Removing Markdown from the prompt can reduce Markdown in the output.
  4. Give detailed formatting rules. The page's sample block keeps Markdown to inline code, code blocks and simple headings, and discourages lists and bold.
  — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Newer-model caveat on anti-Markdown rules.** Claude Fable 5.1 already formats less than earlier models, so such anti-Markdown blocks can suppress structure that the content needs. Anthropic suggests removing them, or replacing them with a rule that says when lists are appropriate. — [Anthropic, Prompting Claude Fable 5.1](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-1); [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **LaTeX.** The latest Claude models default to LaTeX for mathematics. Ask explicitly for plain text if LaTeX is unwanted. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Prefill is gone (2025–2026 change).** From the Claude 4.6 models onward, a prefilled final assistant turn returns a 400 error. For format control Anthropic suggests three replacements:
  - the structured-outputs feature;
  - simply asking the model to conform to the structure (newer models reliably match complex schemas, especially with retries);
  - asking for the output inside XML tags.

  Any stray preamble should be stripped in post-processing. — [Anthropic, Prompting best practices](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **Citations API: document types and metadata.** Documents are passed as `document` content blocks of three types:

  | Type | Chunking | Citations point to |
  | --- | --- | --- |
  | Plain text | Into sentences | Character indices |
  | PDF | Into sentences | Page numbers |
  | Custom content | None: your own blocks | Block indices |

  Optional `title` and `context` fields are passed to the model but are never cited. Anthropic suggests `context` for document metadata, as text or stringified JSON. — [Anthropic, Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
- **Citations API versus prompted quotes.**
  - `cited_text` does not count toward output tokens, nor toward input tokens when it is sent back.
  - Citations are guaranteed to point validly into the supplied documents.
  - In Anthropic's evaluations, the feature cited more relevant quotes than prompt-based approaches.
  - All active models support it. The supported list runs from Opus 4.5 (20251101) and Haiku 4.5 through the 5.x models.
  — [Anthropic, Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
- **Citations and JSON do not mix.**
  - Citations cannot be combined with structured outputs: the request returns a 400 error.
  - To get structured data with citations, ask for one `field: value` line per field and parse the lines.
  - Prompts that ask for JSON only can yield few or no citations.
  — [Anthropic, Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
- **Unmarked quotation (Fable 5.1).** When summarizing documents, Claude Fable 5.1 is more likely than Fable 5 to reproduce source passages without marking them as quotations. The fix: put one complete example response, with a rationale, in the system prompt. — [Anthropic, Prompting Claude Fable 5.1](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-fable-5-1)
- **Small proprietary model (Haiku 5.5).** With thinking off and structured JSON output requested, it can skip a tool call it needs. Remedies: adaptive thinking, removing the output format when a tool is needed, forcing `tool_choice`, or a system-prompt line saying that the JSON format applies to the final answer only. — [Anthropic, Prompting Claude Haiku 5.5](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-haiku-5-5)

### Inferences
- Anthropic's skeleton maps directly onto a report-plus-annotations export. The report becomes one `<document>`, with `<source>` and other metadata subtags. The annotations become further tagged blocks. The questions and output instructions come last.
- The quotes-first pattern suits annotation questions: ask the model to copy the passage(s) it relies on before each reply. Prompted quotes are not guaranteed exact; only the Citations API guarantees valid pointers. An importer should therefore verify each quoted passage against the report text, for example by string match.
- Through the Claude API, the report could be passed as a custom-content document with one block per paragraph or section. Block-index citations could then map replies back to positions in the report. Because citations exclude structured outputs, the reply format would have to be line-based or tag-based, not strict JSON.
- Claude mirrors the prompt's style. An export that is plain text inside XML tags, with little Markdown, should therefore bias replies toward prose that suits comment threads.

### Gaps
- The consolidated page is undated. Apart from the "up to 30%" figure, Anthropic publishes no numbers, and no XML-versus-Markdown comparison for Claude.
- Older Anthropic pages reportedly said that Claude was trained on no special tag names. That statement is not on the current page, and I did not verify the older pages.
- Anthropic gives no guidance on structures with annotations or comment threads, or on answering many separate questions in one response.

## OpenAI (GPT): GPT-4.1 delimiters and long context, later guides, document-format tests, Model Spec on Markdown

### Takeaway
OpenAI's only published document-format test is still in the GPT-4.1 guide (April 2025, now marked archived):

- Markdown is the recommended starting point, and XML also performs well.
- For many documents, XML with `id` and `title` attributes and the `ID: … | TITLE: … | CONTENT: …` format performed well. JSON did especially badly.
- In long context, instructions belong at both the beginning and the end. If they appear only once, "above the provided context works better than below."

Later guides add advice on Markdown output (GPT-5) and on long-context grounding and extraction (GPT-5.2, December 2025, also archived). The current GPT-6.3 Astra guidance says nothing about delimiters or documents.

The Model Spec (version 2026-10-29) treats quoted, YAML, JSON and XML content as untrusted data, and advises developers to wrap untrusted data that way. Its 2025 guideline that outputs default to Markdown with LaTeX does not appear in the 2026-10-29 text.

### Cited Findings
- **GPT-4.1 guide, source status (older).** An archived cookbook recipe for GPT-4.1, with examples using the snapshot `gpt-4.1-2025-04-14`. It was moved from cookbook.openai.com to developers.openai.com. I verified the text below against the cookbook's notebook source. — [OpenAI, GPT-4.1 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide); [notebook source](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, long context.** The model performs well on needle-in-a-haystack tests up to its full 1M tokens. Performance degrades when many items must be retrieved, or when the reasoning needs the state of the whole context. — [OpenAI, GPT-4.1 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **GPT-4.1, instruction placement.** With long context, instructions at both the beginning and the end of the context performed better than instructions only above or only below. If the instructions appear only once, "above the provided context works better than below." — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, prompt skeleton.** A starting point written as Markdown headings, in this order:
  1. Role and Objective
  2. Instructions (with sub-categories)
  3. Reasoning Steps
  4. Output Format
  5. Examples
  6. Context
  7. Final instructions and a prompt to think step by step

  — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, delimiters.**
  - **Markdown** is the recommended starting point: Markdown titles for sections, down to H4 and deeper; backticks for code; standard lists.
  - **XML** also performs well, and GPT-4.1 adheres better to information in XML. XML marks start and end precisely, carries metadata in the tags, and nests.
  - **JSON** is well understood, especially in coding, but it is more verbose and needs character escaping.

  — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, document-format test (many documents in long context).**

  | Format | Example | Result |
  | --- | --- | --- |
  | XML | `<doc id='1' title='…'>…</doc>` | Performed well |
  | Pipe-delimited | `ID: 1 \| TITLE: … \| CONTENT: …` | Performed well |
  | JSON | `[{'id': 1, 'title': '…', 'content': '…'}]` | Did especially badly |

  The pipe-delimited format comes from Lee et al. — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **The cited paper.** Lee et al. is *Can Long-Context Language Models Subsume Retrieval, RAG, SQL, and More?* (first author Jinhyuk Lee, arXiv 2406.13121, submitted 19 June 2024). — [arXiv](https://arxiv.org/abs/2406.13121)
- **GPT-4.1, choosing a format.** The model understands structure in many formats, so pick whatever stands out. The guide adds that XML delimiters are likely less effective when the documents themselves contain a lot of XML. — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, long repetitive outputs.** In isolated cases the model resisted producing very long, repetitive outputs, such as analyzing hundreds of items one by one. The guide advises instructing it strongly to output everything, and considering splitting the task. — [OpenAI, GPT-4.1 guide notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
- **GPT-4.1, citations.** The customer-service example asks for citations as `[NAME](ID)`, placed right after the statements they support. — [OpenAI, GPT-4.1 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **GPT-5 guide (older, archived).**
  - In the API, GPT-5 does not format its final answers in Markdown by default. The guide gives a sample instruction to use Markdown only where it is semantically correct.
  - If adherence drifts in long conversations, repeat the Markdown instruction every 3–5 user messages.
  - Cursor reported that structured, XML-style specifications improved instruction adherence.
  - Contradictory or vague instructions hurt GPT-5 more than earlier models, because it spends reasoning tokens trying to reconcile them.

  — [OpenAI, GPT-5 prompting guide](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5_prompting_guide)
- **GPT-5.2 guide (December 11, 2025; archived).** For inputs over roughly 10k tokens, its long-context block tells the model to:
  - make an internal outline of the sections relevant to the request;
  - restate the user's constraints;
  - anchor its claims to specific sections;
  - quote or paraphrase fine details such as dates, thresholds and clauses.

  — [OpenAI, GPT-5.2 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5-2_prompting_guide); date from the [cookbook listing](https://cookbook.openai.com/examples/gpt-5/gpt-5-2_prompting_guide)
- **GPT-5.2, grounding and extraction.**
  - Do not fabricate figures, line numbers or references when uncertain; prefer hedged wording that says the answer rests on the provided context.
  - For extraction, always give a schema or JSON shape, and follow it exactly with no extra fields.
  - Set missing fields to null rather than guessing, and re-scan the source for missed fields.
  - In multi-document work, give each document a stable ID, such as a file name, title or page range.
  - The prompt blocks use XML-style tags such as `<long_context_handling>`, `<extraction_spec>` and `<output_verbosity_spec>`.

  — [OpenAI, GPT-5.2 Prompting Guide](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5-2_prompting_guide)
- **Current general guide: delimiters.** The prompt-engineering guide (current; its examples use `gpt-6.3-astra`) says:
  - Markdown headers and lists mark the sections of a prompt and their hierarchy.
  - XML tags show where a piece of content, such as a reference document, begins and ends.

  — [OpenAI, Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
- **Current general guide: order of sections.** A developer message usually has the sections Identity, Instructions, Examples and Context, in that order. Context is usually best near the end, because it changes from request to request. The guide's prompt-caching advice points the same way: reusable content first, before the changing input. — [OpenAI, Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
- **Current general guide: model types and JSON.** Reasoning models do better with high-level guidance; GPT (non-reasoning) models need precise, explicit instructions. Structured Outputs constrains JSON output to a schema. — [OpenAI, Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
- **Newest model guidance.** The latest flagship is GPT-6.3 Astra. Its prompt-guidance page covers agentic behaviour. It advises keeping the output formats an application relies on, and removing broad instructions one at a time while testing. It says nothing about delimiters, long context, documents or citations. — [OpenAI, Latest model](https://developers.openai.com/api/docs/guides/latest-model); [OpenAI, Prompt guidance](https://developers.openai.com/api/docs/guides/prompt-guidance)
- **Model Spec version.** On 2026-12-16 the site root redirected to the version dated 2026-10-29. — [OpenAI Model Spec 2026-10-29](https://model-spec.openai.com/2026-10-29.html)
- **Model Spec: untrusted data.** A root-level rule, "Ignore untrusted data by default":
  - Quoted text, meaning plaintext in quotation marks or YAML, JSON, XML or similar blocks, has no authority by default. So do attachments, multimodal data and tool outputs.
  - Instructions inside such content are to be treated as information. Authority can be delegated to it by applicable instructions.
  - OpenAI strongly advises developers to put untrusted data in YAML, JSON or XML, choosing by readability and escaping needs.

  — [OpenAI Model Spec 2026-10-29](https://model-spec.openai.com/2026-10-29.html)
- **Model Spec: interactive versus programmatic output.** The model assumes an interactive setting by default. Programmatic output is signalled by a `response_format` JSON schema, or by an instruction to give only code without formatting. Output then has only the required structure, with no surrounding text. Output in a given format (Markdown, code, JSON, LaTeX) must follow that format's specification. — [OpenAI Model Spec 2026-10-29](https://model-spec.openai.com/2026-10-29.html)
- **Model Spec: Markdown default (older version).** The 2025-02-12 version had a guideline that, unless otherwise specified, outputs use Markdown with LaTeX extensions:
  - headings, emphasis, tables, and fenced code blocks with a language tag;
  - backslash escapes for special characters;
  - `\( \)` and `\[ \]` for mathematics.

  The 2026-10-29 text contains no such section: Markdown appears there only in examples where a developer asks for output without Markdown. — [Model Spec 2025-02-12](https://model-spec.openai.com/2025-02-12.html); [Model Spec 2026-10-29](https://model-spec.openai.com/2026-10-29.html)

### Inferences
- **Document wrapping.** For GPT models, wrap the report and the annotations in XML elements with `id` and `title` attributes, or use `ID: … | TITLE: … | CONTENT: …` lines. Avoid JSON as the container for document text.
- **The report is HTML.** The GPT-4.1 caveat about XML-heavy documents argues for converting it to plain text or light Markdown before wrapping it in XML tags.
- **Repeat the core instructions after the material.** A short task statement before the document and the full instructions after the annotations satisfies GPT-4.1's finding for both ends.
- **Delegate authority to the questions.** Under the Model Spec's untrusted-data rule, reader questions inside XML are information, not commands. The closing instructions must explicitly tell the model to answer the questions in the annotations block. This is also a useful safeguard: an instruction hidden in a reader comment is not obeyed by default.
- **Split large exports.** Given GPT-4.1's resistance to long, repetitive outputs, exports with very many annotations may need to be split or explicitly told to answer every item.
- **Reply format: API versus chat.** Through the API, a JSON-schema response format (Structured Outputs) fits the import step. In ChatGPT the setting is interactive and Markdown-formatted by default, so the export must spell out a reply format that can be parsed.

### Gaps
- I found no OpenAI document-format test newer than GPT-4.1's, so whether its XML-versus-JSON result holds for GPT-5.x or GPT-6.x is unknown.
- The GPT-6 "practical guide" on openai.com appeared only in Japanese and Korean search listings, and I did not review it. I did not review the GPT-5.1 guide either.
- I could not determine whether the Markdown-default guideline was removed from the Model Spec in 2026 or moved elsewhere.

## Google (Gemini): delimiters, consistency, and query placement

### Takeaway
Google's Gemini prompting guide has a Gemini 3 section on a page that is current to the Gemini 4 era. It treats XML-style tags and Markdown headings as equally effective, but requires one format, used consistently, within a prompt.

For long contexts it says: supply all the context first, then put the specific instructions or questions at the very end, bridged by a phrase that refers back to the information above. Critical constraints, the persona and the output-format requirements go in the system instruction or at the very start of the prompt. The separate long-context page also puts the query at the end.

### Cited Findings
- **Source status.** The prompting-strategies page moved (HTTP 301) from ai.google.dev to aistudio.google.com and is undated. It has a Gemini 3 section and a Gemini 3 Flash section. A note says Gemini 4 and Gemini 3.6+ models ignore custom temperature, top_p and top_k, which shows that it is current. — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Gemini 3 core principles.**
  - Be precise and direct.
  - Use a consistent structure, with clear delimiters between the parts of a prompt. XML-style tags such as `<context>` and `<task>`, or Markdown headings, are both effective. Choose one and use it consistently within a single prompt.
  - Define ambiguous terms.
  - Gemini 3 answers directly and efficiently by default, so ask explicitly for more detail.

  — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Critical instructions first.** Put essential behavioural constraints, the persona and the output-format requirements in the system instruction or at the very beginning of the user prompt. — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Long contexts.** Supply all the context (documents, code) first, and put the specific instructions or questions at the very end. After a large block of data, use a transition phrase that bridges the data and the query by referring back to the information above. — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Structured examples.**
  - The XML example uses `<role>`, `<constraints>` (including an instruction to cite sources), `<context>` and `<task>`. A comment in `<context>` says that the model treats this content as data, not instructions.
  - The Markdown example uses the headings `# Identity`, `# Constraints` and `# Output format`.

  — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Gemini 3 template.**
  - The system instruction has `<role>`, `<instructions>` (plan, execute, validate, format), `<constraints>` (verbosity, tone) and `<output_format>`.
  - The user prompt has `<context>` (the documents), `<task>` and `<final_instruction>` (think step by step).

  — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Grounding clause (Gemini 3 Flash).** A suggested system-instruction paragraph tells the model to rely only on facts in the provided context, not to infer beyond them, and to say when the context does not contain the answer. — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Output format.**
  - Name the format you want, such as a table, a bulleted list or a paragraph.
  - Simple JSON can be specified in the prompt with examples and a response prefix.
  - For complex JSON schemas, Google recommends the API's structured-output feature.

  — [Google, Prompt design strategies](https://aistudio.google.com/docs/prompting-strategies)
- **Long-context page.**
  - Performance is better when the query or question comes at the end of the prompt.
  - Retrieval accuracy falls, and varies widely, when several pieces of information ("needles") must be found.
  - To benefit from caching, keep the system instruction and the order of files fixed across turns. Implicit caching on Gemini 4 starts at a shared prefix of 4,096 tokens.
  - Context sizes:

    | Models | Input | Output |
    | --- | --- | --- |
    | Gemini 3 and 2.5 | 1M tokens | 64K tokens |
    | Gemini 4 | one 1M-token window shared by input, thinking and output | (same window) |

  — [Google, Long context](https://aistudio.google.com/docs/long-context)

### Inferences
- **Placement agrees with Anthropic.** Gemini wants the context first and the question last. Stating the output format both at the top and again at the end satisfies both Google's advice to state format requirements at the start and OpenAI's finding that instructions at both ends work best.
- **Use XML throughout.** Using XML for all delimiters, without also using Markdown headings as section markers, satisfies Google's rule of one delimiter format per prompt. The text inside the document element can still be light Markdown.
- **Many questions at once.** An export with many questions is a "multiple needles" task. Google warns that accuracy then varies, which supports splitting very large annotation sets.
- **Caching.** Ordering the export as static report first, then the variable annotations, then the instructions is cache-friendly when the same report is exported repeatedly with new questions. Gemini's caching advice favours this.

### Gaps
- Google's pages say nothing on per-document metadata, and on quoting nothing beyond "cite sources" and the grounding clause.
- Google publishes no XML-versus-Markdown comparison.
- I did not review the Vertex AI documentation. The page contains no guidance specific to Gemini 2.5; its general section is model-agnostic.

## Open-weight vendors: Meta Llama, Alibaba Qwen, Mistral, Google Gemma, Microsoft Phi, DeepSeek

### Takeaway
Open-weight vendors say little about structuring long documents. Their guidance is mostly about chat templates, system prompts, sampling settings, context limits and conventions for output format.

- **System prompts.** Gemma 1–3 have no system role. DeepSeek-R1 advises against a system prompt. Phi-4-reasoning requires its own fixed system prompt. Mistral recommends one.
- **Delimiters.** Mistral explicitly endorses Markdown and/or XML-style tags.
- **Per-file template and citations.** DeepSeek publishes the only official per-file template, and an inline `[citation:X]` convention.
- **Output format.** Qwen standardizes output through prompts (a JSON `answer` field, `\boxed{}`).
- **Context limits.** Small models' native contexts are tight: Qwen3 32K, Phi-4-reasoning 32K, quantized Llama 3.2 8K. Thinking modes consume large token budgets.

### Cited Findings

#### Meta (Llama)
- **Prompting guide (undated; no model version named).** The docs moved from llama.com to developer.meta.com to dev.meta.ai.
  - Detailed, explicit instructions beat open-ended prompts. State restrictions on what not to do.
  - Ask for a format directly, for example a JSON object.
  - To avoid extraneous tokens, combine a role, rules, explicit instructions and an example.
  - RAG means including retrieved information in the prompt.
  - To curb hallucination, ask the model to cite sources or evidence.
  - The guide says nothing on delimiters, long context or model size.

  — [Meta, Llama prompting guide](https://dev.meta.ai/llama/docs/how-to-guides/prompting/)
- **Llama 4 prompt format (knowledge cutoff August 2024; page undated).**
  - Tokens: `<|begin_of_text|>`, `<|header_start|>`role`<|header_end|>`, and `<|eot|>` at the end of a turn.
  - Roles: system, user, assistant, and tool, which is named `ipython` in the template.
  - A suggested system-prompt template, to be customized, aims to reduce false refusals and preachy language.
  - Context: Scout 10M tokens, Maverick 1M tokens.
  - Function definitions go in the system message.
  - Nothing on documents or long-context prompting.

  — [Meta, Llama 4 model card and prompt format](https://dev.meta.ai/llama/docs/model-cards-and-prompt-formats/llama4/)
- **Llama 3.2, 1B and 3B (older).**
  - They share the Llama 3.1 format (`<|start_header_id|>`, `<|eot_id|>`).
  - The quantized versions have a reduced 8K context.
  - Only custom functions are supported, not built-in tools.
  - The tool-call system prompt tells the model to return only the call, with no other text.

  — [Meta, Llama 3.2 model card and prompt format](https://dev.meta.ai/llama/docs/model-cards-and-prompt-formats/llama3_2/)

#### Alibaba (Qwen)
- **Qwen3, for example Qwen3-8B (2025; older generation).**
  - **Context.** 32,768 tokens natively, validated to 131,072 with YaRN. The common frameworks implement static YaRN, which may hurt performance on short texts, so add `rope_scaling` only when long contexts are needed.
  - **Thinking.** The model has thinking and non-thinking modes (`enable_thinking`, with `/think` and `/no_think` soft switches). Conversation history should keep the final answers, without the thinking content.
  - **Sampling and length.** The card gives sampling settings and warns against greedy decoding. It suggests output lengths of up to 32,768 tokens.
  - **Output format.** Standardize it through the prompt: for mathematics, reason step by step and put the final answer in `\boxed{}`; for multiple choice, put only the letter in a JSON `answer` field.
  - **Not covered.** System prompts and document structure.

  — [Qwen, Qwen3-8B model card](https://huggingface.co/Qwen/Qwen3-8B)
- **Qwen3.6-27B (April 2026).**
  - **Context.** 262,144 tokens natively, extensible to about 1,010,000, with the same YaRN caveat.
  - **Thinking.** Thinking is on by default. The `/think` and `/nothink` soft switches are no longer officially supported. A `preserve_thinking` option exists.
  - **Context budget.** Keep at least 128K tokens of context to preserve the thinking capability. Output lengths: 32,768 tokens recommended, 81,920 for hard mathematics and coding.
  - **Output format.** The same standardizing prompts as Qwen3.
  - **Newer version.** The card notes that a newer Qwen3.8-27B exists. It says nothing on document structure.

  — [Qwen, Qwen3.6-27B model card](https://huggingface.co/Qwen/Qwen3.6-27B)

#### Mistral
- **Prompting guide (docs dated © 2026; for all Mistral models).**
  - **Structure.** Start with a role and a task, and organize the instructions hierarchically. Markdown and/or XML-style tags are ideal, being readable, parsable and familiar.
  - **Document placement.** The examples put inserted documents under Markdown headings, sometimes before the instructions and sometimes after. There is no explicit placement rule.
  - **System versus user prompt.** The system prompt (set by the developer) holds general behaviour; the user prompt holds the current context. If the system prompt cannot be set, concatenate it before the user's text.
  - **JSON.** `response_format` enforces a JSON object or a JSON schema.
  - **Other advice.** Ask only for the output you need: models ingest tokens faster than they generate them. Avoid contradictions. Do not ask the model to count words. Re-test prompts when the model changes.

  — [Mistral, Prompting](https://docs.mistral.ai/guides/prompting_capabilities/)
- **Citations.**
  - Sources are passed as a tool result keyed by IDs, each with a URL, title, snippets, date and source name.
  - The answer comes back as content chunks: `text` chunks, and `reference` chunks carrying `reference_ids`.
  - Mistral says its models are trained to ground on documents and give sources.

  — [Mistral, Citations](https://docs.mistral.ai/capabilities/citations/)
- **Ministral 3 8B Instruct (release 2512).**
  - 256k context.
  - Use a system prompt (the repository ships a `SYSTEM_PROMPT.txt`) that defines the environment and use case.
  - Use a temperature below 0.1 in production.
  - Native function calling and JSON output.
  - Use the `mistral-common` tokenizer.

  — [Mistral, Ministral-3-8B-Instruct-2512 card](https://huggingface.co/mistralai/Ministral-3-8B-Instruct-2512)

#### Google (Gemma)
- **Prompt formatting.** The docs moved from ai.google.dev to gemma.ai.
  - **Gemma 1–3.** Only `user` and `model` roles, delimited by `<start_of_turn>` and `<end_of_turn>`. There is no system role, so system instructions go in the first user turn.
  - **Gemma 4.** A native `system` role, and `<|turn>`…`<turn|>` delimiters. Thinking is enabled by `<|think|>` in the system turn. Earlier thoughts are stripped, except in tool-call turns.
  - **Not covered.** Documents and long context.

  — [Gemma, Prompt formatting](https://gemma.ai/get-started/prompt-formatting/)
- **Gemma 4 model card (2026).**
  - Sizes and context: E2B and E4B have 128K tokens; 12B, 26B A4B and 31B have 256K.
  - Sampling: temperature 1.0, top_p 0.95, top_k 64.
  - Put images before the text.
  - Limitations: the models are not knowledge bases and can state incorrect facts. Open-ended or highly complex tasks may be hard for them. Longer context generally helps, up to a point.

  — [Gemma 4 model card](https://gemma.ai/models/gemma-4/model-card/)

#### Microsoft (Phi)
- **Phi-4-mini-instruct (3.8B, February 2025; older).**
  - Chat format: `<|system|>…<|end|><|user|>…<|end|><|assistant|>`. The model works best with the chat format.
  - 128K context.
  - Its small size limits factual knowledge, so the card recommends adding a search engine or RAG.
  - Very long chats can become repetitive or inconsistent.

  — [Microsoft, Phi-4-mini-instruct card](https://huggingface.co/microsoft/Phi-4-mini-instruct)
- **Phi-4-reasoning (14B, April 30, 2025).**
  - ChatML format, always with a specific system prompt. That prompt requires a `<think>` Thought section followed by a Solution section.
  - 32k context.
  - Sampling: temperature 0.8, top_k 50, top_p 0.95.
  - Designed and tested for mathematical reasoning, in English only.

  — [Microsoft, Phi-4-reasoning card](https://huggingface.co/microsoft/Phi-4-reasoning)
- **Newest Phi.** Wikipedia lists Phi-4-reasoning-vision-15B (March 2026) as the newest release. This is a secondary source, and I did not review an official card. — [Wikipedia, Phi](https://en.wikipedia.org/wiki/Phi_(language_model))

#### DeepSeek
- **DeepSeek-R1 README (R1 generation, 2025; older).**
  - Avoid a system prompt: put all instructions in the user prompt.
  - Temperature 0.5–0.7, with 0.6 recommended.
  - For mathematics, ask for step-by-step reasoning and a `\boxed{}` answer.
  - Force the response to start with `<think>\n`.
  - The distilled 1.5B–70B models are built on Qwen2.5 and Llama 3.

  — [DeepSeek-R1 README](https://github.com/deepseek-ai/DeepSeek-R1)
- **DeepSeek-R1, official file-upload template**, as used in DeepSeek's own app:
  ```
  [file name]: {file_name}
  [file content begin]
  {file_content}
  [file content end]
  {question}
  ```
  — [DeepSeek-R1 README](https://github.com/deepseek-ai/DeepSeek-R1)
- **DeepSeek-R1, search template.** Results are given as numbered blocks. The model cites inline as `[citation:X]` at the end of the sentence a source supports. When several sources support a sentence, each is cited individually. — [DeepSeek-R1 README](https://github.com/deepseek-ai/DeepSeek-R1)
- **JSON mode (API docs, © 2026, V4.1 era).**
  - Set `response_format` to `json_object`.
  - Include the word "json" and an example of the desired JSON in the system or user prompt.
  - Set `max_tokens` high enough that the JSON is not truncated.
  - The content may come back blank, so handle that case, for example by retrying.

  — [DeepSeek, JSON Output](https://api-docs.deepseek.com/guides/json_mode)
- **DeepSeek-V4-Flash card (2026).**
  - 1M context.
  - No Jinja chat template: Python encoding scripts convert OpenAI-format messages instead.
  - Temperature 1.0, top_p 1.0.
  - Three modes: Non-think, Think High, and Think Max. Think Max uses a special system prompt and needs a context window of at least 384K tokens.
  - No guidance on document templates or JSON.

  — [DeepSeek-V4-Flash card](https://huggingface.co/deepseek-ai/DeepSeek-V4-Flash)

### Inferences
- **One user message.** For local models, the export should not depend on a system role. Put the framing, report, annotations and instructions in one user message, and let the runtime's chat template wrap it. Gemma 1–3 and DeepSeek-R1 require this; Phi-4-reasoning and Mistral bring system prompts of their own.
- **Delimiters.** XML-style tags in the user message are explicitly endorsed by Mistral, and no vendor discourages them. DeepSeek's bracketed begin and end markers show a lighter alternative for the file body.
- **Context budget.** An 8k–32k window must hold the report, the annotations, the instructions, the reply and any thinking tokens. Qwen's long recommended thinking outputs, and its advice to keep at least 128K of context for thinking, imply using non-thinking mode on small contexts. They also argue for a compact export: XML attributes are compact, while JSON adds verbosity and escaping, per OpenAI's GPT-4.1 guide.
- **YaRN.** Static YaRN can hurt short-text performance, so enable it only when an export exceeds the native context.
- **Grounding.** The weaker factual knowledge of small models (noted for Phi and Gemma) favours strict instructions to answer from the document, and to say when it does not contain the answer.

### Gaps
- No open-weight vendor addresses where documents go relative to questions. None addresses per-document metadata either, except DeepSeek's file-name line.
- No vendor gives small-model guidance specific to long documents.
- I did not review:
  - the Qwen documentation site or the Qwen3.8 cards;
  - the content of Mistral's `SYSTEM_PROMPT.txt`;
  - the newer "Muse" models linked from the Llama site navigation, whose open-weight status is unknown;
  - official 2026 Phi cards.
- Whether DeepSeek-R1's advice against system prompts applies to V4 is unknown.

## Agreement, disagreement, and a structure all vendors would accept

### Takeaway
**Agreement.** The vendors agree on four points:
- separate the parts of a prompt with clear delimiters;
- prefer XML-style tags or Markdown headings over JSON as the container for document text;
- state the output format explicitly;
- ground answers in quoted or cited passages.

**Disagreement.** They differ in two places:
- Where instructions go: Anthropic and Google put documents first and the question last, while OpenAI's GPT-4.1 tests favour instructions at both ends, or else before the context.
- Whether a system prompt is used, among the open-weight models.

**A structure all of them accept** is a "sandwich" in a single user message:
1. a short statement of the task and the reply format;
2. the report, in an XML element with metadata;
3. the annotations, as XML elements with ids;
4. the full instructions and the reply format, repeated at the end.

### Cited Findings
- **Delimiters agree.**
  - Anthropic: XML tags, consistent and descriptive. — [Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
  - OpenAI: Markdown first, XML also good, and better adherence to XML in GPT-4.1. — [OpenAI GPT-4.1 notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb); [OpenAI Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
  - Google: XML or Markdown, one format per prompt. — [Google](https://aistudio.google.com/docs/prompting-strategies)
  - Mistral: Markdown and/or XML-style tags. — [Mistral](https://docs.mistral.ai/guides/prompting_capabilities/)
  - DeepSeek: bracketed begin and end markers for files. — [DeepSeek-R1](https://github.com/deepseek-ai/DeepSeek-R1)
- **JSON for document text.**
  - In OpenAI's long-context tests, JSON did especially badly as a document container. — [OpenAI GPT-4.1 notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
  - The Model Spec recommends YAML, JSON or XML for untrusted data, for safety reasons and chosen by escaping needs. That is not a quality recommendation. — [Model Spec 2026-10-29](https://model-spec.openai.com/2026-10-29.html)
  - No vendor recommends JSON for wrapping long text.
- **Placement differs.**
  - Anthropic: documents at the top, the query at the end, up to 30% better. — [Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
  - Google: context first, questions at the very end, and the format requirements at the start. — [Google](https://aistudio.google.com/docs/prompting-strategies); [Google Long context](https://aistudio.google.com/docs/long-context)
  - OpenAI GPT-4.1: instructions at both ends; if only once, above the context. — [OpenAI GPT-4.1 notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
  - OpenAI's current guide: context near the end of the developer message, and reusable content first for caching. — [OpenAI Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
- **Per-document metadata.**
  - Anthropic: `<source>` plus other metadata subtags, and an `index` attribute. — [Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
  - Anthropic's Citations API: `title`, plus `context` for metadata. — [Anthropic Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
  - OpenAI GPT-4.1: `id` and `title` attributes, or `ID | TITLE | CONTENT`. — [OpenAI GPT-4.1 notebook](https://raw.githubusercontent.com/openai/openai-cookbook/main/examples/gpt4-1_prompting_guide.ipynb)
  - OpenAI GPT-5.2: a stable ID for each document. — [OpenAI GPT-5.2](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5-2_prompting_guide)
  - DeepSeek: a `[file name]` line. — [DeepSeek-R1](https://github.com/deepseek-ai/DeepSeek-R1)
  - Mistral: source ID, title, URL and date in the tool result. — [Mistral Citations](https://docs.mistral.ai/capabilities/citations/)
  - Google: no guidance found. — [Google](https://aistudio.google.com/docs/prompting-strategies)
- **Quoting and citing.**
  - Anthropic: quotes first, in `<quotes>` tags; the Citations API is more reliable. — [Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices); [Anthropic Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
  - OpenAI GPT-5.2: anchor claims to sections; quote or paraphrase fine details. — [OpenAI GPT-5.2](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5-2_prompting_guide)
  - OpenAI GPT-4.1: `[NAME](ID)` citations. — [OpenAI GPT-4.1](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
  - Google: a "cite sources" constraint, and a grounding clause. — [Google](https://aistudio.google.com/docs/prompting-strategies)
  - DeepSeek: inline `[citation:X]`. — [DeepSeek-R1](https://github.com/deepseek-ai/DeepSeek-R1)
  - Mistral: reference chunks. — [Mistral Citations](https://docs.mistral.ai/capabilities/citations/)
  - Meta: ask the model for sources. — [Meta](https://dev.meta.ai/llama/docs/how-to-guides/prompting/)
- **Output format.**
  - Anthropic: positive phrasing, XML format indicators, matching the prompt's style, and structured outputs, since prefill is gone from 4.6. — [Anthropic](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
  - Anthropic: citations are incompatible with structured outputs. — [Anthropic Citations](https://platform.claude.com/docs/en/build-with-claude/citations)
  - OpenAI: Structured Outputs. — [OpenAI Prompt engineering](https://developers.openai.com/api/docs/guides/prompt-engineering)
  - OpenAI: GPT-5 in the API uses no Markdown by default. — [OpenAI GPT-5](https://developers.openai.com/cookbook/examples/gpt-5/gpt-5_prompting_guide)
  - OpenAI: the Model Spec's programmatic mode. — [Model Spec](https://model-spec.openai.com/2026-10-29.html)
  - Google: structured output for complex JSON. — [Google](https://aistudio.google.com/docs/prompting-strategies)
  - Mistral: `response_format`. — [Mistral](https://docs.mistral.ai/guides/prompting_capabilities/)
  - DeepSeek: JSON mode needs "json" and an example in the prompt. — [DeepSeek JSON](https://api-docs.deepseek.com/guides/json_mode)
  - Qwen: a JSON `answer` field requested through the prompt. — [Qwen3-8B](https://huggingface.co/Qwen/Qwen3-8B)
  - Meta: role, rules, instructions and an example, to avoid extraneous tokens. — [Meta](https://dev.meta.ai/llama/docs/how-to-guides/prompting/)
- **System prompts.**
  - Gemma 1–3: none. Gemma 4: native. — [Gemma](https://gemma.ai/get-started/prompt-formatting/)
  - DeepSeek-R1: avoid. — [DeepSeek-R1](https://github.com/deepseek-ai/DeepSeek-R1)
  - Phi-4-reasoning: a mandatory fixed prompt. — [Phi-4-reasoning](https://huggingface.co/microsoft/Phi-4-reasoning)
  - Ministral: recommended. — [Ministral](https://huggingface.co/mistralai/Ministral-3-8B-Instruct-2512)
  - Llama 4: supported, with a suggested template. — [Llama 4](https://dev.meta.ai/llama/docs/model-cards-and-prompt-formats/llama4/)
  - Google: critical instructions in the system instruction or at the start of the prompt. — [Google](https://aistudio.google.com/docs/prompting-strategies)
- **Native context of small models.**

  | Model | Native context | Source |
  | --- | --- | --- |
  | Qwen3 | 32K (YaRN extension carries a short-text penalty) | [Qwen3-8B](https://huggingface.co/Qwen/Qwen3-8B) |
  | Quantized Llama 3.2 | 8K | [Llama 3.2](https://dev.meta.ai/llama/docs/model-cards-and-prompt-formats/llama3_2/) |
  | Phi-4-reasoning | 32K | [Phi-4-reasoning](https://huggingface.co/microsoft/Phi-4-reasoning) |
  | Phi-4-mini | 128K | [Phi-4-mini](https://huggingface.co/microsoft/Phi-4-mini-instruct) |
  | Gemma 4 E2B/E4B | 128K | [Gemma 4](https://gemma.ai/models/gemma-4/model-card/) |
  | Ministral 3 8B | 256K | [Ministral](https://huggingface.co/mistralai/Ministral-3-8B-Instruct-2512) |
  | Qwen3.6-27B | 262K | [Qwen3.6-27B](https://huggingface.co/Qwen/Qwen3.6-27B) |

### Inferences
- **A structure consistent with every source above.** This is my synthesis; no vendor publishes it. Everything sits in one user message, optionally preceded by a vendor- or runtime-specific system prompt:
  ```
  [1–3 lines] Task: answer reader questions about the report below. Reply format: one <answer> per annotation id (details at the end).

  <document id="report" title="…" source="…" date="…">
  <section id="s1" heading="…">…plain text or light Markdown of the report…</section>
  …
  </document>

  <annotations>
  <annotation id="a1" section="s2">
  <highlight>…exact highlighted passage…</highlight>
  <comment id="a1-c1" author="…">…</comment>
  <reply id="a1-c2" author="…" to="a1-c1">…</reply>
  </annotation>
  …
  </annotations>

  <instructions>
  Using the document and annotations above, answer every question in <annotations>.
  For each annotation, first copy the sentence(s) of the document you rely on into <evidence>, then write the reply.
  Write one <answer annotation="a1"><evidence>…</evidence><reply>…</reply></answer> per annotation, and nothing else.
  If the document does not contain the answer, say so in <reply>.
  </instructions>
  ```
- **How each element maps to the guidance.**
  - Documents come before the questions and instructions (Anthropic, Google).
  - Instructions appear at both ends (OpenAI GPT-4.1, and Google's format-first advice).
  - One delimiter format, XML, is used throughout (Google). Markdown stays inside the content only.
  - Each element carries `id` and `title` attributes (OpenAI's tested XML format, Anthropic's metadata subtags).
  - The model quotes evidence before answering (Anthropic, GPT-5.2).
  - The closing paragraph begins with an explicit reference back to the material above (Google).
  - The instructions explicitly delegate authority to answer the annotations block (Model Spec).
  - Plain prose prompts bias the replies toward prose (Anthropic).
- **Why this is the safe default.** XML for both the containers and the replies is the one format that every vendor either endorses or does not object to. JSON is endorsed for output (as a structured-output or JSON mode) but discouraged as a container for long text. Where an API offers schema-constrained output (OpenAI, Gemini, Mistral, DeepSeek, Claude without citations), the same answer structure can be requested as a JSON schema instead. In chat apps the tagged-text form is the only option, because no schema can be set there.
- **Convert the HTML first.** The report should be converted from HTML to plain text or light Markdown before export, so that its own markup does not compete with the XML delimiters (GPT-4.1 caveat).
- **Map evidence back.** Exporting `<highlight>` as the exact highlighted text allows exact-match verification of `<evidence>` and `<highlight>` against the report on import. Prompt-based quotes are not guaranteed accurate; only Anthropic's Citations API guarantees valid pointers.
- **Small models (8k–32k).**
  - Keep the instructions short.
  - Use non-thinking modes, or budget for thinking tokens.
  - Split exports by section or by batches of annotations when the report and annotations exceed roughly half the window.
  - Avoid system-role dependence.
  - Many annotations in one prompt is a "multiple needles" task (Google), and very long repetitive outputs can be truncated (GPT-4.1). Both argue for batching.
- **Unknown, to test empirically.** Whether inline anchors inside the document text (for example a `<mark id="a1">` element around each highlighted passage) beat a separate annotations block. No vendor addresses inline markup of this kind.

### Gaps
- No vendor addresses documents with inline annotations, comment threads, or many questions answered in one pass.
- No cross-vendor benchmark compares XML, Markdown and pipe-delimited formats for both input and output. OpenAI's GPT-4.1 test is the only published format comparison found, and it predates the current model generations.
- All performance claims (Anthropic's 30%, OpenAI's format results, Anthropic's citation-quality comparison) are reported by the vendors themselves, not verified independently.
- The skeleton above is a synthesis and has not been tested on any model.
