// The pictures of the Legend: colours and symbols only, never a piece of the map (user, 31 Dec).
// Each is drawn as the map draws it (core/src/mapdraw/marks.rs, the plants of skymap.ts); the
// colours of the ground, the plants and the water are those of that day.

/** Size of a picture, px. */
export const [WIDE, HIGH] = [46, 26];
const NS = "http://www.w3.org/2000/svg";
const INK = "#2b2622";
const EDGE = "#dedbcf";

/** A picture: a colour with symbols on it. */
export function picture(ground: string | null, inside = ""): SVGSVGElement {
  const s = document.createElementNS(NS, "svg");
  s.setAttribute("viewBox", `0 0 ${WIDE} ${HIGH}`);
  s.setAttribute("aria-hidden", "true");
  if (ground) s.style.background = ground;
  s.innerHTML = inside;
  return s;
}

const line = (d: string, colour: string, width = 1.4, more = "") => `<path d="${d}" fill="none" stroke="${colour}" stroke-width="${width}" stroke-linecap="round" stroke-linejoin="round" ${more}/>`;
const shape = (d: string, colour: string, more = "") => `<path d="${d}" fill="${colour}" ${more}/>`;
/** The same on a pale edge, as the signs of the places. */
const sign = (d: string, colour: string, width: number) => line(d, EDGE, width + 2.4) + line(d, colour, width);
const SPOTS = [[6, 7], [14, 17], [19, 6], [27, 13], [34, 20], [39, 7], [9, 21], [23, 21], [32, 5], [42, 14], [4, 14], [17, 12], [29, 20], [37, 13], [24, 9], [12, 4]];
const dots = (colour: string, many: number, r: number) => SPOTS.slice(0, many).map(([x, y], i) => `<circle cx="${x}" cy="${y}" r="${r * (i % 3 ? 1 : 1.35)}" fill="${colour}"/>`).join("");
const tufts = (at: number[][], colour: string) => at.map(([x, y]) => line(`M${x - 5} ${y}H${x + 5}M${x - 2} ${y}L${x - 3.6} ${y - 4}M${x + 2} ${y}L${x + 3.6} ${y - 4}M${x} ${y - 5}V${y}`, colour, 1.2)).join("");
const dashes = (colour: string) => line("M4 6H12M18 6H26M32 6H40M8 13H16M22 13H30M36 13H43M4 20H12M18 20H26M32 20H40", colour, 1.3);

/** The symbols on a ground, by its ID (data/source/world/ground_types.csv); the others are known
 * by their colour alone. */
const GROUNDS: Record<string, string> = {
  rock: line("M7 5L5 12M15 13L13 21M24 4L22 11M33 12L31 20M41 5L39 12", "#74695b", 1.2) + line("M20 16H28M24 12V20", "#74695b", 1.2),
  scree: dots("#918b80", 10, 1.4),
  boulders: dots("#8c8579", 7, 2.6),
  gravel: dots("#979690", 13, 1),
  fan: dots("#b8ac93", 11, 1),
  moraine: dots("#987c5f", 16, 1.1),
  lava: dots("#64625e", 12, 1.3),
  ash: dots("#827f78", 6, 1),
  mud: dots("#a89c82", 10, 0.9),
  marsh: tufts([[11, 11], [33, 12], [22, 22]], "#85a077"),
  bog: tufts([[11, 11], [33, 12], [22, 22]], "#85a077"),
  ice: line("M5 8C12 5 18 6 23 9M20 18C27 15 34 16 41 19M30 6C34 5 38 6 42 8", "#5e8fb4", 1.2),
  icefall: line("M6 6L13 4L15 10L8 12ZM20 9L28 7L29 13L22 15ZM33 4L41 5L40 11L34 11ZM11 17L19 16L20 22L12 23ZM30 17L38 16L39 22L31 23Z", "#5e8fb4", 1.1),
  polygons: line("M0 8L8 5L15 10L12 18L3 19M8 5L10 0M15 10L25 8L31 14L26 22L15 21L12 18M25 8L28 0M31 14L41 11L46 14M26 22L28 26M41 11L39 3L46 0M3 19L0 23M15 21L13 26", "#8d8a76", 1.1),
  lapiaz: line("M5 8L14 5M18 11L29 7M33 9L42 6M8 18L19 14M24 19L35 15M38 18L44 16M12 23L20 20", "#84827d", 1.2),
  badlands: line("M23 26V17L16 9L12 2M23 17L30 10L33 2M16 9L20 2M9 26L7 18L3 11M37 26L38 17L43 10", "#a08a70", 1.1),
};
const COVERS: Record<string, string> = {
  reeds: tufts([[11, 11], [33, 12], [22, 22]], "#85a077"),
  swampforest: dashes("#3870b0"),
};
export const groundMarks = (id: string): string => GROUNDS[id] ?? "";
export const coverMarks = (id: string): string => COVERS[id] ?? "";

