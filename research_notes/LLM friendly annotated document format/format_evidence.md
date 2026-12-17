# Evidence on how a document's input format, model size and token cost affect LLM reading comprehension (as of December 2026)

Labels used below: **[PR]** peer-reviewed (venue given); **[PP]** preprint, not peer-reviewed; **[BLOG]** blog post, vendor write-up or technical report; **[DOCS]** a model vendor's own documentation. **(older models)** marks results on models such as GPT-3/3.5, Llama 2, Falcon or Flan-T5, which newer models may have overtaken. Numbers are copied from the sources. Where a fetched summary pointed out an inconsistency inside a paper, the inconsistency is noted.

## 1. Prompt-format sensitivity: how large are the effects, who is most sensitive, which formats win, and is it shrinking?

### Takeaway
On 2023–2024 models, formatting changes that keep the meaning the same moved accuracy a lot: a median of about 7.5 points, up to 76 points on LLaMA-2-13B, and about 54 points on one GPT-4 task. No format won across models or tasks, and format rankings hardly transfer from one model to another. Newer evidence is mixed. Stronger models are generally more robust, and an EMNLP 2025 paper finds that much of the measured sensitivity comes from rigid answer scoring. But a NeurIPS 2026 benchmark still finds that single meaning-preserving perturbations cut performance by up to 12% and flip model rankings in 63% of cases.

