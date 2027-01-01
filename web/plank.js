// The menu: a paw in the corner that works anywhere, and the small plank it
// brings up, with everything that can be opened standing on it. The things are
// painted here, pixel by pixel, like the toys and props of the world.

import { $, el, saved } from "./dom.js";
import { face } from "./wasm.js";

const INK = "#1E1A2E";
const rgb = (color) => [1, 3, 5].map((n) => parseInt(color.slice(n, n + 2), 16));
const hex = (values) => `#${values.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, "0")).join("")}`;
const mix = (from, to, t) => hex(rgb(from).map((v, n) => v + (rgb(to)[n] - v) * t));
/** A colour in the shade (less than 100) or in the light (more). */
const shade = (color, much) => (much <= 100 ? mix(INK, color, much / 100) : mix(color, "#FFF8E8", (much - 100) / 100));
const pick = (tones, v) => tones[Math.max(0, Math.min(tones.length - 1, Math.floor(v)))];
/** How light a ball is at a point of it, from the upper left to the lower right. */
const roundness = (dx, dy) => (-dx * 0.45 - dy * 0.72 + Math.sqrt(Math.max(0, 1 - dx * dx - dy * dy)) * 0.52 + 0.62) * 2.9;
const spell = (lines, colors) => (set) => lines.forEach((line, y) => [...line].forEach((letter, x) => colors[letter] && set(x + 1, y + 1, colors[letter])));
const GOLD = ["#8E5A3A", "#C98438", "#F0B044", "#FFD873", "#FFF3BE"];
const STEEL = ["#574A80", "#8072A8", "#AA9CCB", "#D3C8E6", "#F8F2FB"];

