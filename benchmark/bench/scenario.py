"""The single, fixed business request shared across every configuration.

Only the *capability* (MCP tool / Skill / inline rules) and the system prompt
change between runs — this request is held constant so the comparison is fair.
The benchmark measures token usage and answer latency only.
"""

# The customer profile.
CUSTOMER = {
    "birth_date": "1990-05-15",
    "zip_code": "90210",
    "interests": ["hiking", "music"],
    "max_budget": 100.0,
}

USER_REQUEST = (
    "A customer has this profile:\n"
    f"- Birth date: {CUSTOMER['birth_date']}\n"
    f"- ZIP code: {CUSTOMER['zip_code']}\n"
    f"- Interests: {', '.join(CUSTOMER['interests'])}\n"
    f"- Maximum budget: ${CUSTOMER['max_budget']:.0f}\n\n"
    "Calculate their age, determine their generation, and recommend the best "
    "budget-appropriate activities for them."
)
