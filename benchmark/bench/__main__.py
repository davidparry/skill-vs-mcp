"""Benchmark entrypoint.

Sweeps every (model x configuration) combination for N runs against the same
business request and records token usage and answer latency. Writes a JSON
result file and prints a summary table.

Usage:
    python -m bench --runs 3
    python -m bench --dry-run                 # validate MCP wiring, no model calls
    python -m bench --models anthropic/claude-opus-4-8,gpt-5 --runs 5

Model selection defaults to whichever providers have API keys in the environment
(CLAUDE_API_KEY for Anthropic / OPENAI_API_KEY for OpenAI). Override the exact ids
with --models or the ANTHROPIC_MODEL / OPENAI_MODEL env vars.
"""

from __future__ import annotations

import argparse
import asyncio
import json
import os
import time
from difflib import SequenceMatcher
from pathlib import Path

from . import mcp_bridge
from .configs import CONFIGS
from .scenario import CUSTOMER

_RESULTS_DIR = Path(__file__).resolve().parents[1] / "results"


def _bridge_anthropic_key() -> None:
    """The environment provides the Anthropic key as CLAUDE_API_KEY, but LiteLLM
    reads ANTHROPIC_API_KEY. Mirror it so no per-call plumbing is needed."""
    claude_key = os.environ.get("CLAUDE_API_KEY")
    if claude_key and not os.environ.get("ANTHROPIC_API_KEY"):
        os.environ["ANTHROPIC_API_KEY"] = claude_key


def _provider_of(model: str) -> str:
    if model.startswith("anthropic/") or "claude" in model:
        return "anthropic"
    if "ollama" in model:
        return "ollama"
    if model.startswith("openai/") or model.startswith("gpt"):
        return "openai"
    return "other"


def _default_models() -> list[str]:
    models: list[str] = []
    if os.environ.get("CLAUDE_API_KEY") or os.environ.get("ANTHROPIC_API_KEY"):
        models.append(os.environ.get("ANTHROPIC_MODEL", "anthropic/claude-opus-4-8"))
    if os.environ.get("OPENAI_API_KEY"):
        models.append(os.environ.get("OPENAI_MODEL", "gpt-5"))
    # Local Ollama model (no API key). Set OLLAMA_MODEL="" to disable.
    ollama = os.environ.get("OLLAMA_MODEL", "ollama_chat/qwen3:30b")
    if ollama:
        models.append(ollama)
    return models


def _parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description="Skills-vs-MCP token-economics benchmark")
    p.add_argument("--runs", type=int, default=15, help="runs per (model, config)")
    p.add_argument(
        "--models",
        type=str,
        default="",
        help="comma-separated model ids (LiteLLM format); defaults from env keys",
    )
    p.add_argument("--dry-run", action="store_true", help="only validate MCP wiring")
    p.add_argument("--out", type=str, default="", help="output JSON path")
    return p.parse_args()


def _similarity(a: str, b: str) -> float:
    if not a and not b:
        return 1.0
    return SequenceMatcher(None, a or "", b or "").ratio()


def _annotate_variance(results: list[dict]) -> dict[tuple[str, str], float | None]:
    """Compute, per (model, config) set of runs:
      - each successful run's textual % change vs. the set's first successful run
        (written back onto the run record), and
      - the set's response variance = mean pairwise % difference across all
        successful runs (0% = every answer identical). Returned for the table.
    """
    groups: dict[tuple[str, str], list[dict]] = {}
    for r in results:
        groups.setdefault((r["model"], r["config"]), []).append(r)

    variance: dict[tuple[str, str], float | None] = {}
    for key, runs in groups.items():
        ok = [r for r in runs if not r["error"]]
        if ok:
            baseline = ok[0]["final_answer"]
            for r in ok:
                r["response_change_pct"] = round(
                    (1 - _similarity(baseline, r["final_answer"])) * 100, 2
                )
        texts = [r["final_answer"] for r in ok]
        if len(texts) >= 2:
            diffs = [
                (1 - _similarity(texts[i], texts[j])) * 100
                for i in range(len(texts))
                for j in range(i + 1, len(texts))
            ]
            variance[key] = round(sum(diffs) / len(diffs), 2)
        else:
            variance[key] = None
    return variance


