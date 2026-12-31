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
  /** Hot ground: each of its pools, vents, mud pots..., with its place, km. */
  marks?: [string, number, number][];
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
  /** What a place without a name is called on the map, and how names lie; the limits of notes. */
  names: NameRow[];
  notes: Record<string, number>;
  /** The kinds of cairns (cairns.csv). */
  cairns: { id: CairnKind; name: string; minutes: number }[];
}
/** A row of data/source/map/names.csv. */
export interface NameRow {
  id: string;
  kind: string;
  label: string;
  /** 1 the greatest; one less from `greater` of its measure on. No label under `least`. */
  rank: number;
  measure?: string;
  least?: number;
  greater?: number;
  lies: "point" | "line" | "inside";
  /** It shows once it is found. */
  hidden: boolean;
}
/** A place that can bear a name (core/src/names.rs): its row, its key (signs.ts, keyOf), its
 * measure, where a name can lie, how wide the shape is there (km), the line along it, its cells
 * (row, first, last; 50 a km). */
export interface Named {
  id: string;
  key: string;
  x: number;
  y: number;
  z?: number;
  m?: number | null;
  at: [number, number];
  wide?: number;
  line?: [number, number][] | null;
  cells?: [number, number, number][];
}
/** The inks of the notes: the last one is the colour of the explorer's cross. */
export type Ink = "graphite" | "white" | "cross";
/** A note, a name or a line drawn by the player (core/src/game/notes.rs); km. */
export interface Mark {
  id: number;
  kind: "name" | "note" | "drawing";
  ink: Ink;
  text?: string;
  at: [number, number];
  /** The line drawn; for the name of an area, its outline. */
  line?: [number, number][];
  /** The key of the place it names. */
  place?: string;
  /** Metres a pixel of the map it was written on. */
  scale: number;
}
export type CairnKind = "small" | "large";
/** A cairn the explorer built: whole, worn after a season, fallen after two. */
export interface Cairn {
  x: number;
  y: number;
  kind: CairnKind;
  state: "whole" | "worn" | "fallen";
}
/** A row of data/source/map/legend.csv. */
export interface LegendRow {
  id: string;
  name: string;
  section: string;
  finds: "water" | "cliff" | "plant" | "line" | "sign" | "mark";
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
  /** The sinkholes: km from the square's corner, radius (km), other than 0 where water sinks. */
  holes: [number, number, number, number][];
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
export type Stop = "cliff" | "water" | "gorge" | "river" | "ice" | "edge";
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
  /** In a world, whose ground follows the explorer: the corner (km) of the square now under them;
   * of the one that is needed next, null when it is the same; whether they wait for it. */
  land?: [number, number];
  wants?: [number, number] | null;
  held?: boolean;
  /** What is known of the whole world, when it was asked for: the tiles of 1 km known, by column
   * and row; far cells a side (100 m each; null without them); the paths outside the square. */
  atlas?: { tiles: [number, number][]; far: number | null; lines: PathLine[] };
  /** The Observe or Analyse under way (null: none); what was said, the newest last; the hidden
   * places found. */
  doing?: Doing | null;
  seen?: Statement[];
  finds?: Find[];
  /** The places used or done, by their key (signs.ts). */
  progress?: Record<string, Progress>;
  /** The thoughts and the statuses told: the new ones, and all that the Log keeps; the last events
   * of the walks. */
  heard?: { new: Heard[]; kept: Heard[] };
  /** What is shown once over the explorer. */
  happened?: Happened[];
  log?: LogEntry[];
  /** What the player wrote and drew: all of it, or what changed. */
  marks?: { all: boolean; set: Mark[]; gone: number[] };
  cairns?: Cairn[];
  /** The stretches found of the animal trails, by trail: all, or those that changed. */
  trails?: { all: boolean; set: Record<string, [number, number][][]> };
  /** `skills`: those besides Hiking, by name. */
  gear?: { skill: number; skills: Record<string, number>; rig: boolean; lamp: boolean; boat: boolean; straight: boolean; own_map: boolean; walking: boolean; again: boolean; pause: Pause; slowed: number };
}
/** Places found, and how many; a stream or a river the explorer goes into. */
export type Happened = { what: "found"; n: number } | ({ what: "crossing"; of: Crossed } & Ford);
type Crossed = "stream" | "river";
/** What the clock does while the player writes: it stops, runs slowly (`slowed`: how fast against
 * its own pace), or runs on. */
export type Pause = "real" | "slowed" | "none";
/** A thought, by its line in data/source/text/thoughts.csv, or a status, by its row in
 * data/source/voice/statuses.csv. */
