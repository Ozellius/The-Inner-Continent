// The marked keywords of the game's texts (design, KW1 to KW6): `{bad:thin ice}`, `{good:dry}`,
// `{imp:a cave}`. The marks are in the data; how they look is in style.css and in Settings.

const MARK = /\{(bad|good|imp):([^{}]*)\}/g;

/** The text without its marks. */
export const plain = (text: string): string => text.replace(MARK, "$2");

/** The text with its keywords coloured. */
export function rich(text: string): DocumentFragment {
  const out = document.createDocumentFragment();
  let from = 0;
  for (const m of text.matchAll(MARK)) {
    const e = document.createElement("span");
    e.className = `kw kw-${m[1]}`;
    e.textContent = m[2];
    out.append(text.slice(from, m.index), e);
    from = m.index + m[0].length;
  }
  out.append(text.slice(from));
  return out;
}

/** Copies the IDs with their texts, one a line, and says so on the button. */
export function copyIds(button: HTMLButtonElement, rows: () => { id: string; text: string }[]): void {
  const name = button.textContent;
  button.addEventListener("click", () => {
    const all = rows().map((r) => `${r.id}\t${plain(r.text)}`);
    const say = (t: string) => {
      button.textContent = t;
      window.setTimeout(() => (button.textContent = name), 1500);
    };
    if (!all.length) return say("None");
    navigator.clipboard.writeText(all.join("\n")).then(
      () => say("Copied"),
      () => say("Failed"),
    );
  });
}
