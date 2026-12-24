// The compass of the test map: the north, and around it where the sun and the wind of the moment
// come from (user, 24 Dec). The sun's arrow goes the way its light does; the wind's is red where
// the explorer is exposed, green where sheltered (design, Game UI).
import type { TestDay } from "./api";
import { rowAt } from "./live";
import { el } from "./places";

const POINTS = ["N", "NNE", "NE", "ENE", "E", "ESE", "SE", "SSE", "S", "SSW", "SW", "WSW", "W", "WNW", "NW", "NNW"];
export const pointOf = (deg: number) => POINTS[Math.round((((deg % 360) + 360) % 360) / 22.5) % 16];

export interface Compass {
  readonly box: HTMLElement;
  show(d: TestDay, hour: number): void;
}

export function compass(): Compass {
  const box = el("div", "well test-compass");
  const dial = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  dial.setAttribute("viewBox", "-72 -72 144 144");
  dial.setAttribute("aria-hidden", "true");
  const turned = (n: number, d: string) => Array.from({ length: n }, (_, i) => `<path d="${d}" transform="rotate(${(i * 360) / n})"/>`).join("");
  // both arrows are drawn as coming from the north, then turned; the sun's stays outside the
  // wind's, so they never cover each other
  dial.innerHTML = `<g class="ring"><circle r="37"/>${turned(12, "M0 -37v4")}<path class="needle" d="M0 -17l4.5 17h-9z"/><path d="M0 17l4.5 -17h-9z"/></g>
    <g class="sun"><g transform="translate(0 -63)"><circle r="4.5"/>${turned(8, "M0 -6.5v-2.5")}</g><path d="M-6 -51l6 6l6 -6"/></g>
    <g class="wind"><path d="M0 -40v20M-6 -27l6 7l6 -7M-5 -43l5 5l5 -5M-5 -37l5 5l5 -5"/></g>`;
  const [sun, wind] = [".sun", ".wind"].map((s) => dial.querySelector(s) as SVGGElement);
  const sunText = el("div");
  const windText = el("div");
  box.append(dial, sunText, windText);
  return {
    box,
    show(d, hour) {
      const [height, bearing] = rowAt(d, hour);
      const up = height > 0;
      sun.style.display = up ? "" : "none";
      sun.setAttribute("transform", `rotate(${bearing.toFixed(1)})`);
      sun.classList.toggle("hidden-sun", !d.shadows);
      sunText.textContent = up ? `Sun ${pointOf(bearing)}, ${Math.round(height)}° up` : "Sun down";
      sunText.title = up && !d.shadows ? "Behind the clouds: no shadows" : "";
      wind.setAttribute("transform", `rotate(${d.wind_from})`);
      wind.classList.toggle("sheltered", d.sheltered);
      windText.textContent = `Wind ${pointOf(d.wind_from)}, ${d.sheltered ? "sheltered" : "exposed"}`;
      windText.title = "The world's prevailing wind: its force and its changes come with the simulated weather";
    },
  };
}
