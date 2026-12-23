// What the sandbox's maps share about the places of the land index: how each kind is drawn and
// named, and the rules that chose it.

export interface KindStyle {
  kind: string;
  name: string;
  colour: number;
  shape: "triangle" | "diamond" | "square" | "dot" | "ring" | "cross" | "line";
  /** Drawn from the start. */
  on: boolean;
  /** Also draws the place's line, thin (a cave's underground river). */
  track?: boolean;
}

export const KINDS: KindStyle[] = [
  { kind: "summit", name: "Summits", colour: 0x5a3416, shape: "triangle", on: true },
  { kind: "col", name: "Cols", colour: 0xc8642a, shape: "diamond", on: false },
  { kind: "ridge", name: "Ridges", colour: 0x4a3f36, shape: "line", on: true },
  { kind: "crag", name: "Crags", colour: 0xc0182a, shape: "square", on: true },
  { kind: "way", name: "Climbing ways", colour: 0xe0506a, shape: "dot", on: false },
  { kind: "fall", name: "Falls", colour: 0x1f5fbf, shape: "dot", on: true },
  { kind: "rapid", name: "Rapids", colour: 0x139a9a, shape: "line", on: false },
  { kind: "portage", name: "Portages", colour: 0x0b5050, shape: "line", on: false },
  { kind: "lake", name: "Lakes", colour: 0x2f7fc8, shape: "ring", on: false },
  { kind: "island", name: "Lake islands", colour: 0x3a8a3a, shape: "dot", on: false },
  { kind: "low point", name: "Lowest point", colour: 0x111111, shape: "cross", on: true },
  { kind: "cave", name: "Caves", colour: 0x3b2a4a, shape: "dot", on: false, track: true },
  { kind: "spring", name: "Karst springs", colour: 0x00a0d0, shape: "diamond", on: false },
  { kind: "cave network", name: "Cave networks", colour: 0x3b2a4a, shape: "ring", on: false },
  { kind: "lava tube", name: "Lava tubes", colour: 0xb03a00, shape: "line", on: false },
  { kind: "shelter", name: "Rock shelters", colour: 0xa86a2a, shape: "square", on: false },
  { kind: "gorge", name: "Gorges", colour: 0x6b4a2b, shape: "line", on: false },
  { kind: "canyon", name: "Canyons", colour: 0xd0262e, shape: "line", on: false },
  { kind: "glacier", name: "Glaciers", colour: 0x4fb3d9, shape: "ring", on: false },
  { kind: "geothermal", name: "Geothermal spots", colour: 0xe08a00, shape: "diamond", on: false, track: true },
  { kind: "lore", name: "Lost teams (sites, routes)", colour: 0xd0108a, shape: "dot", on: false, track: true },
  { kind: "remains", name: "Single remains", colour: 0x303030, shape: "square", on: false },
  { kind: "landing", name: "Landing spot", colour: 0xd8a000, shape: "cross", on: false },
  { kind: "empty region", name: "Empty regions", colour: 0x606060, shape: "ring", on: false },
  { kind: "animal trail", name: "Animal trails (hidden in play)", colour: 0x9a5a2a, shape: "line", on: false },
  { kind: "beaver dam", name: "Beaver dams", colour: 0x7a4e2c, shape: "dot", on: false },
  { kind: "crystal", name: "Crystals", colour: 0x2a9db0, shape: "diamond", on: false },
  { kind: "fossil", name: "Fossils", colour: 0x8a6d3b, shape: "square", on: false },
  { kind: "fossil reveal zone", name: "Fossils revealed by events", colour: 0xb08a50, shape: "ring", on: false },
  { kind: "inselberg", name: "Inselbergs (special)", colour: 0xa0522d, shape: "triangle", on: false },
  { kind: "doline far from limestone", name: "Dolines far from limestone (special)", colour: 0x5c4033, shape: "ring", on: false },
  { kind: "island in a lake", name: "Islands in a lake (special)", colour: 0x2e8b57, shape: "dot", on: false },
  { kind: "frost hollow", name: "Frost hollows (summer snow) (special)", colour: 0x7fb2d9, shape: "ring", on: false },
  { kind: "natural arch", name: "Natural arches (special)", colour: 0x8b0000, shape: "diamond", on: false },
  { kind: "waterfall into a hole", name: "Waterfalls into a hole (special)", colour: 0x1e3a8a, shape: "diamond", on: false },
  { kind: "natural bridge", name: "Natural bridges (special)", colour: 0x4b4b4b, shape: "square", on: false },
  { kind: "erratic", name: "Erratics (special)", colour: 0x6a5acd, shape: "square", on: false },
  { kind: "lake with two outlets", name: "Lakes with two outlets (special)", colour: 0x0077be, shape: "ring", on: false },
  { kind: "rock pillar or sea stack", name: "Rock pillars and sea stacks (special)", colour: 0x222222, shape: "triangle", on: false },
  { kind: "open fissure", name: "Open fissures (special)", colour: 0x000000, shape: "cross", on: false },
  { kind: "oldest tree", name: "Oldest trees (special)", colour: 0x1f6b1f, shape: "dot", on: false },
];

