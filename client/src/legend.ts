// The Legend of the map (design, Map view: a real cartographic legend, only what is in view and
// known; the local ground first, under "This region"). Only symbols and colours (user, 31 Dec):
// the colours are read off the map where that ground, water or plant shows best, so they are always
// those of that day.
import type { GroundCells, LegendRow } from "./api";
import { CLIFF_FROM } from "./debug";
import { cliffMark, coverMarks, groundMarks, HIGH, picture, placeMark, plantMark, streamMark, WIDE } from "./pictures";
import { el } from "./places";
import { signIcon } from "./signs";
import type { SkyMap } from "./skymap";

/** Side of the piece of the map the colours are read off, m. */
const PIECE = 24;
/** A cell counts as its plants from this cover on, else as its ground. */
const COVERED = 38;
/** What covers less than this share of the view is left out. */
const LEAST = 0.002;

export interface LegendHost {
  sky(): SkyMap | null;
  /** The view, km from the map's corner. */
  view(): { x: number; y: number; width: number; height: number };
  /** Whether the explorer knows a cell well enough (always, on the whole map). */
  knows(k: number): boolean;
  /** The signs in view, by name (signs.ts); whether a place of a kind the map draws itself is in a
   * part of the map, km from its corner. */
  signs(): Set<string>;
  /** Whether an animal trail is in view. */
  trails(): boolean;
  place(kind: string, x: number, y: number, wide: number, high: number): boolean;
}

interface Colours {
  most: string;
  middle: string;
  dark: string;
  blue: string;
}
interface Named {
  id: string;
  name: string;
}

