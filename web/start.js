// The start screen: the title over the pier, and the dock where a new pup is
// made. Everything lies on the real lake, so it is placed in pixels of the art,
// counted from the middle of the screen.

import { pup } from "./wasm.js";
import { $, el, icon } from "./dom.js";
import { float, hanging, lily, logo, pad, written } from "./letters.js";
import { scale } from "./skin.js";

const root = $("#start");
const TITLE = 0;
const DOCK = 1;

/** The screen in pixels of the art, and how many of the page's each has. */
let size = { w: 640, h: 360, scale: 2 };
let step = TITLE;
/** What is written on each pad. */
const words = new Map([...root.querySelectorAll(".pad")].map((button) => [button, button.textContent]));

export const atDock = () => step === DOCK;

/** Puts the middle of a node at a place. */
function put(node, x, y) {
  node.style.left = `calc(50% + ${Math.round(x) * 2}px)`;
  node.style.top = `calc(50% + ${Math.round(y) * 2}px)`;
}

/** Two of the page's pixels for one of the art; `#start` is zoomed to fit. */
function show(node) {
  node.style.width = `${node.width * 2}px`;
  node.style.height = `${node.height * 2}px`;
  return node;
}

/** Turns a button into a lily pad. */
function leafy(button, { x, y, rx, ry, turn = 0, k, flower, aside = 0 }) {
  put(button, x, y);
  button.classList.add("pad");
  button.style.zoom = "";
  button.style.width = `${rx * 4}px`;
  button.style.height = `${ry * 4}px`;
  const key = [rx, ry, turn, k, flower, aside, words.get(button)].join();
  if (button.dataset.key === key) return;
  button.dataset.key = key;
  const { leaf, rings } = pad(rx, ry, turn);
  rings.className = "rings";
  const text = words.get(button) ?? "";
  const art = k && written(text, k);
  const label = el("span.says", {}, art ? show(art) : text);
  // What a picture says is also there to be read aloud.
  if (art) label.append(el("span.unseen", {}, text));
  const top = el("span.leaf", {}, show(leaf), label);
  label.style.left = `${aside * 2}px`;
  if (flower) {
    const bloom = show(lily());
    bloom.className = "bloom";
    bloom.style.left = `calc(50% + ${flower[0] * 2}px)`;
    bloom.style.top = `calc(50% + ${flower[1] * 2}px)`;
    top.append(bloom);
  }
  button.replaceChildren(show(rings), top);
}

/** Leaves a button as it is in the rest of the game, and as large as there. */
function plain(button, x, y, wide, picture) {
  const zoom = (scale() * 2) / size.scale;
  button.classList.remove("pad");
  button.style.zoom = zoom;
  button.style.left = `calc(50% + ${(x * 2) / zoom}px)`;
  button.style.top = `calc(50% + ${(y * 2) / zoom}px)`;
  button.style.width = `${wide}px`;
  button.style.height = "";
  const key = `${picture} ${words.get(button)}`;
  if (button.dataset.key === key) return;
  button.dataset.key = key;
  button.replaceChildren(...(picture ? [icon(picture)] : []), words.get(button) ?? "");
}

/** Writes on a button. */
export function say(button, text) {
  words.set(button, text);
  place();
}

let painted = 0;
function title(k, x, top) {
  const h1 = $("h1");
  put(h1, x, top);
  if (k === painted) return;
  painted = k;
  const { node, dots } = logo(k);
  const r = Math.max(4, Math.round(8 * k));
  h1.replaceChildren(el("span.unseen", {}, "Pup goes fishing"), show(node), ...dots.map(([dx, dy]) => {
    const dot = show(float(r));
    dot.className = "dot";
    dot.style.left = `calc(50% + ${Math.round(dx - node.width / 2) * 2}px)`;
    dot.style.top = `${Math.round(dy) * 2}px`;
    return dot;
  }));
}

