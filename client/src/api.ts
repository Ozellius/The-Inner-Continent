// What the shell offers the page (shell/src/preload.ts). Absent when the page runs outside the
// shell (vite dev): the sandbox then says so.

export interface WorldInfo {
  code: string;
  label: string;
  /** Map side, km. */
  km: number;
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
  seed: number;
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

export interface World extends WorldInfo {
  index: Index;
  /** The 100 m overview picture, a data URL. */
  overview: string;
  /** The rules that chose the places, by file (data/game/sites: land_index, traces, trails). */
  rules?: Record<string, Record<string, unknown>>;
}

export interface Detail {
  x0: number;
  y0: number;
  km: number;
  image: string;
}

interface GameApi {
  quit(): Promise<void>;
  worlds(): Promise<WorldInfo[]>;
  world(code: string): Promise<World>;
  detail(code: string, x0: number, y0: number, km: number): Promise<Detail>;
  probe(code: string, x: number, y: number): Promise<string>;
}

declare global {
  interface Window {
    game?: GameApi;
    /** Read by the shell's smoke test: "ready" once the menu is up, or the error text. */
    gameStatus?: string;
  }
}

export const api = (): GameApi | undefined => window.game;