/** Width, height, and what paints each of them with `set(x, y, colour)`. */
const THINGS = {
  book: [19, 16, spell([
    ".VVVVVVVVVVVVVV..", "dVvvvvvvvvvvvvvp.", "dVvvvvvvvvvvvvvpq", "dvvvvvggvvvvvvvpq", "dvvvgFFFFgvvggvpq", "dvvFFffffFfgfgvpq", "dvgfeffffffffvvpq", "dvvffffffggfgvvpq", "dvvvggffggvvggvpq", "dvvvvvggvvvvvvupq", "dvvvvvvvvvvvvuupq", "duuuuuuuuuuuuuupq", ".dppppppprpppppqq", "..qqqqqqqrqqqqq.."],
    { V: "#BDB2F4", v: "#9387DC", u: "#7566C2", d: "#5D4F9F", F: "#FFEDA6", f: "#FFD062", g: "#CC8A34", e: "#3A2342", p: "#FFF6E2", q: "#DCC6BC", r: "#EC7867" })],
  pups: [23, 18, (set) => {
    const one = (ox, oy, lines, c) => lines.forEach((l, y) => [...l].forEach((ch, x) => c[ch] && set(ox + x, oy + y, c[ch])));
    // Behind: a violet one with hanging ears. In front: an orange one with upright ears.
    one(11, 1, ["..hhhhhhh..", ".hhhaaahhh.", "uhhaaaaaahu", "uaaaaaaaaau", "uaakaaakaau", "udakwnwkadu", "udcwwwwwcdu", ".u.awwwa.u.", "...aaaaa...", "..aawwwaa..", "..aawwwaa..", "..daawaad..", "..dd...dd.."], { h: "#C8B4F2", a: "#A48DDC", u: "#6F589F", d: "#7D66B4", k: "#2A1F36", w: "#F6EBFA", n: "#4A3552", c: "#F2A0B8" });
    for (let y = 3; y < 17; y++) for (let x = 11; x < 12; x++) set(x, y, null);
    one(1, 3, [".o.......o.", "oro.....oro", "orohhhhhoro", "ohhoooooooo", "oooooooooos", "ookoooooks.", "ookownwoks.", "scwwwwwwcs.", ".swwwwwws..", "..ooooos...", ".ooowwoos..", ".ooowwoos..", ".ss...ss..."], { h: "#FFD79A", o: "#F2A35E", s: "#C47348", r: "#F3A7A0", k: "#2A1F36", w: "#FFF6E2", n: "#4A2A32", c: "#EC7867" });
  }],
  ball: [17, 17, (set) => {
    const turned = 2.6, cap = [Math.sin(turned) * 3.6, Math.cos(turned) * 2.4 - 1];
    for (let y = -7; y <= 7; y++) for (let x = -7; x <= 7; x++) {
      if (x * x + y * y > 50) continue; const [ax, ay] = [x - cap[0], y - cap[1]], part = ((Math.floor((Math.atan2(ay, ax) + turned) / (Math.PI / 3)) % 6) + 6) % 6, l = x + y * 1.3;
      set(8 + x, 8 + y, shade(ax * ax + ay * ay < 3 ? "#FFF6E2" : { 0: "#E8675A", 2: "#F7CB55", 4: "#4FA8B8" }[part] ?? "#FFF6E2", l < -8 ? 128 : l > 7 ? 70 : l > 3.5 ? 86 : 100));
    }
  }],
  isle: [23, 21, (set) => {
    for (let x = 1; x < 22; x++) {
      const far = (x - 11) / 10.5, thick = Math.sqrt(Math.max(0, 1 - far * far)), deep = Math.round(thick * 5 + Math.max(0, 1 - Math.abs(x - 10) / 7) * 4 + [0, 1, 0, 2, 1, 0, 1][x % 7]);
      for (let y = 0; y < deep; y++) set(x, 12 + y, ["#8A5A62", "#A8685C", "#C98A6C"][x < 8 ? (y < 2 ? 2 : 1) : x < 14 ? (y < 3 ? 1 : 0) : 0]);
      for (let y = -Math.round(thick * 2); y <= 1; y++) set(x, 11 + y, y === 1 ? (x % 3 ? "#4C8A50" : "#6BAA58") : x < 9 && y < 0 ? "#C2EB93" : x > 15 ? "#6BAA58" : "#8FCB6A");
    }
    for (let y = 6; y < 11; y++) { set(8, y, "#A8685C"); set(9, y, "#7B4752"); }
    for (let y = -4; y <= 4; y++) for (let x = -5; x <= 5; x++) if ((x / 5.3) ** 2 + (y / 4.4) ** 2 <= 1) set(8 + x, 5 + y, pick(["#A8527E", "#D06F92", "#F094A6", "#FFBFC0", "#FFE4DA"], roundness(x / 5.3, y / 4.4)));
    spell(["..r..", ".rRr.", "rRrrr", ".wwd.", ".wkd."], { R: "#FFB39B", r: "#EC7867", w: "#FFF3DA", d: "#DCC0B0", k: "#7B4752" })((x, y, c) => set(x + 13, y + 5, c));
  }],
  horn: [20, 18, (set) => {
    // A brass horn that lies with its mouth towards you on the right; a red ribbon is tied around it.
    for (let x = 0; x <= 12; x++) { const r = 1.1 + (x / 12) ** 2.2 * 5.6, cy = 9.5 - x * 0.06; for (let y = Math.ceil(cy - r); y <= cy + r; y++) set(x + 1, y, pick(GOLD, 3.9 - ((y - cy + r) / (2 * r)) * 3.6)); }
    for (let y = -8; y <= 8; y++) for (let x = -4; x <= 4; x++) { const d = (x / 4.1) ** 2 + (y / 7.6) ** 2; if (d > 1) continue; const inner = (x / 2.7) ** 2 + (y / 5.9) ** 2; set(14 + x, 9 + y, inner > 1 ? pick(GOLD, x - y > 4 ? 4 : y < 0 ? 4 : y < 5 ? 3 : 2) : x < -0.5 || y < -3 ? "#6B3A40" : inner > 0.45 ? "#A9633A" : "#8E4C3C"); }
    set(0, 8, GOLD[3]); set(0, 9, GOLD[2]); set(0, 10, GOLD[1]);
    for (const [x, y, c] of [[5, 8, "#FFB39B"], [5, 9, "#EC7867"], [5, 10, "#AC4453"], [4, 11, "#EC7867"], [3, 12, "#EC7867"], [3, 13, "#AC4453"], [6, 11, "#EC7867"], [6, 12, "#EC7867"], [7, 13, "#AC4453"]]) set(x, y, c);
  }],
  cog: [19, 20, (set) => {
    const solid = (x, y) => { const [dx, dy] = [x - 9, y - 9], r = Math.hypot(dx, dy), a = Math.atan2(dy, dx); return r >= 2.9 && (r <= 6.3 || (r <= 8.4 && Math.cos(a * 8) > 0.1)); };
    for (let y = 0; y < 20; y++) for (let x = 0; x < 19; x++) if (solid(x, y - 2) || solid(x, y - 1)) set(x, y, STEEL[0]);
    for (let y = 0; y < 19; y++) for (let x = 0; x < 19; x++) if (solid(x, y)) {
      const r = Math.hypot(x - 9, y - 9), ring = r > 4.3 && r < 5.6, up = !solid(x, y - 1) || !solid(x - 1, y);
      set(x, y, STEEL[up ? 4 : ring ? (x + y < 18 ? 1 : 2) : x + y < 15 ? 3 : 2]);
    }
  }],
  hammer: [19, 19, (set) => {
    for (let n = 0; n < 11; n++) for (let k = 0; k < 3; k++) set(9 - n + k + 3, 7 + n, ["#E0A06C", "#C07E56", "#8E5A3A"][k]);
    for (let y = 0; y < 7; y++) for (let x = 0; x < 14; x++) {
      if ((y === 0 && x < 2) || (y === 6 && x > 11) || (x > 10 && y > 4)) continue;
      set(4 + x, 1 + y, STEEL[y === 0 ? 4 : y < 3 ? 3 : y < 5 ? 2 : 1]);
    }
    for (let y = 0; y < 7; y++) set(7, 1 + y, STEEL[1]);
  }],
};