/** Marker radius, screen pixels. */
export const MARK = 5;

/** Where the rules of each kind of place are: the file of data/game/sites and its section. */
const RULES: Record<string, [string, string]> = {
  summit: ["land_index", "summit"],
  col: ["land_index", "col"],
  ridge: ["land_index", "ridge"],
  crag: ["land_index", "wall"],
  way: ["land_index", "wall"],
  fall: ["land_index", "fall"],
  rapid: ["land_index", "rapid"],
  portage: ["land_index", "rapid"],
  lake: ["land_index", "lake"],
  island: ["land_index", "lake"],
  "low point": ["land_index", "records"],
  cave: ["land_index", "cave"],
  spring: ["land_index", "cave"],
  "cave network": ["land_index", "cave"],
  "lava tube": ["land_index", "cave"],
  shelter: ["land_index", "cave"],
  gorge: ["land_index", "canyon"],
  canyon: ["land_index", "canyon"],
  glacier: ["land_index", "glacier"],
  geothermal: ["land_index", "geothermal"],
  lore: ["traces", ""],
  remains: ["traces", ""],
  landing: ["traces", ""],
  "empty region": ["traces", ""],
  "animal trail": ["trails", ""],
  "beaver dam": ["beavers", ""],
  crystal: ["finds", ""],
  fossil: ["finds", ""],
  "fossil reveal zone": ["finds", ""],
  "inselberg": ["specials", ""],
  "doline far from limestone": ["specials", ""],
  "island in a lake": ["specials", ""],
  "frost hollow": ["specials", ""],
  "natural arch": ["specials", ""],
  "waterfall into a hole": ["specials", ""],
  "natural bridge": ["specials", ""],
  "erratic": ["specials", ""],
  "lake with two outlets": ["specials", ""],
  "rock pillar or sea stack": ["specials", ""],
  "open fissure": ["specials", ""],
  "oldest tree": ["specials", ""],
};

export const el = <K extends keyof HTMLElementTagNameMap>(tag: K, cls?: string, text?: string) => {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text !== undefined) e.textContent = text;
  return e;
};

export const fmt = (v: number) => (Math.abs(v) >= 100 ? v.toFixed(0) : String(Math.round(v * 100) / 100));

/** The rules that chose a kind of place: the data section's description and its values. */
export function rulesBox(kind: string, rules?: Record<string, Record<string, unknown>>): HTMLElement {
  const box = el("details", "rules");
  box.open = true;
  const [file, section] = RULES[kind] ?? ["", ""];
  const data = rules?.[file];
  const sec = (section ? data?.[section] : data) as Record<string, unknown> | undefined;
  box.append(el("summary", undefined, `Rules that chose it (data/game/sites/${file}.json${section ? `, ${section}` : ""})`));
  if (!sec) {
    box.append(el("p", "count", "No rules found for this kind."));
    return box;
  }
  if (typeof sec._about === "string") box.append(el("p", undefined, sec._about));
  const vals = Object.entries(sec).filter(([k]) => !k.startsWith("_"));
  box.append(el("pre", undefined, vals.map(([k, v]) => `${k}: ${JSON.stringify(v)}`).join("\n")));
  return box;
}
