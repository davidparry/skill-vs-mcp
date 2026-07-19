"""Per-run metric record. Measures token usage and answer latency only."""

from __future__ import annotations

from dataclasses import asdict, dataclass
from typing import Any, Optional


@dataclass
class RunMetrics:
    provider: str
    model: str
    config: str
    run_index: int
    input_tokens: int
    output_tokens: int
    total_tokens: int
    model_calls: int
    tool_calls: int
    latency_s: float
    cost_usd: float
    final_answer: str
    error: Optional[str] = None
    # Textual % change of this run's final answer vs. the first successful run
    # in its (model, config) set. Filled in during post-run analysis.
    response_change_pct: Optional[float] = None

    def to_dict(self) -> dict[str, Any]:
        return asdict(self)
