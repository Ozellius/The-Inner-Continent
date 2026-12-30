// The IDs of the texts, shown in the sandbox only (user, 30 Dec, TRANSMISSION 592).

/** Copies the IDs with their texts, one a line, and says so on the button. */
export function copyIds(button: HTMLButtonElement, rows: () => { id: string; text: string }[]): void {
  const name = button.textContent;
  button.addEventListener("click", () => {
    const all = rows().map((r) => `${r.id}\t${r.text}`);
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
