---
paths:
  - "data/**"
  - "tools/text_lint/**"
  - "tools/data/**"
---

# Game text writing standard

Applies to every game text: thoughts, Look/Observe/Analyse, journal, encounters, arcs, team pages, tickets, endings, tutorial, hints, remains.

- Quality first. Human writing, never flat or robotic. Simple when simple works, rich when it earns it. Nuance; dark and happy themes. Inspired by real writing, never copied (strict).
- English only. No real-world places, dates, brands or species names that tie the world to Earth's map or calendar.
- "then", "than" and "as if" are allowed but very rare. "Then" never opens a sentence.
- Only existing mechanics, items, skills (16, see CLAUDE.md), attributes and triggers. A line never states a game event that did not happen.
- Every text keeps its stable ID (PT-, JN-, EN-, LT-, NA6-, NA9-, LR-...). Never renumber.
- Placeholders: `{place}`, `{species}`, `{season}`, `{day}`, `{days_to_flight}`, `{F1}`, `{F2}`, `{TIME}`, `{DIR}`, `{SENDER}`, and in team hints `{WAY}` with the route parts `{S1}`, `{S2}`, `{S3}`, `{END}` (LP7e). No other placeholder without a design entry.
- Per-library limits (word counts, sentence length, self-orders, one-word sentences) are in `data/source/text/fields.csv` and enforced by `py tools/data/export.py`. Run it after any text change.