/** A hand mirror that shows the face of the player's own pup. */
function mirror(id) {
  const seen = id ? face(id).getContext("2d").getImageData(0, 0, 28, 28).data : new Uint8ClampedArray(28 * 28 * 4);
  return [21, 24, (set) => {
    for (let y = -10; y <= 10; y++) for (let x = -10; x <= 10; x++) {
      const r = Math.hypot(x, y);
      if (r > 9.3) continue;
      if (r > 7.4) {
        set(10 + x, 10 + y, pick(GOLD, r > 8.4 ? 2.6 - (x + y) * 0.17 : 2 + (x + y) * 0.14));
        continue;
      }
      const n = ((16 + y) * 28 + 14 + x) * 4;
      set(10 + x, 10 + y, seen[n + 3] ? hex([...seen.subarray(n, n + 3)]) : x + y < -4 ? "#EAF8FF" : x + y < 4 ? "#C4E2F6" : "#A3C6EA");
      if (r < 6.6 && (x + y === -8 || x + y === -7)) set(10 + x, 10 + y, "#FFFFFF");
    }
    for (let y = 19; y < 22; y++) for (let n = 0; n < 3; n++) set(9 + n, y, GOLD[3 - n]);
    for (let x = 8; x <= 12; x++) set(x, 22, GOLD[x < 10 ? 4 : x < 12 ? 2 : 1]);
    set(10, 23, GOLD[1]);
  }];
}

/** Paints a thing with a dark line in its own colours around it. */
function draw([w, h, paint]) {
  const dots = new Map();
  const key = (x, y) => y * 4096 + x;
  paint((x, y, color) => (color ? dots.set(key(x, y), color) : dots.delete(key(x, y))));
  const canvas = el("canvas", { width: w + 2, height: h + 2, style: `width:${(w + 2) * 2}px;height:${(h + 2) * 2}px` });
  const c = canvas.getContext("2d");
  for (let y = -1; y <= h; y++) for (let x = -1; x <= w; x++) {
    const own = dots.get(key(x, y));
    const beside = own ?? [[0, 1], [0, -1], [1, 0], [-1, 0]].map(([a, b]) => dots.get(key(x + a, y + b))).find(Boolean);
    if (!beside) continue;
    c.fillStyle = own ?? mix(INK, beside, 0.34);
    c.fillRect(x + 1, y + 1, 1, 1);
  }
  return canvas;
}

// --- the plank -----------------------------------------------------------------

/** Pieces for plank.css: the wood, the shadow under a thing, and the tail of
 *  the bubble to write in. */
