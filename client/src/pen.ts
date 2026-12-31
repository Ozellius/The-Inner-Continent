// The pen of the two maps (N; design, Planning layer and PN0; user, 31 Dec, TRANSMISSION 607):
// notes, freehand lines and names of areas, in three inks; each can be changed or removed later,
// here or by a right click, and every step undone. The clock goes on while the player writes by
// the pause of the world (core/src/game.rs). What is drawn is in notes.ts.
import type { Ink, Intent, Mark, Named } from "./api";
import { tape } from "./look";
import { fontOf, guide, heartOf, inkOf, NOTE_PX, type NotesLayer, type Sheet, stroke, thinned } from "./notes";
import { el } from "./places";

type Pt = [number, number];
type Tool = "write" | "draw" | "area" | "rub";

/** One of the two maps, for the pen. */
export interface Surface {
  /** As it was drawn last; null when it is not shown. */
  sheet(): Sheet | null;
  /** The point (km) under a pixel of it. */
  km(x: number, y: number): Pt;
  /** The live map: the outline of an area is drawn on the big one. */
  live: boolean;
  redraw(): void;
}
export interface PenHost {
  do(intent: Intent): Promise<unknown>;
  rules: Record<string, number>;
  layer: NotesLayer;
  /** The pen is taken, or put away. */
  shown(open: boolean): void;
}
/** A line of the menu of a right click. */
export interface MenuRow {
  /** Its name for the window checks. */
  id: string;
  name: string;
  /** Said beside it; with `no`, why it cannot be done. */
  more?: string;
  no?: boolean;
  run(): Promise<unknown>;
}
export interface Pen {
  readonly box: HTMLElement;
  /** Laid over the maps: what is being written. */
  readonly over: HTMLElement;
  isOpen(): boolean;
  toggle(): void;
  /** Esc: leaves the text, then puts the pen away; false when it was not out. */
  back(): boolean;
  undo(): void;
  /** The map in view: the pen writes on it. */
  on(s: Surface): void;
  /** The pointer goes down, moves and goes up at a pixel of the map; true when the pen takes it. */
  down(x: number, y: number): boolean;
  move(x: number, y: number): void;
  up(): void;
  /** A click that moved nothing; true when the pen used it. */
  click(x: number, y: number): boolean;
  /** What a right click offers there. */
  rows(x: number, y: number): MenuRow[];
  /** The marks that are not drawn now: edited, or being rubbed out. */
  but(): Set<number>;
  /** An area is being drawn or named: those already there show. */
  areas(): boolean;
  /** Draws the line under way, and puts the text at its place. */
  draw(): void;
  dispose(): void;
}

const TOOLS: [Tool, string, string][] = [
  ["write", "Write", "A click writes a note there; on a note or a name, changes it"],
  ["draw", "Draw", "Hold the button and draw a line"],
  ["area", "Area", "Draw round an area, then name it"],
  ["rub", "Rub out", "Removes what the pointer goes over"],
];
const INKS: [Ink, string][] = [
  ["graphite", "Graphite"],
  ["white", "White"],
  ["cross", "The colour of your cross (Settings)"],
];
/** A line keeps its shape to so many px; an outline smaller than so many px is none. */
const OFF = 0.6;
const LEAST = 24;
const exact = (p: Pt): Pt => [Math.round(p[0] * 1e5) / 1e5, Math.round(p[1] * 1e5) / 1e5];

/** A text under the pen. */
interface Edit {
  kind: "name" | "note";
  /** Where it is written now, km. */
  show: Pt;
  at: Pt;
  scale: number;
  place?: string;
  line?: Pt[];
  /** The mark it changes. */
  old?: Mark;
  /** The pen was away: it goes away again after. */
  once: boolean;
}

