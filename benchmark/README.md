# Skills vs MCP — LiteLLM Benchmark

A lightweight harness that runs the **same** business request under three
configurations and records the token economics of each:

| Config   | Capability given to the model                                        |
|----------|----------------------------------------------------------------------|
| `mcp`    | The Rust `recommend_activities` MCP tool (server does the logic)     |
| `skill`  | A Skill (`skill/SKILL.md`) the model executes itself                 |
| `prompt` | All business rules embedded directly in the system prompt            |

Only the capability and the system prompt change — the customer request in
`bench/scenario.py` is identical across all three. Provider access goes through
[LiteLLM](https://docs.litellm.ai/), so the same code benchmarks Anthropic,
OpenAI, and local (Ollama) models.

## What it measures

Per run: **input / output / total tokens** and **answer latency**, plus model
calls and tool calls. From the token counts and the per-model unit prices below
we derive the **input-token cost, output-token cost, and total cost** of each
run. Each run's final answer is also stored, and per (model × config) set we
compute a **response variance** — the mean pairwise textual difference across the
15 answers (0% = every run identical; higher = more divergent). Lower variance =
more consistent, more auditable output.

## Token pricing used

Prices are per 1,000,000 tokens (standard, non-cached API rates):

| Model                          | Input $/1M | Output $/1M |
|--------------------------------|-----------:|------------:|
| `anthropic/claude-opus-4-8`    | $5.00      | $25.00      |
| `gpt-5`                        | $1.25      | $10.00      |
| `ollama_chat/qwen3:30b` (local)| $0.00      | $0.00       |

The hosted prices reconcile exactly with the cost LiteLLM computes from its own
pricing table (`litellm.completion_cost`). Sources: OpenAI GPT-5 model page and
the Anthropic models overview (see bottom).

## Results

Sweep of **15 runs** per (model × config), averaged. Output tokens are the
expensive ones (5× the input rate on the hosted models), so the configuration
that makes the model *generate less* wins. `resp var` is the response-variance
metric described above — lower means the 15 answers were more alike.

> Produced on an **Apple M4 Max, 128 GB RAM, macOS 26.5.2**. The hosted-model
> token and cost figures are hardware-independent; the local `qwen3:30b` latency
> figures are specific to this machine.

### Claude Opus 4.8 ($5 in / $25 out per 1M)

| Config   | in_tok | out_tok | tot_tok | calls | in $     | out $    | **total $** | time s | resp var |
|----------|-------:|--------:|--------:|------:|---------:|---------:|------------:|-------:|---------:|
| skill    |   1210 |    1193 |    2403 |     1 | 0.00605  | 0.02983  | **0.03588** | 12.5   | 48.5%    |
| **mcp**  |   2071 |     561 |    2632 |     2 | 0.01036  | 0.01403  | **0.02438** |  9.0   | **38.8%**|
| prompt   |   1131 |    1231 |    2362 |     1 | 0.00566  | 0.03078  | **0.03643** | 12.9   | 61.9%    |

### GPT-5 ($1.25 in / $10 out per 1M)

| Config   | in_tok | out_tok | tot_tok | calls | in $     | out $    | **total $** | time s | resp var |
|----------|-------:|--------:|--------:|------:|---------:|---------:|------------:|-------:|---------:|
| skill    |    802 |    2089 |    2891 |     1 | 0.00100  | 0.02089  | **0.02189** | 16.1   | 76.8%    |
| **mcp**  |    963 |     408 |    1371 |     2 | 0.00120  | 0.00408  | **0.00529** |  4.8   | **38.7%**|
| prompt   |    783 |    2320 |    3103 |     1 | 0.00098  | 0.02320  | **0.02418** | 20.8   | 67.8%    |

### qwen3:30b (local via Ollama — tokens free)

| Config   | in_tok | out_tok | tot_tok | calls | in $ | out $ | **total $** | time s | resp var |
|----------|-------:|--------:|--------:|------:|-----:|------:|------------:|-------:|---------:|
| skill    |    898 |    4192 |    5090 |     1 | 0.00 | 0.00  | **0.00**    | 43.4   | 76.7%    |
| **mcp**  |   1480 |    1086 |    2565 |     2 | 0.00 | 0.00  | **0.00**    | 10.8   | **58.9%**|
| prompt   |    882 |    5112 |    5994 |     1 | 0.00 | 0.00  | **0.00**    | 54.4   | 73.2%    |

### Cost per 1,000 requests (hosted models)

| Model         | mcp    | skill   | prompt  | mcp vs skill | mcp vs prompt |
|---------------|-------:|--------:|--------:|-------------:|--------------:|
| Opus 4.8      | $24.38 | $35.88  | $36.43  | **−32%**     | **−33%**      |
| GPT-5         |  $5.29 | $21.89  | $24.18  | **−76%**     | **−78%**      |

## Outcome — what this proves

- **MCP trades cheap input tokens for expensive output tokens, and wins.** The
  `mcp` runs carry *more* input tokens (the tool schema plus a tool-result
  round-trip → 2 model calls) but far *fewer* output tokens, because the model
  calls the tool instead of reasoning through age, discount, eligibility, and
  ranking math. Since output is priced 5× input, total cost drops.
- **Lower cost:** MCP is 32–33% cheaper on Opus 4.8 and 76–78% cheaper on GPT-5.
  GPT-5 under `skill`/`prompt` burns ~2,100–2,300 output tokens doing the
  arithmetic itself; the MCP tool cuts that to ~400.
- **Lower latency, everywhere:** Opus 9.0 s vs 12.9 s, GPT-5 4.8 s vs 20.8 s,
  qwen3 10.8 s vs 54.4 s — the model generates far less under MCP.
- **Most consistent, everywhere:** MCP had the lowest response variance in every
  case (Opus 38.8% vs 48–62%; GPT-5 38.7% vs 68–77%; qwen3 58.9% vs 73–77%). The
  server returns one authoritative result; the model only formats it, so answers
  converge. This is the determinism/auditability win.
- **Local model, free tokens — MCP still wins.** qwen3:30b costs $0 per token
  (self-hosted), yet MCP cut its output tokens ~4–5× and latency ~5×. Even when
  tokens are free, the compute and wall-clock are not.
- **`skill` ≈ `prompt`.** They land within a few percent of each other: both make
  the model execute the logic. The only difference is *where* the rules come
  from, not *who* does the work.

## Correctness — the verdict

Cost/latency/variance are the easy metrics. The one that decides fitness for
production is whether the answer was **right**. Reading all 135 stored answers
against the business rules:

- **Recommendations tied.** All three configs returned the same three activities
  in the same rank order on all three models (Guided Nature Walk $20 → Mountain
  Hiking Tour $45 → Jazz Club Evening $60). On the visible output alone, you'd see
  no difference.
- **The computed age did not tie.** The customer record has a birth date but **no
  current date**. `mcp` reads the system clock and computes age deterministically;
  `skill`/`prompt` force the *model* to invent "today" and it anchors to training
  data. Correct age (born 1990-05-15, run 2026-07-19) is **36**:

  | Config   | Opus 4.8        | GPT-5           | qwen3:30b        |
  |----------|-----------------|-----------------|------------------|
  | **mcp**  | **36 ✓ (15/15)**| **36 ✓ (15/15)**| **36 ✓** (valid) |
  | skill    | **35 ✗** (14/15)| 36 ✓ (mostly)   | **33 ✗** (12/15) |
  | prompt   | **35 ✗** (15/15)| 36 ✓ (mostly)   | **33 ✗** (14/15) |

  Opus assumed 2025 → 35 (off by 1); qwen3 assumed 2023 → 33 (off by 3); GPT-5
  guessed the right year, which is not a property to depend on.
- **Why it didn't blow up here — and why that's the trap.** This customer sits
  inside every boundary: ages 33/35/36 are all *adult (26–40)*, *millennial*, and
  *0% discount*. The error changed nothing downstream **by luck**. A customer near
  a boundary (turning 65 → senior discount, 18 → youth tier / min-age gates) would
  be silently mis-priced with a plausible-looking recommendation list.
- **Instability, observed.** Several local `skill`/`prompt` runs evaluated a
  *Cooking Class* (matches neither interest) mid-reasoning before recovering. `mcp`
  never deviated across 45 runs.

**Verdict: `mcp` met the business requirements most accurately** — the only config
with a correct, stable profile on all three models. `skill`/`prompt` produced the
right recommendation list but the **wrong age on two of three models**: a silent,
well-formatted, confidently-wrong field. Cheaper and faster are the visible wins;
correct and auditable is the one that matters — and it points the same way.

The takeaway matches the article's thesis: **push deterministic business logic
into an MCP server and let the LLM orchestrate.** The gap widens as the business
logic grows, because that logic would otherwise be paid for in output tokens —
and reasoning drift — on every single request.

> Numbers are from one representative 15-run sweep; re-running regenerates them
> (LLM output length varies run to run). Absolute values shift slightly; the
> relationship between the three configurations is stable.

## Prerequisites

1. Build the Rust MCP server (from the repo root):
   ```sh
   cargo build --release
   ```
2. Install the harness:
   ```sh
   cd benchmark
   python -m venv .venv && source .venv/bin/activate
   pip install -e .
   ```
3. Export the API keys for the hosted providers you want to benchmark:
   ```sh
   export CLAUDE_API_KEY=...        # Anthropic; runs anthropic/claude-opus-4-8 by default
   export OPENAI_API_KEY=...        # OpenAI; runs gpt-5 by default
   ```
   (`CLAUDE_API_KEY` is mirrored to the `ANTHROPIC_API_KEY` LiteLLM expects.)
4. Optional local model via [Ollama](https://ollama.com): with Ollama running,
   `ollama pull qwen3:30b`. It's included by default (`ollama_chat/qwen3:30b`,
   no key). Disable with `OLLAMA_MODEL=""` or point elsewhere with `OLLAMA_MODEL`.

## Run

```sh
python -m bench --dry-run                 # validate MCP wiring only (no keys/costs)
python -m bench                           # full sweep, 15 runs per (model x config)
python -m bench --runs 5                  # fewer runs
python -m bench --models anthropic/claude-opus-4-8,ollama_chat/qwen3:30b --runs 5
```

Override model ids with `--models` or the `ANTHROPIC_MODEL` / `OPENAI_MODEL` env
vars (use LiteLLM's naming, e.g. `anthropic/claude-sonnet-5`). Results are written
to `results/benchmark-<timestamp>.json` and a summary table is printed.

## Notes

- **Sampling params.** `litellm.drop_params = True` is set so LiteLLM strips
  parameters a provider rejects (e.g. `temperature` on Claude Opus 4.8 / Sonnet 5,
  which return 400 on any sampling parameter) instead of erroring.
- **The `mcp` config needs `litellm[proxy]`.** LiteLLM lazily imports its
  proxy/MCP handler (fastapi, orjson, …) whenever a request includes `tools`;
  that extra is pinned in `pyproject.toml`.
- Keep `skill/SKILL.md` and `bench/rules.py` in sync with the Rust catalog/rules.

## Sources

- [GPT-5 Model — OpenAI API](https://developers.openai.com/api/docs/models/gpt-5) ($1.25 in / $10.00 out per 1M)
- [Pricing — OpenAI API](https://developers.openai.com/api/docs/pricing)
- [Models overview — Anthropic](https://platform.claude.com/docs/en/about-claude/models/overview) (Claude Opus 4.8: $5.00 in / $25.00 out per 1M)