function piece(name, w, h, paint) {
  const canvas = el("canvas", { width: w, height: h });
  const c = canvas.getContext("2d");
  paint((color, x, y, bw = 1, bh = 1) => { c.fillStyle = color; c.fillRect(x, y, bw, bh); });
  document.documentElement.style.setProperty(`--${name}`, `url(${canvas.toDataURL()})`);
}
piece("plank", 32, 12, (box) => {
  box("#3A2342", 1, 0, 30, 12);
  box("#3A2342", 0, 1, 32, 10);
  box("#D9986E", 1, 1, 30, 10);
  box("#F4C79A", 1, 1, 30);
  box("#A8685C", 1, 9, 30, 2);
  for (const x of [3, 27]) { box("#7B4752", x, 5, 2, 2); box("#FFE6C8", x, 5); }
});
piece("thing-shadow", 22, 5, (box) => [14, 20, 22, 20, 14].forEach((w, y) => box("rgb(58 35 66 / 42%)", 11 - w / 2, y, w)));
piece("tail-art", 8, 5, (box) => [[8, 6], [7, 5], [5, 3], [3, 1], [1, 0]].forEach(([out, inner], y) => {
  box("#3A2342", Math.round(4 - out / 2), y, out);
  if (inner) box("#FFFBF0", Math.round(4 - inner / 2), y, inner);
}));

/** What stands on it: what it opens, its picture, its name and its key. */
const ROW = [
  ["creator", null, "My pup", "C"], ["people", "pups", "Pups here", "P"], ["toys", "ball", "Toys", "T"], ["book", "book", "Fish book", "B"],
  ["isles", "isle", "Isles", "I"], ["mute", "horn", "Sound", "M"], ["options", "cog", "Options", "O"], ["build", "hammer", "Build", "H"],
];
const plank = $("#plank");
const paw = $("#paw");
const things = Object.fromEntries(ROW.map(([name, picture, label, key]) => [name, el("button.thing", { type: "button", "data-thing": name, "aria-label": label },
  picture ? draw(THINGS[picture]) : draw(mirror(0)), el("b.lined", { "aria-hidden": "true" }, el("span", {}, label), el("kbd", {}, key)))]));
plank.append(...Object.values(things));
things.build.hidden = true;

export const isOpen = () => document.body.classList.contains("menu");

/** Set by main.js: { choose(name), opened(), closed() }. */
let game;
export function connect(it) {
  game = it;
  for (const [name, button] of Object.entries(things)) {
    button.onclick = () => {
      // Sound is only switched, so the plank stays.
      if (name !== "mute") close();
      game.choose(name);
    };
  }
}

/** `byKey` gives the first thing the keyboard. */
export function open(byKey = false) {
  document.body.classList.add("menu");
  game.opened();
  paw.setAttribute("aria-expanded", true);
  paw.classList.remove("fresh");
  saved.set("pawed", true);
  // Not all of them are there while building.
  if (byKey) Object.values(things).find((thing) => thing.offsetParent)?.focus();
}

export function close() {
  if (!isOpen()) return;
  const had = plank.contains(document.activeElement);
  document.body.classList.remove("menu");
  paw.setAttribute("aria-expanded", false);
  if (had) game.closed();
}

// The mouse takes over from the keyboard.
plank.addEventListener("pointermove", (e) => {
  const held = document.activeElement;
  if (e.pointerType === "mouse" && plank.contains(held) && !held.contains(e.target)) held.blur();
});

/** Until then the paw does nothing. */
let rests = 0;
export const rest = (ms) => { rests = performance.now() + ms; };
paw.onclick = () => (isOpen() ? close() : performance.now() > rests && open());
// Nobody has to be told about it twice.
if (!saved.get("pawed", false)) paw.classList.add("fresh");

export function setFace(id) {
  things.creator.querySelector("canvas").replaceWith(draw(mirror(id)));
}

/** Another name for a thing, as what it does changes. */
export function rename(name, label) {
  things[name].setAttribute("aria-label", label);
  const words = things[name].querySelector("span");
  if (words.textContent !== label) words.textContent = label;
}

export function setSound(on) {
  things.mute.setAttribute("aria-pressed", !on);
  rename("mute", on ? "Sound" : "Muted");
}

/** New fish are in the book. */
export function setNews(news) {
  things.book.classList.toggle("news", news);
  paw.classList.toggle("news", news);
}

/** The pup may build here. */
export function allowBuilding(may) {
  document.body.classList.toggle("mayBuild", may);
  things.build.hidden = !may;
}

export function setBuilding(on) {
  things.build.setAttribute("aria-pressed", on);
  rename("build", on ? "Done building" : "Build");
}
