// Pictures of the window for reviews; it also starts the checks.
import { app, type BrowserWindow } from "electron";
import * as fs from "node:fs";
import { argValue, pageErrors, pressKey, reloadPage } from "./common";
import { checkGameUi } from "./interface";
import { checkLook, checkVoices } from "./look";
import { checkNews } from "./news";
import { checkNotes } from "./notes";
import { checkScenes, checkDebug, checkGpu } from "./scenes";
import { checkSettings } from "./settings";
import { checkCross, checkLive, checkMove } from "./walks";

export async function takeShot(win: BrowserWindow, file: string): Promise<void> {
  const wrong = pageErrors(win);
  // (a graphics card that is stopped on purpose makes the page say so)
  const leave = (bad: number) => app.exit(bad || (!process.argv.includes("--shot-test-gpu") && wrong()) ? 1 : 0);
  const js = (s: string) => win.webContents.executeJavaScript(s).catch(() => undefined);
  const wait = async (test: string, s = 60) => {
    for (let i = 0; i < 4 * s && !(await js(test)); i++) await new Promise((r) => setTimeout(r, 250));
  };
  await wait("window.gameStatus === 'ready'");
  // --shot-size=1600x900: the size of the page
  const size = argValue("shot-size")?.split("x").map(Number);
  if (size) win.setContentSize(size[0], size[1]);
  if (process.argv.includes("--shot-settings-check")) {
    leave(await checkSettings(win));
    return;
  }
  // --shot-look=<name:value,...>: these settings first, e.g. tape:#2f6fae,size:130
  const lookArg = argValue("shot-look");
  if (lookArg) {
    const look = Object.fromEntries(lookArg.split(",").map((p) => p.split(":")).map(([k, v]) => [k, k === "size" ? Number(v) : v]));
    await js(`localStorage.setItem('settings', ${JSON.stringify(JSON.stringify(look))})`);
    await reloadPage(win);
  }
  if (process.argv.includes("--shot-sandbox")) {
    await js("document.querySelector('.menu-sandbox').click()");
    await wait("document.querySelector('.layers .layer') !== null");
    // --shot-world=<label start>: open that world first (e.g. "Volcano G2")
    const world = argValue("shot-world");
    if (world) {
      await js(`(() => { const p = document.querySelector('select.pick');
        const o = [...p.options].find((o) => o.textContent.startsWith(${JSON.stringify(world)}));
        if (o && p.value !== o.value) { p.value = o.value; p.dispatchEvent(new Event('change')); } })()`);
      await new Promise((r) => setTimeout(r, 500));
      await wait("document.querySelector('.layers .layer') !== null");
    }
    // --shot-layers=summit,ridge: only these layers shown
    const layers = argValue("shot-layers");
    if (layers) {
      await js(`(() => { const want = ${JSON.stringify(layers.split(","))};
        document.querySelectorAll('.layer').forEach((l) => {
          const on = want.some((w) => l.textContent.toLowerCase().startsWith(w));
          const b = l.querySelector('input');
          if (b.checked !== on) b.click();
        }); })()`);
    }
    // --shot-test[=<keys>]: the Test map tab, once its map is drawn (up to 3 min), then those
    // keys (e.g. f++ to centre on the explorer and zoom in; X for Shift+X); it prints the hash
    if (process.argv.some((a) => a.startsWith("--shot-test"))) {
      // --shot-live=x,y: a click on that point (km) of the world shown, then its live view
      // instead of the test map
      const liveAt = argValue("shot-live")?.split(",").map(Number);
      if (liveAt) {
        const code = String(await js("document.querySelector('select.pick').value"));
        const km = Number(/_S([\d.]+)/.exec(code)?.[1]);
        await js(`(() => { const c = document.querySelector('.map canvas'), r = c.getBoundingClientRect(), z = Math.min(r.width, r.height) / ${km};
          c.setPointerCapture = () => {};
          for (const t of ['pointerdown', 'pointerup']) c.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, clientX: r.left + r.width / 2 + (${liveAt[0]} - ${km / 2}) * z, clientY: r.top + r.height / 2 + (${liveAt[1]} - ${km / 2}) * z })); })()`);
      }
      await js(pressKey(liveAt ? "V" : "T"));
      const drawn = async () => {
        for (let i = 0; i < 720; i++) {
          if ((await js(`(document.querySelector('.test-port')?.dataset.drawn ?? '') !== ''`)) === true) break;
          await new Promise((r) => setTimeout(r, 250));
        }
      };
      await drawn();
      if (process.argv.includes("--shot-test-ui")) {
        leave(await checkGameUi(win));
        return;
      }
      if (process.argv.includes("--shot-test-look")) {
        leave(await checkLook(win, argValue("shot") ?? "look.png"));
        return;
      }
      if (process.argv.includes("--shot-test-news")) {
        leave(await checkNews(win, file));
        return;
      }
      if (process.argv.includes("--shot-test-finds")) {
        leave(await checkNews(win, file, true));
        return;
      }
      if (process.argv.includes("--shot-test-notes")) {
        leave(await checkNotes(win, file));
        return;
      }
      if (process.argv.includes("--shot-test-voices")) {
        leave(await checkVoices(win, argValue("shot") ?? "voices.png"));
        return;
      }
      if (process.argv.includes("--shot-test-debug")) {
        leave(await checkDebug(win));
        return;
      }
      if (process.argv.includes("--shot-test-gpu")) {
        leave(await checkGpu(win));
        return;
      }
      if (process.argv.includes("--shot-test-scenes")) {
        leave(await checkScenes(win));
        return;
      }
      if (process.argv.includes("--shot-test-live")) {
        leave(await checkLive(win));
        return;
      }
      if (process.argv.includes("--shot-test-cross")) {
        leave(await checkCross(win));
        return;
      }
      if (process.argv.includes("--shot-test-move")) {
        leave(await checkMove(win));
        return;
      }
      for (const key of argValue("shot-test") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 400));
      }
      // --shot-test-replay=<id>[,<step>]: replays that scenario, then opens that step of it
      const scene = argValue("shot-test-replay")?.split(",");
      if (scene) {
        await js(pressKey("A"));
        await js(`document.querySelector('[data-replay="${scene[0]}"]').click()`);
        await wait("document.querySelector('.scene-step') !== null");
        if (scene[1]) await js(`document.querySelectorAll('.scene-step')[${Number(scene[1]) - 1}].click()`);
        await new Promise((r) => setTimeout(r, 4000));
      }
      // --shot-test-click=0.5,0.5: a click on that point of the map
      const at = argValue("shot-test-click")?.split(",").map(Number);
      if (at) {
        await js(`(() => { const p = document.querySelector('.test-port'); const r = p.getBoundingClientRect(); p.setPointerCapture = () => {};
          for (const t of ['pointerdown', 'pointerup']) p.dispatchEvent(new PointerEvent(t, { bubbles: true, pointerId: 1, clientX: r.left + r.width * ${at[0]}, clientY: r.top + r.height * ${at[1]} })); })()`);
      }
      // --shot-test-hover=0.5,0.5: the pointer over that point in the pictures of the states
      const hoverAt = argValue("shot-test-hover")?.split(",").map(Number);
      const point = () => js(`(() => { const p = document.querySelector('.test-port'); const r = p.getBoundingClientRect();
          p.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: r.left + r.width * ${hoverAt?.[0]}, clientY: r.top + r.height * ${hoverAt?.[1]} })); })()`);
      // --shot-test-walk=76.5,82.4;78.0,79.3: puts the explorer there, one after the other
      for (const at of argValue("shot-test-walk")?.split(";") ?? []) {
        const [x, y] = at.split(",").map(Number);
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('put', { detail: [${x}, ${y}] }))`);
        await new Promise((r) => setTimeout(r, 2500));
      }
      // --shot-test-then=<keys>: keys pressed after the walk (e.g. f+ to centre there)
      for (const key of argValue("shot-test-then") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-test-hiking=<0 to 100>: this skill for the walk
      const hiking = argValue("shot-test-hiking");
      if (hiking) await js(`(() => { const e = document.querySelector('#hiking'); e.value = ${Number(hiking)}; e.dispatchEvent(new Event('input')); })()`);
      // --shot-test-sky=196,12,fog: this day, hour and weather for the walk
      const over = argValue("shot-test-sky")?.split(",");
      if (over) {
        await js(`(() => { const [d, h] = document.querySelectorAll('.live input[type=range]');
          for (const [e, v] of [[d, ${Number(over[0])}], [h, ${Number(over[1])}]]) { e.value = v; e.dispatchEvent(new Event('input')); }
          document.querySelector('[data-weather=${JSON.stringify(over[2])}]').click();
        })()`);
        await new Promise((r) => setTimeout(r, 2000));
      }
      // --shot-test-boat: a boat on the rig; --shot-test-done=<kind x y>,<used or done>;...: the
      // player used these places, or is done with them
      if (process.argv.includes("--shot-test-boat")) await js("[...document.querySelectorAll('.live button')].find((b) => b.textContent === 'Boat').click()");
      for (const at of argValue("shot-test-done")?.split(";") ?? []) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('stage', { detail: ${JSON.stringify(at.split(","))} }))`);
        await new Promise((r) => setTimeout(r, 300));
      }
      // --shot-test-legend: the legend open, at its signs
      if (process.argv.includes("--shot-test-legend")) await js("(() => { const l = document.querySelector('.legend'); l.scrollTop = 1e5; })()");
      // --shot-test-layers: every layer of the live map on
      if (process.argv.includes("--shot-test-layers")) await js("document.querySelectorAll('.test-page .layer input, .layers .layer input').forEach((b) => { if (b.offsetParent && !b.checked) b.click(); })");
      // --shot-test-on=<layer name start>,...: only these layers of the live map on
      const only = argValue("shot-test-on")?.toLowerCase().split(",");
      if (only) await js(`(() => { const want = ${JSON.stringify(only)}; for (const l of document.querySelectorAll('.layer')) { const b = l.querySelector('input'); if (b.offsetParent && b.checked !== want.some((w) => l.title.toLowerCase().startsWith(w))) b.click(); } })()`);
      // --shot-test-keep=<name>: saves the state under that name (in target/sandbox/_states)
      const keep = argValue("shot-test-keep");
      if (keep) {
        await js(`window.game.testSave(${JSON.stringify(keep)})`);
        await new Promise((r) => setTimeout(r, 500));
      }
      // --shot-test-route=76.5,82.4;78.0,79.3: draws the way through these points; with
      // --shot-test-go=<speed>[,<seconds>] the explorer walks it, for so long (else to its end)
      const route = argValue("shot-test-route")?.split(";") ?? [];
      for (const at of route) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-test-trek=<x,y>;<x,y>...: walks to these points one after the other at x60, over as
      // many squares as it takes; <file>_1.png and on: a picture after each
      const trek = argValue("shot-test-trek")?.split(";") ?? [];
      if (trek.length) await js("document.querySelector('[data-speed=\"60\"]').click()");
      for (const [n, at] of trek.entries()) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('route', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 600));
        await js(pressKey("Enter"));
        await new Promise((r) => setTimeout(r, 400));
        await wait("document.querySelector('[data-button=Move]').getAttribute('aria-pressed') !== 'true'", 100);
        await js(pressKey("f"));
        await wait("document.querySelector('.test-port').dataset.drawn === 'yes'", 60);
        await new Promise((r) => setTimeout(r, 1500));
        const said = String(await js("document.querySelector('.gui-route .route-note').textContent"));
        console.log(`trek ${n + 1}: at ${String(await js("document.querySelector('.test-port .paper-grid').dataset.at"))}, square ${String(await js("document.querySelector('.test-port').dataset.square"))}${said ? `: ${said}` : ""}`);
        fs.writeFileSync(file.replace(/\.png$/, `_${n + 1}.png`), (await win.webContents.capturePage()).toPNG());
        // (one Escape too many would leave the test map)
        for (let i = 0; i < 4 && (await js("document.querySelector('.gui-route').hidden")) === false; i++) {
          await js(pressKey("Escape"));
          await new Promise((r) => setTimeout(r, 300));
        }
      }
      // --shot-test-paper=0,4: the big paper map, zoomed out by so many steps; <file>_paper<n>.png
      for (const far of argValue("shot-test-paper")?.split(",").map(Number) ?? []) {
        await js(pressKey("m"));
        await new Promise((r) => setTimeout(r, 1000));
        for (let i = 0; i < far; i++) {
          await js(pressKey("-"));
          await new Promise((r) => setTimeout(r, 300));
        }
        await wait("document.querySelector('.world-map').dataset.drawn === 'yes'", 100);
        await new Promise((r) => setTimeout(r, 800));
        fs.writeFileSync(file.replace(/\.png$/, `_paper${far}.png`), (await win.webContents.capturePage()).toPNG());
        await js(pressKey("Escape"));
      }
      const [pace, seconds] = argValue("shot-test-go")?.split(",").map(Number) ?? [];
      if (pace) {
        await js(`document.querySelector('[data-speed="${pace}"]').click()`);
        await js(pressKey("Enter"));
        // (how smooth the walk is: the time from each frame to the next)
        await js("(() => { const f = (window.shotFrames = []); let last = 0; const t = (now) => { if (last) f.push(now - last); last = now; requestAnimationFrame(t); }; requestAnimationFrame(t); })()");
        for (let i = 0; i < 4 * (seconds || 100); i++) {
          await new Promise((r) => setTimeout(r, 250));
          if (!seconds && (await js("document.querySelector('[data-button=Move]').getAttribute('aria-pressed')")) === "false") break;
        }
        const f = ((await js("window.shotFrames")) as number[]).sort((a, b) => a - b);
        const at = (q: number) => Math.round(f[Math.min(f.length - 1, Math.floor(q * f.length))] ?? 0);
        console.log(`walk at x${pace}: ${f.length} frames; half under ${at(0.5)} ms, 95 % under ${at(0.95)}, 99 % under ${at(0.99)}, longest ${at(1)}; ${f.filter((v) => v > 50).length} over 50 ms`);
        await new Promise((r) => setTimeout(r, seconds ? 0 : 1500));
      }
      // --shot-test-again=<n>: the walk done again on 10 days, n times; --shot-test-last=<keys>
      // after it
      for (let i = 0; i < Number(argValue("shot-test-again") ?? 0); i++) {
        await js("document.querySelector('[data-again]').click()");
        await new Promise((r) => setTimeout(r, 500));
        await wait("document.querySelector('.gui-route').ariaBusy !== 'true'");
        await new Promise((r) => setTimeout(r, 1500));
      }
      // --shot-test-next=<x,y>;<x,y>: from the first point, the way to the second is drawn
      const nextWay = argValue("shot-test-next")?.split(";") ?? [];
      for (const [i, at] of nextWay.entries()) {
        await js(`document.querySelector('.test-port').dispatchEvent(new CustomEvent('${i ? "route" : "put"}', { detail: [${at.split(",").map(Number).join(", ")}] }))`);
        await new Promise((r) => setTimeout(r, 2000));
      }
      for (const key of argValue("shot-test-last") ?? "") {
        await js(pressKey(key));
        await new Promise((r) => setTimeout(r, 500));
      }
      // --shot-test-states=15,13,clear;196,22.5,clear: a picture of each day, hour and weather,
      // <file>_1.png and on
      const states = argValue("shot-test-states")?.split(";") ?? [];
      for (const [n, st] of states.entries()) {
        const [day, hour, weather] = st.split(",");
        await js(`(() => { const [d, h] = document.querySelectorAll('.live input[type=range]');
          for (const [e, v] of [[d, ${Number(day)}], [h, ${Number(hour)}]]) { e.value = v; e.dispatchEvent(new Event('input')); }
          document.querySelector('[data-weather=${JSON.stringify(weather)}]').click();
        })()`);
        if (hoverAt) await point();
        await new Promise((r) => setTimeout(r, 2000));
        win.webContents.invalidate();
        await new Promise((r) => setTimeout(r, 150));
        fs.writeFileSync(file.replace(/\.png$/, `_${n + 1}.png`), (await win.webContents.capturePage()).toPNG());
      }
      // --shot-test-save: moves the date, saves the state, goes back to the start, loads it again
      // and deletes it; prints the hash after each (the start's must come back, then the saved one)
      if (process.argv.includes("--shot-test-save")) {
        const rest = () => new Promise((r) => setTimeout(r, 2500));
        const hash = async () => String(await js("document.querySelector('[data-hash]')?.textContent"));
        const click = (text: string) => js(`(() => { const b = [...document.querySelectorAll('.live button')].find((e) => e.textContent.trim() === ${JSON.stringify(text)}); b?.click(); return !!b; })()`);
        await click("Back to the start");
        await rest();
        const start = await hash();
        await js("(() => { const e = document.querySelector('.live input[type=range]'); e.value = 40; e.dispatchEvent(new Event('input')); })()");
        await rest();
        const moved = await hash();
        await js("document.querySelector('#test-state-name').value = 'Check 1'");
        await click("Save");
        await rest();
        await click("Back to the start");
        await rest();
        const back = await hash();
        const loaded = await click("Check 1");
        await rest();
        const again = await hash();
        await click("Delete");
        await click("Really?");
        await rest();
        const gone = !(await click("Check 1"));
        const ok = start === back && moved === again && start !== moved && loaded === true && gone;
        console.log(`saved states: ${ok ? "ok" : "WRONG"} (${start} ${moved} ${back} ${again}, loaded ${String(loaded)}, deleted ${String(gone)})`);
      }
      console.log(`test map: ${String(await js("[...document.querySelectorAll('.test-box tr')].find((r) => r.textContent.startsWith('hash'))?.textContent + ' ' + document.querySelector('.test-box .about p')?.textContent"))}`);
      await new Promise((r) => setTimeout(r, 2500));
    }
    // --shot-hover=0.5,0.4: the pointer over that point of the map (shares of its picture)
    const hover = argValue("shot-hover")?.split(",").map(Number);
    if (hover) {
      await js(`(() => { const c = document.querySelector('.map canvas'); const r = c.getBoundingClientRect();
        c.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, clientX: r.left + r.width * ${hover[0]}, clientY: r.top + r.height * ${hover[1]} }));
        const k = document.querySelector('.season-key'); if (k) k.scrollIntoView({ block: 'center' }); })()`);
      await new Promise((done) => setTimeout(done, 300));
    }
    // --shot-gen[=random|custom|code]: the Map generation tab, after its preview is drawn
    if (process.argv.some((a) => a.startsWith("--shot-gen"))) {
      await js(pressKey("G"));
      const m = argValue("shot-gen");
      if (m) await js(pressKey({ random: "1", custom: "2", code: "3" }[m] ?? "2"));
      await wait("document.querySelector('.pv-img')?.getAttribute('src')?.startsWith('data:') === true");
      // --shot-click=<selector>[,<selector>...]: clicks these first (e.g. wind points), in order
      const clicks = argValue("shot-click");
      if (clicks) {
        for (const sel of clicks.split(",")) {
          await js(`document.querySelectorAll(${JSON.stringify(sel.split("#")[0])})[${Number(sel.split("#")[1] ?? 0)}]?.dispatchEvent(new MouseEvent('click', { bubbles: true }))`);
          await new Promise((r) => setTimeout(r, 400));
        }
        await new Promise((r) => setTimeout(r, 1200));
      }
      // --shot-gen-start=<code>: makes that world through the queue and waits for it (up to
      // 20 min; an end-to-end check of the tab)
      const startCode = argValue("shot-gen-start");
      if (startCode) {
        await js(`window.game.genStart(${JSON.stringify(startCode)}, "Shot test")`);
        for (let i = 0; i < 4800; i++) {
          const st: unknown = await js(`window.game.genJobs().then((j) => j.at(-1)?.state)`);
          if (st === "done" || st === "failed" || st === "cancelled") break;
          await new Promise((r) => setTimeout(r, 250));
        }
      }
    }
    // --shot-paper[=<zoom steps>]: the big paper map (drawn first if needed, up to 10 min),
    // then that many + presses
    if (process.argv.some((a) => a.startsWith("--shot-paper"))) {
      await js(pressKey("P"));
      for (let i = 0; i < 2400; i++) {
        const done: unknown = await js("document.querySelector('.paper-layer img') !== null || /could not|no bake/.test(document.querySelector('.paper-wait')?.textContent ?? '')");
        if (done === true) break;
        await new Promise((r) => setTimeout(r, 250));
      }
      // (--shot-paper-at=<x,y>: about this point, km, with the wheel, instead of the middle)
      const about = argValue("shot-paper-at")?.split(",").map(Number);
      for (let i = 0; i < Number(argValue("shot-paper") ?? 0); i++) {
        if (about) {
          await js(`(() => { const port = document.querySelector('.paper .paper-port'), r = port.getBoundingClientRect();
            window.paperAt ??= (() => { const l = document.querySelector('.paper .paper-layer').getBoundingClientRect(), k = l.width / (parseFloat(document.querySelector('.paper .paper-layer').style.width) / 50);
              return [l.left + ${about[0]} * k, l.top + ${about[1]} * k]; })();
            port.dispatchEvent(new WheelEvent('wheel', { deltaY: -1, clientX: window.paperAt[0], clientY: window.paperAt[1], bubbles: true, cancelable: true })); })()`);
          continue;
        }
        await js(pressKey("+"));
        await new Promise((r) => setTimeout(r, 100));
      }
      // --shot-grid: with the map grid
      if (process.argv.includes("--shot-grid")) await js(pressKey("G"));
    }
    // --shot-pan (with --shot-paper): drags the paper map for 3 s at four zooms and prints the
    // time between frames (the M1 gate: a 100 km world pans smoothly)
    if (process.argv.includes("--shot-pan")) {
      const res: unknown = await js(`(async () => {
        const port = document.querySelector('.paper-port'), out = [];
        const key = (k) => window.dispatchEvent(new KeyboardEvent('keydown', { key: k }));
        const frame = () => new Promise((r) => requestAnimationFrame(r));
        const r = port.getBoundingClientRect(), cx = r.left + r.width / 2, cy = r.top + r.height / 2;
        const send = (type, x, y) => port.dispatchEvent(new PointerEvent(type, { clientX: x, clientY: y, pointerId: 1, bubbles: true }));
        port.setPointerCapture = () => {};
        for (const steps of [0, 4, 4, 5]) {
          for (let i = 0; i < steps; i++) key('+');
          for (let i = 0; i < 30; i++) await frame();
          send('pointerdown', cx, cy);
          const gaps = [];
          let last = await frame();
          const t0 = last;
          while (last - t0 < 3000) {
            const a = (last - t0) / 3000 * 4 * Math.PI;
            send('pointermove', cx + 0.4 * r.width * Math.sin(a), cy + 0.4 * r.height * Math.sin(1.5 * a));
            const t = await frame();
            gaps.push(t - last);
            last = t;
          }
          send('pointerup', cx, cy);
          gaps.sort((p, q) => p - q);
          const at = (f) => gaps[Math.min(gaps.length - 1, Math.floor(f * gaps.length))].toFixed(1);
          out.push(document.querySelector('.paper-scale span').textContent + ' bar: ' + gaps.length + ' frames, median ' + at(0.5) + ' ms, 95 % ' + at(0.95) + ' ms, 99 % ' + at(0.99) + ' ms, longest ' + at(1) + ' ms');
        }
        return out.join('\\n');
      })()`);
      console.log(`pan test\n${String(res)}`);
      leave(0);
      return;
    }
    // --shot-wheel (with --shot-paper): the wheel zooms about the pointer, so the place under it
    // stays there (user, 22 Dec: the map jumped away); two points off the middle, in and out
    if (process.argv.includes("--shot-wheel")) {
      const size = win.getContentBounds();
      console.log(`wheel test at ${Math.round(win.webContents.getZoomFactor() * 100)} %`);
      const under = async (x: number, y: number) => {
        win.webContents.sendInputEvent({ type: "mouseMove", x: x + 1, y });
        win.webContents.sendInputEvent({ type: "mouseMove", x, y });
        await new Promise((r) => setTimeout(r, 150));
        const s: unknown = await js("document.querySelector('.paper-where').textContent + ' | ' + document.querySelector('.paper-layer:not(.test-port *)').style.transform");
        return { text: String(s), x: parseFloat(String(s)), y: parseFloat(String(s).split("east, ")[1] ?? "") };
      };
      let bad = 0;
      for (const [fx, fy] of [[0.4, 0.35], [0.62, 0.7]]) {
        const [x, y] = [Math.round(size.width * fx), Math.round(size.height * fy)];
        await js(pressKey("F"));
        for (const up of [1, 1, 1, 1, -1, -1]) {
          const a = await under(x, y);
          win.webContents.sendInputEvent({ type: "mouseWheel", x, y, deltaX: 0, deltaY: 120 * up });
          await new Promise((r) => setTimeout(r, 150));
          const b = await under(x, y);
          const off = Math.hypot(a.x - b.x, a.y - b.y);
          if (!(off < 0.15) || a.text.split("|")[1] === b.text.split("|")[1]) {
            bad++;
            console.log(`wheel: from ${a.text} to ${b.text}`);
          }
        }
      }
      console.log(bad ? `wheel test: FAILED, ${bad} of 12 steps` : "wheel test: the place under the pointer stays, 12 steps");
      leave(bad ? 1 : 0);
      return;
    }
    // --shot-record=<n> or --shot-record=<name start>, e.g. "longest canyon"
    const recArg = argValue("shot-record");
    const rec = Number(recArg);
    if (recArg !== undefined) {
      const pick = Number.isInteger(rec)
        ? `document.querySelectorAll('.record')[${rec}]`
        : `[...document.querySelectorAll('.record')].find((r) => r.textContent.startsWith(${JSON.stringify(recArg)}))`;
      await js(`${pick}.click()`);
      if (process.argv.includes("--shot-detail")) {
        await js(pressKey("D"));
        await wait("document.querySelector('.detail-pic img') !== null || /Could not/.test(document.querySelector('.status').textContent)");
      }
    }
  }
  // --shot-settings: the settings window over the screen shown
  // --shot-settings[=<page>]: the settings, on that page (1 to 3)
  if (process.argv.some((v) => /^--shot-settings(=|$)/.test(v))) {
    await js(pressKey("s"));
    await js(`document.querySelector('.set-tabs button:nth-child(${Number(argValue("shot-settings") ?? 1)})').click()`);
  }
  await new Promise((r) => setTimeout(r, 1500));
  // --shot-hover-ridge: the pointer put on the first ridge found on the 20 m map or the paper
  // map, to show its path
  if (process.argv.includes("--shot-hover-ridge")) {
    await js(`(() => { const t = document.querySelector('.detail-pic img') ?? document.querySelector('.paper-layer:not(.test-port *)')?.parentElement;
      if (!t) return;
      const r = t.getBoundingClientRect();
      for (let y = r.top + 4; y < r.bottom; y += 8) for (let x = r.left + 4; x < r.right; x += 8) {
        t.dispatchEvent(new PointerEvent('pointermove', { clientX: x, clientY: y, bubbles: true }));
        if (document.querySelector('.line-hover polyline')) return;
      } })()`);
    await new Promise((r) => setTimeout(r, 300));
  }
  // (a still page paints nothing, and the capture would wait for ever: ask for a frame)
  const again = setInterval(() => win.webContents.invalidate(), 200);
  fs.writeFileSync(file, (await win.webContents.capturePage()).toPNG());
  clearInterval(again);
  console.log("shot: saved", file);
  leave(0);
}
