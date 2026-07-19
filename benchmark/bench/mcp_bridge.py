"""Thin async bridge to the Rust MCP server over stdio.

Spawns the compiled `activity-recommender-mcp` binary, lists its tools, and
exposes helpers to (a) translate the tool schema into the OpenAI/LiteLLM
function-tool format and (b) invoke a tool and return its text output.
"""

from __future__ import annotations

import contextlib
import os
from pathlib import Path
from typing import Any, AsyncIterator

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

# benchmark/ -> repo root -> target/<profile>/activity-recommender-mcp
_REPO_ROOT = Path(__file__).resolve().parents[2]


def _default_server_binary() -> Path:
    """Prefer a release build, fall back to debug."""
    for profile in ("release", "debug"):
        candidate = _REPO_ROOT / "target" / profile / "activity-recommender-mcp"
        if candidate.exists():
            return candidate
    # Return the debug path so the error message is actionable.
    return _REPO_ROOT / "target" / "debug" / "activity-recommender-mcp"


def server_binary() -> Path:
    override = os.environ.get("MCP_SERVER_BIN")
    return Path(override) if override else _default_server_binary()


@contextlib.asynccontextmanager
async def open_session() -> AsyncIterator[ClientSession]:
    """Launch the Rust MCP server and yield an initialized session."""
    binary = server_binary()
    if not binary.exists():
        raise FileNotFoundError(
            f"MCP server binary not found at {binary}. "
            "Build it first: `cargo build --release` in the repo root."
        )
    params = StdioServerParameters(command=str(binary))
    async with stdio_client(params) as (read, write):
        async with ClientSession(read, write) as session:
            await session.initialize()
            yield session


def to_openai_tools(mcp_tools: Any) -> list[dict]:
    """Convert `list_tools()` output into LiteLLM/OpenAI function-tool dicts."""
    tools = []
    for tool in mcp_tools.tools:
        tools.append(
            {
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description or "",
                    "parameters": tool.inputSchema,
                },
            }
        )
    return tools


async def call_tool(session: ClientSession, name: str, arguments: dict) -> str:
    """Invoke an MCP tool and return its concatenated text content."""
    result = await session.call_tool(name, arguments)
    parts = [c.text for c in result.content if getattr(c, "type", None) == "text"]
    return "\n".join(parts) if parts else "(no textual output)"
