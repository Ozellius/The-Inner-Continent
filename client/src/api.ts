// What the shell offers the page (shell/src/preload.ts). Absent when the page runs outside the
// shell (vite dev): the sandbox then says so.
import type { DebugData } from "./debug";

/** Whether a world's big paper map is drawn (`sandbox:paperState`). */
export interface PaperState {
  ready: boolean;
  baked: boolean;
  km: number;
  drawing?: boolean;
}

/** The big paper map: the whole world at 20 m a pixel, in one sheet or several side by side
 * (sheet positions in pixels). */
export type Altitude = [x: number, y: number, turn: number, alt: number, from: number];

export interface Paper {
  km: number;
  px: number;
  /** WebP pictures. */
  sheets: { x: number; y: number; image: Uint8Array<ArrayBuffer> }[];
  /** The altitudes written on the contours: middle (map pixels), turn (degrees), metres, zoom it
   * appears from, contour (0 brown, 1 grey, 2 blue), colour of the ground; the farthest zooms first. */
  numbers: [number, number, number, number, number, number, string][];
}

export interface WorldInfo {
  code: string;
  label: string;
  /** Map side, km. */
  km: number;
  /** Made in the Map generation tab (can be deleted there). */
  made?: boolean;
}

/** One place of the land index (core/src/sites, Place). */
export interface Place {
  id: number;
  kind: string;
  x: number;
  y: number;
  z: number;
  biome: string;
  m: Record<string, number>;
  line?: [number, number][][];
  links?: number[];
  /** Exact, so as text: it is longer than a number holds. */
  seed: string;
  why: string;
  /** A logbook page's hint toward the team's next site (slice 4). */
  hint?: string;
}

export interface Record_ {
  what: string;
  id: number;
  value: number;
  unit: string;
}

export interface Index {
  code: string;
  stamp: string;
  counts: Record<string, number>;
  records: Record_[];
  places: Place[];
}

/** The rain seasons of a world (from G8), one value a cell of its sheet, by rows; -1 the sea. */
export interface Seasons {
  /** Cells a side. */
  n: number;
  cell_km: number;
  /** The kinds: even, dry summer, dry winter, snowy winter. */
  names: string[];
  /** Why a place has its season, in words. */
  reasons: string[];
  /** Index into `names`. */
  kind: number[];
  /** Index into `reasons`. */
  why: number[];
}

export interface World extends WorldInfo {
  index: Index;
  /** The 100 m overview picture, a data URL. */
  overview: string;
  seasons?: Seasons;
  /** The rules that chose the places, by file (data/game/sites: land_index, traces, trails). */
  rules?: Record<string, Record<string, unknown>>;
  /** How a world made in the Map generation tab was made: its steps and what they made. */
  make?: { seconds: number; steps: { step: string; facts: [string, string][] }[] };
}

/** A code checked by the core: its usual spelling and size, or why it is refused. */
export interface Checked {
  ok: boolean;
  code?: string;
  km?: number;
  error?: string;
}

/** The world sheet of a code as a small picture, and what it holds. */
export interface Preview {
  code?: string;
  km?: number;
  image?: string;
  facts?: [string, string][];
  error?: string;
}

/** One world in the generation queue (shell/src/generate.ts). */
export interface Job {
  id: number;
  code: string;
  label: string;
  state: "waiting" | "running" | "done" | "failed" | "cancelled";
  progress: number;
  started?: number;
  expected: number;
  step?: string;
  stepLabel?: string;
  sub?: string;
  steps: { step: string; label: string; facts?: [string, string][]; image?: string }[];
  error?: string;
  seconds?: number;
}

export interface Started {
  ok?: boolean;
  code?: string;
  error?: string;
  /** Already in the library. */
  exists?: string;
  /** Already waiting or being made. */
  queued?: string;
}

export interface Detail {
  x0: number;
  y0: number;
  km: number;
  image: string;
}

/** The start of the fixed test map (core/src/testmap.rs, State); places in km of its world. */
export interface TestState {
  code: string;
  x0: number;
  y0: number;
  km: number;
  world_km: number;
  x: number;
  y: number;
  day: number;
  hour: number;
  weather: string;
}

