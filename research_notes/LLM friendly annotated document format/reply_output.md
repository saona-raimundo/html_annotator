# Getting LLMs to return importable replies: output formats and how to enforce them (one W3C Web Annotation reply per question)

Research done 2026-12-16; every page was fetched that day unless noted. Each source's date follows its link. **[older]** marks results from before 2025, or about models that have since been replaced. Under *Cited Findings*, each line says what its source documents. *Inferences* holds my own assessment, and each one is labelled **Assessment**.

## 1. How reliable is LLM output in JSON, XML, YAML or Markdown sections, especially for long free-text values and small open models?

### Takeaway
Of JSON, XML and YAML, JSON is the one small models produce most parseably. Without enforcement, though, small models still break the structure often. Recent studies found 0.6–4B models schema-valid only 78.6–92.9% of the time, and 7–9B models produced 0% usable JSON under naive prompting. Constrained decoding brings structural validity to 100%. Long free text inside JSON costs extra: escaping errors (LaTeX, quotes) and lower-quality content. The evidence for that is older (2023–2024) but consistent. I found no benchmark of "Markdown sections" as an output format.

### Cited Findings

#### Structural validity by model size
- In a benchmark of five small open models (0.6B–4B) on 14 structured-output tasks, schema validity was 78.6%–92.9% without constrained decoding (CD) and 100% with it, using Outlines or XGrammar. CD fully rescued type-coercion failures, but "instruction-semantic failures" (e.g. multi-step function calling) remained. The author concludes that schema conformance is necessary but not sufficient. — [Chavan, arXiv:2609.23742, 20 Sep 2026](https://arxiv.org/abs/2609.23742)
- Three 7–9B open models and GPT-4o were tested on GSM8K/MATH with strict JSON output. NAIVE prompting (no system prompt) reached up to 85% task accuracy but **0% output accuracy** (correct *and* valid JSON) across all models and datasets. A minimal hand-written JSON prompt still gave 0% for two of four models. GPT-4o's 0% came from "systematic markdown-fence wrapping". Constrained decoding enforced syntax but "degrades task performance substantially in several settings", at 3.6×–8.2× latency. An iteratively optimised system prompt reached 84–87% output accuracy on GSM8K. — [Galeone et al., arXiv:2605.02363, 4 May 2026](https://arxiv.org/abs/2605.02363)
- Small language models extracting attributes from clinical notes produced JSON, YAML and XML: "JSON consistently yields the highest parseability". Robustness improved with targeted prompting and with larger models, and fell for longer documents. — [Neveditsin et al., arXiv:2507.01810, 2 Jul 2025, ACL 2025 SRW](https://arxiv.org/abs/2507.01810)
- StructuredRAG ran 24 experiments with Gemini 1.5 Pro and Llama 3 8B-instruct (4-bit). The average JSON formatting success was 82.55%, ranging "from 0 to 100%". Lists and composite objects were hardest, and Llama 3 8B often matched Gemini 1.5 Pro. **[older, Aug 2024]** — [Shorten et al., arXiv:2408.11061, 7 Aug 2024](https://arxiv.org/abs/2408.11061)
- LM Studio's documentation says: "Not all models are capable of structured output, particularly LLMs below 7B parameters." — [LM Studio docs, undated](https://lmstudio.ai/docs/developer/openai-compat/structured-output)
- On OpenAI's complex JSON-schema-following eval, gpt-4o-2024-08-06 with Structured Outputs "scores a perfect 100%", against "less than 40%" for gpt-4-0613 without it. This is a vendor eval. **[older, Aug 2024]** — [OpenAI, 6 Aug 2024](https://openai.com/index/introducing-structured-outputs-in-the-api/)
- JSONSchemaBench tests six constrained-decoding frameworks (Guidance, Outlines, llama.cpp, XGrammar, OpenAI, Gemini) on 10K real-world JSON schemas, measuring efficiency, coverage and quality. The abstract I fetched gives no per-framework numbers. — [Geng et al., arXiv:2501.10868, v1 18 Jan 2025, v3 27 Feb 2025](https://arxiv.org/abs/2501.10868)

#### Free text inside JSON (quotes, newlines, backslashes)
- Aider tested four models on 133 Exercism tasks. Code returned inside JSON scored worse than code in Markdown fences for every model, and OpenAI's `strict` mode did not help. "The models can reliably produce valid JSON, but code inside is more prone to syntax errors." Sonnet made no syntax errors yet still scored lower in JSON, which the author reads as JSON wrapping impairing reasoning, not just syntax. **[older, Aug 2024; models since replaced]** — [Aider, 14 Aug 2024](https://aider.chat/2024/08/14/code-in-json.html)
- A developer reported that GPT-4 "doesn't escape special characters in latex correctly", which made function-call JSON unparseable. A reply suggested XML, or moving the LaTeX out of the structured part. **[older, 28 Aug 2023]** — [OpenAI community](https://community.openai.com/t/function-calling-with-latex/335143)
- In JSON strings, a backslash may only start `\"`, `\\`, `\/`, `\b` (backspace), `\f` (form feed), `\n` (line feed), `\r`, `\t` (tab) or `\uXXXX`, and control characters must be escaped. — [RFC 8259 §7, Dec 2017](https://www.rfc-editor.org/rfc/rfc8259#section-7)
- llama.cpp: with `"additionalProperties": true`, the generated grammar "may produce keys that contain unescaped newlines". — [llama.cpp grammars README, master](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md)

#### XML, YAML, Markdown
- In XML, `&` and `<` "MUST NOT appear in their literal form" except as markup delimiters, or inside a comment, a processing instruction or a CDATA section. — [XML 1.0 §2.4, W3C](https://www.w3.org/TR/xml/#syntax)
- A YAML literal block scalar (`|`) keeps its content verbatim, without escape processing, but depends on indentation. — [YAML 1.2.2 §8.1.2, Oct 2021](https://yaml.org/spec/1.2.2/#812-literal-style)
- Two more studies, which I did *not* open (search-result summaries only), found YAML less reliable than JSON across models, and different models stronger in different formats. — [Long et al., "LLMs Are Biased Towards Output Formats!", arXiv:2408.08656, 2024 **[older]**](https://arxiv.org/abs/2408.08656); [Xia et al., FoFo, arXiv:2402.18667, 2024 **[older]**](https://arxiv.org/abs/2402.18667)

### Inferences
- **Assessment:** For small open models (1B–30B) without enforcement, expect a real rate of structural failure: about 1 in 10 outputs or worse below 4B, and much worse when the prompt is naive. With constrained decoding, structure stops being the problem and *content* becomes the risk. So use enforcement wherever the runtime offers it (all the local engines below do), and still validate.
- **Assessment:** GPT-4o's systematic fence-wrapping (arXiv:2605.02363) means an importer should accept a JSON document wrapped in a single ```` ```json ```` fence, and strip the fence before parsing. Chat-app users will paste exactly that.
- **Assessment:** StructuredRAG found lists of composite objects hardest, and many replies in one array is exactly that. One reply per request (API route) is the most robust; a long array of replies in one chat answer is the least.

### Gaps
- I found no benchmark of "Markdown sections" (headings or delimiters keyed by id) as a machine-read output format, and no study comparing it with JSON for parse rates.
- I found no study that measures escaping errors for TeX or Markdown inside JSON strings by model size. The evidence is anecdotal (2023 forum) or about code (2024 Aider).
- I did not get per-model parse rates for JSON, YAML and XML from arXiv:2507.01810: the PDF could not be read here. A search summary quoted Llama-3.1-8B at 59.8 (JSON), 54.2 (XML) and 23.4 (YAML); these numbers are unverified.

## 2. Which structured-output mechanisms exist, who can use them, and can they express a W3C reply ("@context" keys, fixed values, nested objects)?

### Takeaway
Every API and local engine checked enforces a JSON Schema by grammar-constrained decoding. All of them handle nested objects, and all can pin a field to a fixed value: by `const` (Anthropic, llama.cpp, xgrammar) or by a single-value `enum`, which is the portable choice. None documents any restriction on property names such as `"@context"`. The limits that matter differ:
- Anthropic allows `minItems` of only 0 or 1.
- OpenAI requires every field to be required.
- llama.cpp's `prefixItems` is broken.
- llama.cpp and Ollama do not show the schema to the model.

For a chat-app user, the only schema enforcement I found documented is the "Structured outputs" toggle in Google AI Studio. ChatGPT, Claude.ai and the Gemini app document none.

### Cited Findings

#### OpenAI (API: Chat Completions / Responses)
- Supported: string, number, boolean, integer, object, array, enum and anyOf; string `pattern`, `format` (date-time, time, date, duration, email, hostname, ipv4, ipv6, uuid) and `minLength`/`maxLength`; numeric bounds; `minItems`/`maxItems`; `$ref`/`$defs` and recursion. — [OpenAI Structured Outputs guide, fetched 2026-12-16](https://developers.openai.com/api/docs/guides/structured-outputs)
- `const` is **not** listed as a supported keyword. It appears only in the size limit, where "const values" count towards a 120,000-character total. `prefixItems` is not mentioned. `allOf`, `not`, `if/then/else` and `dependent*` are unsupported. — [same](https://developers.openai.com/api/docs/guides/structured-outputs)
- Requirements and limits:
  - "all fields or function parameters must be specified as `required`";
  - `additionalProperties: false`;
  - the root must be an object and not `anyOf`;
  - at most 5000 properties and 10 levels of nesting;
  - at most 1000 enum values.
  - Keys come out in schema order.
  - No restriction on property-name characters is stated. — [same](https://developers.openai.com/api/docs/guides/structured-outputs)
- JSON mode guarantees valid JSON but not schema adherence; OpenAI recommends Structured Outputs instead. Refusals come back in a `refusal` field that need not follow the schema. Truncation shows as `incomplete` / `max_output_tokens`. — [same](https://developers.openai.com/api/docs/guides/structured-outputs)
- The schema is compiled to a context-free grammar, and invalid tokens are masked. The first request with a new schema has added latency. "The model may still make mistakes within the values." **[Aug 2024]** — [OpenAI blog, 6 Aug 2024](https://openai.com/index/introducing-structured-outputs-in-the-api/)

#### Anthropic (API: Messages; also Bedrock, Vertex, Foundry)
- JSON outputs go in `output_config.format` (`type: "json_schema"`); strict tool use is `strict: true` on a tool. The feature is now stable. The old `output_format` parameter is deprecated: it needs the beta header `structured-outputs-2025-11-13`, which dates the original beta to November 2025. It is "available on every model". — [Anthropic structured outputs docs, fetched 2026-12-16](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
- Supported:
  - all basic types;
  - `enum` and `const` (of strings, numbers, booleans or null);
  - `anyOf`, `allOf` (with limits), `$ref`/`$defs`;
  - `required`, and `additionalProperties`, which must be `false`;
  - string formats including `date-time` and `uuid`;
  - simple regex `pattern`.

  Not supported: recursive schemas, `oneOf`, `not`, numeric and string-length constraints, external `$ref`, and array constraints "beyond `minItems` of 0 or 1". Unsupported features return a 400 error. — [same](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
- Caveats:
  - "Structured outputs don't guarantee the capitalization of string `enum` and `const` values", "typically in the first letter of a word following a space".
  - Required properties come first, then optional ones.
  - Limits: 24 optional parameters and 16 union-type parameters across strict schemas; "Schema is too complex for compilation" errors; a 180 s compilation timeout.
  - A refusal (`stop_reason: "refusal"`) or `max_tokens` cut-off can break the schema.
  - Incompatible with prefilling and Citations. — [same](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
- "Grammars apply only to Claude's direct output, not to … thinking", so Claude can "think freely while still producing structured output". A property that asks for step-by-step reasoning "might lead to a `reasoning_extraction` refusal". — [same](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)

#### Google Gemini (API)
- The current docs page, which `ai.google.dev/gemini-api/docs/structured-output` now redirects to, uses `response_format` with `mime_type: application/json` and a `schema`. Its examples send `Api-Revision: 2026-05-20`.
  - Supported: types (null via type arrays), `title`/`description`, `properties`/`required`/`additionalProperties`, string `enum` and `format` (date-time, date, time), `minimum`/`maximum`, `items`, **`prefixItems`**, and `minItems`/`maxItems`, which are "enforced".
  - `anyOf` is supported; `oneOf` behaves like `anyOf`; `allOf` is ignored.
  - `minLength`, `maxLength`, `uniqueItems` and similar keywords are silently stripped.
  - `const` and `pattern` are not mentioned.
  - A too-complex schema returns `400 INVALID_ARGUMENT`.
  - The docs advise: "While output is syntactically correct JSON, always validate values in your application." — [Gemini structured output docs, fetched 2026-12-16](https://aistudio.google.com/docs/structured-output)
- In the Google AI Studio web UI there is a "Structured outputs" toggle, with a schema editor that accepts `$defs`/`$ref`. Both sources are third-party, and they describe its location differently. — [DEV Community walkthrough](https://dev.to/neraa/from-playground-to-code-three-versions-of-one-prompt-in-google-ai-studio-3871); [Google AI developer forum](https://discuss.ai.google.dev/t/structured-output-improvements-announcement-and-actual-support/114359)

#### llama.cpp (local; GBNF)
- A JSON schema is accepted in three places: the `json_schema` body field of llama-server's completion endpoint; `response_format` in `/chat/completions`; and `--json`/`-j` in llama-cli and llama-completion. — [llama.cpp grammars README, master](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md)
- "The JSON schema is only used to constrain the model output and is not injected into the prompt. The model has no visibility into the schema", so describe it in the prompt. — [same](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md)
- Known gaps:
  - `prefixItems` "is broken" (`items` works);
  - `properties` cannot be mixed with `anyOf`/`oneOf`;
  - nested `$ref`s are broken;
  - patterns must be anchored with `^…$`;
  - no `uri`/`email` formats;
  - no `patternProperties` or `uniqueItems`;
  - "Unsupported features are skipped silently";
  - `additionalProperties` defaults to false. — [same](https://github.com/ggml-org/llama.cpp/blob/master/grammars/README.md)
- In the converter's source, `const` becomes an exact literal rule (`_generate_constant_rule` → `format_literal(value.dump())`). Property names are emitted as JSON-encoded string literals (`format_literal(json(prop_name).dump())`), so a key like `"@context"` is matched byte for byte. — [json-schema-to-grammar.cpp, master, fetched 2026-12-16](https://github.com/ggml-org/llama.cpp/blob/master/common/json-schema-to-grammar.cpp)

#### Ollama (local)
- `format` takes `"json"` or a JSON schema object, in `/api/chat` and in the OpenAI-compatible `response_format`. The docs list no supported keywords. They advise: "It is ideal to also pass the JSON schema as a string in the prompt", and to set temperature to 0. "Ollama's cloud currently does not support structured outputs." — [Ollama docs, undated, fetched 2026-12-16](https://docs.ollama.com/capabilities/structured-outputs)
- Schema-constrained output was introduced on 6 Dec 2024. That announcement lists "Performance and accuracy improvements for structured outputs" as future work. **[Dec 2024]** — [Ollama blog](https://ollama.com/blog/structured-outputs)

#### vLLM (local or self-hosted server)
- Backends: xgrammar, guidance and outlines, with the default `auto` choosing per request. lm-format-enforcer "was removed in v0.35.0", and the `guided_*` parameters were removed in v0.12.0. Requests use `extra_body={"structured_outputs": {"json": …}}` or OpenAI `response_format` `json_schema`. With a reasoning parser, constraints activate "after the first reasoning-end prefix". — [vLLM docs, page dated 26 Nov 2026](https://docs.vllm.ai/en/latest/features/structured_outputs.html)
- XGrammar's JSON-schema converter handles `const` and `enum`, accepts `items`/`prefixItems`, and logs "Keyword … is not supported" for the rest. Unsupported string `format` values are ignored with a warning. — [xgrammar json_schema_converter.cc, main, fetched 2026-12-16](https://github.com/mlc-ai/xgrammar/blob/main/cpp/json_schema_converter.cc)

#### LM Studio (local app)
- LM Studio enforces structure through `response_format` `json_schema` on its OpenAI-compatible server and SDKs. GGUF models use "llama.cpp's grammar-based sampling", and MLX models use Outlines. — [LM Studio docs](https://lmstudio.ai/docs/developer/openai-compat/structured-output)
- Its structured-output pages describe only the API/SDK route; neither mentions a toggle in the chat UI. — [LM Studio docs](https://lmstudio.ai/docs/advanced/structured-output)

### Inferences
- **Assessment: who can use what.**

  | Route | Schema enforcement available to the user | Pins fixed values | `"@context"` key | Forces one item per question (tuple) |
  |---|---|---|---|---|
  | ChatGPT / Claude.ai / Gemini app (copy by hand) | none documented | — | — | — |
  | Google AI Studio (web UI) | yes, toggle + schema editor | enum (const undocumented) | no stated limit | `prefixItems` documented |
  | OpenAI API | yes (strict) | single-value `enum` (const unlisted) | no stated limit | no `prefixItems`; `minItems`/`maxItems` yes |
  | Anthropic API | yes | `const` / `enum` (casing caveat) | no stated limit | no; `minItems` only 0/1 |
  | Gemini API | yes | `enum` | no stated limit | `prefixItems`, `minItems`/`maxItems` |
  | llama.cpp | yes (CLI flag or server) | `const` (source-verified) | literal match | `prefixItems` broken |
  | Ollama | yes (`format`) | not documented; built on llama.cpp's converter per older versions (unverified) | — | — |
  | vLLM (xgrammar) | yes | `const` / `enum` | — | `prefixItems` parsed |
  | LM Studio | API/SDK only (documented) | via llama.cpp / Outlines | — | — |

  The table is built from the findings above; cells marked "no stated limit" mean the docs say nothing, not that anyone tested it.
- **Assessment: the W3C envelope as fixed values.** A reply can be expressed so that every field except the answer is fixed:
  - `@context`, `type`, `motivation`, `id`, `target`, `creator` and `body.type` become single-value enums (or `const`);
  - `created` becomes a fixed value too, or `format: date-time`;
  - `body.value` is the only free string.

  The grammar then makes it impossible for the model to mint, copy or alter an id. That removes the "reply reuses an existing id" hazard at the source, and keeps the output native W3C. Two exceptions:
  - Claude's documented capitalisation caveat for `enum`/`const`. Ids such as `urn:uuid:…` contain no spaces, so the documented trigger is unlikely, but the importer must still compare exactly.
  - Engines that skip unsupported keywords silently (llama.cpp).
- **Assessment: one reply per question.** Only Gemini (and, untested, xgrammar) document `prefixItems`, so binding answer *i* to question *i* inside one array cannot be enforced everywhere. The portable pattern is **one request per question**, each returning one reply object with its fixed ids. Prompt caching or a shared prefix keeps the repeated document context cheap (my assumption, not checked here). With a single multi-question request, the importer must check that each expected target appears exactly once.
- **Assessment:** llama.cpp and Ollama do not show the schema to the model, and Ollama recommends repeating it in the prompt. So the prompt must also carry the template, or the model writes blind inside the grammar, which is the setup the quality studies in §3 warn about.

### Gaps
- None of OpenAI, Anthropic, Google, Ollama or LM Studio documents whether property names beginning with `@` are accepted. llama.cpp's source suggests they are. Test it with one request per provider before relying on it.
- Whether OpenAI strict mode accepts `const` is unclear (it is unlisted, yet counted in a limit). The single-value `enum` is documented.
- Ollama's docs do not say which converter or which JSON Schema keywords it supports. I could not locate the current source path.
- Not checked: OpenAI Playground, Anthropic Console/Workbench, Open WebUI, the llama.cpp server web UI, and LM Studio's current chat UI. Any of them may expose schema enforcement to non-programmers.
- Consumer chat apps (ChatGPT, Claude.ai, Gemini app): I found no documentation of user-facing schema enforcement. That is an absence of evidence, not a documented "no".

## 3. Do format constraints hurt answer quality? Tam et al. 2024, the .txt rebuttal, 2025–2026 work, and recommended patterns

### Takeaway
The 2024 claim that format restrictions degrade reasoning was largely an artefact of mismatched prompts and formats. 2025–2026 work finds that constrained decoding with equivalent prompts is neutral or beneficial for validity. Real costs remain:
- forcing the answer to begin in a rigid structure;
- small models whose probability mass on valid tokens is low;
- free text written inside JSON.

The robust pattern is reason first (thinking blocks, or an unconstrained draft), then emit a constrained envelope whose only free field is the answer text.

### Cited Findings
- **Tam et al.** found "a significant decline in LLMs reasoning abilities under format restrictions", and that "stricter format constraints generally lead to greater performance degradation in reasoning tasks". **[older: v1 5 Aug 2024, v3 14 Oct 2024]** — [arXiv:2408.02442](https://arxiv.org/abs/2408.02442)
- **.txt rebuttal ("Say What You Mean", Will Kurt; undated on the page, written in response to the 2024 paper).**
  - Its criticisms of the paper: NL and JSON runs used different prompts; the JSON prompt never mentioned JSON or a schema; it conflated JSON mode with structured generation; it relied on an AI answer-parser; and it read its own results selectively, since structured output did better on some classification tasks.
  - It re-ran the tasks with Llama-3-8B-Instruct, structured vs unstructured: GSM8K 0.78 vs 0.77, Last Letter 0.77 vs 0.73, Shuffled Objects 0.44 vs 0.41.
  - Its recommendations: use the same prompt for both, put the schema in the prompt, give an example with a reasoning field before the answer, and use the chat template. — [blog.dottxt.ai](https://blog.dottxt.ai/say-what-you-mean.html)
- **CRANE (ICML 2025)** argues that very restrictive grammars, allowing only syntactically valid final answers, reduce reasoning. It shows that adding grammar rules for reasoning preserves it, with gains of "up to 10% points" on GSM-symbolic and FOLIO. — [Banerjee et al., arXiv:2502.09061, v1 13 Feb 2025, v4 5 Sep 2025](https://arxiv.org/abs/2502.09061)
- **Draft-Conditioned Constrained Decoding** traces the harm to probability-mass distortion when the model assigns low probability to valid continuations (a "projection tax"). It generates an unconstrained draft first, then constrains decoding conditioned on it. Strict structured accuracy rose by up to +24 points; for a 1B model on GSM8K it went from 15.2% to 39.0%. Smaller model pairs matched larger constrained baselines. — [Reddy et al., arXiv:2603.03305, v1 8 Feb 2026, v2 27 Jun 2026](https://arxiv.org/abs/2603.03305)
- **"Constrained Decoding: Harmful or Beneficial?"** covers eleven open models from four families. "Apparent performance degradation largely stems from non-equivalent prompting and output formats rather than from decoder-level masking." Validity constraints improve reliability and extractability. — [Nguyen et al., arXiv:2610.35328, 26 Oct 2026](https://arxiv.org/abs/2610.35328)
- **Small models**: CD removes all structural failures, but a scale-dependent semantic gap remains. — [arXiv:2609.23742, Sep 2026](https://arxiv.org/abs/2609.23742). A second study found CD degraded task accuracy in several 7–9B settings, at 3.6–8.2× latency, and that prompt optimisation did better. — [arXiv:2605.02363, May 2026](https://arxiv.org/abs/2605.02363)
- A search-result snippet says JSONSchemaBench found constrained decoding gave *higher* reasoning-task accuracy than unconstrained decoding. I could not confirm this from the abstract I fetched. — [arXiv:2501.10868](https://arxiv.org/abs/2501.10868)
- Free text written inside JSON lowered code quality across models; strict mode did not help. **[older, Aug 2024]** — [Aider](https://aider.chat/2024/08/14/code-in-json.html)
- **Vendor guidance on reasoning before structure:**
  - Anthropic's grammar does not apply to thinking blocks, and it advises keeping reasoning in thinking rather than in a schema property, which may cause a `reasoning_extraction` refusal. — [Anthropic docs](https://platform.claude.com/docs/en/build-with-claude/structured-outputs)
  - vLLM applies constraints only after the reasoning-end marker when a reasoning parser is configured. — [vLLM docs, 26 Nov 2026](https://docs.vllm.ai/en/latest/features/structured_outputs.html)
  - OpenAI emits keys in schema order; its chain-of-thought example puts `steps` before `final_answer`. — [OpenAI guide](https://developers.openai.com/api/docs/guides/structured-outputs)

### Inferences
- **Assessment: recommended patterns, in order of preference.**
  1. *Reasoning outside the grammar, then a fixed envelope.* Use a thinking model (Claude extended thinking; vLLM or llama.cpp with a reasoning parser) or a two-pass draft-then-constrain. The constrained part is the W3C envelope with fixed ids and one free `body.value` string.
  2. *Write the schema and a filled example into the prompt.* This keeps prompt and structure equivalent, which is the main lesson of the .txt rebuttal and of arXiv:2610.35328, and is required for llama.cpp and Ollama, whose schema the model never sees.
  3. *For small models, keep CD* for structure (it takes validity to 100%), but keep the constrained part minimal, so the projection tax falls only on boilerplate the grammar fully determines.
- **Assessment:** Under this pattern almost nothing is generated "inside" the structure except the answer string, so the Tam et al. style penalty mostly does not apply. What remains is the cost of writing a long answer as a JSON-escaped string, which §5 covers.
- **Assessment:** A free-text answer that the tool wraps itself is the quality-optimal pattern (no escaping, no constraint), but it conflicts with the W3C-only import constraint; §4 discusses this.

### Gaps
- No study measures the quality cost of writing a *long prose or TeX answer* as a JSON string value, as opposed to code (Aider) or short answers (GSM8K-style).
- The model lists and sizes for arXiv:2609.23742 and 2610.35328 were not on the abstract pages.

## 4. Can models produce valid W3C JSON-LD from a template or schema? Are LLMs poor at minting ids? Template (a) vs minimal answers the tool wraps (b) vs full JSON-LD (c)

### Takeaway
LLM-written linked-data markup is error-prone when unconstrained: 40–50% of GPT-3.5/GPT-4 schema.org markup was invalid, non-factual or non-compliant. LLMs are poor random generators and corrupt long random ids when copying them, so they should neither mint nor retype ids. The strongest option that keeps the native-W3C constraint is (a), a template whose ids the tool has already minted. Fixed values should lock those ids wherever a schema engine is available, and the importer should validate them strictly everywhere else. Option (c) is the weakest. Option (b) is the most robust for text, but is a departure unless the wrapping is a separate, documented converter that emits W3C before import.

### Cited Findings

#### What a W3C reply must contain
- An Annotation "MUST have 1 or more `@context` values and `http://www.w3.org/ns/anno.jsonld` MUST be one of them". It "MUST have exactly 1 IRI that identifies it" and "1 or more types, and the `Annotation` class MUST be one of them". "There MUST be 1 or more `target`"; there "SHOULD be 1 or more `body`". — [W3C Web Annotation Data Model §3.1, Recommendation 23 Feb 2017](https://www.w3.org/TR/annotation-model/#annotations)
- TextualBody: "There MUST be exactly 1 `value`". The body SHOULD have the `TextualBody` class and SHOULD have exactly one `format` (§3.2.1, §3.2.4). — [W3C §3.2.4](https://www.w3.org/TR/annotation-model/#embedded-textual-body). `text/markdown` is a registered media type usable as `format`. — [RFC 7763, Mar 2016](https://www.rfc-editor.org/rfc/rfc7763)
- `replying`: "The motivation for when the user intends to reply to a previous statement, either an Annotation or another resource." — [W3C §3.3.5](https://www.w3.org/TR/annotation-model/#motivation-and-purpose)
- `creator` SHOULD be exactly one. `Software` is "a software agent, such as a user's client or a machine learning system that creates Annotations". Each agent SHOULD have exactly one `name`. `created` SHOULD be exactly one and is an `xsd:dateTime` with the UTC timezone written as "Z". — [W3C §3.3.1–3.3.2](https://www.w3.org/TR/annotation-model/#lifecycle-information)
- An AnnotationPage "MUST have 1 or more types, and the `AnnotationPage` class MUST be one of them" and "MUST have an array of 1 or more Annotations as the value of `items`". A standalone page MUST have `@context`. — [W3C §5.2](https://www.w3.org/TR/annotation-model/#annotation-page)
- The W3C's conformance tests are vendored in the repository at `tests/w3c/annotation-tests/` (`annotationMusts.test`, `annotationOptionals.test`), per the project's CLAUDE.md. — local files

#### LLM-generated linked data
- "40-50% of the markup produced by GPT-3.5 and GPT-4" for schema.org (JSON-LD) were "either invalid, non-factual, or non-compliant with the Schema.org ontology". The errors could be removed by LLM-powered checking agents; reviewers describe a SHACL validity agent. **[older models; submitted Jun 2024, published 2025]** — [Dang et al., LLM4Schema.org, Semantic Web journal](https://www.semantic-web-journal.net/content/llm4schemaorg-generating-schemaorg-markups-large-language-models)

#### Minting and copying ids
- In a test of 11 models across 15 distributions, batch generation reached "a 7% median pass rate", and "10 of 11 models passing none of the distributions" when sampled by independent requests. The authors conclude that LLMs "lack a functional internal sampler" and that external tools are needed. — [Zhao et al., arXiv:2601.05414, v1 8 Jan 2026, v3 21 Apr 2026](https://arxiv.org/abs/2601.05414)
- LLMs asked for random numbers often answer deterministically, with biases that vary by model and prompt language. — [Coronado-Blázquez, arXiv:2502.19965, Feb 2025](https://arxiv.org/abs/2502.19965)
- Copying corrupts ids: gpt-4.1-mini returned `…-333181908abf5` for `…-333181908ab1` while echoing object ids. A reply notes that "UUIDs are the last thing a model would be able to properly quote" and suggests placeholders that code replaces. — [OpenAI community, 1 May 2025](https://community.openai.com/t/gpt-4-1-mini-breaks-the-guuids/1247962)
- An anecdote: ChatGPT-generated UUIDs produced a duplicate-key error because the model repeated ones it had already produced. — [Julia Discourse, date not checked](https://discourse.julialang.org/t/llms-and-uuids/115217)
- A practitioner article (seen as a search summary only) recommends making the model choose from a fixed set of valid ids, or use simple readable identifiers, instead of inventing UUIDs. — [DEV Community](https://dev.to/nikhilverma/llms-as-unreliable-narrators-dealing-with-uuid-hallucination-151e)

### Inferences
- **Assessment: why the observed hazard happens.** The evidence above says models neither produce random strings nor copy long ones faithfully. A model asked to write a reply id with no id slot of its own will reuse a nearby id (the question's, or another annotation's) or invent a non-unique one. Merge-by-id then turns this into silent data loss. The fix must not depend on model behaviour.
- **Assessment: comparing the three options against the native-W3C constraint.**
  - **(a) Tool-filled template; the model writes only `body.value`.** The output is native W3C, so it fits the constraint.
    - *With an API or local engine:* fixed values lock `@context`, `id`, `type`, `motivation`, `target`, `creator` and `body.type` (§2). The model cannot touch ids, and structure is guaranteed. One request per question gives exactly one reply per question.
    - *In a chat app:* there is no enforcement. The model may still retype or alter ids, drop entries, or mis-escape TeX. The importer must therefore treat the template's pre-minted ids as an allow-list: every reply's `id` must be one the tool minted for this export, and must not already exist in the store. Every `target` must be the question paired with that id. Reject (never merge) any reply that fails.
    - *Overall:* the best fit; its failures are detectable.
  - **(b) Minimal format (id → text, or Markdown sections) that the tool wraps.** No JSON escaping is needed, the model never sees the reply ids, and the tool mints them. But the importer would accept a non-W3C format, which breaks the hard constraint. It is acceptable only as an explicit, documented departure, or as a separate converter that writes W3C JSON-LD which is then imported normally.
  - **(c) The model writes full W3C JSON-LD.** The model must mint ids (unreliable), copy targets (error-prone) and produce `created` timestamps it may not know. LLM4Schema.org's error rate suggests unconstrained JSON-LD often fails validation. Use it only when every field except the text is locked by a schema, at which point it *is* (a).
- **Assessment:** Short question labels (Q1…Qn) in the prompt, mapped back by the tool, reduce copy errors, as the forum advice suggests. In (a), though, the full ids must still appear in the output. That is acceptable only when enforced by grammar or verified by the importer.
- **Assessment:** `created` and `creator.name` are best filled by the tool. The tool knows the time and the model id it called, whereas a model may misreport either. A chat-app export can pre-fill a placeholder `name` that the user edits.

### Gaps
- No published study measures how often LLMs reuse or alter ids when asked to write W3C or other JSON-LD replies. The evidence is indirect: randomness studies, and anecdotes about copying UUIDs.
- I found no study of LLMs generating W3C Web Annotations specifically; LLM4Schema.org (schema.org) is the closest.

## 5. Which output format is most robust when answers contain Markdown and TeX?

### Takeaway
Text that is only delimited (Markdown sections, a YAML literal block, XML CDATA) needs no escaping of TeX or Markdown, but none of these is W3C, and YAML and XML parse worse for small models. JSON parses best and is the native format. Its specific danger for TeX is that a *single* backslash before `f`, `b`, `n`, `r`, `t` produces *valid* JSON with silently corrupted text: `\frac`, `\beta`, `\nabla`, `\rho`, `\theta`. Constrained decoding prevents parse errors but not this corruption.

### Cited Findings
- JSON escapes are limited to `\" \\ \/ \b \f \n \r \t \uXXXX`. — [RFC 8259 §7](https://www.rfc-editor.org/rfc/rfc8259#section-7)
- GPT-4 failed to escape LaTeX in function-call JSON. **[older, 2023]** — [OpenAI community](https://community.openai.com/t/function-calling-with-latex/335143)
- Code inside JSON had more syntax errors than code in Markdown fences, because quotes need double escaping. **[older, 2024]** — [Aider](https://aider.chat/2024/08/14/code-in-json.html)
- XML requires `&` and `<` to be escaped outside CDATA, which matters because TeX uses `&` for alignment and `<` in math. — [XML 1.0 §2.4](https://www.w3.org/TR/xml/#syntax)
- YAML literal blocks need no escaping but depend on indentation. — [YAML 1.2.2 §8.1.2](https://yaml.org/spec/1.2.2/#812-literal-style)
- For small models, JSON parsed best of JSON, YAML and XML. — [arXiv:2507.01810, Jul 2025](https://arxiv.org/abs/2507.01810)
- A constrained JSON string grammar lets the model emit only legal escapes. Gemini's docs say outputs are "syntactically correct" but values must still be validated. — [Gemini docs](https://aistudio.google.com/docs/structured-output); [OpenAI blog, 2024](https://openai.com/index/introducing-structured-outputs-in-the-api/)

### Inferences
- **Assessment: the TeX failure modes in JSON, derived from RFC 8259.**
  - A single backslash before `a`, `c`, `d`, `e`, `g`, `l`, `m`, `p`, `s`, `v` and so on is an invalid escape. It causes a parse error, which is loud and recoverable by the user. Examples: `\alpha`, `\sum`, `\int`, `\mathbb`, `\left`, `\cdot`.
  - `\u` in `\underline` or `\usepackage` fails unless four hex digits follow.
  - A single backslash before `b`, `f`, `n`, `r`, `t` is a *legal* escape and parses silently into a control character: `\beta`→U+0008+"eta", `\frac`→U+000C+"rac", `\nabla`/`\neq`/`\nu`→newline+…, `\rho`/`\right`→CR+…, `\theta`/`\tau`/`\times`/`\text`→tab+….
  - Under constrained decoding the first two kinds become impossible, but the silent kind remains possible: a grammar would accept a model "meaning" `\frac` but emitting `\f`.
- **Assessment: mitigations, keeping JSON (W3C) as the format.**
  1. Put an example in the prompt whose `value` contains doubled backslashes (`"\\frac{a}{b}"`), Markdown and a newline escape, so the model sees the intended escaping.
  2. On import, flag (do not auto-fix) any `body.value` containing U+0008, U+000C, U+000D or a tab directly followed by letters that complete a common TeX command. Show the user the suspected `\frac` / `\beta` / `\theta` reading.
  3. In chat apps, ask for the JSON in one fenced code block, so the chat UI does not render the Markdown or TeX before copying. Accept that fence on import.
  4. Declare `"format": "text/markdown"` on the TextualBody, so the client renders the value as Markdown with math.
- **Assessment: overall ranking for this tool.**
  - *JSON under constrained decoding, with fixed ids:* best when an API or local engine is available.
  - *Plain JSON from a filled template, with strict import validation and TeX-corruption flags:* best for chat apps, where a schema cannot be enforced.
  - *Delimited Markdown sections:* robust for text, but only as a documented departure or pre-import converter.
  - *YAML or XML:* not recommended. They are non-native, parse worse on small models, and TeX's `&`/`<` hit XML.

### Gaps
- No benchmark measures how often current models (2026) single-escape TeX inside JSON, either free or under constrained decoding. The silent-corruption analysis above is derived from RFC 8259, not measured.
- No source checked whether chat apps' copy buttons preserve backslashes in fenced JSON. It is expected, but unverified.
