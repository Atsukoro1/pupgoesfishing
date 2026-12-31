// Small pictures of isles adrift in the sky, painted pixel by pixel like the
// frames in skin.js. They stand in the window where one travels.

const INK = "#3A2342";
const EARTH = ["#B07A78", "#8E5C70", "#6D4566", "#4F3156"];
/** Grass from light to dark, its drips over the edge, and two kinds of leaves,
 *  for every climate. */
const CLIMATES = [
  { grass: ["#FFCFA6", "#F6A98C", "#E48678", "#C4606A"], leaves: [["#FFE0C0", "#F7A992", "#DE7479", "#A84C66"], ["#FFEDB8", "#F9C67C", "#E89A58", "#B4664C"]] },
  { grass: ["#EBD7F7", "#CDB0EA", "#AA8CD8", "#8164B4"], leaves: [["#FFE3F2", "#F2B4D6", "#CF82B8", "#8E5596"], ["#F3DFF9", "#C9A8E8", "#9C7ACD", "#644A98"]] },
  { grass: ["#F2FBFF", "#C6E3F3", "#98C0E4", "#6A8FC8"], leaves: [["#F4FCFF", "#BFDFF2", "#8AB2DE", "#5674B0"], ["#E2F6D8", "#9BD9B4", "#5BAF98", "#2F7480"]] },
];
const WATER = ["#D8F4F0", "#8FD8D4", "#5AAFC4", "#4079AE"];
const SKIES = [
  ["#8C86D8", "#A79BE2", "#C6AFE8", "#E6C3E0", "#FBD6CE", "#FFE3C0"],
  ["#5F55A8", "#7A6CC0", "#9A86D2", "#BBA2E0", "#DBBFEA", "#F3DAEC"],
  ["#6A8AD0", "#86A8E0", "#A5C6EC", "#C3DEF4", "#DDEFF9", "#F2FAFC"],
];

/** The same number for the same place every time, from 0 to 1. */
const chance = (x, y, seed) => {
  let h = Math.imul(x * 374761393 + y * 668265263 + seed * 1274126177, 1103515245);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return ((h ^ (h >>> 16)) >>> 0) / 2 ** 32;
};
/** The same, but neighbours are alike. */
const wave = (x, seed) => {
  const [at, part] = [Math.floor(x), x - Math.floor(x)];
  const soft = part * part * (3 - 2 * part);
  return chance(at, 0, seed) * (1 - soft) + chance(at + 1, 0, seed) * soft;
};

function paper(w, h) {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [w, h];
  const c = canvas.getContext("2d");
  const box = (color, x, y, bw = 1, bh = 1) => { c.fillStyle = color; c.fillRect(Math.round(x), Math.round(y), bw, bh); };
  return { canvas, c, box };
}

/** A line in ink around everything that is painted. */
function outline({ canvas, c, box }) {
  const { width: w, height: h } = canvas;
  const { data } = c.getImageData(0, 0, w, h);
  const solid = (x, y) => x >= 0 && y >= 0 && x < w && y < h && data[(y * w + x) * 4 + 3] > 0;
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    if (!solid(x, y) && (solid(x - 1, y) || solid(x + 1, y) || solid(x, y - 1) || solid(x, y + 1))) box(INK, x, y);
  }
}

/** A round thing with light from the top left. */
function ball(box, cx, cy, r, tones) {
  for (let y = Math.floor(cy - r); y <= cy + r; y++) for (let x = Math.floor(cx - r); x <= cx + r; x++) {
    const [dx, dy] = [(x - cx) / r, (y - cy) / r];
    if (dx * dx + dy * dy > 1) continue;
    const light = dx * 0.5 + dy * 0.8 + ((x + y) % 2) * 0.12;
    box(tones[light < -0.55 ? 0 : light < 0.1 ? 1 : light < 0.6 ? 2 : 3], x, y);
  }
}