export function legend(cells: GroundCells, km: number, plants: Uint8Array, rows: LegendRow[], names: { grounds: Named[]; covers: Named[] }, host: LegendHost): { box: HTMLElement; refresh(): void } {
  const box = el("div", "well legend");
  const { n } = cells;
  const size = km / n;
  const mid = (k: number): [number, number] => [((k % n) + 0.5) * size, (Math.floor(k / n) + 0.5) * size];
  // what a cell is on the map: water, cliff, plants, or bare ground
  const kind = (k: number): string => (cells.water[k] ? `w${cells.water[k]}` : cells.cliffs[k] >= CLIFF_FROM ? "cliff" : cells.cover[k] >= COVERED && cells.veg[k] ? `v${cells.veg[k]}` : `g${cells.ground[k]}`);

  /** The colours of the map round a point: the one there is most of, that of its middle, the
   * darkest and the bluest. */
  const colours = (x: number, y: number): Colours | null => {
    const sky = host.sky();
    if (!sky) return null;
    const { data } = sky.excerpt(x, y, 1000, PIECE, PIECE);
    const css = (c: number[]) => `rgb(${c.map(Math.round).join()})`;
    const at = (q: number) => [data[q], data[q + 1], data[q + 2]];
    const many = new Map<number, number[]>();
    let [dark, blue] = [[255, 255, 255], at(0)];
    for (let q = 0; q < data.length; q += 4) {
      const c = at(q);
      const key = ((c[0] >> 3) << 10) | ((c[1] >> 3) << 5) | (c[2] >> 3);
      const m = many.get(key) ?? [0, 0, 0, 0];
      many.set(key, [m[0] + 1, m[1] + c[0], m[2] + c[1], m[3] + c[2]]);
      if (c[0] + c[1] + c[2] < dark[0] + dark[1] + dark[2]) dark = c;
      if (c[2] - c[0] > blue[2] - blue[0]) blue = c;
    }
    const [n, ...sum] = [...many.values()].sort((a, b) => b[0] - a[0])[0];
    return { most: css(sum.map((v) => v / n)), middle: css(at((PIECE * PIECE + PIECE) * 2)), dark: css(dark), blue: css(blue) };
  };
  const ground = (x: number, y: number, marks: (c: Colours) => string): SVGSVGElement | null => {
    const c = colours(x, y);
    return c && picture(c.most, marks(c));
  };
  const line = (r: LegendRow): SVGSVGElement => {
    const dotted = r.value === "trail" ? ' stroke-linecap="round" stroke-dasharray="0.1 4.6"' : "";
    return picture(null, `<path d="M0 17C12 6 20 22 30 12S42 9 ${WIDE} 11" fill="none" stroke="${r.colour ?? ""}" stroke-width="${r.width ?? 1}"${dotted}/>`);
  };

  const refresh = () => {
    const v = host.view();
    const at = (c: number) => Math.min(n - 1, Math.max(0, Math.floor(c / size)));
    const [a, b, c, d] = [at(v.x), at(v.x + v.width), at(v.y), at(v.y + v.height)];
    const [cx, cy] = [v.x + v.width / 2, v.y + v.height / 2];
    // for each kind: how much of the view it is, and the cell most surrounded by its like
    const found = new Map<string, { count: number; like: number; far: number; k: number }>();
    let all = 0;
    const note = (what: string, k: number, like: number) => {
      const [x, y] = mid(k);
      const far = Math.hypot(x - cx, y - cy);
      const f = found.get(what);
      if (!f) found.set(what, { count: 1, like, far, k });
      else {
        f.count++;
        if (like > f.like || (like === f.like && far < f.far)) [f.like, f.far, f.k] = [like, far, k];
      }
    };
    for (let j = c; j <= d; j++) {
      for (let i = a; i <= b; i++) {
        const k = j * n + i;
        if (!host.knows(k)) continue;
        all++;
        const own = kind(k);
        let like = 0;
        for (const [p, q] of [[-1, 0], [1, 0], [0, -1], [0, 1], [-1, -1], [1, 1], [-1, 1], [1, -1]]) {
          const [x, y] = [i + p, j + q];
          if (x >= 0 && y >= 0 && x < n && y < n && kind(y * n + x) === own) like++;
        }
        note(own, k, like);
      }
    }
    const row = (name: string, picture: Element | null) => {
      if (!picture) return null;
      const r = el("div", "legend-row");
      r.append(picture, el("span", undefined, name));
      return r;
    };
    const seen = (what: string) => {
      const f = found.get(what);
      return f && f.count >= LEAST * all ? f : null;
    };
    const local = [...names.covers.map((o, i) => ({ ...o, what: `v${i}`, marks: coverMarks(o.id) })), ...names.grounds.map((o, i) => ({ ...o, what: `g${i}`, marks: groundMarks(o.id) }))]
      .flatMap((o) => {
        const f = seen(o.what);
        return f ? [{ ...o, f }] : [];
      })
      .sort((p, q) => q.f.count - p.f.count)
      .map(({ name, f, marks }) => row(name, ground(...mid(f.k), () => marks)));
    // the nearest plant of each form to the middle of the view
    const near = new Map<number, { far: number; x: number; y: number; form: number }>();
    const view = new DataView(plants.buffer, plants.byteOffset, plants.byteLength);
    for (let i = 0; i + 8 <= plants.length; i += 8) {
      const [x, y] = [(view.getUint16(i, true) / 65535) * km, (view.getUint16(i + 2, true) / 65535) * km];
      if (x < v.x || y < v.y || x > v.x + v.width || y > v.y + v.height || !host.knows(at(y) * n + at(x))) continue;
      const far = Math.hypot(x - cx, y - cy);
      const o = near.get(plants[i + 6]);
      if (!o || far < o.far) near.set(plants[i + 6], { far, x, y, form: plants[i + 6] });
    }
    const marks = new Map<string, (Element | null)[]>();
    for (const r of rows) {
      const codes = String(r.value ?? "").split(";").map(Number);
      let shown: Element | null = null;
      if (r.finds === "line") shown = (r.value === "trail" ? host.trails() : all) ? line(r) : null;
      else if (r.finds === "plant") {
        const o = codes.flatMap((f) => near.get(f) ?? []).sort((p, q) => p.far - q.far)[0];
        shown = o ? ground(o.x, o.y, (c) => plantMark(o.form, c.middle)) : null;
      } else if (r.finds === "sign") shown = host.signs().has(String(r.value)) ? signIcon(String(r.value)) : null;
      else if (r.finds === "mark") {
        const marks = placeMark(String(r.value));
        shown = marks && host.place(String(r.value), v.x, v.y, v.width, v.height) ? picture(null, marks) : null;
      } else {
        const f = r.finds === "cliff" ? found.get("cliff") : codes.flatMap((w) => found.get(`w${w}`) ?? []).sort((p, q) => q.like - p.like)[0];
        const marks = (c: Colours) => (r.finds === "cliff" ? cliffMark(c.dark) : r.id === "river" || r.id === "seasonal" ? streamMark(c.blue, r.id === "seasonal") : `<path d="M0 0H${WIDE}V${HIGH}H0Z" fill="${c.most}"/>`);
        shown = f ? ground(...mid(f.k), marks) : null;
      }
      const made = row(r.name, shown);
      if (made) marks.set(r.section, [...(marks.get(r.section) ?? []), made]);
    }
    const part = (title: string, list: (Element | null)[]) => {
      const shown = list.filter((e) => e !== null);
      return shown.length ? [el("h4", undefined, title), ...shown] : [];
    };
    box.replaceChildren(...part("This region", local), ...[...marks].flatMap(([title, list]) => part(title, list)));
    if (!box.childElementCount) box.append(el("span", "count", "Nothing known in view"));
  };
  return { box, refresh };
}