export function pen(host: PenHost): Pen {
  const { layer, rules } = host;
  const box = el("section", "box gui-pen");
  box.hidden = true;
  const head = el("div", "gui-title");
  head.append(tape("Note"));
  const well = el("div", "pen-keys");
  const said = el("p", "pen-said");
  said.setAttribute("role", "status");
  box.append(head, well, said);
  // (a click on the box leaves the text under the pen as it is)
  box.addEventListener("pointerdown", (ev) => ev.preventDefault());
  box.addEventListener("mousedown", (ev) => ev.preventDefault());

  const over = el("div", "pen-over");
  const paper = el("div", "pen-paper");
  paper.hidden = true;
  const field = el("textarea");
  field.spellcheck = false;
  field.rows = 1;
  const hint = el("small");
  paper.append(field, hint);
  over.append(paper);

  let open = false;
  let tool: Tool = "write";
  let ink: Ink = "graphite";
  let map: Surface | null = null;
  let edit: Edit | null = null;
  /** The line under way, km; what is being rubbed out. */
  let line: Pt[] | null = null;
  /** An outline just drawn, until the core has said whether its ground is free. */
  let held: Pt[] | null = null;
  /** Leads an outline round the areas already there. */
  let lead: ReturnType<typeof guide> | null = null;
  let rubbed: Set<number> | null = null;

  const say = (text: string) => {
    said.textContent = text;
    said.hidden = !text;
  };
  const failed = (e: unknown) => {
    if (!open) toggle(true);
    say(e instanceof Error ? e.message.replace(/^Error: /, "") : String(e));
  };
  const redraw = () => map?.redraw();

  // ---- the box ----
  const group = (name: string) => {
    const g = el("div", "pen-group");
    g.setAttribute("role", "group");
    g.setAttribute("aria-label", name);
    well.append(g);
    return g;
  };
  const key = (into: HTMLElement, name: string, title: string, run: () => void) => {
    const b = el("button", "small", name);
    b.type = "button";
    b.title = title;
    b.addEventListener("click", () => b.ariaDisabled !== "true" && run());
    into.append(b);
    return b;
  };
  const toolBox = group("Tool");
  const tools = TOOLS.map(([id, name, title]) => {
    const b = key(toolBox, name, title, () => {
      keep();
      tool = id;
      say("");
      pressed();
      redraw();
    });
    b.dataset.tool = id;
    return [b, id, title] as const;
  });
  const inkBox = group("Ink");
  const inks = INKS.map(([id, name]) => {
    const b = key(inkBox, "", name, () => {
      ink = id;
      pressed();
      field.focus({ preventScroll: true });
      redraw();
    });
    b.dataset.ink = id;
    b.setAttribute("aria-label", name);
    b.append(el("i"));
    return [b, id] as const;
  });
  const last = group("Undo and close");
  key(last, "Undo", "Takes the last step back (Ctrl+Z)", () => undo());
  key(last, "Close", "Esc", () => toggle(false));

  const pressed = () => {
    // (an area is drawn on the big map)
    if (tool === "area" && map?.live) tool = "write";
    for (const [b, id, title] of tools) {
      b.setAttribute("aria-pressed", String(id === tool));
      if (id !== "area") continue;
      b.ariaDisabled = String(map?.live === true);
      b.title = map?.live ? "On the big map (M): draw round an area, then name it" : title;
    }
    for (const [b, id] of inks) {
      b.setAttribute("aria-pressed", String(id === ink));
      (b.firstElementChild as HTMLElement).style.background = inkOf(id);
    }
    paper.dataset.ink = ink;
    field.style.color = inkOf(ink);
    document.documentElement.dataset.pen = open ? tool : "";
  };
  window.addEventListener("settings", pressed);
  const onKey = (ev: KeyboardEvent) => {
    if (!open || edit || !ev.ctrlKey || ev.altKey || ev.shiftKey || ev.key.toLowerCase() !== "z") return;
    ev.preventDefault();
    undo();
  };
  window.addEventListener("keydown", onKey);

  const toggle = (yes: boolean) => {
    if (!yes) keep();
    open = yes;
    // (it always begins by writing: the rubber is never in hand by surprise)
    if (yes) tool = "write";
    box.hidden = !yes;
    [line, rubbed] = [null, null];
    say("");
    pressed();
    host.shown(yes);
    redraw();
  };

  // ---- a text ----
  const start = (e: Omit<Edit, "once">, text: string, of: Ink) => {
    const once = edit?.once ?? !open;
    keep();
    if (!open) toggle(true);
    edit = { ...e, once };
    ink = of;
    say("");
    field.value = text;
    field.maxLength = e.kind === "name" ? rules.name_longest : rules.note_longest;
    field.setAttribute("aria-label", e.kind === "name" ? "Name" : "Note");
    field.style.font = fontOf(e.kind, e.kind === "name" ? 20 : NOTE_PX);
    paper.dataset.kind = e.kind;
    hint.textContent = "Ctrl+Enter keeps it, Esc leaves it";
    paper.hidden = false;
    pressed();
    redraw();
    field.focus({ preventScroll: true });
    field.select();
    host.do({ do: "writing", on: true }).catch(failed);
  };
  const ended = () => {
    const once = edit?.once;
    edit = null;
    paper.hidden = true;
    host.do({ do: "writing", on: false }).catch(failed);
    if (once) toggle(false);
    else redraw();
  };
  /** Keeps the text under the pen; an empty one is no note, and removes the one it changes. */
  const keep = () => {
    const e = edit;
    if (!e) return;
    const text = field.value.replace(/[ \t]+$/gm, "").trim();
    const same = e.old && text === e.old.text && ink === e.old.ink;
    const { kind, at, scale, place } = e;
    const mark = { kind, at: exact(at), scale, text, ink, ...(place ? { place } : {}), ...(e.line ? { line: e.line } : {}) };
    const intent: Intent | null = !text ? (e.old ? { do: "rub", ids: [e.old.id] } : null) : same ? null : e.old ? { do: "rewrite", mark_id: e.old.id, mark } : { do: "write", mark };
    if (intent) host.do(intent).catch(failed);
    ended();
  };
  field.addEventListener("keydown", (ev) => {
    // (no key of the game while the player writes)
    ev.stopPropagation();
    if (ev.key === "Escape") {
      ev.preventDefault();
      ended();
    } else if (ev.key === "Enter" && (ev.ctrlKey || ev.metaKey)) {
      ev.preventDefault();
      keep();
    } else if (ev.key === "Enter" && edit?.kind === "name" && field.value.split("\n").length >= rules.name_lines) ev.preventDefault();
  });
  for (const e of ["pointerdown", "wheel", "contextmenu"]) paper.addEventListener(e, (ev) => ev.stopPropagation());
  const change = (m: Mark, show: Pt = m.at) => {
    const { at, scale, place, line } = m;
    start({ kind: m.kind === "name" ? "name" : "note", show, at, scale, place, line: line?.length ? line : undefined, old: m }, m.text ?? "", m.ink);
  };
  const scaleNow = () => 1000 / (map?.sheet()?.perKm ?? 1000);
  const name = (p: Named, show: Pt) => start({ kind: "name", show, at: p.at, scale: scaleNow(), place: p.key }, "", "graphite");

  const undo = () => {
    if (edit) return;
    host
      .do({ do: "unwrite" })
      .then((done) => say(done === true ? "" : "Nothing to undo"))
      .catch(failed);
  };
  const rub = (ids: number[]) => host.do({ do: "rub", ids });

  /** The points drawn so far, px. */
  const inPx = (s: Sheet, l: Pt[]) => l.map((q) => s.at(...q));
  return {
    box,
    over,
    isOpen: () => open,
    toggle: () => toggle(!open),
    back() {
      if (edit) ended();
      else if (open) toggle(false);
      else return false;
      return true;
    },
    undo,
    on(s) {
      if (map === s) return;
      if (map) keep();
      map = s;
      [line, rubbed] = [null, null];
      pressed();
    },
    down(x, y) {
      if (!open || !map) return false;
      if (tool === "draw" || tool === "area") {
        keep();
        say("");
        // (areas never overlap: over one that is there, the pen slides along its edge)
        lead = tool === "area" ? guide(layer.areas()) : null;
        line = lead ? lead(map.km(x, y)) : [map.km(x, y)];
        return true;
      }
      if (tool === "rub") {
        rubbed = new Set();
        this.move(x, y);
        return true;
      }
      return false;
    },
    move(x, y) {
      const s = map?.sheet();
      if (!map || !s) return;
      if (rubbed) {
        const m = layer.hit(x, y)?.mark;
        if (!m || rubbed.has(m.id)) return;
        rubbed.add(m.id);
        redraw();
      } else if (line) {
        const next = lead ? lead(map.km(x, y)) : [map.km(x, y)];
        const near = (p: Pt) => {
          const [a, b] = [s.at(...(line as Pt[])[(line as Pt[]).length - 1]), s.at(...p)];
          return Math.hypot(a[0] - b[0], a[1] - b[1]) < 1.5;
        };
        const more = next.filter((p, i) => (i === next.length - 1 ? !near(p) : true));
        if (!more.length) return;
        line.push(...more);
        redraw();
      }
    },
    up() {
      const s = map?.sheet();
      const [l, r] = [line, rubbed];
      [line, rubbed] = [null, null];
      if (r?.size) rub([...r]).catch(failed);
      if (!l || !s || !map) return redraw();
      const p = inPx(s, l);
      const of = (k: 0 | 1) => Math.max(...p.map((q) => q[k])) - Math.min(...p.map((q) => q[k]));
      const [w, h] = [of(0), of(1)];
      // (kept as points of the ground, as few as its shape needs)
      let off = OFF;
      let few = thinned(p, off);
      while (few.length > rules.line_points) few = thinned(p, (off *= 1.6));
      const kept = few.map((q) => exact((map as Surface).km(...q)));
      if (tool === "area") {
        if (w < LEAST || h < LEAST || kept.length < 3) return redraw();
        const at = heartOf(kept);
        const scale = scaleNow();
        const on = map;
        held = kept;
        host
          .do({ do: "area", line: kept })
          .then((taken) => {
            held = null;
            if (!open || map !== on) return;
            if (typeof taken === "string") say(`It runs over "${taken}": areas cannot overlap`);
            else start({ kind: "name", show: at, at, scale, line: kept }, "", ink);
          })
          .catch((e) => {
            held = null;
            failed(e);
          })
          .finally(redraw);
      } else if (w + h > 4 && kept.length > 1) {
        host.do({ do: "write", mark: { kind: "drawing", at: kept[0], line: kept, scale: scaleNow(), ink } }).catch(failed);
      }
      redraw();
    },
    click(x, y) {
      if (!open || !map) return false;
      // (a click beside the text keeps it)
      if (edit) return keep(), true;
      if (tool !== "write") return true;
      const m = layer.hit(x, y, 0)?.mark;
      const q = map.km(x, y);
      if (m && m.kind !== "drawing") change(m, m.line?.length || m.place ? q : m.at);
      else start({ kind: "note", show: q, at: q, scale: scaleNow() }, "", ink);
      return true;
    },
    rows(x, y) {
      const s = map?.sheet();
      if (!s || !map) return [];
      const here = map.km(x, y);
      const hit = layer.hit(x, y);
      const out: MenuRow[] = [];
      const both = (m: Mark) => {
        const what = { name: "the name", note: "the note", drawing: "the drawing" }[m.kind];
        if (m.kind !== "drawing") out.push({ id: "Edit", name: m.kind === "name" ? "Rename" : "Edit the note", more: m.kind === "name" ? (m.text ?? "").replace(/\n/g, " ") : "", run: async () => change(m, here) });
        out.push({ id: "Remove", name: `Remove ${what}`, run: () => rub([m.id]) });
      };
      if (hit?.mark) both(hit.mark);
      const p = hit?.place ?? layer.placeAt(s, ...here);
      if (!p || hit?.mark?.place === p.key) return out;
      const own = layer.nameOf(p.key);
      if (own) both(own);
      else out.push({ id: "Name", name: "Name it", more: layer.row(p)?.label, run: async () => name(p, here) });
      return out;
    },
    areas: () => open && (tool === "area" || !!edit?.line),
    but: () => new Set([...(rubbed ?? []), ...(edit?.old ? [edit.old.id] : [])]),
    draw() {
      const s = map?.sheet();
      if (!s) return;
      const under = line ?? held ?? edit?.line;
      if (under && under.length > 1) {
        const { g } = s;
        const area = tool === "area" || !!edit?.line;
        g.save();
        g.lineCap = g.lineJoin = "round";
        for (const [wide, c, a] of [[area ? 3 : 4.4, ink === "white" ? "#2f2c27" : "#f3f1e4", 0.45], [area ? 1.3 : 2.4, inkOf(ink), 1]] as const) {
          g.lineWidth = wide;
          g.strokeStyle = s.shade(c);
          g.globalAlpha = a;
          stroke(g, inPx(s, under), !line && area);
        }
        g.restore();
      }
      if (!edit) return;
      const [x, y] = s.at(...edit.show);
      const [w, h] = [paper.offsetWidth, paper.offsetHeight];
      const inside = (v: number, most: number) => Math.min(Math.max(4, v), Math.max(4, most - 4));
      paper.style.transform = `translate(${inside(x - w / 2, s.width - w)}px, ${inside(y - field.offsetHeight / 2, s.height - h)}px)`;
    },
    dispose() {
      window.removeEventListener("settings", pressed);
      window.removeEventListener("keydown", onKey);
      delete document.documentElement.dataset.pen;
    },
  };
}
