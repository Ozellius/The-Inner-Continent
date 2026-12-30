// The debug layer of the test map (GM6a; user, 23 and 24 Dec): what lies under the pointer, with
// its IDs, its values and its row of game data; the texts that go with a place or a ground, each
// with a button that copies its ID (NA11); and how long the frames take.
import { api, type LegendRow } from "./api";
import { plain, rich } from "./keywords";
import { el, fmt } from "./places";

export type Row = Record<string, unknown>;
export interface TextRow {
  id: string;
  text: string;
  kind: string;
  target: string;
  skill?: string;
  clarity?: string;
}
/** From this share of a cell drawn as a cliff (of 255), the Legend counts it as one, and so does
 * the readout. */
export const CLIFF_FROM = 64;
/** The tables the cells of the map point into, and the Look texts. */
export interface DebugData {
  ground_types: Row[];
  vegetation_types: Row[];
  forest_stands: Row[];
  shrub_stands: Row[];
  texts: TextRow[];
}
/** The waters and cliffs of the map (data/source/map/legend.csv), and the cells drawn as cliffs. */
export interface Drawn {
  legend: LegendRow[];
  cliffs: Uint8Array | null;
}
/** What the core says of a cell (core/src/testmap.rs, cell). */
export type Cell = Record<string, unknown> & { cell: [number, number] };

/** Cells a km. */
const PER_KM = 50;
/** The pointer rests so long on a cell before the core is asked, ms. */
const REST = 60;
/** Cells kept once read. */
const KEPT = 4000;

const cells = new Map<string, Promise<Cell>>();
/** A cell of the map, asked once. */
export function cellAt(x: number, y: number): Promise<Cell> {
  const at = (v: number) => (Math.floor(v * PER_KM + 1e-6) + 0.5) / PER_KM;
  const key = `${at(x)} ${at(y)}`;
  let c = cells.get(key);
  if (!c) {
    const g = api();
    if (!g) return Promise.reject(new Error("no game window"));
    if (cells.size > KEPT) cells.clear();
    c = g.testCell(at(x), at(y)) as Promise<Cell>;
    cells.set(key, c);
    c.catch(() => cells.delete(key));
  }
  return c;
}

/** The rows of game data a cell points to: the table, then its row. */
export function rowsOf(c: Cell, d: DebugData & Drawn): [string, Row][] {
  const out: [string, Row][] = [];
  const add = (table: string, row: Row | undefined) => row && row.id !== "none" && out.push([table, row]);
  add("ground_types", d.ground_types[Number(c.ground_code)]);
  add("vegetation_types", d.vegetation_types[Number(c.plants_code)]);
  add("forest_stands", d.forest_stands[Number(c.stand ?? 0)]);
  add("shrub_stands", d.shrub_stands[Number(c.shrubs ?? 0)]);
  const codes = (r: LegendRow) => String(r.value ?? "").split(";").map(Number);
  const water = d.legend.find((r) => r.finds === "water" && codes(r).includes(Number(c.water)));
  if (c.water) add("legend", water && { ...water });
  const n = Math.sqrt(d.cliffs?.length ?? 0);
  if ((d.cliffs?.[c.cell[1] * n + c.cell[0]] ?? 0) >= CLIFF_FROM) {
    const cliff = d.legend.find((r) => r.finds === "cliff");
    add("legend", cliff && { ...cliff });
  }
  return out;
}
/** The Look texts whose target bears one of these names ("Glacier, crevasses" goes with "glacier"). */
export function textsOf(names: string[], d: DebugData): TextRow[] {
  const want = new Set(names.map((n) => n.toLowerCase()));
  return d.texts.filter((t) => want.has(t.target.split(",")[0].toLowerCase()));
}

const value = (v: unknown): string => (typeof v === "number" ? fmt(v) : Array.isArray(v) ? v.join(", ") : String(v));
/** A row of data as one line. */
const line = (r: Row) =>
  Object.entries(r)
    .filter(([k]) => k !== "id" && k !== "name")
    .map(([k, v]) => `${k.replace(/_/g, " ")} ${value(v)}`)
    .join(" · ");

