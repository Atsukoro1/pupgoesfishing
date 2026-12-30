// A colour picker made of big pixels: a square for strength and brightness, a
// bar for the hue, a field for the exact number and ready colours.

import { el } from "./dom.js";

const [W, H] = [24, 14];
const READY = [
  0x2a2232, 0x4a2f28, 0x7b4b32, 0xb9713f, 0xd98a45, 0xe9d3a6, 0xfff6e2, 0xffffff,
  0x5f6674, 0x9a9ca8, 0xc5cbd3, 0xc8453c, 0xf08a3c, 0xf2be4b, 0xf7e98a, 0x6dbb5a,
  0x3e8f6a, 0x5fc4cf, 0x3f74bd, 0x2c3a5a, 0x6a5bc0, 0xb478d8, 0xf29bb2, 0xe85d9b,
];

const css = (rgb) => `#${rgb.toString(16).padStart(6, "0")}`;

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
let choose = () => {};

const square = el("canvas.square", { width: W, height: H, tabIndex: 0, "aria-label": "Strength and brightness. Use the arrow keys." });
const hue = el("input.hue", { type: "range", min: 0, max: 359, "aria-label": "Hue" });
const code = el("input", { maxLength: 7, spellcheck: false, "aria-label": "Colour code" });
const chip = el("i.chip");
const mine = el("div.ready");
const ready = el("div.ready");
const box = el("div", { id: "picker", popover: "auto" },
  square, hue, el("div.row", {}, chip, code),
  el("small", {}, "On your pup"), mine, el("small", {}, "Ready colours"), ready);

function show(typing = false) {
  const c = square.getContext("2d");
  for (let y = 0; y < H; y++) {
    for (let x = 0; x < W; x++) {
      c.fillStyle = css(toRgb(h, x / (W - 1), 1 - y / (H - 1)));
      c.fillRect(x, y, 1, 1);
    }
  }
  const [x, y] = [Math.round(s * (W - 1)), Math.round((1 - v) * (H - 1))];
  c.strokeStyle = v > 0.6 && s < 0.6 ? "#2E2A3F" : "#FFFDF4";
  c.lineWidth = 1;
  c.strokeRect(x - 0.5, y - 0.5, 2, 2);
  hue.value = Math.round(h * 360) % 360;
  chip.style.background = css(toRgb(h, s, v));
  if (!typing) code.value = css(toRgb(h, s, v));
}

function set(next, typing) {
  [h, s, v] = next;
  show(typing);
  choose(toRgb(h, s, v));
}

function take(rgb) {
  const next = toHsv(rgb);
  // Greys have no hue; keep the one the bar shows.
  if (!next[1]) next[0] = h;
  return next;
}

function point(e) {
  if (!(e.buttons & 1)) return;
  const r = square.getBoundingClientRect();
  const part = (at, from, long) => Math.min(1, Math.max(0, (at - from) / long));
  set([h, part(e.clientX, r.left, r.width), 1 - part(e.clientY, r.top, r.height)]);
}

square.onpointerdown = (e) => { square.setPointerCapture(e.pointerId); point(e); };
square.onpointermove = point;
square.onkeydown = (e) => {
  const move = { ArrowLeft: [-0.05, 0], ArrowRight: [0.05, 0], ArrowUp: [0, 0.05], ArrowDown: [0, -0.05] }[e.key];
  if (!move) return;
  e.preventDefault();
  const keep = (n) => Math.min(1, Math.max(0, n));
  set([h, keep(s + move[0]), keep(v + move[1])]);
};
hue.oninput = () => set([hue.value / 360, s, v]);
code.oninput = () => {
  const found = /^#?([0-9a-f]{6})$/i.exec(code.value.trim());
  if (found) set(take(parseInt(found[1], 16)), true);
};

const chips = (colors) => colors.map((rgb) => el("button", {
  type: "button", title: css(rgb), "aria-label": css(rgb), style: `background:${css(rgb)}`,
  onclick: () => set(take(rgb)),
}));

ready.append(...chips(READY));

/** Opens next to `anchor`; `onPick` gets every colour that is tried. */
export function pickColor(anchor, now, used, onPick) {
  choose = onPick;
  [h, s, v] = take(now);
  mine.replaceChildren(...chips(used.slice(0, 16)));
  // Next to the button, because only the open window can be clicked.
  anchor.parentNode.append(box);
  box.showPopover();
  show();
  const zoom = Number(getComputedStyle(document.documentElement).getPropertyValue("--zoom")) || 1;
  const at = anchor.getBoundingClientRect();
  const { width, height } = box.getBoundingClientRect();
  const left = Math.min(at.left, innerWidth - width - 12);
  const top = at.bottom + 10 + height > innerHeight ? Math.max(12, innerHeight - height - 12) : at.bottom + 10;
  box.style.left = `${Math.max(12, left) / zoom}px`;
  box.style.top = `${top / zoom}px`;
}