export interface Heard {
  what: "thought" | "status";
  id: string;
  text: string;
  /** How much a status helps or harms. */
  level?: Level;
  day: number;
  hour: number;
  /** Its place in the Log, among the events too. */
  n: number;
}
/** The scale shared by statuses and needs (gameui.ts, LEVELS). */
export type Level = "strong" | "help" | "info" | "watch" | "hinder" | "harm" | "crit";
/** The end of a walk (core/src/game.rs, Entry): what stopped it, and its metres. */
export interface LogEntry {
  day: number;
  hour: number;
  /** Its place in the Log, among the others. */
  n: number;
  what: string;
  why?: string;
  m: number;
  /** The kind of cairn built or repaired; the water crossed. */
  of?: CairnKind | Crossed;
}
/** Look, Observe and Analyse (core/src/game/looking.rs). Hours of the game's clock. */
export interface Doing {
  act: "observe" | "analyse" | "build" | "repair";
  at: [number, number] | null;
  done: number;
  hours: number;
}
export interface Statement {
  act: "look" | "observe" | "analyse" | "seen";
  /** Of the line, in data/source/text/look.csv (or of a table's row, for a plain name). */
  id: string;
  text: string;
  day: number;
  hour: number;
  /** What it is about, how far it was (m) and on which side; null: all around. */
  at: [number, number] | null;
  m: number;
  side: string;
  /** 1 far, 2 rough, 3 well. */
  clarity: number;
}
/** How far the player is with a place: used once, or all of it done. */
export type Progress = "used" | "done";
export interface Find {
  kind: string;
  x: number;
  y: number;
}
/** What the menu of a point can offer: metres away; how clearly it shows now and at best, 0 to 3;
 * what keeps Analyse from it, which reaches so many metres. */
export interface Aim {
  m: number;
  now: number;
  best: number;
  /** An Observe reaches it. */
  observe: boolean;
  analyse: "far" | "nothing" | null;
  reach: number;
  /** Near the feet: the cairn there, or what keeps the explorer from building one. */
  cairn: { kind: CairnKind; state: Cairn["state"] } | { no: "stones" | "snow" | "water" | null } | null;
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
/** The maps that come with `atlas`: 50 x 50 cells a tile, one tile after the other; the far cells
 * of the world, by rows. */
export interface WorldMaps {
  tiles: Uint8Array;
  far: Uint8Array;
}
/** What the player wants (core/src/play.rs). */
export type Intent =
  | { do: "add"; x: number; y: number }
  | { do: "go" | "back" | "start" | "forget" | "hash" | "world" }
  | { do: "enter"; square: string }
  | ({ do: "set" } & Partial<Pick<TestState, "x" | "y" | "day" | "hour" | "weather">>)
  | { do: "open"; state: TestState; skill: number; rig: boolean; lamp: boolean }
  | { do: "equip"; skill: number; rig: boolean; lamp: boolean }
  | { do: "boat"; on: boolean }
  | { do: "progress"; place: string; to: Progress | null }
  | { do: "learn"; skill: string; level: number }
  | { do: "aim" | "look"; x: number; y: number }
  | { do: "observe" | "analyse"; x?: number; y?: number }
  | { do: "choose"; straight: boolean; own_map: boolean }
  | { do: "speed"; speed: number }
  | { do: "voices"; often: "often" | "sometimes" | "rare" | "off" }
  | { do: "again"; times: number }
  | { do: "write"; mark: Partial<Mark> }
  | { do: "rewrite"; mark_id: number; mark: Partial<Mark> }
  | { do: "rub"; ids: number[] }
  /** The name of the area an outline runs over; null when it is free. */
  | { do: "area"; line: [number, number][] }
  | { do: "unwrite" | "repair" }
  | { do: "writing"; on: boolean }
  | { do: "pause"; how: Pause }
  | { do: "build"; cairn: CairnKind };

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
  /** The column and row of its first sheet, by which the sheets are named. */
  first: [number, number];
  ended?: string;
}

/** A part of the big paper map, 50 pixels a km: where it lies (km from the world's corner), its
 * picture, that of its big shapes only, and the altitudes on its contours, from its corner (WebP). */
export interface PaperPart {
  x: number;
  y: number;
  km: number;
  paper: Uint8Array<ArrayBuffer>;
  far: Uint8Array<ArrayBuffer>;
  numbers: Paper["numbers"];
  /** Its places that can bear a name. */
  names: Named[];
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
  testPictures(x: number, y: number, square?: string): Promise<TestPictures>;
  /** The square of the world whose corner is there (its key, its places), cut and worked out if
   * need be; then read by the game, which can enter it. */
  testNext(x0: number, y0: number): Promise<{ square: string; index: Index }>;
  testBring(square: string): Promise<void>;
  /** A part of the big paper map, by its column and row; null: the world has no bake. */
  testPaper(i: number, j: number): Promise<PaperPart | null>;
  // (these: of the square shown, or of the one named)
  testPlants(square?: string): Promise<Uint8Array>;
  testColours(day: number, square?: string): Promise<{ tint: Uint8Array<ArrayBuffer>; leaves: Uint8Array }>;
  testPicture(name: string, square?: string): Promise<Uint8Array<ArrayBuffer>>;
  /** The altitudes along the contours: km east and south of the map's corner, turn (degrees),
   * altitude (m), pixels a km from which it shows; the farthest scales first. */
  testNumbers(square?: string): Promise<Altitude[]>;
  /** The places that can bear a name, and where it can lie. */
  testNames(square?: string): Promise<Named[]>;
  testGround(square?: string): Promise<GroundCells>;
  testSnow(day: number, square?: string): Promise<{ n: number; snow: Uint8Array; ice: Uint8Array }>;
  testPlay(up: (told: Update | null, maps: Partial<Knowledge & WorldMaps>, ended?: string) => void): Promise<() => void>;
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