def _summarize(
    results: list[dict], variance: dict[tuple[str, str], float | None]
) -> None:
    print("\n=== Summary (means over successful runs per model x config) ===")
    header = (
        f"{'model':<26} {'config':<7} {'n':>3} {'in_tok':>8} {'out_tok':>8} "
        f"{'tot_tok':>8} {'calls':>5} {'tools':>5} {'cost$':>9} {'time_s':>7} "
        f"{'resp_var%':>9}"
    )
    print(header)
    print("-" * len(header))
    by_key: dict[tuple[str, str], list[dict]] = {}
    for r in results:
        by_key.setdefault((r["model"], r["config"]), []).append(r)

    for (model, config), runs in by_key.items():
        ok = [r for r in runs if not r["error"]] or runs
        n = len([r for r in runs if not r["error"]])
        avg = lambda k: sum(r[k] for r in ok) / len(ok)
        var = variance.get((model, config))
        var_str = "-" if var is None else f"{var:.2f}"
        print(
            f"{model:<26} {config:<7} {n:>3} {avg('input_tokens'):>8.0f} "
            f"{avg('output_tokens'):>8.0f} {avg('total_tokens'):>8.0f} "
            f"{avg('model_calls'):>5.1f} {avg('tool_calls'):>5.1f} "
            f"{avg('cost_usd'):>9.5f} {avg('latency_s'):>7.2f} {var_str:>9}"
        )


async def _run() -> None:
    args = _parse_args()
    _bridge_anthropic_key()
    models = (
        [m.strip() for m in args.models.split(",") if m.strip()]
        if args.models
        else _default_models()
    )

    async with mcp_bridge.open_session() as session:
        mcp_tools = await session.list_tools()
        tools = mcp_bridge.to_openai_tools(mcp_tools)

        if args.dry_run:
            names = [t["function"]["name"] for t in tools]
            sample = await mcp_bridge.call_tool(session, "recommend_activities", CUSTOMER)
            print(f"MCP wiring OK. Tools exposed: {names}")
            print("Sample tool output:")
            print(sample)
            return

        if not models:
            print(
                "No models to run. Set CLAUDE_API_KEY and/or OPENAI_API_KEY, "
                "or pass --models."
            )
            return

        from .runner import run_once  # imported here so --dry-run needs no litellm

        results: list[dict] = []
        for model in models:
            provider = _provider_of(model)
            for config in CONFIGS:
                for i in range(args.runs):
                    print(
                        f"  running {model} / {config} / run {i + 1}/{args.runs} ...",
                        flush=True,
                    )
                    metrics = await run_once(
                        model=model,
                        provider=provider,
                        config=config,
                        run_index=i,
                        session=session,
                        tools=tools,
                    )
                    if metrics.error:
                        print(f"    ! error: {metrics.error}", flush=True)
                    results.append(metrics.to_dict())

    # Annotate each run with its % change vs. the set baseline, and compute the
    # per-set response variance for the summary table.
    variance = _annotate_variance(results)

    payload = {
        "generated_at": time.strftime("%Y-%m-%dT%H:%M:%S"),
        "customer": CUSTOMER,
        "runs_per_config": args.runs,
        "response_variance_pct": {
            f"{m}|{c}": v for (m, c), v in variance.items()
        },
        "results": results,
    }

    _RESULTS_DIR.mkdir(exist_ok=True)
    out_path = (
        Path(args.out)
        if args.out
        else _RESULTS_DIR / f"benchmark-{time.strftime('%Y%m%d-%H%M%S')}.json"
    )
    out_path.write_text(json.dumps(payload, indent=2), encoding="utf-8")

    _summarize(results, variance)
    print(f"\nWrote {len(results)} run records to {out_path}")


def main() -> None:
    asyncio.run(_run())


if __name__ == "__main__":
    main()
