// A colour picker made of big pixels: a square for strength and brightness, a
// bar for the hue, a field for the exact number and ready colours. It is a part
// of the window it is used in, so it never lies over what is being coloured.

import { el } from "./dom.js";

const [W, H] = [24, 14];
const READY = [
  0x2a2232, 0x4a2f28, 0x7b4b32, 0xb9713f, 0xd98a45, 0xe9d3a6, 0xfff6e2, 0xffffff,
  0x5f6674, 0x9a9ca8, 0xc5cbd3, 0xc8453c, 0xf08a3c, 0xf2be4b, 0xf7e98a, 0x6dbb5a,
  0x3e8f6a, 0x5fc4cf, 0x3f74bd, 0x2c3a5a, 0x6a5bc0, 0xb478d8, 0xf29bb2, 0xe85d9b,
];

export const css = (rgb) => `#${rgb.toString(16).padStart(6, "0")}`;

function toRgb(h, s, v) {
  const channel = (n) => {
    const k = (n + h * 6) % 6;
    return Math.round(255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1))));
  };
  return (channel(5) << 16) | (channel(3) << 8) | channel(1);
}

function toHsv(rgb) {
  const [r, g, b] = [rgb >> 16, (rgb >> 8) & 255, rgb & 255].map((c) => c / 255);
  const top = Math.max(r, g, b);
  const range = top - Math.min(r, g, b);
  if (!range) return [0, 0, top];
  const turn = top === r ? (g - b) / range : top === g ? 2 + (b - r) / range : 4 + (r - g) / range;
  return [((turn + 6) % 6) / 6, range / top, top];
}

let [h, s, v] = [0, 0, 0];
let shown = -1;
let choose = () => {};
let done = () => {};

const square = el("canvas.square", { width: W, height: H, tabIndex: 0, "aria-label": "Strength and brightness. Use the arrow keys." });
const hue = el("input.hue", { type: "range", min: 0, max: 359, "aria-label": "Hue" });
const code = el("input", { maxLength: 7, spellcheck: false, autocomplete: "off", "aria-label": "Colour code" });
const mine = el("div.ready");
const ready = el("div.ready");
const more = el("button.more", { type: "button" });
export const box = el("div", { id: "picker", role: "group", "aria-label": "Colour" },
  square, hue,
  el("div.colours", {}, el("small", {}, "On your pup"), mine, el("small", {}, "Ready colours"), ready),
  el("div.row", {}, code, more, el("button.main", { type: "button", onclick: () => done() }, "OK")));

/** The square for one hue, kept because dragging in it does not change the hue. */
const back = el("canvas", { width: W, height: H });
let backHue = -1;

function paintBack() {
  if (backHue === h) return;
  backHue = h;
  const c = back.getContext("2d");
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      c.fillStyle = css(toRgb(h, x / (W - 1), 1 - y / (H - 1)));
      c.fillRect(x, y, 1, 1);
    }
  }
}

function show() {
  paintBack();
  const c = square.getContext("2d");
  c.drawImage(back, 0, 0);
  const [x, y] = [Math.round(s * (W - 1)), Math.round((1 - v) * (H - 1))];
  c.strokeStyle = v > 0.6 && s < 0.6 ? "#2E2A3F" : "#FFFDF4";
  c.lineWidth = 1;
  c.strokeRect(x - 0.5, y - 0.5, 2, 2);
  hue.value = Math.round(h * 360) % 360;
  if (document.activeElement !== code) code.value = css(shown);
  for (const chip of box.querySelectorAll(".ready button")) chip.classList.toggle("here", chip.rgb === shown);
}

function set(...next) {
  [h, s, v] = next;
  shown = toRgb(h, s, v);
  show();
  choose(shown);
}

/** Shows one exact colour. */
export function match(rgb) {
  if (rgb === shown) return;
  shown = rgb;
  const next = toHsv(rgb);
  // Greys have no hue; keep the one the bar shows.
  [h, s, v] = next[1] ? next : [h, 0, next[2]];
  show();
}

function pick(rgb) {
  match(rgb);
  choose(rgb);
}

function point(e) {
  if (!(e.buttons & 1)) return;
  const r = square.getBoundingClientRect();
  const part = (at, from, long) => Math.min(1, Math.max(0, (at - from) / long));
  set(h, part(e.clientX, r.left, r.width), 1 - part(e.clientY, r.top, r.height));
}

square.onpointerdown = (e) => { square.setPointerCapture(e.pointerId); point(e); };
square.onpointermove = point;
square.onkeydown = (e) => {
  const move = { ArrowLeft: [-0.05, 0], ArrowRight: [0.05, 0], ArrowUp: [0, 0.05], ArrowDown: [0, -0.05] }[e.key];
  if (!move) return;
  e.preventDefault();
  const keep = (n) => Math.min(1, Math.max(0, n));
  set(h, keep(s + move[0]), keep(v + move[1]));
};
hue.oninput = () => set(hue.value / 360, s, v);
code.oninput = () => {
  const found = /^#?([0-9a-f]{6})$/i.exec(code.value.trim());
  if (found) pick(parseInt(found[1], 16));
};
code.onkeydown = (e) => {
  if (e.key !== "Enter") return;
  // Or it would also press the button that gets the keyboard back.
  e.preventDefault();
  done();
};
code.onblur = () => { code.value = css(shown); };

const chips = (colors) => colors.map((rgb) => el("button", {
  type: "button", rgb, title: css(rgb), "aria-label": css(rgb), style: `background:${css(rgb)}`,
  onclick: () => pick(rgb),
}));

ready.append(...chips(READY));

/** Starts with the colour `now`. `onPick` gets every colour that is tried and
 *  `onDone` is called by the button; `extra` is one more button, if any:
 *  its label and what it does. */
export function pickColor({ now, used, extra, onPick, onDone }) {
  [choose, done] = [onPick, onDone];
  mine.replaceChildren(...chips(used.slice(0, 12)));
  mine.scrollLeft = ready.scrollLeft = 0;
  more.hidden = !extra;
  if (extra) [more.textContent, more.onclick] = extra;
  shown = -1;
  match(now);
}
