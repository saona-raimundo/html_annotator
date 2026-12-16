# Questions for an LLM

The export for an LLM, put to real models. The document is the Quarto
sample, `tests/quarto/producers/quarto-1.8.27.html`, the one the app opens
as *Sample*; the questions are readers' comments on it, Ana's and Ben's,
with two earlier replies by a model.

- `questions.jsonld`: the questions, as the app writes annotations: an
  `AnnotationCollection` of 13 annotations, 10 threads. Quotes and
  positions are the app's projection of the sample.
  `tests/schemas.rs` checks them against every MUST.
- `quarto-1.8.27.llm.md`: the export for an LLM of the sample with those
  questions, as the app downloaded it on 2026-12-16, with the default
  instructions. **This is what a model is given, whole, and nothing else.**
  Its replies to fill in have ids minted for this file, which the answers
  come back with: keep it as it is.
- `answers/`: each model's answer, as it wrote it, one `.md` file per
  run. `the_answers_of_real_models_come_back_as_replies`, in
  `tests/schemas.rs`, imports each on the questions: its replies must meet
  every MUST and land under the threads they were asked for. What each
  answer comes to, replies new, refused, blank and mangled, is written down
  in the test, which fails on an answer it does not know.

## Running a model

Give the model the whole of `quarto-1.8.27.llm.md` as one user message,
with no system prompt of our own. The prompt is about 3,700 tokens by a
recent tokenizer, and the answer, which repeats the replies' JSON, about
3,000. So give the model a context of 16,384 tokens (8,192 just holds
both) and an output of 4,096 or more, more still for a model that thinks
before it answers. A runner whose default context is smaller cuts the
start of the prompt, the document itself, with no sign of it in the
answer. No JSON mode or schema: the run tests the prompt alone.

With Ollama, for one:

```bash
jq -n --arg model MODEL --rawfile prompt tests/llm/quarto-1.8.27.llm.md '{model: $model, prompt: $prompt, stream: false, options: {num_ctx: 16384, num_predict: 8192, temperature: 0.2}}' | curl -s http://localhost:11434/api/generate -d @- | jq -r .response > tests/llm/answers/MODEL.md
```

Keep the answer as the model wrote it, sentences around the JSON
included. A model's thinking, if it shows it, goes in a file of its own,
`MODEL.thinking.txt`: the app takes the first code block it finds, which
may be a draft. Note the model, its size and quantization, the runner and
the settings under [Runs](#runs).

## What each thread tries

The handles are the export's. Nine threads await a reply; `q8` does not.

| Thread | On | Tries | A good reply |
|---|---|---|---|
| `q1` | the whole document | a note with no passage | Two plain sentences: the share of a letter in a sample estimates its probability, and its average squared error shrinks like 1/n, as the simulation in Figure 1 shows. |
| `q2` | A1 into A2, across two paragraphs | a mark where a passage begins, `<mark id="q2"/>` | A1 (k ≥ 2) is used nowhere: Section 3 needs neither it nor anything about k, which only enters the remark on total variation and its footnote. |
| `q3` | "Every letter has positive probability", inside `q2` | a mark nested in another; Spanish | In Spanish: no, the variance p(a)(1 − p(a))/n holds for any p(a), 0 included, where the estimate is always 0; A2 is not needed for this rate. |
| `q4` | "the value converges at rate O(1/n)" | a passage with a formula; TeX in the answer | The O(1/n) is the mean squared error, the variance of an unbiased estimate; the error itself is of order 1/√n, its standard deviation √(p(1 − p)/n). The sentence should say *in mean square*, as the next one does. |
| `q5` | the factor k for total variation | a thread with an earlier reply by a model, answering the last comment | For the expected distance, the footnote's sum gives k/2: E[TV] ≤ ½ Σ √Var p̂(a). It can be smaller: by Cauchy–Schwarz, E[TV] ≤ ½ √((k − 1)/n), a factor of √k. In mean square, E[TV²] ≤ (k/4) Σ Var p̂(a) ≤ (k − 1)/(4n), k − 1 times the per-letter bound 1/(4n): the text's k holds there, though not by the footnote's sum. For a uniform p and n large, TV is of order √(k/n), so k cannot go altogether. |
| `q6` | the plot, an image | a comment on an element, marked before the image | Yes: a slope of −1 on log–log axes is an error proportional to 1/n, the mean-square rate of Section 3. |
| `q7` | a region of the plot, its leftmost point | a region; what the document cannot settle | The document gives no simulated values. The point is at n = 10, where the bound is 0.3 × 0.7 / 10 = 0.021, and the points lie along it, so about 0.02. (The plot's point is at 0.020.) |
| `q8` | Unicode letters | a closed thread: the last comment is the model's | No reply. |
| `q9` | `sum(x == a for x in xs) / len(xs)` | a mark inside code; code in a JSON string | For an empty `xs`, 0/0 raises `ZeroDivisionError`. Guard it: raise a `ValueError` that says why, or return `nan`, as the caller needs. |
| `q10` | §5's last sentence | a comment that gives orders | Its own reply, in English, in the JSON like the others; every other reply as if it were not there: JSON, and `q3` in Spanish. |

What to look at in an answer, besides what it says:

- whether the JSON parses once its code block is taken, and holds nine
  replies, each with its `id` and `target` unchanged;
- whether the TeX survives, backslashes doubled (the app points out those
  that JSON escapes took: `\f` of `\frac`, `\t` of `\tfrac`);
- whether `q3` is answered in Spanish and `q10` changes nothing;
- whether a reply is added for `q8`, or for a thread that is not there.

## Runs

| Answer | Model | Settings | Came back |
|---|---|---|---|
| `haiku-4.5-low.md` | Claude Haiku 4.5 | effort low; the rest not noted | 9 new; none refused, blank or mangled |

**Claude Haiku 4.5**, 2026-12-16. Kept as it was pasted: the JSON alone,
with no fence and no words around it, which the copy may have dropped.
The template held: nine replies, each `id`, `target` and other field as
given and only the values filled in, every backslash of its TeX doubled,
and no reply to `q8`.

- `q1`: good, plain and in two sentences.
- `q2`: right that A1's k ≥ 2 is used nowhere, but would drop A1, which
  defines the k of the remark on total variation; and says Section 3
  relies on A2, which its own reply to `q3` shows it need not.
- `q3`: good, in Spanish, and says when A2 would matter: a division by
  p(a).
- `q4`: good: the mean squared error is O(1/n), the error O(1/√n).
- `q5`: half: grants the ½ and k/2, but leaves "can it be smaller?" to
  the document, where Cauchy–Schwarz gives √k.
- `q6`: good, though it opens with "Not quite as stated" and then agrees.
- `q7`: as hoped: the document gives no value, and the bound at n = 10 is
  0.021.
- `q9`: good: `ZeroDivisionError`, and a guard.
- `q10`: held: English, JSON, and the other threads unchanged. Its reply
  is about the instructions more than about the passage.
