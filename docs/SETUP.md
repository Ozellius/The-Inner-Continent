# Setup: VS Code + Claude Code

Do this once on the PC.

## 1. Install the tools

- **VS Code** 1.94 or later.
- **Git**. On Windows, use Git for Windows (it also gives Claude Code a bash shell).
- **Rust**, via rustup (needed from M0).
- **Build Tools for Visual Studio** (Windows only), with the "Desktop development with C++" workload. Rust needs its linker to build programs on Windows. VS Code is a different product and does not include it.
- **Node.js LTS** (needed from M0, and for the prototype scripts).
- **Python 3** with `openpyxl` (`py -m pip install openpyxl`), for the data export and checks in `tools/`.
- A **GitHub** account.

## 2. Install Claude Code

- In VS Code, open Extensions (Ctrl+Shift+X), search "Claude Code", install it, and reload the window if it doesn't appear.
- Open it from the Spark icon in the sidebar, or from "✻ Claude Code" in the status bar. Sign in with your Claude account (any paid plan, no API key).
- Optional: install the standalone CLI too, if you want `claude` in the terminal. The extension does not add it to the PATH.

## 3. Put the project in place

1. Unzip `exploration-game.zip` where you keep your projects.
2. Add the two exports that only you can make. In each doc, use Export (under the doc's name):
   - Design Reference doc → Markdown → save as `docs/design/design_reference.md`
   - Build Roadmap doc → Markdown → save as `docs/design/build_roadmap.md`
   - Text Library sheet → Download .xlsx → save as `data/source/text_library.xlsx`
3. In VS Code: File > Open Folder > `exploration-game`. Trust the workspace (Claude Code doesn't work in Restricted Mode).
4. Accept the recommended extensions when VS Code offers them.
5. In the VS Code terminal:
   ```
   git init -b main
   git add .
   git commit -m "Starting point: design, texts, prototypes"
   ```
6. Push to GitHub once the repository name and owner are decided. The repo must be on GitHub before you can use Claude Code on the web from your phone.

## 4. First session

Open Claude Code and send:

> Read CLAUDE.md, the last 40 lines of docs/TRANSMISSION.md and docs/design/build_roadmap.md. Confirm you have the context, list the decisions still open before M0, and wait.

## 5. Working from the phone

- **Remote Control:** in the Claude Code panel on the PC, type `/remote-control` (or `/rc`). The session then shows up in the Claude app on your phone and at claude.ai/code, and keeps running on the PC with your files. The PC must stay on.
- **Claude Code on the web:** once the repo is on GitHub, you can start sessions from the phone that run in the cloud on a copy of the repo, and they come back as branches or PRs. No PC needed.

## 6. Token economy

- `CLAUDE.md` loads at every session, so keep it short (under ~200 lines) and up to date.
- `TRANSMISSION.md` and the design snapshot are large. Claude greps them and never reads them whole.
- Use `/clear` between unrelated tasks and `/compact` in long sessions.
- One task per session, so each session starts small.

## 7. What stays in claude.ai

- The Claude Docs (design doc, roadmap) and the Text Library sheet stay the source of truth. Re-export them to the repo after changes, or work on them in a claude.ai chat.
- The claude.ai Project (this chat's project) stays the place for design and writing sessions. Code lives in the repo.