export interface TestMap {
  state: TestState;
  index: Index;
  /** The hash of what was just loaded, and the one approved. */
  hash: string;
  expected: string;
  rules: Record<string, Record<string, unknown>>;
  weathers: { id: string; name: string }[];
  /** The numbers of walk_rules.csv, and the levels of the paths (path_levels.csv). */
  walk: Record<string, number>;
  paths: { id: string; name: string; crossings: number }[];
  legend: LegendRow[];
  /** The tables its cells point into, and the Look texts (the debug layer). */
  debug: DebugData;
  /** The scenarios (data/source/sandbox); none in the live view. */
  scenarios: Scenario[];
}
/** A row of data/source/map/legend.csv. */
export interface LegendRow {
  id: string;
  name: string;
  section: string;
  finds: "water" | "cliff" | "plant" | "line";
  value?: string;
  colour?: string;
  width?: number;
}
/** The cells of the map, `n` a side, 20 m each: heights (km, floats), codes, shares of 255. */
export interface GroundCells {
  n: number;
  heights: Uint8Array<ArrayBuffer>;
  ground: Uint8Array;
  veg: Uint8Array;
  cover: Uint8Array;
  water: Uint8Array;
  cliffs: Uint8Array;
}
/** A row of scenarios.csv. */
export interface Scenario {
  id: string;
  name: string;
  shows: string;
  x: number;
  y: number;
  day: number;
  hour: number;
  weather: string;
  hiking: number;
  rig: boolean;
  lamp: boolean;
}
/** What the replay of a scenario gave (core/src/scenario.rs): its steps up to the first wrong
 * result, each with the state after it, and how many it has in all. */
export interface Replay {
  id: string;
  name: string;
  ok: boolean;
  steps: number;
  done: { id: string; text: string; ok: boolean; state: TestState; found?: string; wanted?: string; line?: [number, number][] }[];
}

/** The sky and the light through one day where the explorer stands (core/src/land.rs, day). */
export interface TestDay {
  latitude: number;
  /** Hours; the sun stands highest at 12. */
  day_length: number;
  /** 0 new, 0.5 full; the lit share of its face. */
  moon_phase: number;
  moon_lit: number;
  air_c: number;
  snow_cm: number;
  ice_cm: number;
  /** Flow of the rivers against the mean of the year. */
  flow: number;
  shadows: boolean;
  light_left: number;
  veil: number;
  veil_known: number;
  /** Where the prevailing wind comes from, degrees from the north, and whether the ground
   * upwind shelters the explorer. */
  wind_from: number;
  sheltered: boolean;
  ice_walk: number;
  river_ice: number;
  /** From midnight to midnight in even steps: height and bearing of the sun, height of the
   * moon, light (0 to 1), how far one makes out big shapes, map detail and every symbol (m),
   * the name of the light, in the shade or not. */
  rows: [number, number, number, number, number, number, number, string, boolean][];
}

/** A point of the way with what it took to come there from its start (core/src/game.rs): x, y,
 * height, metres, hours, metres of easy walking, on known ground or not (1 or 0), and why the
 * step to here is tiring (numbers in the way's `causes`, the main one first). */
export type WayRow = [x: number, y: number, z: number, m: number, hours: number, effort: number, known: number, why: number[]];
/** A crossing on foot: metres, metres a second, difficulty from 0 (easy) to 1 (the limit). */
export interface Ford {
  width: number;
  depth: number;
  current: number;
  difficulty: number;
  minutes: number;
}
export type Stop = "cliff" | "water" | "gorge" | "river" | "ice";
export interface Way {
  points: WayRow[];
  /** The streams waded, by the number of the point they are on the step to. */
  fords: [number, Ford][];
  /** For each point asked for and reached, the number of its last point. */
  ends: number[];
  stop: Stop | null;
  causes: string[];
}
/** What the Route box says besides the way. */
export type Said =
  | { what: "stopped"; stop: Stop; off: number | null }
  | { what: "beside" | "noticed"; off: number }
  | { what: "noway" }
  | { what: "again"; counted: number; day: number; why: "short" | "winding" | "ground" | null; level: number }
  | { what: "failed"; text: string };
/** How the walk slides off its line (core/src/drift.rs): the share of the distance, what for,
 * what cuts it, and whether the explorer is on their own line. */
export interface Slide {
  share: number;
  causes: [string, number][];
  cuts: [string, number][];
  sure: boolean;
}
/** What changed in the game: only the parts that did. */
export interface Update {
  state?: TestState;
  /** Metres along the way, and of the whole walk; null when nobody walks. */
  gone?: number | null;
  metres?: number | null;
  day?: TestDay;
  /** The points to walk to, and the way through them (null: none yet, or none at all). */
  points?: [number, number][];
  way?: Way | null;
  /** The line behind the explorer with its hours of the year, null at a gap: the new points, or
   * all of them. */
  trail?: ([number, number, number] | null)[];
  trail_all?: boolean;
  paths?: Paths;
  lines?: PathLine[];
  /** The line aimed for once the feet left it: x, y, metres; `from` + the metres walked is where
   * they are on it. */
  aimed?: { points: [number, number, number][]; from: number; to: [number, number] } | null;
  said?: Said | null;
  slide?: Slide | null;
  gear?: { skill: number; rig: boolean; lamp: boolean; straight: boolean; own_map: boolean; walking: boolean; again: boolean };
}
/** How clearly the explorer sees and knows each cell (core/src/know.rs): clarity from 0 to 3,
 * times 84, now and at best; the edges of the three levels as drawn. */
