// The Legend of the map (design, Map view: a real cartographic legend, only what is in view and
// known; the local ground first, under "This region"). Each sample is a piece of the map itself,
// taken where that ground, water or plant shows best, so it always looks as the map does that day.
import type { GroundCells, LegendRow } from "./api";
import { CLIFF_FROM } from "./debug";
import { el } from "./places";
import { signIcon } from "./signs";
import type { SkyMap } from "./skymap";

/** Size of a sample, css pixels, at 1 m a pixel. */
const [WIDE, HIGH] = [46, 26];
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
  /** The signs in view, by name (signs.ts); a place of a kind the map draws itself, in a part of
   * the map, km from its corner; that corner. */
  signs(): Set<string>;
  place(kind: string, x: number, y: number, wide: number, high: number): { x: number; y: number } | undefined;
  corner: [number, number];
}

export function legend(cells: GroundCells, km: number, plants: Uint8Array, rows: LegendRow[], names: { grounds: string[]; covers: string[] }, host: LegendHost): { box: HTMLElement; refresh(): void } {
  const box = el("div", "well legend");
  const { n } = cells;
  const size = km / n;
  const mid = (k: number): [number, number] => [((k % n) + 0.5) * size, (Math.floor(k / n) + 0.5) * size];
  // what a cell is on the map: water, cliff, plants, or bare ground
  const kind = (k: number): string => (cells.water[k] ? `w${cells.water[k]}` : cells.cliffs[k] >= CLIFF_FROM ? "cliff" : cells.cover[k] >= COVERED && cells.veg[k] ? `v${cells.veg[k]}` : `g${cells.ground[k]}`);

  const sample = (x: number, y: number): HTMLCanvasElement | null => {
    const sky = host.sky();
    if (!sky) return null;
    const dpr = Math.max(1, Math.round(window.devicePixelRatio));
    const c = el("canvas");
    [c.width, c.height] = [WIDE * dpr, HIGH * dpr];
    c.getContext("2d")?.putImageData(sky.excerpt(x, y, 1000 * dpr, c.width, c.height), 0, 0);
    return c;
  };
  const line = (r: LegendRow): SVGSVGElement => {
    const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
    s.setAttribute("viewBox", `0 0 ${WIDE} ${HIGH}`);
    s.innerHTML = `<path d="M0 17C12 6 20 22 30 12S42 9 46 11" fill="none" stroke="${r.colour ?? ""}" stroke-width="${r.width ?? 1}"/>`;
    return s;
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
    const region = [...names.covers.entries()].map(([i, name]) => ["v", i, name] as const);
    const local = [...region, ...[...names.grounds.entries()].map(([i, name]) => ["g", i, name] as const)]
      .flatMap(([t, i, name]) => {
        const f = seen(`${t}${i}`);
        return f ? [{ name, f }] : [];
      })
      .sort((p, q) => q.f.count - p.f.count)
      .map(({ name, f }) => row(name, sample(...mid(f.k))));
    // the nearest plant of each form to the middle of the view
    const near = new Map<number, { far: number; x: number; y: number }>();
    const view = new DataView(plants.buffer, plants.byteOffset, plants.byteLength);
    for (let i = 0; i + 8 <= plants.length; i += 8) {
      const [x, y] = [(view.getUint16(i, true) / 65535) * km, (view.getUint16(i + 2, true) / 65535) * km];
      if (x < v.x || y < v.y || x > v.x + v.width || y > v.y + v.height || !host.knows(at(y) * n + at(x))) continue;
      const far = Math.hypot(x - cx, y - cy);
      const o = near.get(plants[i + 6]);
      if (!o || far < o.far) near.set(plants[i + 6], { far, x, y });
    }
    const marks = new Map<string, (Element | null)[]>();
    for (const r of rows) {
      const codes = String(r.value ?? "").split(";").map(Number);
      let picture: Element | null = null;
      if (r.finds === "line") picture = all ? line(r) : null;
      else if (r.finds === "plant") {
        const o = codes.flatMap((f) => near.get(f) ?? []).sort((p, q) => p.far - q.far)[0];
        picture = o ? sample(o.x, o.y) : null;
      } else if (r.finds === "sign") picture = host.signs().has(String(r.value)) ? signIcon(String(r.value)) : null;
      else if (r.finds === "mark") {
        const p = host.place(String(r.value), v.x, v.y, v.width, v.height);
        picture = p ? sample(p.x - host.corner[0], p.y - host.corner[1]) : null;
      } else {
        const f = r.finds === "cliff" ? found.get("cliff") : codes.flatMap((w) => found.get(`w${w}`) ?? []).sort((p, q) => q.like - p.like)[0];
        picture = f ? sample(...mid(f.k)) : null;
      }
      const made = row(r.name, picture);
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
