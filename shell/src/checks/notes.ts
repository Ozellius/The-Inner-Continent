// The check of notes, drawings, names, cairns and trails.
import { type BrowserWindow } from "electron";
import * as fs from "node:fs";
import { pressKey } from "./common";

/** Notes, drawings, names and cairns (--shot-test-notes): written, changed, removed and undone on
 * both maps with a real pointer and real keys; the clock while writing. A picture of each step is
 * kept beside the one of --shot. */
export async function checkNotes(win: BrowserWindow, file: string): Promise<number> {
  const js = (s: string): Promise<unknown> => win.webContents.executeJavaScript(s);
  const pause = (ms: number) => new Promise((r) => setTimeout(r, ms));
  let bad = 0;
  const check = (what: string, ok: boolean, more = "") => {
    if (!ok) bad++;
    console.log(`${ok ? "ok    " : "FAILED"} ${what}${more ? ` (${more})` : ""}`);
  };
  const until = async (test: string, s: number) => {
    for (let i = 0; i < 20 * s; i++) {
      if ((await js(test)) === true) return true;
      await pause(50);
    }
    return false;
  };
  const key = async (k: string) => {
    await js(pressKey(k));
    await pause(300);
  };
  const picture = async (name: string) => {
    win.webContents.invalidate();
    await pause(150);
    fs.writeFileSync(file.replace(/\.png$/, `_${name}.png`), (await win.webContents.capturePage()).toPNG());
  };
  const put = async (x: number, y: number) => {
    await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
    await pause(1500);
    await key("f");
    await pause(1200);
  };
  const middle = async () => (await js("(() => { const r = document.querySelector('.test-port').getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; })()")) as [number, number];
  // real pointer events, so far from the middle of the map
  const mouse = async (type: "mouseDown" | "mouseUp" | "mouseMove", dx: number, dy: number, button: "left" | "right" = "left", held = false) => {
    const [x, y] = await middle();
    const ev: Electron.MouseInputEvent = { type, x: Math.round(x + dx), y: Math.round(y + dy), button, clickCount: 1 };
    if (held) ev.modifiers = ["leftbuttondown"];
    win.webContents.sendInputEvent(ev);
    await pause(25);
  };
  const click = async (dx: number, dy: number, button: "left" | "right" = "left") => {
    await mouse("mouseMove", dx, dy);
    await mouse("mouseDown", dx, dy, button);
    await mouse("mouseUp", dx, dy, button);
    await pause(500);
  };
  const drag = async (points: [number, number][]) => {
    await mouse("mouseMove", ...points[0]);
    await mouse("mouseDown", ...points[0]);
    for (const p of points.slice(1)) await mouse("mouseMove", ...p, "left", true);
    await mouse("mouseUp", ...points[points.length - 1]);
    await pause(500);
  };
  const round = (cx: number, cy: number, rx: number, ry: number): [number, number][] => Array.from({ length: 41 }, (_, i) => [cx + rx * Math.cos((i / 40) * 6.2) * (1 + 0.08 * Math.sin(i)), cy + ry * Math.sin((i / 40) * 6.2)]);
  const type = async (text: string, keep = true) => {
    // (after a shortcut that was used, the page drops a letter that no key goes down for)
    win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Shift" });
    win.webContents.sendInputEvent({ type: "keyUp", keyCode: "Shift" });
    for (const c of text) {
      if (c === "\n") {
        win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter" });
        win.webContents.sendInputEvent({ type: "char", keyCode: "\r" });
        win.webContents.sendInputEvent({ type: "keyUp", keyCode: "Enter" });
      } else win.webContents.sendInputEvent({ type: "char", keyCode: c });
      await pause(12);
    }
    if (!keep) return;
    win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter", modifiers: ["control"] });
    await pause(500);
  };
  interface Written {
    id: number;
    kind: string;
    ink: string;
    text?: string;
    place?: string;
    line?: unknown[];
    scale: number;
  }
  const marks = async () => JSON.parse(String((await js("document.querySelector('.test-port').dataset.written")) ?? "[]")) as Written[];
  const writing = "!document.querySelector('.pen-paper').hidden";
  const out = "!document.querySelector('.gui-pen').hidden";
  const tool = async (name: string) => {
    await js(`document.querySelector('[data-tool=${name}]').click()`);
    await pause(200);
  };
  const ink = async (name: string) => {
    await js(`document.querySelector('.gui-pen [data-ink=${name}]').click()`);
    await pause(200);
  };
  const menu = async (dx: number, dy: number) => {
    await click(dx, dy, "right");
    await until("!document.querySelector('.look-menu').hidden", 3);
    return (await js("[...document.querySelectorAll('.look-row')].map((b) => [b.dataset.do, b.querySelector('small').textContent, b.getAttribute('aria-disabled') === 'true'])")) as [string, string, boolean][];
  };
  const pick = async (id: string) => {
    await js(`document.querySelector('.look-row[data-do="${id}"]').click()`);
    await pause(500);
  };
  win.setContentSize(1600, 900);
  win.webContents.focus();
  await js("(() => { for (const [i, v] of [[0, 196], [1, 12]]) { const e = document.querySelectorAll('.live input[type=range]')[i]; e.value = v; e.dispatchEvent(new Event('input')); } })()");
  await put(78.4, 83.6);

  // a note: N, a click, a text
  await key("n");
  check("N takes the pen out", (await js(out)) === true);
  await click(-250, -60);
  check("a click opens a text there", (await js(writing)) === true && (await js("document.activeElement?.tagName")) === "TEXTAREA");
  await type("dry wood here,\ngood place for a camp", false);
  await picture("writing");
  win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Enter", modifiers: ["control"] });
  await pause(500);
  let all = await marks();
  check("Ctrl+Enter keeps it, with its two lines", all.length === 1 && all[0].text === "dry wood here,\ngood place for a camp" && all[0].kind === "note", JSON.stringify(all));
  check("the keys of the game did nothing meanwhile", (await js("document.querySelector('.world-map').hidden")) === true && (await js("document.querySelector('.gui-log').hidden")) === true);
  await click(-250, -60);
  check("a click on it opens it again", (await js("document.querySelector('.pen-paper textarea').value")) === "dry wood here,\ngood place for a camp");
  await key("x");
  win.webContents.sendInputEvent({ type: "keyDown", keyCode: "Escape" });
  await pause(400);
  all = await marks();
  check("Esc leaves it as it was, the pen still out", all.length === 1 && (await js(writing)) === false && (await js(out)) === true);
  await click(200, -170);
  await ink("cross");
  await type("up here at dawn", false);
  await click(330, 60);
  all = await marks();
  check("a click beside the text keeps it, in its ink", all.length === 2 && all[1].text === "up here at dawn" && all[1].ink === "cross", JSON.stringify(all[1]));

  // lines, Undo, the rubber
  await tool("draw");
  await drag([[-120, 60], [-90, 20], [-40, -10], [20, -30], [70, -80], [100, -140], [150, -160]]);
  await ink("white");
  await drag(round(-330, 120, 90, 60));
  all = await marks();
  check("two lines are drawn", all.filter((m) => m.kind === "drawing").length === 2 && all[3]?.ink === "white" && (all[3]?.line?.length ?? 0) > 8, `${all.length} marks, ${all[3]?.line?.length} points`);
  await picture("drawn");
  await js("[...document.querySelectorAll('.gui-pen button')].find((b) => b.textContent === 'Undo').click()");
  await pause(400);
  check("Undo takes the last one back", (await marks()).length === 3);
  await tool("rub");
  await drag([[-150, -60], [-60, -40], [-50, 40], [-45, -14]]);
  all = await marks();
  check("the rubber removes the line it goes over, and no more", all.length === 2 && all.every((m) => m.kind === "note"), JSON.stringify(all.map((m) => m.text)));
  await js("window.dispatchEvent(new KeyboardEvent('keydown', { key: 'z', ctrlKey: true, bubbles: true }))");
  await pause(400);
  check("Ctrl+Z brings it back", (await marks()).length === 3);
  await key("Escape");
  check("Esc puts the pen away", (await js(out)) === false);

  // the name of a waterfall, by a right click (78.39, 83.77; 833 pixels a km in this window)
  const fall: [number, number] = [-0.01 * 833, 0.17 * 833];
  let rows = await menu(...fall);
  check("a right click on a waterfall offers its name", rows.some((r) => r[0] === "Name" && r[1] === "Unnamed Falls"), rows.map((r) => r.join(":")).join(" | "));
  await picture("menu");
  await pick("Name");
  check("the pen comes out for it", (await js(writing)) === true);
  await type("Veil\nof Ash");
  all = await marks();
  check("the fall has its name, and the pen is away again", all.at(-1)?.place === "fall 78.390 83.770" && all.at(-1)?.text === "Veil\nof Ash" && (await js(out)) === false, JSON.stringify(all.at(-1)));
  rows = await menu(...fall);
  check("then it offers to change or remove it", ["Edit", "Remove"].every((id) => rows.some((r) => r[0] === id)) && !rows.some((r) => r[0] === "Name"), rows.map((r) => r[0]).join());
  await key("Escape");
  await picture("named");
  rows = await menu(-250, -60);
  check("a right click on a note too", ["Edit", "Remove"].every((id) => rows.some((r) => r[0] === id)));
  await pick("Remove");
  check("and removes it", (await marks()).every((m) => !m.text?.startsWith("dry wood")));

  // the clock while writing
  const at = () => js("document.querySelector('.test-port .paper-grid').dataset.at");
  await js("document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [78.0, 83.3] }))");
  await pause(1200);
  await js("document.querySelector('[data-speed=\"10\"]').click()");
  const clock = "document.querySelector('[data-pause]')";
  await js(`${clock}.click()`);
  await pause(300);
  check("the clock can stop while one writes", (await js(`${clock}.textContent`)) === "Clock: stops", String(await js(`${clock}.textContent`)));
  await key("Enter");
  await pause(800);
  const far = async (ms: number) => {
    const a = String(await at()).split(" ").map(Number);
    await pause(ms);
    const b = String(await at()).split(" ").map(Number);
    return 1000 * Math.hypot(a[0] - b[0], a[1] - b[1]);
  };
  const goes = await far(1000);
  await key("n");
  await click(300, 60);
  await pause(400);
  const stops = await far(1000);
  check("the explorer walks, and stands still while one writes", goes > 5 && stops < 0.01, `${goes.toFixed(1)} m, then ${stops.toFixed(1)} m in a second`);
  for (let i = 0; i < 2; i++) {
    await js(`${clock}.click()`);
    await pause(400);
  }
  const slow = await far(1500);
  check("or goes on slowly", (await js(`${clock}.textContent`)) === "Clock: slowed" && slow > 0.01 && slow < goes, `${slow.toFixed(1)} m in a second and a half`);
  await js("document.querySelector('.pen-paper textarea').dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))");
  await pause(500);
  check("then at its own pace", (await far(1000)) > slow);
  await key("Escape");
  for (let i = 0; i < 4 && (await js("document.querySelector('.gui-route').hidden")) === false; i++) await key("Escape");

  // a cairn: stones are needed near, and time
  await js("document.querySelector('[data-speed=\"1\"]').click()");
  const feet = async () => {
    await js("document.querySelector('[data-button=Actions]').click()");
    await until("!document.querySelector('.look-menu').hidden", 3);
    return (await js("[...document.querySelectorAll('.look-row')].map((b) => [b.dataset.do, b.querySelector('small').textContent, b.getAttribute('aria-disabled') === 'true'])")) as [string, string, boolean][];
  };
  await put(78.15, 83.45);
  rows = await feet();
  check("no cairn without loose stones", rows.filter((r) => r[0].startsWith("Build")).length === 2 && rows.filter((r) => r[0].startsWith("Build")).every((r) => r[2] && r[1] === "no loose stones near"), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await key("Escape");
  await put(78.45, 83.83);
  rows = await feet();
  check("stones near: a small one or a large one", rows.some((r) => r[0] === "Build small" && r[1] === "15 min" && !r[2]) && rows.some((r) => r[0] === "Build large" && r[1] === "1 h" && !r[2]), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await picture("build");
  await pick("Build small");
  const doing = "!document.querySelector('.look-doing').hidden";
  check("it takes its time", (await until(doing, 3)) && (await js("document.querySelector('.look-doing span').textContent")) === "Building a cairn");
  await until(`!(${doing})`, 40);
  await pause(500);
  const cairns = JSON.parse(String((await js("document.querySelector('.test-port').dataset.cairns")) ?? "[]")) as { kind: string; state: string }[];
  check("the cairn stands", cairns.length === 1 && cairns[0].kind === "small" && cairns[0].state === "whole", JSON.stringify(cairns));
  rows = await feet();
  check("nothing to repair yet", rows.some((r) => r[0] === "Repair" && r[2]), rows.map((r) => r.slice(0, 2).join(":")).join(" | "));
  await key("Escape");
  await key("k");
  await pause(600);
  // (its sign shows beside the explorer's cross, which would cover it)
  const [area, dark] = JSON.parse(
    String(
      await js(`(() => {
        const c = document.querySelector('.test-port .paper-grid');
        const box = c.getBoundingClientRect();
        const [k, x, y] = [c.width / box.width, c.width / 2, c.height / 2];
        const d = c.getContext('2d').getImageData(x + 10 * k, y - 8 * k, 18 * k, 16 * k).data;
        let n = 0;
        for (let i = 0; i < d.length; i += 4) if (d[i + 3] > 200 && d[i] < 70 && d[i + 1] < 70 && d[i + 2] < 70) n++;
        return JSON.stringify([d.length / 4, n]);
      })()`),
    ),
  ) as [number, number];
  check("its sign stands beside the cross", dark / area > 0.08, `${dark} dark of ${area}`);
  check("the Legend has it", (await js("[...document.querySelectorAll('.legend-row')].some((r) => r.textContent === 'your own cairn')")) === true);
  await key("k");
  await picture("cairn");

  // the big paper map: the same names and notes, and the areas
  await key("m");
  await until("document.querySelector('.world-map').dataset.drawn === 'yes'", 60);
  await pause(1500);
  await key("n");
  await tool("area");
  /** The colours of points of the map, so far from its middle, without what is written. */
  const colours = async (points: [number, number][]) => {
    win.webContents.invalidate();
    await pause(200);
    const image = await win.webContents.capturePage();
    const [b, size] = [image.toBitmap(), image.getSize()];
    const [x, y] = await middle();
    return points.map(([dx, dy]) => {
      const o = 4 * (Math.round(((y + dy) * size.width) / 1600) * size.width + Math.round(((x + dx) * size.width) / 1600));
      return [b[o + 2], b[o + 1], b[o]];
    });
  };
  const ring = round(60, 40, 150, 95).filter((_, i) => i % 4 === 0);
  const within: [number, number][] = [[-50, 60], [160, 60], [0, 95], [60, -30]];
  const same = (a: number[][], b: number[][]) => a.every((c, i) => c.every((v, k) => Math.abs(v - b[i][k]) <= 3));
  const bare = await colours([...ring, ...within]);
  await drag(round(60, 40, 150, 95));
  check("an outline asks for a name", (await js(writing)) === true);
  await type("Low Woods");
  all = await marks();
  check("the area has its name", all.at(-1)?.text === "Low Woods" && (all.at(-1)?.line?.length ?? 0) > 8, JSON.stringify(all.at(-1)).slice(0, 160));
  // its name alone shows; its ground, in purple, while another is drawn: none may overlap
  const purple = await colours(within);
  check("while another is drawn, its ground shows in purple", purple.every((c, i) => c[1] < bare[ring.length + i][1] - 15 && c[2] > c[1]), `${JSON.stringify(purple)}, before ${JSON.stringify(bare.slice(ring.length))}`);
  await tool("write");
  check("else its name alone, no border", same(await colours([...ring, ...within]), bare));
  await tool("area");
  await drag(round(60, 40, 235, 170));
  check("no area goes round another", (await js(writing)) === false && (await js("document.querySelector('.pen-said').textContent")) === 'It runs over "Low Woods": areas cannot overlap', String(await js("document.querySelector('.pen-said').textContent")));
  await picture("refused");
  await drag(round(270, 60, 130, 90));
  await picture("beside");
  check("one drawn over its border stops there", (await js(writing)) === true);
  await type("High Meadows");
  check("both have their names", (await marks()).filter((m) => m.line?.length && m.kind === "name").length === 2);
  await picture("areas");
  await tool("write");
  await click(-160, -120);
  await type("what is up there?");
  check("a note too", (await marks()).at(-1)?.text === "what is up there?" && ((await marks()).at(-1)?.scale ?? 0) > 5, `written at ${(await marks()).at(-1)?.scale.toFixed(1)} m a pixel`);
  await key("Escape");
  await picture("paper");
  check("Esc puts the pen away first, the map stays", (await js(out)) === false && (await js("document.querySelector('.world-map').hidden")) === false);
  rows = await menu(-160, -120);
  check("a right click there offers what was written only", rows.map((r) => r[0]).join() === "Edit,Remove", rows.map((r) => r[0]).join());
  await pick("Remove");
  await key("Escape");
  check("then Esc closes the map", (await js("document.querySelector('.world-map').hidden")) === true);
  await picture("end");
  console.log(bad ? `${bad} failed` : "all as expected");
  return bad ? 1 : 0;
}
