"""The three configurations under test.

Each builds a system prompt. Only the capability and the system instruction
change; the user request (scenario.USER_REQUEST) is identical everywhere.

- mcp:    the model is given the MCP tool and told to use it. No rules inline.
- skill:  the model is given the Skill (instructions + logic) to execute itself.
- prompt: all business rules are embedded directly in the system prompt.
"""

from __future__ import annotations

from pathlib import Path

from .rules import BUSINESS_RULES

_SKILL_PATH = Path(__file__).resolve().parents[1] / "skill" / "SKILL.md"

# The three config names, in reporting order: for each model we show the
# 15-run set for skill, then mcp, then prompt.
CONFIGS = ("skill", "mcp", "prompt")

# Whether a config needs the MCP tool wired into the request.
USES_TOOL = {"mcp": True, "skill": False, "prompt": False}


def _skill_text() -> str:
    return _SKILL_PATH.read_text(encoding="utf-8")


def system_prompt(config: str) -> str:
    if config == "mcp":
        return (
            "You are a customer-activity assistant. You have a tool called "
            "`recommend_activities` that performs all deterministic business "
            "logic (age, generation, discounts, eligibility, ranking) and "
            "returns the authoritative result. Call it with the customer's "
            "details, then present its result to the user. Do not compute any of "
            "the business logic yourself."
        )
    if config == "skill":
        return (
            "You are a customer-activity assistant. Use the following Skill to "
            "compute the recommendation yourself. Perform every calculation "
            f"exactly as the Skill specifies.\n\n{_skill_text()}"
        )
    if config == "prompt":
        return (
            "You are a customer-activity assistant. Compute the recommendation "
            "yourself by applying the rules below exactly. Perform every "
            f"calculation step by step.\n\n{BUSINESS_RULES}"
        )
    raise ValueError(f"unknown config: {config}")
