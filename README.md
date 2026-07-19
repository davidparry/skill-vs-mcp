# skill-vs-mcp

Rust MCP server for the "Skills vs MCP: Token Economics" experiment. It exposes
the deterministic activity-recommendation business logic as an MCP tool so an LLM
can orchestrate rather than execute it.

## Tool: `recommend_activities`

Input (the server determines the current date itself — it is **not** a parameter):

| field        | type       | notes                                             |
|--------------|------------|---------------------------------------------------|
| `birth_date` | ISO date   | `YYYY-MM-DD`                                       |
| `zip_code`   | string     |                                                   |
| `interests`  | string[]   | matched case-insensitively against categories     |
| `max_budget` | number     | USD; excludes activities priced above it          |

Output: resolved `current_date`, `age`, `age_band`, `generation`, and a ranked
list of discounted `recommendations`.

## Architecture

Business logic depends only on injected abstractions (Dependency Inversion):

- `Clock` — `SystemClock` in the binary, `FixedClock` in tests.
- `ActivityRepository` — `StaticCatalog` seed; swappable for a DB/API source.
- `DiscountPolicy` — `StandardDiscountPolicy`.
- `Recommender` — the transport layer holds `Arc<dyn Recommender>`, never the concrete engine.

`main.rs` is the composition root: the only place concrete types are named.

## Develop

```sh
cargo test      # unit tests for every module
cargo clippy --all-targets
cargo run       # serves the MCP tool over stdio
```

## Benchmark

The [`benchmark/`](benchmark/README.md) harness runs the same request as a
**Skill**, an **MCP server**, and **prompt-only** across Claude Opus 4.8, GPT-5,
and a local `qwen3:30b` (Ollama) — measuring tokens, cost, latency, and response
variance, 15 runs each. MCP was the cheapest, fastest, and most consistent on
every model. Full results and methodology: **[benchmark/README.md](benchmark/README.md)**.

The results committed in this repo were produced on an **Apple M4 Max, 128 GB
RAM, macOS 26.5.2**. The hosted-model token and cost figures are
hardware-independent; the local `qwen3:30b` latency figures are specific to this
machine.
