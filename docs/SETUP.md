# Setup: VS Code + Claude Code

Do this once on the PC.

## 1. Install the tools

- **VS Code** 1.94 or later.
- **Git**. On Windows, use Git for Windows (it also gives Claude Code a bash shell).
- **Rust**, via rustup (needed from M0).
- **Build Tools for Visual Studio** (Windows only), with the "Desktop development with C++" workload. Rust needs its linker to build programs on Windows. VS Code is a different product and does not include it.
- **Node.js LTS** (needed from M0, and for the prototype scripts).
- **Python 3**, for the data export and checks in `tools/` (standard library only).
- A **GitHub** account.

## 2. Install Claude Code

- In VS Code, open Extensions (Ctrl+Shift+X), search "Claude Code", install it, and reload the window if it doesn't appear.
- Open it from the Spark icon in the sidebar, or from "✻ Claude Code" in the status bar. Sign in with your Claude account (any paid plan, no API key).
- Optional: install the standalone CLI too, if you want `claude` in the terminal. The extension does not add it to the PATH.

## 3. Put the project in place

1. In a terminal: `git clone https://github.com/Ozellius/The-Inner-Continent.git exploration-game`
2. In VS Code: File > Open Folder > `exploration-game`. Trust the workspace (Claude Code doesn't work in Restricted Mode).
3. Accept the recommended extensions when VS Code offers them.
4. Sign the GitHub CLI in once: `gh auth login --web` (Claude merges pull requests with it).

## 4. First session

Open Claude Code and send:

> Read CLAUDE.md, the last 40 lines of docs/TRANSMISSION.md and docs/design/build_roadmap.md. Confirm you have the context, list the decisions still open before M0, and wait.

## 5. Working from the phone

- **Remote Control:** in the Claude Code panel on the PC, type `/remote-control` (or `/rc`). The session then shows up in the Claude app on your phone and at claude.ai/code, and keeps running on the PC with your files. The PC must stay on.
- **Claude Code on the web:** once the repo is on GitHub, you can start sessions from the phone that run in the cloud on a copy of the repo, and they come back as branches or PRs. No PC needed.

## 6. Token economy

- `CLAUDE.md` loads at every session, so keep it short (under ~200 lines) and up to date.
- `TRANSMISSION.md` and the design reference are large. Claude greps them and never reads them whole.
- Use `/clear` between unrelated tasks and `/compact` in long sessions.
- One task per session, so each session starts small.

## 7. Where things live

- Everything lives in the repository: the design reference and the roadmap in `docs/design/`, texts and game data as CSV files in `data/source/` (TRANSMISSION 228). Nothing needs exporting from claude.ai any more.
- The claude.ai Docs and Sheets are an archive of 3 Dec. A claude.ai chat can still be used for design and writing talk; its decisions come into the repo through Claude Code.
- To read the CSV tables comfortably in VS Code, use a CSV extension (for example Rainbow CSV or Edit CSV), or open them in Excel.
