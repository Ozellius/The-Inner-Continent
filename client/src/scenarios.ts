// The scenarios of the test map (part 4 of TRANSMISSION 511, 565): a click on a name opens the
// situation; Replay runs its steps in the core (core/src/scenario.rs), the same as the automatic
// checks do, and lists what each gave, up to the first wrong result, in red. A click on a step
// puts the map in that moment.
import { api, type Replay, type Scenario, type TestState } from "./api";
import { el } from "./places";

export interface SceneHost {
  /** The situation a scenario starts from. */
  open(s: Scenario): void;
  /** The moment of a step. */
  moment(s: TestState): void;
  /** The lines walked, the last one of them the one looked at; `frame`: shows them whole. */
  lines(lines: [number, number][][], frame: boolean): void;
}

export function scenarios(list: Scenario[], host: SceneHost): HTMLElement {
  const box = el("div", "scenes");
  const note = el("p", "count");
  note.setAttribute("role", "status");
  const steps = el("div", "scene-steps");
  steps.hidden = true;
  const buttons: HTMLButtonElement[] = [];
  const marks = new Map<string, HTMLElement>();
  const small = (text: string, run: () => void) => {
    const b = el("button", "small", text);
    b.type = "button";
    b.addEventListener("click", run);
    return b;
  };
  const close = () => {
    steps.hidden = true;
    note.textContent = "";
    host.lines([], false);
  };
  const say = (e: unknown) => (note.textContent = (e instanceof Error ? e.message : String(e)).replace(/^.*Error: /, ""));

  /** The mark of a scenario: replayed as expected, or not. */
  const tell = (r: Replay) => {
    const m = marks.get(r.id);
    if (!m) return;
    m.textContent = r.ok ? "✓" : "✗";
    m.className = `scene-mark ${r.ok ? "right" : "wrong"}`;
    m.title = r.ok ? "As expected" : "A wrong result";
  };
  const show = (r: Replay) => {
    const rows = r.done.map((d, i) => {
      const b = el("button", `scene-step${d.ok ? "" : " wrong"}`);
      b.type = "button";
      b.append(el("span", "scene-mark", d.ok ? "✓" : "✗"), el("span", undefined, d.text));
      if (d.found) b.append(el("small", undefined, d.ok || !d.wanted ? d.found : `${d.found}, expected ${d.wanted}`));
      if (d.wanted) b.title = `Expected ${d.wanted} (${d.id})`;
      else b.title = d.id;
      b.addEventListener("click", () => look(i, false));
      return b;
    });
    const look = (i: number, frame: boolean) => {
      rows.forEach((b, k) => b.setAttribute("aria-current", String(k === i)));
      host.lines(r.done.slice(0, i + 1).flatMap((d) => (d.line ? [d.line] : [])), frame);
      host.moment(r.done[i].state);
    };
    const left = r.steps - r.done.length;
    const listed = el("div", "scene-list");
    listed.append(...rows);
    steps.replaceChildren(el("h4", undefined, r.name), listed);
    if (left) steps.append(el("p", "scene-stop", `Stopped here: ${left} more step${left > 1 ? "s" : ""} not run`));
    steps.append(small("Close", close));
    steps.hidden = false;
    if (rows.length) look(rows.length - 1, true);
    if (!r.ok) listed.scrollTop = listed.scrollHeight;
  };

  /** One question to the core at a time. */
  const replay = async (which: Scenario[]) => {
    const g = api();
    if (!g || !which.length) return;
    close();
    for (const b of buttons) b.disabled = true;
    box.ariaBusy = "true";
    let [bad, last]: [Replay | null, Replay | null] = [null, null];
    try {
      for (const s of which) {
        note.textContent = `Replaying: ${s.name}…`;
        last = await g.testReplay(s.id);
        tell(last);
        if (!last.ok) bad ??= last;
      }
      const wrong = which.filter((s) => marks.get(s.id)?.classList.contains("wrong")).length;
      note.textContent = which.length > 1 ? (wrong ? `${wrong} of ${which.length} with a wrong result` : `All ${which.length} as expected`) : wrong ? "A wrong result" : "As expected";
      // (of several, the first wrong one is worth a look)
      const r = bad ?? (which.length === 1 ? last : null);
      if (r) show(r);
    } catch (e) {
      say(e);
    } finally {
      for (const b of buttons) b.disabled = false;
      box.ariaBusy = "false";
    }
  };

  for (const s of list) {
    const row = el("div", "live-acts scene");
    const name = el("button", "link", s.name);
    name.type = "button";
    name.title = s.shows;
    name.dataset.scene = s.id;
    name.addEventListener("click", () => {
      close();
      host.open(s);
      note.textContent = s.shows;
    });
    const run = small("Replay", () => void replay([s]));
    run.dataset.replay = s.id;
    run.setAttribute("aria-label", `Replay ${s.name}`);
    const mark = el("span", "scene-mark");
    marks.set(s.id, mark);
    buttons.push(name, run);
    row.append(name, mark, run);
    box.append(row);
  }
  const every = small("Replay all", () => void replay(list));
  every.dataset.replay = "";
  buttons.push(every);
  box.append(every, note, steps);
  return box;
}
