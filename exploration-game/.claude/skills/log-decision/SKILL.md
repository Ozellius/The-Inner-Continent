---
name: log-decision
description: Record a design or build decision in docs/TRANSMISSION.md with the next entry number. Use when the user decides something, accepts a proposal, or a milestone gate passes.
---

# Log a decision

1. Find the last entry number without reading the whole file: `grep -oE '\(([0-9]+)\):' docs/TRANSMISSION.md | tail -1`.
2. Append one line at the end of `docs/TRANSMISSION.md`:
   `- <D Mon> (<n+1>): <what was decided, by whom (user or accepted proposal)>, <where it is applied>.`
   Plain English, one entry per decision group, no "Then" at the start of a sentence.
3. If the decision changes design, remind the user in one line that the Claude Doc "Design Reference" must get the same entry (or add it yourself if the Claude Docs tools are available in this session).
4. If the decision changes the current milestone or open questions, update "Current state" in `CLAUDE.md`.