### Cited Findings
**Sclar et al., "Quantifying Language Models' Sensitivity to Spurious Features in Prompt Design" (FormatSpread), 2023 [PR: ICLR 2024] (older models)**
- The models were LLaMA-2-7B, -13B and -70B (the 70B run with 4-bit quantization in the spread experiments), Falcon-7B, Falcon-7B-Instruct and GPT-3.5-Turbo. Only "spurious" formatting was varied: separators (": ", " -- ", "||", newlines), spacing, the casing of descriptors, and enumeration style ("(A)", "A.", Roman numerals) — [ar5iv full text](https://ar5iv.labs.arxiv.org/html/2310.11324)
- The largest gap was up to 76 accuracy points, for LLaMA-2-13B in few-shot settings. The abstract states that the sensitivity persists when model size, the number of few-shot examples, or instruction tuning is increased. — [arXiv](https://arxiv.org/abs/2310.11324)
- With 10 sampled formats per task, the median spread was 7.5 points. In every LLaMA-2 setting, 20% of tasks had a spread of at least 15 points, and several tasks exceeded 70. With 320 formats, 1-shot LLaMA-2-70B had a median spread of 17.1 points (25% of tasks at least 29.2). GPT-3.5, scored by exact prefix match, had a median spread of 6.4 points (25% of tasks at least 14.8) — [ar5iv](https://ar5iv.labs.arxiv.org/html/2310.11324)
- Format rankings transfer weakly between models. The ordering of formats was preserved 57.5% of the time between LLaMA-2-7B and 13B, 55.9% between LLaMA-2-7B and Falcon-7B, and 61.1% between Falcon-7B and Falcon-7B-Instruct, against 50% by chance. The authors conclude that no format is inherently good or bad across models — [ar5iv](https://ar5iv.labs.arxiv.org/html/2310.11324)

**He et al., "Does Prompt Formatting Have Any Impact on LLM Performance?", Nov 2024 [PP, Microsoft] (older models)**
- The models were gpt-35-turbo-0613, gpt-35-turbo-16k-0613, gpt-4-1106-preview and gpt-4-32k-0613. The formats were plain text, Markdown, YAML and JSON, applied to the whole prompt template (persona, instructions, examples, output-format instructions, user request). The input is wrapped as well, but input-only formatting is not isolated, and HTML and XML were not tested — [arXiv HTML](https://arxiv.org/html/2411.10541)
- The largest gaps in its Table 1:
  - gpt-4-32k-0613 on HumanEval: 76.2 pass@1 with plain text, 21.95 with JSON.
  - gpt-35-turbo-0613 on HumanEval: 59.8 with JSON, 40.2 with plain text.
  - gpt-35-turbo-0613 on MMLU: 59.7 with JSON, 50.0 with Markdown.
  - gpt-35-turbo-0613 on NER Finance: 37.2 with plain text, 24.6 with YAML.

  The abstract's "up to 40%" for code translation is not reproduced exactly by the tables — [arXiv HTML](https://arxiv.org/html/2411.10541)
- The winning format differs by model. JSON was best for GPT-3.5 on MMLU, HumanEval and CODEXGLUE, and Markdown was best for gpt-4-1106-preview on MMLU, HumanEval and FIND. The authors conclude that no format is best everywhere, not even within one generation of a model family. The overlap (IoU) of the top formats across model families was often below 0.2 — [arXiv HTML](https://arxiv.org/html/2411.10541)
- GPT-4 was more robust. Its coefficient of mean deviation stayed below 0.036 for gpt-4-1106-preview on every benchmark, against 0.035–0.176 for GPT-3.5. On MMLU, only 16% of GPT-3.5's responses matched between the Markdown and JSON prompts — [arXiv HTML](https://arxiv.org/html/2411.10541)

**Mizrahi et al., "State of What Art? A Call for Multi-Prompt LLM Evaluation", 2024 [PR: TACL 2024] (older models)**
- The study covers 6.5M instances and 39 tasks from three benchmarks — [arXiv](https://arxiv.org/abs/2401.00595)
- It tested 16 open instruction-tuned models (Flan-T5 from 80M to 11B, T0, Alpaca, Vicuna, Falcon-7B-Instruct, MPT-7B and others) and 4 OpenAI models (davinci, text-davinci-002/003, GPT-3.5-Turbo). It varied the wording of instructions, with about 175–240 validated paraphrases per task, not the markup format — [arXiv HTML](https://arxiv.org/html/2401.00595)
- Model rankings agreed poorly across paraphrases: Kendall's W was 0.271–0.540 on LMentry, and Kendall's τ was negative for 15 of 25 tasks. Single edits swung accuracy:
  - Falcon-7B went from 0.81 to 0.19 when "contain" became "have".
  - text-davinci-003 went from 0.60 to 0.14 after a quotation-mark change.
  - GPT-3.5-Turbo went from 0.04 to 0.70.

  The paper proposes reporting MaxP, AvgP, saturation and a combined score over many prompts — [arXiv HTML](https://arxiv.org/html/2401.00595)

**Zhuo et al., ProSA, 2024 [PR: EMNLP 2024 Findings]**
- Larger models are more robust to prompt variation, and few-shot examples reduce sensitivity. Sensitivity is higher on complex reasoning tasks, and higher decoding confidence goes with robustness. The abstract gives no effect sizes — [arXiv](https://arxiv.org/abs/2410.12405)

**Hua et al., "Flaw or Artifact? Rethinking Prompt Sensitivity in Evaluating LLMs", 2025 [PR: EMNLP 2025 main]**
- The study tested seven models: Llama-3.1-8B-Instruct, Qwen2-7B-Instruct, Gemma-2-9B-it, Ministral-8B, GPT-4o-mini, GPT-4.1-mini and Gemini 2.0 Flash. It used 6 benchmarks × 12 templates, varying wording, answer format and delimiters — [arXiv HTML](https://arxiv.org/html/2509.01790v1); [ACL Anthology](https://aclanthology.org/2025.emnlp-main.1006/)
- Much of the measured sensitivity comes from heuristic scoring (log-likelihood or rigid answer matching):
  - Gemma-2 on ARC-Challenge ranged from 0.25 to 0.90 across templates (std 0.28) under heuristic scoring, but had a std of 0.005 when an LLM judge scored the answers.
  - The mean Spearman correlation of model rankings across prompts rose from 0.30 to 0.95 on ARC, and from 0.15 to 0.90 on GPQA.

  — [arXiv HTML](https://arxiv.org/html/2509.01790v1)
- With judge scoring, no clean size pattern remains: on ARC the 7–9B open models had std 0.0048–0.0105, and the proprietary models 0.0037–0.0050 — [arXiv HTML](https://arxiv.org/html/2509.01790v1)

**Romanou et al., Brittlebench, 2026 [PR: NeurIPS 2026 according to arXiv]**
- Semantics-preserving perturbations reduce the performance of state-of-the-art open-weight and commercial models by up to 12%. A single perturbation changes the models' relative ranking in 63% of cases, and perturbations can account for up to half of a model's performance variance. The abstract names neither the models nor the perturbation types — [arXiv](https://arxiv.org/abs/2603.13285)

**McMillan, "Structured Context Engineering for File-Native Agentic Systems", Feb 2026 [PP]**
- The study ran 9,649 experiments on 11 models: frontier Claude, GPT and Gemini, plus open-source models. The task was SQL generation from schemas written in YAML, Markdown, JSON or TOON.
- Format had no significant effect on overall accuracy (χ²=2.45, p=0.484), but individual models, especially open-source ones, showed format-specific sensitivities.
- The 21-point gap between frontier and open-source models exceeded any format effect.

— [arXiv](https://arxiv.org/abs/2602.05447)

**Vendor guidance on delimiters for documents [DOCS]**
- OpenAI's GPT-4.1 guide reports that XML did well in its long-context testing, as did Lee et al.'s `ID: 1 | TITLE: … | CONTENT: …` layout, while "JSON performed particularly poorly". It recommends Markdown as the starting point for structuring a prompt — [OpenAI cookbook](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- Anthropic recommends wrapping each document in `<document>` tags with `<document_content>` and `<source>` subtags, and nesting tags where content has a hierarchy — [Claude docs](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)

### Inferences
- The most dramatic effects (76 points, 0.81→0.19) were measured on 2023-era models with log-likelihood or exact-match scoring. For free-text answers judged on meaning, the 2025 evidence suggests that current models are much less sensitive to format, but not insensitive (Brittlebench 2026).
- Format rankings do not transfer between models. So a document format for small models should be checked on the specific target models, not chosen from a literature "winner".
- The one recommendation that holds across sources: separate documents, metadata and questions with explicit delimiters (XML-style tags), and do not put long prose inside JSON strings. Both rest on vendor guidance (OpenAI, Anthropic), not on peer-reviewed comparisons.

### Gaps
- I found no peer-reviewed study that isolates the format of the input document (as opposed to the whole prompt template) for reading comprehension on 2025–2026 frontier models such as Claude 4.x/5.x, GPT-5.x or Gemini 2.5/3.x.
- The Brittlebench abstract does not say which models were tested or whether markup or format changes are among its perturbations. Only the abstract was available.
- ProSA's model list and effect sizes were not retrieved; only the abstract was available.

## 2. Document representation for QA and RAG: plain text, Markdown, HTML (raw or cleaned)

### Takeaway
Raw HTML is clearly worst: in HtmlRAG it scored 10–16 points below plain text with Llama-3.1-8B and 70B. Once boilerplate is cleaned out, plain text, Markdown and cleaned HTML land within a few points of each other. For the 8B model, plain text was as good as or better than cleaned HTML on most metrics. HtmlRAG's headline gain comes from pruning the input to 4K tokens, not from HTML itself. For structured content such as tables or questionnaires, the evidence conflicts: one study favours HTML for open models, another finds HTML worst for open models. Frontier models are nearly insensitive to the format.

### Cited Findings
**Tan et al., HtmlRAG, 2024 [PR: WWW 2025]**
- The readers were Llama-3.1-8B-Instruct and Llama-3.1-70B-Instruct, on six QA datasets: ASQA, HotpotQA, NQ, TriviaQA, MuSiQue and ELI5 — [arXiv HTML](https://arxiv.org/html/2411.02959)
- Results at 128K context with no pruning (raw HTML / plain text / Markdown / cleaned HTML):

  | Metric | Llama-3.1-70B | Llama-3.1-8B |
  |---|---|---|
  | ASQA Hit@1 | 44.00 / 59.75 / 56.00 / 58.75 | 47.75 / 61.50 / 61.75 / 61.00 |
  | NQ Hit@1 | 46.75 / 59.75 / 57.00 / 58.00 | 47.25 / 59.25 / 57.50 / 59.00 |
  | HotpotQA EM | 28.00 / 41.00 / 39.00 / 42.25 | 28.75 / 39.25 / 37.50 / 39.50 |
  | TriviaQA Hit@1 | not extracted | 85.00 / 94.00 / 91.50 / 92.00 |

  — [arXiv HTML](https://arxiv.org/html/2411.02959)
- For the 8B model, plain text beat cleaned HTML on ASQA, NQ and TriviaQA Hit@1 and EM, ROUGE-L and BLEU. The authors attribute the smaller model's weaker HTML results to the extra tags taking up context — [arXiv HTML](https://arxiv.org/html/2411.02959)
- Pruned HTML at 4K tokens was best: ASQA Hit@1 was 71.75 for 8B and 68.50 for 70B. So most of the gain comes from removing irrelevant content — [arXiv HTML](https://arxiv.org/html/2411.02959)

**Ahmad et al., HCT-QA, v3 March 2026 [PP]**
- This is human-centric table QA, scored as F1 (CSV / Markdown / HTML):

  | Model | CSV | Markdown | HTML |
  |---|---|---|---|
  | ChatGPT 4.1 | 0.484 | 0.529 | 0.543 |
  | ChatGPT 4o | 0.541 | 0.567 | 0.563 |
  | Qwen2.5-72B | 0.422 | 0.453 | 0.582 |
  | Llama-3.3-70B | 0.431 | 0.443 | 0.499 |
  | Qwen2.5-7B | 0.301 | 0.311 | 0.334 |
  | Llama-3.1-8B | 0.191 | 0.262 | 0.311 |

  The paper concludes that large closed models are insensitive to format and that medium and small models do better with HTML. The evidence is six models — [arXiv HTML](https://arxiv.org/html/2504.20047)

**Nguyen et al., QASU (questionnaire data), October 2025 [PP]**
- Six serializations were compared: HTML, JSON, Markdown, Turtle, plain text and XML.
  - On Answer Lookup, GPT-5-mini scored 75.4 with HTML and 66.6 with Turtle.
  - On Answer Lookup, Gemini-2.5-Flash scored best with plain text (88.0); HTML gave 86.9.
  - For the open models, HTML was the worst format on Answer Lookup: Qwen3-32B scored 67.6 with HTML against 78.9 with plain text, and Llama3-70B 64.6 with HTML against 81.1 with XML.

  The best format varies by model and task — [arXiv HTML](https://arxiv.org/html/2510.26238)
- This contradicts HCT-QA's finding that open models do better with HTML.

**OHRBench ("OCR Hinders RAG"), 2024 [PR: ICCV 2025]**
- The generators were Qwen2-7B, Qwen2-72B and Llama-3.1-8B. For tables, HTML performed worse than Markdown and LaTeX in retrieval. In generation, HTML and LaTeX were similar and Markdown was worse, because Markdown cannot represent merged cells — [arXiv HTML](https://arxiv.org/html/2412.02592)

**Hong et al., Chroma "Context Rot", July 2025 [BLOG: technical report]**
- 18 models were tested, including Claude Opus 4 and Sonnet 4, GPT-4.1, o3, Gemini 2.5 Pro and Flash, and Qwen3 at 8B, 32B and 235B.
  - On LongMemEval, focused prompts of about 300 tokens beat the full prompts of about 113K tokens for every model.
  - In the needle tasks, haystacks of shuffled sentences outperformed logically structured ones for all 18 models; the report calls this counterintuitive.

  — [Chroma](https://www.trychroma.com/research/context-rot)

**Blog comparisons of HTML and Markdown (low rigour; they conflict)**
- web2md tested Claude Opus 4.7 on 12 web pages with 36 questions. Factual accuracy was 89% with Markdown, 71% with raw HTML and 76% with plain text. The author sells the Markdown converter, the HTML side was raw `outerHTML`, and there was no significance testing — [web2md, 2026](https://web2md.org/blog/html-vs-markdown-claude-token-test-2026)
- Stagehand tested claude-sonnet-5 on 10 pages for web-agent "READ" tasks.
  - Raw HTML scored 92%, the accessibility tree 88% and Markdown 80%.
  - Tokens per correct answer were 5,094 for raw HTML and 1,992 for Markdown.
  - The task is reading page elements, not reading articles, and the author is a vendor.

  — [Stagehand, Oct 2026](https://www.stagehand.dev/blog/html-vs-markdown-vs-accessibility-tree-llm)

### Inferences
- For prose, the order is clear: raw HTML is worst, and cleaned HTML, Markdown and plain text are close to each other. Small models (8B) lean toward the least markup. Removing irrelevant content (HtmlRAG's pruning, Chroma's focused prompts) matters more than which of the cleaned formats is used.
- Markup is worth keeping where it carries meaning a flat format cannot hold: merged or spanning table cells, and the boundaries of a highlighted passage. Elsewhere it mostly costs tokens.

### Gaps
- I found no study that compares formats on long scientific or technical reports containing math, tables and code together.
- PDF-to-Markdown conversion studies, such as [arXiv 2508.15817](https://arxiv.org/html/2508.15817v1), turned up only in search results and were not read.
- HtmlRAG is the only peer-reviewed comparison of plain text, Markdown and HTML that includes a small open model, and it tests only the Llama-3.1 family.

## 3. Tables: how should they be serialized, and does the answer depend on model size?

### Takeaway
The studies conflict across model generations:
- On GPT-3.5, HTML won (Sui).
- On GPT-3 text-davinci-003, DataFrame code and JSON won and Markdown was worst (Singha).
- On GPT-4.1-nano, Markdown key-value records won and CSV was near the bottom (blog).

2025–2026 work is split. HCT-QA and TeleTables favour HTML for most models, while QASU finds HTML worst for open models on lookup. Markdown and CSV cannot express merged cells or multi-level headers, which costs accuracy on complex tables. The format gaps shrink for stronger models, but not in step with size among small ones.

### Cited Findings
**Sui et al., "Table Meets LLM", 2023 [PR: WSDM 2024] (older models)**
- The models were GPT-3.5 (text-davinci-003) and GPT-4, on the SUC benchmark's seven structural tasks (table partition, cell lookup, reverse lookup, column retrieval, row retrieval, size detection, merged-cell detection). The averages below are unweighted means of those seven tasks:

  | Format | GPT-3.5 | GPT-4 |
  |---|---|---|
  | NL + separators | 55.67 | 70.21 |
  | Markdown | 54.71 | 71.78 |
  | JSON | 55.76 | 70.23 |
  | XML | 56.48 | 72.76 |
  | HTML | 62.43 | 73.62 |

  — [arXiv HTML](https://arxiv.org/html/2305.13062v5)
- HTML's lead shrank with the stronger model. On GPT-3.5 it was about 6.8 points over NL + separators and 7.7 over Markdown; on GPT-4 it was 0.9 over XML and 1.8 over Markdown — [arXiv HTML](https://arxiv.org/html/2305.13062v5)
- Placing the questions behind the table instead of ahead of it cut overall accuracy by 6.81%; size detection fell 14.3 points and row retrieval 10.3. Removing the one-shot example cost about 30% — [arXiv HTML](https://arxiv.org/html/2305.13062v5)

**Singha et al., "Tabular Representation, Noisy Operators, and Impacts on Table Structure Understanding Tasks in LLMs", 2023 [PP] (older model: text-davinci-003 only)**
- Fact-finding (pass@1): DFLoader (pandas DataFrame code) 79.79, JSON 77.93, TSV 75.80, CSV 75.78, Data-Matrix 72.64, HTML 71.40, Markdown 67.32 — [ar5iv](https://ar5iv.labs.arxiv.org/html/2310.10358)
- Transformation (F1): DFLoader 98.55, JSON 94.89, CSV 89.55, HTML 73.11, Markdown 36.11 — [ar5iv](https://ar5iv.labs.arxiv.org/html/2310.10358)
- HTML is verbose: about half as many rows fit in the prompt. Transposing a table was the most damaging noise operation; for JSON it lowered row lookup by 76 points — [ar5iv](https://ar5iv.labs.arxiv.org/html/2310.10358)

**Later work**
- **HCT-QA, 2025–26 [PP]:** HTML scored above Markdown by an average of 4.6 F1 points. The HTML-over-Markdown margin was 12.9 points for Qwen2.5-72B, 5.6 for Llama-3.3-70B, 4.9 for Llama-3.1-8B, 2.3 for Qwen2.5-7B and 1.4 for GPT-4.1, and −0.4 for GPT-4o (Markdown slightly ahead). The spread across formats was about 4 points for GPT-4o and about 16 for Qwen2.5-72B — [arXiv HTML](https://arxiv.org/html/2504.20047)
- **TeleTables, January 2026 [PP, 3GPP standards tables]:** HTML works best for most models, Llama being the exception, and rendered images work worst. Markdown uses about 42% fewer tokens than HTML at competitive accuracy; the tokenizer is not stated — [arXiv HTML](https://arxiv.org/html/2601.04202)
- **QASU, October 2025 [PP]:** No single best format. HTML was lowest for Qwen3-32B and Llama3-70B on answer lookup, and plain text was competitive — [arXiv HTML](https://arxiv.org/html/2510.26238)
- **LTEM, October 2026 [PR: EMNLP 2026 main]:**
  - Markdown and CSV cannot express merged cells, multi-level headers or sectioned layouts.
  - HTML and LaTeX carry excessive token cost, and LaTeX tables led to substantially more invalid responses.
  - A minimal Markdown extension that encodes cell spans matched HTML's accuracy at a lower token cost, across five LLMs that the abstract does not name.

  — [arXiv](https://arxiv.org/abs/2610.29188)
- **LongTableBench, 2025 [PR: EMNLP 2025 Findings]:** 52 LLMs, 7 table formats (Markdown, HTML and SQL among them), inputs up to 128K tokens. Only the strongest models stay robust as context length and format diversity grow — [ACL Anthology](https://aclanthology.org/2025.findings-emnlp.638/)
- **OHRBench [PR: ICCV 2025]:** Markdown tables did worse in generation because they cannot express merged cells; HTML tables did worse in retrieval — [arXiv HTML](https://arxiv.org/html/2412.02592)
- **Improving Agents blog, September 2025 [BLOG]:** GPT-4.1-nano, 1,000 employee records × 8 fields, 1,000 questions, confidence intervals of about ±3 points. Accuracy and token count by format:

  | Format | Accuracy | Tokens |
  |---|---|---|
  | Markdown-KV | 60.7% | 52,104 |
  | XML | 56.0% | 76,114 |
  | INI | 55.7% | 48,100 |
  | YAML | 54.7% | 55,395 |
  | HTML | 53.6% | 75,204 |
  | JSON | 52.3% | 66,396 |
  | Markdown table | 51.9% | 25,140 |
  | Natural language | 49.6% | 43,411 |
  | JSONL | 45.0% | 54,407 |
  | CSV | 44.3% | 19,524 |
  | Pipe-delimited | 41.1% | 43,098 |

  The headers were not repeated in this large table, and the authors expect smaller tables to favour CSV, HTML and Markdown more — [Improving Agents](https://www.improvingagents.com/blog/best-input-data-format-for-llms)

### Inferences
- **Simple tables** (one header row, no spans): a Markdown table is the cheapest readable choice. Repeating column names per record (Markdown-KV, JSON) helped lookups in large tables, at 2–2.6× the tokens.
- **Complex tables** (merged cells, multi-level headers): HTML, or a span-aware Markdown extension such as LTEM, keeps the structure. LTEM was presented at EMNLP 2026 and is not yet a widely used format.
- **For small models**, the evidence on HTML and Markdown is contradictory (HCT-QA against QASU). Two things hold either way: the input should stay short, and the table structure should be lossless.

### Gaps
- Most format comparisons test lookup tasks on synthetic or large tables. I found none on tables embedded in a long report with questions about a highlighted passage.
- LTEM's per-model numbers and LongTableBench's ranking of formats were not retrieved; only their abstracts were available.

## 4. Long context: where should the question go, and do position effects still hold for 2025–2026 models and for small models?

### Takeaway
Two results hold on current models:
- **Accuracy degrades with input length.** This is universal, and far steeper for small models: Llama 3.1 8B has an effective length of 1K tokens on NoLiMa's non-literal retrieval, and Gemma 3 4B less than 1K.
- **For causal decoders, putting the document before the question is consistently better.** Context-first won by 14.7 points across 21 models of 0.5–9B, and by 11.8 points on Gemini 3 Flash without thinking.

The classic U-shaped "lost in the middle" curve has changed shape. It is strongest when the input fills less than half of the model's window; beyond that, information near the end is favoured. Repeating the question helps non-reasoning models. The vendors differ: Anthropic and Google say to put the query at the end, while OpenAI says to put instructions at both ends, or above the context if only once.

### Cited Findings
**Liu et al., "Lost in the Middle", 2023 [PR: TACL 2024] (older models)**
- The models were GPT-3.5-Turbo (4K and 16K), Claude-1.3 (8K and 100K), MPT-30B-Instruct, LongChat-13B-16K, GPT-4 on a subset, and others — [ar5iv](https://ar5iv.labs.arxiv.org/html/2307.03172); [TACL PDF](https://direct.mit.edu/tacl/article-pdf/doi/10.1162/tacl_a_00638/2336043/tacl_a_00638.pdf)
- With 20 documents, GPT-3.5-Turbo scored 75.8% when the answer document came first, 53.8% when it was in the middle and 63.2% when it was last, against 56.1% closed-book — [ar5iv](https://ar5iv.labs.arxiv.org/html/2307.03172)
- Query-aware contextualization (putting the query both before and after the documents) gave near-perfect key-value retrieval, but barely changed multi-document QA. Extended-context model versions were no better when the input fit both versions — [ar5iv](https://ar5iv.labs.arxiv.org/html/2307.03172)

**Veseli et al., "Positional Biases Shift as Inputs Approach Context Window Limits", 2025 [PR: COLM 2025 according to arXiv]**
- The lost-in-the-middle effect is strongest when the input fills up to 50% of a model's context window. Beyond that, primacy weakens while recency stays stable, leaving a distance-based bias that favours information near the end — [arXiv](https://arxiv.org/abs/2508.07479)
- The models were Llama-3-70B (8K), Llama-3.1-70B and 3.3-70B (128K), Mistral-Small-24B (32K), Qwen-2.5-32B (32K) and Gemma-2-27B (8K), with Llama-3.1-8B in the appendix. The authors report that, despite the differences in scale, positional trends were similar within each context-length setting. — [arXiv HTML](https://arxiv.org/html/2508.07479)

**Tian et al., LongPiBench, 2025 [PR: ACL 2025 Findings]**
- Three commercial and six open models were tested. Most handle "lost in the middle" reasonably well now, but biases remain that depend on the distance between several relevant pieces of information — [ACL Anthology](https://aclanthology.org/2025.findings-acl.28/)

**Ok & Lee, "Lost in the Prompt Order", 2026 [PR: ACL 2026 Findings according to arXiv]**
- The study tested 21 decoder-only models of 0.5–9B (Llama 3.x, Qwen 2.5/3, Gemma 2, base and instruct) on LogiQA, SciQ and RACE.
  - Putting the context before the question and options (CQO) averaged 69.26%, against 54.54% for question and options first (QOC), a gap of 14.72 points.
  - On RACE, with longer passages, the gap was 20.7–24.7 points.

  — [arXiv HTML](https://arxiv.org/html/2601.14152)
- The gap does not shrink with size within 0.5–9B: it was +18.6 for Qwen2.5-1.5B-Instruct and +14.7 for Qwen2.5-7B-Instruct. Instruction tuning does not remove it either: the average gap was 14.70 for base models and 14.12 for instruct models — [arXiv HTML](https://arxiv.org/html/2601.14152)
- gemini-3-flash-preview without thinking showed a gap of 11.84 points, which fell to 1.97 with chain-of-thought.
  - Repeating the options after the context (QOCO) recovered 8.2 points.
  - On SQuAD 2.0, context-then-question beat question-then-context by 11.7 F1 on average across 10 instruct models.

  — [arXiv HTML](https://arxiv.org/html/2601.14152)

**Leviathan et al., "Prompt Repetition Improves Non-Reasoning LLMs", December 2025 [PP, Google]**
- The study tested Gemini 2.0 Flash and Flash Lite, GPT-4o and GPT-4o-mini, Claude 3 Haiku, Claude 3.7 Sonnet and DeepSeek V3, on seven benchmarks.
  - Repeating the query (`<QUERY><QUERY>`) won 47 of 70 model–benchmark combinations and lost none.
  - Gains were larger for options-first orderings than for question-first ones.
  - Padding the prompt to the same length did not help.
  - With reasoning, the effect was neutral: 5 wins, 1 loss and 22 ties.

  — [arXiv HTML](https://arxiv.org/html/2512.14982)

**Effective context length of small models**
- **RULER leaderboard [PP and repository; 2024 models].** A model's effective length is where it stays above Llama-2-7B's 4K score of 85.6%:

  | Model | Effective length | Score at 32K |
  |---|---|---|
  | Llama-3.1-8B | 32K | 87.4 |
  | Phi-3-mini (3.8B) | 32K | 87.5 |
  | Phi-3-medium (14B) | 32K | 86.8 |
  | Mistral-7B v0.2 | 16K | 75.4 |
  | GPT-4-1106 | 64K | 93.2 |
  | Llama-3.1-70B | 64K | 94.8 |
  | Gemini-1.5-Pro | >128K | 95.9 |

  — [RULER GitHub](https://github.com/NVIDIA/RULER)
- **NoLiMa [PR: ICML 2025]:** needles and questions share minimal wording. Effective length is where a model keeps 85% of its short-context base score:

  | Model | Base score | Effective length | 4K | 8K | 32K |
  |---|---|---|---|---|---|
  | GPT-4.1 | 97.0 | 16K | | | 79.8 |
  | GPT-4o | 99.3 | 8K | | | 69.7 |
  | Claude 3.5 Sonnet | 87.6 | 4K | | | 29.8 |
  | Gemini 2.5 Flash (no thinking) | 94.4 | 2K | | | 48.4 |
  | Llama 3.3 70B | 97.3 | 2K | | | 42.7 |
  | Gemma 3 27B | 88.6 | <1K | | 32.7 | 9.5 |
  | Gemma 3 12B | 87.4 | 1K | 39.9 | 27.4 | |
  | Llama 3.1 8B | 76.7 | 1K | | 31.9 | 14.2 |
  | Gemma 3 4B | 73.6 | <1K | 16.4 | 7.5 | |
  | GPT-4.1 nano | 80.7 | <1K | | 28.8 | |
  | GPT-4o mini | 84.9 | <1K | | | |

  — [NoLiMa GitHub](https://github.com/adobe-research/NoLiMa); [arXiv](https://arxiv.org/abs/2502.05167)
- **Chroma, July 2025 [BLOG]:** performance degrades with input length across all 18 models, including 2025 frontier models. Needle position had no notable effect in its needle task. Qwen3-8B began emitting random words at about 5,000 words in the repeated-words task — [Chroma](https://www.trychroma.com/research/context-rot)

**Vendor guidance on placement [DOCS]**
- **Anthropic** recommends putting long documents near the top of the prompt, above the query, instructions and examples. It says queries placed at the end improved response quality by up to 30% in its tests, especially with complex inputs of several documents. It also suggests asking the model to quote the relevant passages first — [Claude docs](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/claude-prompting-best-practices)
- **OpenAI (GPT-4.1 guide):** instructions work best at both the beginning and the end of the context. If they appear only once, placing them above the context works better than below — [OpenAI cookbook](https://developers.openai.com/cookbook/examples/gpt4-1_prompting_guide)
- **Google:** put the query or question at the end of the prompt, after all the other context. Performance on multiple needles is lower than on single-needle evaluations — [Google AI Studio docs](https://aistudio.google.com/docs/long-context)

**Conflicting and older results**
- Sui et al. (text-davinci-003, short tables) found questions placed ahead of the table better, by 6.81% overall — [arXiv HTML](https://arxiv.org/html/2305.13062v5)
- A June 2025 study on GPQA reportedly found long unrelated prior context cutting accuracy by up to 73%, with restating the task just before the question recovering most of the loss. This comes from a search-result summary only; the full paper was not read — [arXiv 2506.00069](https://arxiv.org/pdf/2506.00069)

### Inferences
These are suggestions for a format of a document followed by questions:
- **Document first, questions last.** All three vendors and the causal-attention evidence support this; Sui's opposite result is on a 2023 model.
- **Repeat or preview the questions** before the document for non-reasoning or small models. Evidence: prompt repetition (47/70 wins), OpenAI's "both ends", and the QOCO recovery of 8.2 points.
- **Quote the highlighted passage next to its question** and give it a matching ID in the document. This creates literal overlap, which NoLiMa shows to be what models rely on, and places the relevant text near the end, which Veseli shows is favoured once the window is more than half full.
- **Keep small-model inputs well under their effective length.** With 8K–32K windows and NoLiMa effective lengths of about 1K for 4–12B models, that means trimming or chunking long reports rather than sending the whole thing.

### Gaps
- No study found tests exactly this setup: a full report with several questions anchored to marked passages and answered in one pass.
- Most placement studies use multiple-choice or single-needle tasks.
- Veseli's evidence on small models is thin; only Llama-3.1-8B appears, in the appendix.
- The RULER leaderboard does not include Qwen 2.5/3 or Gemma 3.
- I found no 2025–2026 study of lost-in-the-middle specifically on 1–4B models over long documents.

## 5. Math: LaTeX, MathML or Unicode?

### Takeaway
I found no study that compares LLM comprehension of the same math written as LaTeX, MathML or Unicode, nor any published token counts for these. The indirect evidence points to LaTeX:
- LLMs can judge whether two LaTeX formulas mean the same thing (r=0.78 agreement with human raters).
- Formatting noise in formulas and tables hurts smaller models more.
- MathML takes several times more characters than LaTeX.

### Cited Findings
- **Horn & Keuper, "Benchmarking Document Parsers on Mathematical Formula Extraction from PDFs", 2025 [PR: ICPR 2026, Best Scientific Paper award, track as listed].** The authors used an LLM to judge whether a parsed formula was semantically equivalent to the LaTeX ground truth. The LLM's verdicts correlated with human judgments at r=0.78 (250 formula pairs, 30 raters), against r=0.34 for character-level CDM matching and r≈0 for text similarity. This is indirect evidence that LLMs read LaTeX semantics well — [arXiv](https://arxiv.org/abs/2512.09874)
- **OHRBench [PR: ICCV 2025].** Here "formatting noise" means formula spacing, symbol substitutions, styling, and inconsistent Markdown, LaTeX or HTML representations.
  - Questions on tables, formulas and charts suffered more from it than plain-text questions: up to 12.7% lost in retrieval (BGE-M3) and 9.1% in generation (Llama-3.1-8B).
  - The authors conclude that more advanced models are more resilient to formatting noise: Qwen2-72B answered 9.4% more samples correctly despite formatting noise than Qwen2-7B.

  — [arXiv HTML](https://arxiv.org/html/2412.02592)
- **LTEM [PR: EMNLP 2026].** In table settings, LaTeX caused substantially more invalid responses than the proposed extended Markdown, and HTML and LaTeX cost too many tokens — [arXiv](https://arxiv.org/abs/2610.29188)
- **Size of MathML.** In a 2008 W3C mailing-list message, the same content took 145 characters in iTeX (TeX-like) and 514 characters in whitespace-stripped MathML, about 3.5 times as many. This is an informal measurement — [W3C public-html archive](https://lists.w3.org/Archives/Public/public-html/2008Mar/0333.html)
- **TokSuite** (December 2025) publishes math questions in LaTeX and decorative-Unicode variants to test tokenizer robustness. The dataset card reports no accuracy comparison; the paper is arXiv 2512.20757, not read — [Hugging Face dataset](https://huggingface.co/datasets/toksuite/tokenizer_robustness_completion_math)

### Inferences
- **My own measurement, not a published one.** For the quadratic formula I counted characters, not tokens, with Python:

  | Form | Characters |
  |---|---|
  | LaTeX `x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}` | 38 |
  | Unicode `x = (−b ± √(b² − 4ac)) / (2a)` | 29 |
  | Minimal presentation MathML, no whitespace | 212 (5.6× LaTeX) |
  | MathML that also carries a TeX annotation | 340 |

  This agrees with the 2008 W3C measurement that MathML is several times larger. The token ratio is not known.
- **LaTeX is the economical and probably the best-understood choice.** That rests on the indirect evidence above (LLM judges reliably read LaTeX semantics). It is not a measured comparison.
- **Unicode is the shortest but loses structure** (fractions, limits, matrices).
- **If the source HTML carries both MathML and a TeX annotation, export only the TeX.**

### Gaps
- No controlled comparison found of LaTeX, MathML and Unicode for LLM question answering, on large or small models.
- No published token counts per math notation under the o200k, Llama 3 or Qwen tokenizers.
- TokSuite's accuracy results for its LaTeX and Unicode math variants were not retrieved.

## 6. Token cost of each format

### Takeaway
Published measurements exist mostly for OpenAI's o200k tokenizer and Anthropic's tokenizer. They come from vendor blogs and the TOON repository rather than peer-reviewed work. I found no cross-format measurement for the Llama 3 or Qwen tokenizers. In round numbers:
- **Raw web HTML to Markdown** saves 34–59%, and 80% to 27× when page boilerplate is also stripped.
- **Tables:** HTML and XML cost about 3× a Markdown table and about 4× CSV.
- **Nested data:** Markdown is cheapest, then YAML, then JSON, then XML.
- **TOON** saves 30–60% against pretty-printed JSON on uniform data and is about level with compact JSON on mixed data. Independent tests found it less accurate than YAML or Markdown.

### Cited Findings
**HTML versus Markdown and plain text**
- **HtmlRAG [PR]:** cleaning raw HTML removed about 94% of tokens. Converting to plain text removed 96.7%, and converting to Markdown 90.3% (with the authors' converters) — [arXiv HTML](https://arxiv.org/html/2411.02959)
- **Cloudflare, February 2026 [BLOG]:** one blog post took 16,180 tokens as HTML and 3,150 as Markdown (−80%). The tokenizer is not stated — [Cloudflare](https://blog.cloudflare.com/markdown-for-agents/)
- **Canonical [BLOG]:** with o200k_base, 13 pages averaged about 46,000 tokens as HTML and about 1,700 as Markdown (27×); canonical.com went from 90,997 to 1,826 tokens.
  - Against HTML with only scripts and styles removed, the gap is much smaller: 4,636 against 1,826 tokens.
  - On ubuntu.com, plain text and Markdown were about the same size.

  — [Ubuntu Discourse](https://discourse.ubuntu.com/t/we-put-our-websites-on-a-token-diet-our-homepage-lost-98-of-its-weight/88512)
- **web2md, 2026 [BLOG]:** Markdown took 33–59% fewer tokens than raw outerHTML across 12 page types, for example 24,800 against 16,300 for a Wikipedia article. Plain text was said to be about 10% smaller than Markdown. The tokenizer is not stated — [web2md](https://web2md.org/blog/html-vs-markdown-claude-token-test-2026)
- **Stagehand, October 2026 [BLOG]:** with Anthropic's tokenizer, a 500-row table took 52,977 tokens as raw HTML and 30,087 as Markdown. A books listing took 15,118 and 4,902. The post notes that o200k counts run 17–34% lower than Anthropic's tokenizer for the same input — [Stagehand](https://www.stagehand.dev/blog/html-vs-markdown-vs-accessibility-tree-llm)
- **TeleTables [PP]:** Markdown tables took about 42% fewer tokens than HTML tables — [arXiv HTML](https://arxiv.org/html/2601.04202)

**Tables and structured data**
- **Improving Agents [BLOG]:** token counts for the same 1,000-row table (the tokenizer is not stated) — [Improving Agents](https://www.improvingagents.com/blog/best-input-data-format-for-llms)

  | Format | Tokens | Relative to Markdown table |
  |---|---|---|
  | CSV | 19,524 | 0.8× |
  | TOON | 21,518 | 0.9× ([source](https://www.improvingagents.com/blog/toon-benchmarks/)) |
  | Markdown table | 25,140 | 1.0× |
  | Natural language | 43,411 | 1.7× |
  | Markdown-KV | 52,104 | 2.1× |
  | YAML | 55,395 | 2.2× |
  | JSON | 66,396 | 2.6× |
  | HTML | 75,204 | 3.0× |
  | XML | 76,114 | 3.0× |

- **Improving Agents, nested data, October 2025 [BLOG]:** the formats were tested on GPT-5 Nano, Llama 3.2 3B and Gemini 2.5 Flash Lite.
  - Markdown used the fewest tokens: 34–38% fewer than JSON and about 10–12% fewer than YAML. For GPT-5 Nano the counts were JSON 57,933, YAML 42,477, XML 68,804 and Markdown 38,357.
  - Accuracy for GPT-5 Nano was YAML 62.1%, Markdown 54.3%, JSON 50.3% and XML 44.4%.
  - Llama 3.2 3B showed no significant preference.
  - Data volume was calibrated per model, so the absolute counts are not comparable across models.

  — [Improving Agents](https://www.improvingagents.com/blog/best-nested-data-format/)

**TOON (Token-Oriented Object Notation, 2025)**
- **The maintainers' benchmark** used o200k_base and 244 questions on 13 datasets, with claude-haiku-4.5, gemini-3.6-flash, gpt-5.4-nano and grok-4.5:
  - Mixed-structure data, in tokens: TOON 264,734, compact JSON 260,451, YAML 314,140, pretty JSON 393,637, XML 447,936.
  - Flat data, in tokens: CSV 64,247, TOON 68,030, compact JSON 104,908, YAML 131,249, JSON 164,643, XML 190,515.
  - Accuracy: TOON 72.2% (±2.8) against JSON 71.4% (±2.8). The maintainers call the difference not meaningful.
  - On gpt-5.4-nano, TOON ranked third: 57.0%, against 59.4% for XML and 57.4% for JSON.
  - The maintainers say TOON does not pay off on deeply nested or non-uniform data, where compact JSON often wins.

  — [TOON repository](https://github.com/toon-format/toon)
- **Independent tests**
  - Improving Agents (2025) found TOON at 47.5% on tables with GPT-4.1-nano, against 60.7% for Markdown-KV and 52.3% for JSON, and lowest of five formats on nested data with GPT-5 nano (43.1% against 62.1% for YAML) — [Improving Agents](https://www.improvingagents.com/blog/toon-benchmarks/)
  - "Notation Matters" (2026, [PP]) tested five open-weight LLMs in agentic tool use. TOON cut tokens by up to 18%, at a cost of about 9 accuracy points, and broke down on multi-turn parsing and parallel tool calls — [arXiv](https://arxiv.org/abs/2605.29676)
  - Matveev (2026, [PP]) tested TOON as an output format: plain JSON generation had the best accuracy — [arXiv](https://arxiv.org/abs/2603.03306)

### Inferences
- **The biggest saving is in what is removed, not in the format.** Navigation, scripts and attributes take 80–98% of a web page's tokens. Between cleaned HTML, Markdown and plain text, the differences are tens of percent.
- **Tables are where format choice changes the cost most:** about 3×, Markdown table against HTML.
- **TOON fits uniform arrays of records,** not prose documents with math. For a report export it has little to offer.
- **Token counts depend on the tokenizer.** The 17–34% gap between Anthropic's tokenizer and o200k is the only cross-tokenizer figure found. The export's own output should be measured with each target tokenizer: o200k, Llama 3, Qwen 2.5/3, Gemma.

### Gaps
- No published measurement of the same document in HTML, Markdown, plain text, JSON, YAML and XML with the Llama 3, Qwen or Gemma tokenizers.
- No token counts for math notations.
- Most counts come from vendor blogs or the TOON maintainers. Only HtmlRAG (peer-reviewed) and TeleTables (preprint) report format token reductions in research papers.

## 7. Cross-cutting: does format matter more for small open-weight models than for large proprietary ones?

### Takeaway
Mostly yes, but not uniformly:
- Frontier models are close to format-insensitive on tables and documents, while 7–72B open models show gaps of 5–16 points.
- Small models lose far more accuracy with length and with markup noise.

But format sensitivity is not monotonic in parameter count. Some small models show little preference because their accuracy is low everywhere. The document-before-question ordering effect does not shrink with size in the 0.5–9B range.

### Cited Findings
- **Stronger models are more robust to format:**
  - GPT-4 over GPT-3.5 for prompt formats — [He et al.](https://arxiv.org/html/2411.10541)
  - GPT-4 over GPT-3.5 for table formats (HTML's lead fell from about 7 points to 1–3) — [Sui et al.](https://arxiv.org/html/2305.13062v5)
  - Larger models over smaller ones in ProSA — [ProSA](https://arxiv.org/abs/2410.12405)
- **Sensitivity persists at 70B,** in LLaMA-2 (2023) — [Sclar et al.](https://ar5iv.labs.arxiv.org/html/2310.11324)
- **Open-source models show format-specific sensitivities** that frontier models do not, and the 21-point capability gap exceeds any format effect — [McMillan 2026](https://arxiv.org/abs/2602.05447)
- **Table formats:**
  - The spread across table formats was about 4 F1 points for GPT-4o, about 16 for Qwen2.5-72B, about 12 for Llama-3.1-8B and about 5 for Qwen2.5-7B — [HCT-QA](https://arxiv.org/html/2504.20047)
  - Llama 3.2 3B showed no significant preference among JSON, YAML, XML and Markdown for nested data, at 48–53% accuracy — [Improving Agents](https://www.improvingagents.com/blog/best-nested-data-format/)
- **Markup and noise:**
  - Llama-3.1-8B gained less from cleaned HTML than 70B did, and was as good or better with plain text — [HtmlRAG](https://arxiv.org/html/2411.02959)
  - Larger models were more resilient to formatting noise (Qwen2-72B against Qwen2-7B) — [OHRBench](https://arxiv.org/html/2412.02592)
- **Long-context degradation is much steeper for small models.** On NoLiMa, Gemma 3 4B scored 7.5 and Llama 3.1 8B 31.9 at 8K, against 87.5 for GPT-4.1 — [NoLiMa](https://github.com/adobe-research/NoLiMa)
- **Ordering effects persist at all sizes:** context-first beat question-first by +14.7 points across 0.5–9B models and by +11.8 points on Gemini 3 Flash without thinking — [Ok & Lee](https://arxiv.org/html/2601.14152)
- **With LLM-judge scoring, no clean size pattern remains** between 7–9B open models and proprietary ones — [Hua et al.](https://arxiv.org/html/2509.01790v1)

### Inferences
- An export that serves small models should do three things:
  - Minimize tokens: cleaned Markdown or plain text for prose, LaTeX for math, Markdown for simple tables and HTML for complex ones.
  - Keep a conventional structure that is easy to delimit.
  - Put the document first and the questions after it, with the questions repeated or previewed and each one anchored by a quote of its highlighted passage.
- Large proprietary models will do well with any reasonable cleaned format. So the format should be chosen for the small models, and the cost to the large ones is negligible.

### Gaps
- Few studies test the same format choices on both 1–4B open models and 2025–2026 frontier models. Most size comparisons mix size with model family or generation.
- I found no study of format effects on Phi or Mistral-family models newer than 2024 for document QA.
