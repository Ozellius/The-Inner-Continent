// The keys of the game's screen (data/source/interface/keys.csv), which the player changes in
// Settings, and those of the sandbox's own tools: Shift and a letter, so that the two never meet
// (user, 28 Dec, TRANSMISSION 580). Escape, Tab and the arrows are fixed.
import table from "../../data/game/interface/keys.json";
import { settings } from "./settings";

export interface KeyRow {
  id: string;
  name: string;
  group: string;
  key: string;
}
export const KEYS: readonly KeyRow[] = table;

/** Never given to an action: they have their own use, or are not keys by themselves. */
const FIXED = /^(Escape|Tab|Arrow\w+|Shift|Control|Alt|AltGraph|Meta|CapsLock|NumLock|ScrollLock|Fn|Dead|Process|Unidentified|ContextMenu|F11)$/;
const LETTER = /^\p{L}$/u;
/** Names too long for a button. */
const SHORT: Record<string, string> = { " ": "Space", PageUp: "PgUp", PageDown: "PgDn", Delete: "Del", Insert: "Ins", Backspace: "Back" };

/** The key pressed: a letter in capitals, a sign, or the key's name. */
const pressed = (ev: KeyboardEvent): string => (ev.key.length === 1 ? ev.key.toUpperCase() : ev.key);

/** The key of an action. */
export const keyOf = (id: string): string => settings().keys[id] ?? KEYS.find((k) => k.id === id)?.key ?? "";
export const keyName = (key: string): string => SHORT[key] ?? key;

/** What the kept settings say of the keys, without what is not an action, not a key, or twice there. */
export function readKeys(raw: unknown): Record<string, string> {
  const out: Record<string, string> = {};
  if (!raw || typeof raw !== "object") return out;
  const given = raw as Record<string, unknown>;
  for (const { id, key } of KEYS) {
    const k = given[id];
    if (typeof k === "string" && k && k.length < 16 && k !== key && !FIXED.test(k)) out[id] = k;
  }
  const all = KEYS.map(({ id, key }) => out[id] ?? key);
  return new Set(all).size === all.length ? out : {};
}

/** Gives a key to an action; the action that had it takes the old one. The keys then, and that
 * other action; null for a key that cannot be given. */
export function rebind(id: string, ev: KeyboardEvent): { keys: Record<string, string>; other: KeyRow | null } | null {
  const key = pressed(ev);
  if (FIXED.test(key) || ev.ctrlKey || ev.altKey || ev.metaKey) return null;
  const other = KEYS.find((k) => k.id !== id && keyOf(k.id) === key) ?? null;
  const all = { ...settings().keys, [id]: key };
  if (other) all[other.id] = keyOf(id);
  return { keys: readKeys(all), other };
}

/** The action of the game this key press asks for. */
export function gameKey(ev: KeyboardEvent): string | null {
  const key = pressed(ev);
  if (ev.ctrlKey || ev.altKey || ev.metaKey || (ev.shiftKey && LETTER.test(key))) return null;
  // Enter and Space on a button press that button
  if ((key === "Enter" || key === " ") && ev.target instanceof Element && ev.target.closest("button, input, a, select, textarea")) return null;
  const of = (k: string) => KEYS.find((a) => keyOf(a.id) === k)?.id ?? null;
  // (= is the plus key without Shift)
  return of(key) ?? (key === "=" ? of("+") : null);
}
/** The letter of the sandbox's tool this key press asks for: Shift and that letter. */
export function toolKey(ev: KeyboardEvent): string | null {
  const key = pressed(ev);
  return ev.shiftKey && !ev.ctrlKey && !ev.altKey && !ev.metaKey && LETTER.test(key) ? key : null;
}

const chip = (text: string): HTMLElement => {
  const e = document.createElement("span");
  e.className = "key";
  e.textContent = text;
  return e;
};
/** The key of an action, on its button; it follows the settings. */
export function keyChip(id: string): HTMLElement {
  const e = chip(keyName(keyOf(id)));
  e.dataset.action = id;
  return e;
}
/** The key of a sandbox tool. */
export const toolChip = (letter: string): HTMLElement => chip(`⇧${letter}`);

window.addEventListener("settings", () => {
  for (const e of document.querySelectorAll<HTMLElement>(".key[data-action]")) e.textContent = keyName(keyOf(e.dataset.action ?? ""));
});