function tree(box, x, y, r, tones) {
  box("#6B4058", x - 1, y - r, 2, r + 1);
  box("#8E5C70", x - 1, y - r, 1, r);
  for (const [dx, dy, part] of [[-0.6, -1.1, 0.72], [0.65, -1.15, 0.68], [0, -1.7, 0.85]]) ball(box, x + dx * r, y + dy * r, r * part, tones);
}

/** The door that leads from one isle to the other. */
function door(box, x, y) {
  box(INK, x - 5, y - 13, 10, 14);
  box("#F0DBAE", x - 4, y - 12, 8, 13);
  box("#B98F6B", x + 3, y - 11, 1, 12);
  box("#8C80D6", x - 3, y - 11, 6, 12);
  box("#C9BCF4", x - 2, y - 10, 2, 8);
  box("#FFF6D0", x, y - 7, 2, 2);
  box("#E7DCFF", x - 3, y, 6, 1);
}

/**
 * An isle that is `half` pixels wide to each side. `seed` decides about its
 * shape and what grows on it, `lake` makes it the one where everybody fishes.
 */
export function isle(half, { climate = 0, seed = 1, lake = false } = {}) {
  const [w, up] = [half * 2 + 10, Math.round(half * 0.36) + 24];
  const flat = Math.max(5, half * 0.3);
  const deep = half * 0.72;
  const it = paper(w, Math.round(up + flat + deep + 5));
  const { box, canvas } = it;
  const { grass, leaves } = CLIMATES[climate] ?? CLIMATES[0];
  const cx = w / 2;
  const reach = (x) => Math.sqrt(Math.max(0, 1 - ((x + 0.5 - cx) / half) ** 2));
  const front = (x) => up + reach(x) * flat * (0.86 + wave(x / 7, seed) * 0.28);
  const back = (x) => up - reach(x) * flat * (0.86 + wave(x / 6, seed + 9) * 0.28);

  for (let x = 0; x < w; x++) {
    if (!reach(x)) continue;
    const [top, edge] = [Math.round(back(x)), Math.round(front(x))];
    // The rock below hangs in points.
    const point = 1 - Math.abs((x + 0.5 - cx) / half) ** 1.5;
    const rock = Math.round(deep * point * (0.5 + 0.62 * wave(x / 4.6, seed + 3)));
    const across = (x - cx) / half;
    for (let y = 0; y < rock; y++) {
      const dark = y / deep + across * 0.4 + (wave(x / 2.1, seed + 5) - 0.5) * 0.7;
      box(EARTH[dark < -0.1 ? 0 : dark < 0.3 ? 1 : dark < 0.62 ? 2 : 3], x, edge + y);
    }
    for (let y = top; y <= edge; y++) {
      const far = (y - top) / Math.max(1, edge - top);
      const n = chance(x, y, seed);
      box(grass[n < 0.07 ? 0 : n > 0.93 ? 2 : far < 0.24 && (x + y) % 2 ? 0 : 1], x, y);
    }
    // Grass hangs over the edge.
    const drip = 1 + Math.round(wave(x / 1.7, seed + 7) * 3);
    box(grass[2], x, edge, 1, Math.min(2, rock));
    box(grass[3], x, edge + 2, 1, Math.min(drip, Math.max(0, rock - 2)));
  }

  const pool = (px, py, rx, ry) => {
    for (let y = -ry - 1; y <= ry + 1; y++) for (let x = -rx - 1; x <= rx + 1; x++) {
      const far = (x / rx) ** 2 + (y / ry) ** 2;
      const [ax, ay] = [Math.round(px + x), Math.round(py + y)];
      if (far > 1.25 || ay <= back(ax) || ay >= front(ax)) continue;
      box(far > 0.92 ? "#FFE9C8" : far > 0.62 ? WATER[1] : (x * 3 + y * 5) % 11 === 0 ? WATER[0] : y < 0 ? WATER[2] : WATER[3], ax, ay);
    }
  };
  if (lake) {
    pool(cx, up + 1, half * 0.66, flat * 0.62);
    // The dock.
    for (let y = up - 1; y < front(cx) - 1; y += 1) box(y % 3 ? "#D9986E" : "#A8685C", cx - 3, y, 6, 1);
  } else {
    const side = seed % 2 ? 1 : -1;
    pool(cx + side * half * 0.4, up + flat * 0.32, half * 0.26, flat * 0.3);
    for (let y = up - Math.round(flat * 0.3); y < up + flat * 0.5; y++) box((y + seed) % 3 ? "#F3D3B8" : "#D9AE9C", cx - 2 + (y % 2), y, 4, 1);
    door(box, Math.round(cx), Math.round(up - flat * 0.34));
  }
  const grown = half > 44 ? 5 : half > 30 ? 4 : 3;
  const places = [[-0.66, -0.2], [0.68, -0.1], [-0.36, -0.62], [0.42, -0.58], [-0.42, 0.34]].slice(0, grown);
  places.sort((a, b) => a[1] - b[1]).forEach(([dx, dy], n) => {
    const r = 4 + Math.floor(chance(n, 4, seed) * 2.4 + half / 24);
    tree(box, Math.round(cx + dx * half), Math.round(up + dy * flat), r, leaves[Math.floor(chance(n, 8, seed) * 2)]);
  });
  outline(it);
  return canvas;
}

