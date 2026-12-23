// The game menu (M2, GM6): New game, Continue, Tutorial, Settings, Quit, and the sandbox
// behind a discreet button at the bottom right. Every entry has a key letter; the arrow keys
// move between entries and Enter opens one. Entries whose part of the game is not built yet are
// shown, greyed, with the milestone that brings them.
import { api } from "./api";
import { openSettings } from "./settings";

interface Entry {
  key: string;
  label: string;
  /** Why it cannot be opened yet, or nothing. */
  later?: string;
  run?: () => void;
}

export function showMenu(root: HTMLElement, openSandbox: () => void): () => void {
  const entries: Entry[] = [
    { key: "N", label: "New game", later: "comes with M7" },
    { key: "C", label: "Continue", later: "comes with M7" },
    { key: "T", label: "Tutorial", later: "its sessions come with each milestone" },
    { key: "S", label: "Settings", run: () => openSettings(root) },
    { key: "Q", label: "Quit", run: () => void api()?.quit() },
  ];
  const sandbox: Entry = { key: "X", label: "Sandbox", run: openSandbox };

  const el = document.createElement("div");
  el.className = "menu";
  el.innerHTML = `
    <div class="menu-map"></div>
    <div class="menu-in">
      <h1>The Inner Continent</h1>
      <nav class="menu-list" aria-label="Game menu"></nav>
    </div>
    <button class="menu-sandbox" type="button"></button>`;
  const nav = el.querySelector("nav") as HTMLElement;
  const buttons: HTMLButtonElement[] = [];
  const label = (b: HTMLButtonElement, e: Entry) => {
    const k = document.createElement("span");
    k.className = "key";
    k.textContent = e.key;
    const t = document.createElement("span");
    t.className = "label";
    t.textContent = e.label;
    b.replaceChildren(t, k);
    if (e.later) {
      const n = document.createElement("span");
      n.className = "later";
      n.textContent = e.later;
      k.before(n);
      b.setAttribute("aria-disabled", "true");
    }
    b.addEventListener("click", () => e.run?.());
  };
  for (const e of entries) {
    const b = document.createElement("button");
    b.type = "button";
    label(b, e);
    nav.append(b);
    buttons.push(b);
  }
  const sb = el.querySelector(".menu-sandbox") as HTMLButtonElement;
  label(sb, sandbox);
  root.append(el);
  buttons[0].focus();

  const onKey = (ev: KeyboardEvent) => {
    if (ev.ctrlKey || ev.altKey || ev.metaKey) return;
    const all = [...buttons, sb];
    const at = all.indexOf(document.activeElement as HTMLButtonElement);
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") {
      const step = ev.key === "ArrowDown" ? 1 : -1;
      all[(Math.max(at, 0) + step + all.length) % all.length].focus();
      ev.preventDefault();
      return;
    }
    const hit = [...entries, sandbox].find((e) => e.key === ev.key.toUpperCase());
    if (hit) {
      ev.preventDefault();
      hit.run?.();
    }
  };
  window.addEventListener("keydown", onKey);
  return () => {
    window.removeEventListener("keydown", onKey);
    el.remove();
  };
}