/** A plant by its form (broadleaf, conifer, tropical, thorn tree, tree alone, shrub, tussock). */
export function plantMark(form: number, colour: string): string {
  const [x, y, r] = [WIDE / 2, HIGH / 2, 7];
  if (form === 1) return shape(`M${x} ${y - 8}L${x + 6} ${y + 6}H${x - 6}Z`, colour);
  if (form === 2) {
    const d = [...Array(48).keys()].map((i) => {
      const [a, far] = [(i / 24) * Math.PI, r * (0.95 + 0.2 * Math.cos((i / 4) * Math.PI))];
      return `${(x + far * Math.cos(a)).toFixed(1)} ${(y + far * Math.sin(a)).toFixed(1)}`;
    });
    return shape(`M${d.join("L")}Z`, colour);
  }
  if (form === 3) return `<ellipse cx="${x}" cy="${y - 2}" rx="8.5" ry="4" fill="${colour}"/>` + line(`M${x} ${y}V${y + 7}`, colour, 1.8);
  if (form === 6) return line(`M${x} ${y + 4}V${y - 6}M${x} ${y + 4}L${x - 6} ${y - 3}M${x} ${y + 4}L${x + 6} ${y - 3}`, colour, 2);
  return `<circle cx="${x}" cy="${y}" r="${form === 5 ? 4.4 : r}" fill="${colour}"/>`;
}

/** A cliff: its top line over the edges of the rock. */
export const cliffMark = (ink: string): string =>
  line("M0 6C6 3 11 8 18 5S31 3 37 6S43 7 46 5", ink, 1.6) + line("M3 11C9 9 13 12 20 10M25 9C31 8 36 11 43 10M7 15C12 13 18 16 25 14S34 15 39 14M2 20C8 18 13 21 19 19M24 19C30 17 35 21 44 18", ink, 1);

/** Water: a stream as a line, one that dries up dashed; a lake or the sea is a colour. */
export const streamMark = (colour: string, dries: boolean): string => line("M-2 18C10 6 18 23 29 12S42 9 48 11", colour, dries ? 1.8 : 3.2, dries ? 'stroke-dasharray="5 4"' : "");

const TILDES = [-5, 0, 5].map((y) => `M13 ${13 + y}C17 ${9.5 + y} 21 ${9.5 + y} 23 ${13 + y}S29 ${16.5 + y} 33 ${13 + y}`).join("");
/** The places the map draws itself, by kind. */
const PLACES: Record<string, string> = {
  fall: sign(TILDES, "#2468a8", 1.5),
  "waterfall into a hole": sign(TILDES.replace(/M(\d+)/g, (_, x) => `M${Number(x) - 6}`).replace(/([CS ])(17|21|23|29|33)(?= )/g, (_, a, x) => `${a}${Number(x) - 6}`), "#2468a8", 1.5) + sign("M34 11L38 15L42 11", "#2468a8", 1.6),
  "natural arch": sign("M16 18V14A7 7 0 0 1 30 14V18M20 18V15A3 3 0 0 1 26 15V18", INK, 1.8),
  "natural bridge": sign("M12 6L15 9.5H31L34 6M12 20L15 16.5H31L34 20", INK, 1.5),
  "rock pillar or sea stack": '<circle cx="25" cy="15" r="6.5" fill="#3c3834" opacity=".25"/><circle cx="23" cy="13" r="6" fill="#92887c" stroke="#685f56"/><circle cx="21.4" cy="11.4" r="2.2" fill="#c4bcb0"/>',
  erratic: shape("M15 18L16.5 10.5L22 6.5L29 8L32 14L30.5 19Z", "#968d82", `stroke="${EDGE}" stroke-width="3.6" stroke-linejoin="round" paint-order="stroke"`) + shape("M16.5 10.5L22 6.5L29 8L24.5 12Z", "#cbc4b8") + line("M15 18L16.5 10.5L22 6.5L29 8L32 14L30.5 19ZM16.5 10.5L24.5 12L29 8M24.5 12L25.5 19", INK, 1.2),
  "open fissure": line("M8 17L20 11L38 7.5M9.5 20L21.5 14L39 10.5", "#78502d", 1.3) + line("M13 14.5L12 12.4M20 11L19.2 8.8M28 9.4L27.6 7.2M35 8L34.6 5.8M14.5 17.6L15.6 19.8M22 14L22.8 16.2M30 12.2L30.4 14.4M37 10.8L37.4 13", "#78502d", 1.1),
  "beaver dam": line("M23 -2V28", "#4a8fc4", 3.2) + line("M13 15C18 11 28 11 33 15", "#704e30", 3.4),
  "oldest tree": shape("M23 5.5C26 3.6 29 5.6 29.4 8.4C32.6 9 33.4 12.6 31.4 14.8C32.4 18 29.6 20.6 26.6 19.8C24.6 22.4 21 22 19.6 19.8C16.4 20.4 13.8 17.6 14.8 14.6C12.6 12.4 13.8 9 16.8 8.4C17.2 5.6 20.4 4 23 5.5Z", "#2f5f2a", `stroke="${EDGE}" stroke-width="1.6"`),
};
export const placeMark = (kind: string): string | null => PLACES[kind] ?? null;
