# The Inner Continent

One explorer on foot, a procedural pristine continent drawn as a hiking topo map, and one year before the helicopter comes back.

Status: pre-M0. Design and texts are complete; the build starts with M0 (setup) and M1 (world generation). See `docs/design/build_roadmap.md`.

## Layout

- `CLAUDE.md`: project instructions for Claude Code.
- `docs/`: decision log (`TRANSMISSION.md`), design snapshots, prototype guide.
- `data/source/`: Sheet snapshots (texts, items, fauna and flora). Exported game data will live in `data/`.
- `reference/`: prototypes and their test scripts. Read-only.
- `tools/`: data and text checks.
- `core/`: Rust game core. `client/`: TypeScript and PixiJS. `shell/`: Electron. Built and tested by CI (`.github/workflows/ci.yml`).

Licence: MIT (see `LICENSE`).