/** The rows of data, for the card. */
export function rowsBox(rows: [string, Row][]): HTMLElement {
  const box = el("div", "debug-rows");
  for (const [table, r] of rows) {
    const b = el("div");
    b.append(el("span", "debug-id", `${table} / ${String(r.id)}`), el("div", undefined, String(r.name ?? "")), el("div", "count", line(r)));
    box.append(b);
  }
  if (!rows.length) box.append(el("span", "count", "none"));
  return box;
}
/** The texts, each with a button that copies its ID, a tab and the text (NA11a). */
export function textsBox(texts: TextRow[]): HTMLElement {
  const box = el("div", "debug-rows");
  for (const t of texts) {
    const b = el("div");
    const copy = el("button", "small", t.id);
    copy.type = "button";
    copy.title = "Copy the ID and the text";
    copy.addEventListener("click", () => {
      void navigator.clipboard.writeText(`${t.id}\t${plain(t.text)}`).then(
        () => (copy.textContent = "Copied"),
        () => (copy.textContent = "Could not copy"),
      );
      window.setTimeout(() => (copy.textContent = t.id), 1500);
    });
    const said = el("div");
    said.append(rich(t.text));
    b.append(copy, el("span", "count", ` ${[t.kind, t.clarity].filter(Boolean).join(", ")}`), said);
    box.append(b);
  }
  if (!texts.length) box.append(el("span", "count", "none of this name yet"));
  return box;
}

export interface Hover {
  readonly box: HTMLElement;
  /** The pointer at (sx, sy) on the map's box, over a point; `lines` say what else is there. */
  at(sx: number, sy: number, x: number, y: number, lines: string[]): void;
  hide(): void;
  on: boolean;
}

/** The readout beside the pointer. */
export function hover(data: () => (DebugData & Drawn) | null): Hover {
  const box = el("div", "well debug-hover");
  box.hidden = true;
  let asked = 0;
  let wait = 0;
  let shown = "";
  const head = el("div");
  const body = el("div");
  box.append(head, body);
  const place = (sx: number, sy: number) => {
    const p = box.parentElement;
    if (!p) return;
    const [w, h] = [box.offsetWidth, box.offsetHeight];
    box.style.left = `${sx + 18 + w > p.clientWidth ? Math.max(0, sx - 14 - w) : sx + 18}px`;
    box.style.top = `${Math.max(0, Math.min(sy + 14, p.clientHeight - h))}px`;
  };
  const h: Hover = {
    box,
    on: false,
    at(sx, sy, x, y, lines) {
      if (!h.on) return;
      box.hidden = false;
      head.replaceChildren(...lines.map((l) => el("div", undefined, l)));
      place(sx, sy);
      const key = `${Math.floor(x * PER_KM)} ${Math.floor(y * PER_KM)}`;
      if (key === shown) return;
      shown = key;
      const n = ++asked;
      window.clearTimeout(wait);
      wait = window.setTimeout(() => {
        void cellAt(x, y).then(
          (c) => {
            const d = data();
            if (n !== asked || !d) return;
            const top = el("div", undefined, `cell ${c.cell.join(", ")} · ${value(c.height_m)} m · slope ${value(c.slope_deg)}°`);
            const rest = Object.entries(c).filter(([k, v]) => !["cell", "height_m", "slope_deg", "ground", "plants", "ground_code", "plants_code", "stand", "shrubs"].includes(k) && v);
            const rows = rowsOf(c, d).map(([t, r]) => {
              const e = el("div");
              e.append(el("span", "debug-id", `${t} / ${String(r.id)}`), el("div", "count", line(r)));
              return e;
            });
            body.replaceChildren(top, ...(rest.length ? [el("div", "count", rest.map(([k, v]) => `${k.replace(/_/g, " ")} ${value(v)}`).join(" · "))] : []), ...rows);
            place(sx, sy);
          },
          () => n === asked && body.replaceChildren(el("div", "count", "this cell could not be read")),
        );
      }, REST);
    },
    hide() {
      box.hidden = true;
      shown = "";
      asked++;
      window.clearTimeout(wait);
    },
  };
  return h;
}

/** Writes the mean and the longest time between two frames of the last second. */
export function frameTimes(into: HTMLElement): () => void {
  let [frame, last, from, count, worst] = [0, 0, 0, 0, 0];
  const tick = (t: number) => {
    frame = requestAnimationFrame(tick);
    // (nothing to say of a tab that is not shown, nor of the first frame once it is again)
    if (!into.offsetParent || !last) {
      [last, from, count, worst] = [into.offsetParent ? t : 0, t, 0, 0];
      return;
    }
    count++;
    worst = Math.max(worst, t - last);
    last = t;
    if (t - from < 1000) return;
    into.textContent = `${((t - from) / count).toFixed(1)} ms, longest ${Math.round(worst)}`;
    [from, count, worst] = [t, 0, 0];
  };
  frame = requestAnimationFrame(tick);
  return () => cancelAnimationFrame(frame);
}
