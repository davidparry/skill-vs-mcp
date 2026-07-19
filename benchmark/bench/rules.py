"""The deterministic business rules, in text form.

This mirrors the Rust MCP server's domain logic exactly. It is embedded verbatim
into the `prompt` configuration's system prompt, and the same content backs the
`skill/SKILL.md` file used by the `skill` configuration. Keeping it here as one
constant means the prompt and skill baselines stay in sync with each other.

If the Rust catalog or rules change, update this text (and SKILL.md) to match.
"""

BUSINESS_RULES = """\
# Activity Recommendation Rules

## 1. Age
Full years between birth date and the current date, birthday-aware
(subtract one year if this year's birthday hasn't occurred yet).

## 2. Age band
- 0-12  -> child
- 13-17 -> teen
- 18-25 -> young-adult
- 26-40 -> adult
- 41-64 -> middle-age
- 65+   -> senior

## 3. Generation (by birth year)
- <= 1945     -> silent-generation
- 1946-1964   -> baby-boomer
- 1965-1980   -> generation-x
- 1981-1996   -> millennial
- 1997-2012   -> generation-z
- >= 2013     -> generation-alpha

## 4. Discount rate (by age)
- 0-17  -> 0.15 (youth)
- 18-25 -> 0.10 (student / young adult)
- 65+   -> 0.20 (senior)
- otherwise -> 0.00

## 5. Activity catalog (name | category | base price USD | min age | max age)
- Guided Nature Walk       | hiking   | 20  | 5  | 90
- Mountain Hiking Tour     | hiking   | 45  | 12 | 75
- Jazz Club Evening        | music    | 60  | 21 | 99
- Live Music Festival      | music    | 120 | 16 | 99
- Pottery Workshop         | crafts   | 55  | 10 | 90
- Italian Cooking Class    | cooking  | 80  | 14 | 90
- City Museum Pass         | museums  | 25  | 0  | 120
- Road Cycling Group Ride  | cycling  | 35  | 14 | 70
- Beginner Yoga Retreat    | yoga     | 90  | 16 | 90
- Esports Gaming Arena     | gaming   | 30  | 10 | 45
- Kayaking Adventure       | kayaking | 70  | 12 | 65
- Wine Tasting Tour        | wine     | 95  | 21 | 99

## 6. Eligibility
An activity is eligible when BOTH hold:
- the customer's age is within [min age, max age], AND
- the activity's category matches one of the customer's interests
  (case-insensitive). A customer with no interests matches nothing.

## 7. Pricing and budget
final price = round(base price * (1 - discount rate), 2 decimals).
Exclude any activity whose final price exceeds the maximum budget.

## 8. Ranking (best-first)
Score each eligible activity:
- interest priority: if the matched category is the customer's Nth interest
  (1-based), priority = (number of interests - N + 1); earlier interests score higher.
- affordability bonus: round((1 - final_price / max_budget) * 5), clamped at >= 0.
- score = priority * 10 + affordability bonus.
Sort by score descending, then by cheaper final price, then by name.
Return the top 5.
"""