/** A cloud with a flat belly. */
function cloud(box, x, y, long, tones) {
  for (let n = 0; n < 4; n++) {
    const [dx, rise] = [[0, 2], [0.22, 5], [0.5, 7], [0.78, 3]][n];
    const wide = Math.round(long * 0.34);
    for (let k = 0; k < rise; k++) box(tones[0], x + dx * long - Math.min(k, 1) + (rise - k < 2 ? 1 : 0), y - k, wide - (rise - k < 2 ? 2 : 0), 1);
  }
  box(tones[0], x - 2, y - 1, long + 8, 3);
  box(tones[1], x, y + 2, long + 3, 1);
  box(tones[1], x + 4, y + 1, long * 0.4, 1);
}

/** The sky in the colours of a climate, with the moon that never sets. */
export function sky(w, h, climate = 0) {
  const { canvas, box } = paper(w, h);
  const tones = SKIES[climate] ?? SKIES[0];
  const band = h / tones.length;
  for (let y = 0; y < h; y++) {
    const [n, part] = [Math.floor(y / band), (y / band) % 1];
    box(tones[n], 0, y, w, 1);
    // One colour melts into the next one in dots.
    if (part > 0.55 && tones[n + 1]) for (let x = (y % 2) + (part < 0.8 && y % 4 > 1 ? 2 : 0); x < w; x += part < 0.8 ? 4 : 2) box(tones[n + 1], x, y);
  }
  for (let n = 0; n < w / 9; n++) box("#FFF6D8", Math.floor(chance(n, 1, 5) * w), Math.floor(chance(n, 2, 5) * h * 0.5));
  const [mx, my, r] = [Math.round(w * 0.24), Math.round(h * 0.42), Math.round(h * 0.34)];
  ball(box, mx, my, r, ["#FFFBEA", "#FFF3D2", "#FFECC8", "#FADDC4"]);
  for (const [dx, dy, wide] of [[-0.4, -0.3, 5], [0.3, 0.1, 7], [-0.2, 0.45, 4], [0.45, -0.5, 3]]) box("#F3D9CC", mx + dx * r, my + dy * r, wide, Math.ceil(wide * 0.7));
  const white = [["#FFF9F0", "#E7D3EE"], ["#F1E2FA", "#C9B4E6"], ["#FFFFFF", "#CFE2F4"]][climate] ?? ["#FFF9F0", "#E7D3EE"];
  for (const [x, y, long] of [[0.03, 0.78, 26], [0.36, 0.3, 18], [0.52, 0.86, 34], [0.72, 0.24, 24], [0.9, 0.7, 30]]) cloud(box, Math.round(x * w), Math.round(y * h), long, white);
  return canvas;
}