let sign = "";
function name(x, y, w, h, high) {
  const node = $("#nameline");
  put(node, x, y);
  node.style.width = `${w * 2}px`;
  node.style.height = `${h * 2}px`;
  const key = [w, h, high].join();
  if (key === sign) return;
  sign = key;
  node.querySelector("canvas")?.remove();
  const art = show(hanging(w, h, high));
  art.style.top = `${-high * 2}px`;
  node.prepend(art);
}

/** Lays out the step that is shown. The world behind it is moved to match. */
function place() {
  const { w, h } = size;
  const [half, tall] = [h / 2, w < 400];
  root.classList.toggle("tall", tall);
  if (tall) {
    const k = Math.min(1, (w - 8) / 274);
    const top = Math.max(8, h * 0.06) - half;
    title(k, 0, top);
    put($("#called"), 0, top + 148 * k + 28);
    leafy($("#begin"), { x: 0, y: half - 62, rx: Math.min(62, w / 2 - 18), ry: 22, k: 0.56, flower: [w < 180 ? 34 : 45, -18] });
  } else {
    const x = Math.min(84, w / 2 - 146);
    const top = Math.max(4 - half, -170);
    const k = Math.min(1, (h - 90) / 148);
    title(k, x, top);
    const y = Math.min(104, half - 34);
    put($("#called"), x, y - 46);
    leafy($("#begin"), { x, y, rx: 62, ry: 24, k: 0.6, flower: [45, -20] });
  }

  // Where the paws of the large pup are.
  const feet = tall ? Math.min(26, half - 118) : Math.max(20, Math.min(70, half - 84));
  put($("#startstage"), 0, feet);
  if (tall) {
    // There is no room for pads to float in, so these are buttons like all others.
    name(0, feet + 39, 110, 24, 11);
    const dot = scale() / size.scale;
    const wide = Math.min(164, (w / dot - 24) / 2);
    const row = feet + 60 + 20 * dot;
    plain($("#startdice"), (-wide / 2 - 4) * dot, row, wide, "dice");
    plain($("#startmake"), (wide / 2 + 4) * dot, row, wide, "paw");
    plain($("#play"), 0, row + 58 * dot, Math.min(260, w / dot - 24));
  } else {
    leafy($("#startdice"), { x: -134, y: feet - 16, rx: 60, ry: 21, turn: 3.45, flower: [-44, -15], aside: 8 });
    leafy($("#startmake"), { x: 132, y: feet - 16, rx: 58, ry: 21, aside: -3 });
    name(0, feet + 43, 130, 26, 13);
    // Next to the sign also where there is not much room.
    if (w < 480) leafy($("#play"), { x: w / 2 - 68, y: feet + 46, rx: 64, ry: 24, k: 0.42, flower: [48, -19] });
    else leafy($("#play"), { x: Math.min(162, w / 2 - 82), y: feet + 46, rx: 78, ry: 27, k: 0.5, flower: [58, -21] });
  }

  // Its pup sits on the pier at the left, clear of the title.
  const pier = tall ? [Math.min(18, w / 8), -14] : [Math.min(92, w / 2 - 138), h < 300 ? -44 : 4];
  const view = step === DOCK ? [0, -feet] : pier;
  if (document.body.classList.contains("starting")) pup.lobby(step, ...view);
}

/** The window has another size now. */
export function fit(next) {
  size = next;
  // The art behind is never stretched unevenly, and neither is this.
  root.style.setProperty("--art", size.scale / 2);
  place();
}

let drifted = "";
/** The pads, the sign and the pup stay where they are on the lake while the view
 *  glides to them. Called for every frame. */
export function drift() {
  const way = `translate(${(pup.lobby_x() * 2).toFixed(2)}px, ${(pup.lobby_y() * 2).toFixed(2)}px)`;
  if (way !== drifted) $("#join").style.transform = drifted = way;
}

/** Goes to the title, or to the dock. */
export function go(to) {
  step = to ? DOCK : TITLE;
  root.dataset.step = to ? "dock" : "title";
  $("#join").inert = !to;
  $("#begin").inert = Boolean(to);
  place();
}