export interface Knowledge {
  now: Uint8Array;
  best: Uint8Array;
  cover: Uint8Array;
  detail: Uint8Array;
  symbols: Uint8Array;
}
/** What the player wants (core/src/play.rs). */
export type Intent =
  | { do: "add"; x: number; y: number }
  | { do: "go" | "back" | "start" | "forget" | "hash" }
  | ({ do: "set" } & Partial<Pick<TestState, "x" | "y" | "day" | "hour" | "weather">>)
  | { do: "open"; state: TestState; skill: number; rig: boolean; lamp: boolean }
  | { do: "equip"; skill: number; rig: boolean; lamp: boolean }
  | { do: "choose"; straight: boolean; own_map: boolean }
  | { do: "speed"; speed: number }
  | { do: "again"; times: number };

/** The paths worn on a map (core/src/paths.rs): for each cell its number, where the path runs in
 * it, the crossings, the day of the last one, and the neighbours it goes on to. */
export type Paths = [number, number, number, number, number, number][];
export interface PathLine {
  /** 1 to 4 (path_levels.csv); how much of the season before the next level is lost has gone. */
  level: number;
  pale: number;
  points: [number, number][];
}
/** The pictures of the test map there so far; `ended` once the drawing has: "" or the error. */
export interface TestPictures {
  names: string[];
  ended?: string;
}

interface GameApi {
  quit(): Promise<void>;
  /** The interface size: 1 is 100 %. */
  zoom(factor: number): void;
  worlds(): Promise<WorldInfo[]>;
  world(code: string): Promise<World>;
  detail(code: string, x0: number, y0: number, km: number): Promise<Detail>;
  probe(code: string, x: number, y: number): Promise<string>;
  paperState(code: string): Promise<PaperState>;
  paper(code: string): Promise<Paper>;
  /** The fixed test map, or the square around a point of a generated world. */
  testOpen(at: { code: string; x: number; y: number } | null): Promise<TestMap>;
  testPictures(x: number, y: number): Promise<TestPictures>;
  testPlants(): Promise<Uint8Array>;
  testColours(day: number): Promise<{ tint: Uint8Array<ArrayBuffer>; leaves: Uint8Array }>;
  testPicture(name: string): Promise<Uint8Array<ArrayBuffer>>;
  /** The altitudes along the contours: km east and south of the map's corner, turn (degrees),
   * altitude (m), pixels a km from which it shows; the farthest scales first. */
  testNumbers(): Promise<Altitude[]>;
  testGround(): Promise<GroundCells>;
  testSnow(day: number): Promise<{ n: number; snow: Uint8Array; ice: Uint8Array }>;
  testPlay(up: (told: Update | null, maps: Partial<Knowledge>, ended?: string) => void): Promise<() => void>;
  testDo(intent: Intent): Promise<unknown>;
  testReplay(id: string): Promise<Replay>;
  testStates(): Promise<string[]>;
  testSave(name: string): Promise<void>;
  /** Whether it was saved on this same map. */
  testLoad(name: string): Promise<boolean>;
  testForget(name: string): Promise<void>;
  testCell(x: number, y: number): Promise<Record<string, unknown>>;
  genVersion(): Promise<number>;
  genCheck(code: string): Promise<Checked>;
  genPreview(code: string): Promise<Preview>;
  genStart(code: string, label: string): Promise<Started>;
  genJobs(): Promise<Job[]>;
  genCancel(id: number): Promise<void>;
  genDismiss(id: number): Promise<void>;
  genSize(code: string): Promise<number>;
  genDelete(code: string): Promise<number>;
  genDisk(): Promise<number>;
  genMemory(): Promise<number>;
  onJobs(f: (jobs: Job[]) => void): () => void;
}

declare global {
  interface Window {
    game?: GameApi;
    /** Read by the shell's smoke test: "ready" once the menu is up, or the error text. */
    gameStatus?: string;
  }
}

export const api = (): GameApi | undefined => window.game;
