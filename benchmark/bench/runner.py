"""Run a single (model, config) once: drive the agentic loop and collect metrics.

Measures token usage and latency only — no correctness or determinism scoring.
"""

from __future__ import annotations

import json
import time
from typing import Optional

import litellm

from . import mcp_bridge
from .configs import USES_TOOL, system_prompt
from .metrics import RunMetrics
from .scenario import CUSTOMER, USER_REQUEST

# Let LiteLLM strip params a given provider rejects (e.g. `temperature` on
# Claude Opus 4.8 / Sonnet 5, which 400 on any sampling parameter) instead of
# forwarding them and erroring.
litellm.drop_params = True

MAX_ITERS = 6  # generous ceiling for the MCP tool loop; others finish in 1


async def run_once(
    *,
    model: str,
    provider: str,
    config: str,
    run_index: int,
    session,
    tools: list[dict],
) -> RunMetrics:
    messages = [
        {"role": "system", "content": system_prompt(config)},
        {"role": "user", "content": USER_REQUEST},
    ]
    use_tools = tools if USES_TOOL[config] else None

    input_tokens = output_tokens = total_tokens = 0
    model_calls = tool_calls = 0
    cost = 0.0
    final_answer = ""
    error: Optional[str] = None

    start = time.perf_counter()
    try:
        for _ in range(MAX_ITERS):
            resp = await litellm.acompletion(
                model=model, messages=messages, tools=use_tools
            )
            model_calls += 1

            usage = resp.usage
            input_tokens += usage.prompt_tokens or 0
            output_tokens += usage.completion_tokens or 0
            total_tokens += usage.total_tokens or 0
            try:
                cost += litellm.completion_cost(completion_response=resp) or 0.0
            except Exception:
                pass  # pricing table may lack a brand-new model id

            msg = resp.choices[0].message
            messages.append(msg.model_dump())

            if getattr(msg, "tool_calls", None):
                for tc in msg.tool_calls:
                    args = json.loads(tc.function.arguments or "{}")
                    # The fair-comparison request describes the profile in prose;
                    # supply the structured profile if the model didn't fill it in.
                    if not args:
                        args = CUSTOMER
                    result_text = await mcp_bridge.call_tool(
                        session, tc.function.name, args
                    )
                    tool_calls += 1
                    messages.append(
                        {
                            "role": "tool",
                            "tool_call_id": tc.id,
                            "content": result_text,
                        }
                    )
                continue

            final_answer = msg.content or ""
            break
        else:
            error = f"did not finish within {MAX_ITERS} iterations"
    except Exception as exc:  # network / provider errors shouldn't kill the sweep
        error = f"{type(exc).__name__}: {exc}"

    latency = time.perf_counter() - start

    return RunMetrics(
        provider=provider,
        model=model,
        config=config,
        run_index=run_index,
        input_tokens=input_tokens,
        output_tokens=output_tokens,
        total_tokens=total_tokens,
        model_calls=model_calls,
        tool_calls=tool_calls,
        latency_s=round(latency, 3),
        cost_usd=round(cost, 6),
        final_answer=final_answer,
        error=error,
    )
