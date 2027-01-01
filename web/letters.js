// The lettering of the title and of the lily pads, and the things that float
// on the lake behind the start screen. Every letter is one soft stroke, turned
// into pixels as large as those of the lake.

/** The stroke of each letter, and how far the pen moves on. */
const STROKES = {
  " ": ["", 8],
  G: ["M18 -30C12 -37 0 -35 0 -17.5C0 1 19 3 19 -15H11", 19],
  L: ["M0 -35V0H15", 15],
  P: ["M0 0V-35H8.5A10 10 0 0 1 8.5 -15H0", 18.5],
  S: ["M15 -30C11 -37 0 -36 0 -27.5C0 -18 16.5 -19 16.5 -9C16.5 1.5 4 1.5 0 -4.5", 16.5],
  T: ["M0 -35H21M10.5 -35V0", 21],
  a: ["M0 -11a9.5 11 0 1 1 19 0a9.5 11 0 1 1 -19 0M19 -22V0", 19],
  d: ["M0 -11a9.5 11 0 1 1 19 0a9.5 11 0 1 1 -19 0M19 -36V0", 19],
  e: ["M20.5 -11.5A10.3 12 0 1 0 17 -2", 19, "M1 -9.5H21"],
  f: ["M14 -35C6 -37 5 -32 5 -27V0M-1 -21H12", 12],
  g: ["M0 -11a9.5 11 0 1 1 19 0a9.5 11 0 1 1 -19 0M19 -22V4A9.5 9 0 0 1 2 9", 19],
  h: ["M0 -36V0M0 -11C0 -25 18 -25 18 -11V0", 18],
  i: ["M0 -21V0M0 -32V-31.8", 0],
  // An i that waits for its dot.
  ı: ["M0 -21V0", 0],
  n: ["M0 -22V0M0 -11C0 -25 18 -25 18 -11V0", 18],
  o: ["M0 -11a10 11 0 1 1 20 0a10 11 0 1 1 -20 0", 20],
  p: ["M0 13V-22M0 -11a9.5 11 0 1 1 19 0a9.5 11 0 1 1 -19 0", 19],
  r: ["M0 -22V0M0 -11C0 -19 5 -23 11 -21", 11],
  s: ["M14.5 -19C10 -24 1 -23 1 -16.5C1 -10 15.5 -12.5 15.5 -5.5C15.5 1.5 4 2 0 -3", 15.5],
  t: ["M5 -31V-6C5 -1 9 0 12 -1M-1 -21H11", 12],
  u: ["M0 -22V-9A9 9 0 0 0 18 -9V-22M18 -9V0", 18],
  y: ["M0 -22V-11A9 9 0 0 0 18 -11V-22M18 -11V4A9.5 9 0 0 1 2 9", 18],
};

const EDGE = "#432A70";
const WATER_EDGE = "#2C2F5C";

const pen = document.createElement("canvas").getContext("2d");

/** Which pixels of a picture belong to a shape. */
class Mask {
  constructor(w, h) {
    [this.w, this.h] = [w, h];
    this.bits = new Uint8Array(w * h);
  }
  has(x, y) {
    return x >= 0 && y >= 0 && x < this.w && y < this.h && this.bits[y * this.w + x] === 1;
  }
  fill(inside) {
    for (let y = 0; y < this.h; y++) for (let x = 0; x < this.w; x++) if (inside(x + 0.5, y + 0.5)) this.bits[y * this.w + x] = 1;
    return this;
  }
  /** Writes a line around `x`, standing on `y`. `tilt` moves and turns the
   *  letters a little, as a hand would. */
  write(text, x, y, { k, thick, gap, tilt = [] }) {
    pen.lineCap = pen.lineJoin = "round";
    x -= lineWidth(text, k, gap) / 2;
    [...text].forEach((letter, n) => {
      const [stroke, wide, bar] = STROKES[letter];
      const [lift = 0, turn = 0] = tilt[n] ?? [];
      const [sin, cos] = [Math.sin((turn * Math.PI) / 180) * k, Math.cos((turn * Math.PI) / 180) * k];
      const half = wide / 2;
      const middle = x + half * k;
      pen.setTransform(cos, sin, -sin, cos, middle - half * cos, y + lift - half * sin);
      const parts = [[new Path2D(stroke), thick / k]];
      if (bar) parts.push([new Path2D(bar), thick / k / 2]);
      const [x0, x1] = [Math.floor(middle - (half + 4) * k - thick), Math.ceil(middle + (half + 4) * k + thick)];
      const [y0, y1] = [Math.floor(y - 40 * k - thick), Math.ceil(y + 18 * k + thick)];
      for (const [path, width] of parts) {
        pen.lineWidth = width;
        for (let py = Math.max(0, y0); py < Math.min(this.h, y1); py++) {
          for (let px = Math.max(0, x0); px < Math.min(this.w, x1); px++) {
            if (pen.isPointInStroke(path, px + 0.5, py + 0.5)) this.bits[py * this.w + px] = 1;
          }
        }
      }
      x += wide * k + gap;
    });
    pen.resetTransform();
    return this;
  }
}

const lineWidth = (text, k, gap) => [...text].reduce((all, letter) => all + STROKES[letter][1] * k + gap, -gap);

/** Colours a shape with `tone`, and puts an edge around it that is `drop`
 *  pixels thicker below. */
function paint(c, mask, { tone, edge, ring = 0, drop = 0 }) {
  for (let y = 0; y < mask.h; y++) {
    for (let x = 0; x < mask.w; x++) {
      let color = mask.has(x, y) ? tone(x, y) : null;
      for (let b = -ring - drop; b <= ring && !color; b++) {
        const far = Math.min(b * b, (b + drop) ** 2, b >= -drop && b <= 0 ? 0 : Infinity);
        for (let a = -ring; a <= ring; a++) {
          if (a * a + far <= ring * ring + 0.9 && mask.has(x + a, y + b)) { color = edge; break; }
        }
      }
      if (!color) continue;
      c.fillStyle = color;
      c.fillRect(x, y, 1, 1);
    }
  }
}

const WEAVE = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/** One of the colours from top (0) to bottom (1), its steps woven together. */
function ramp(colors, t, x, y) {
  const at = Math.max(0, Math.min(0.999, t)) * (colors.length - 1);
  const n = Math.floor(at);
  return colors[at - n > (WEAVE[(y % 4) * 4 + (x % 4)] + 0.5) / 16 ? n + 1 : n];
}

function canvas(w, h) {
  const node = document.createElement("canvas");
  [node.width, node.height] = [Math.ceil(w), Math.ceil(h)];
  return node;
}

/** Whether a pixel is on the underside of a shape, `deep` pixels high. */
function under(mask, x, y, deep) {
  for (let n = 1; n <= deep; n++) if (!mask.has(x, y + n)) return true;
  return false;
}

/** The name of the game, `k` times its full size of 276 by 148 pixels, and
 *  where the floats belong that dot its two i's. */
export function logo(k) {
  const node = canvas(276 * k, 148 * k);
  const c = node.getContext("2d");
  const [x, y] = [138 * k, 118 * k];
  const small = k < 0.75;
  const edges = { edge: EDGE, ring: small ? 1 : 2, drop: small ? 2 : 3 };
  const draw = (text, left, base, hand, top, tall) => {
    const mask = new Mask(node.width, node.height).write(text, left, base, hand);
    paint(c, mask, {
      ...edges,
      tone: (px, py) => {
        if ((!mask.has(px, py - 1) || (!small && !mask.has(px, py - 2))) && mask.has(px, py + 3)) return "#FFFFFF";
        if (under(mask, px, py, small ? 1 : 3)) return "#F2A3BA";
        return ramp(["#FFF6E8", "#FFF6E8", "#FFE6DA", "#FFD3D0"], (py - top) / tall, px, py);
      },
    });
  };
  const tilt = (all) => all.map(([lift, turn] = [0, 0]) => [lift * k, turn]);
  draw("Pup goes", x - 4 * k, y - 73 * k, { k: 0.86 * k, thick: 8.5 * k, gap: 12.5 * k, tilt: tilt([[0, -3], [1, 2], [0, -2], , [0, 2], [-1, -3], [1, 2], [0, 3]]) }, y - 105 * k, 44 * k);
  draw("fıshıng", x, y, { k: 1.5 * k, thick: 13.5 * k, gap: 18.5 * k, tilt: tilt([[0, -3], [1, 1], [-1, -2], [0, 2], [1, 0], [0, -2], [-1, 2]]) }, y - 53 * k, 68 * k);
  // The i's are the second and the fifth letter.
  const from = x - lineWidth("fıshıng", 1.5 * k, 18.5 * k) / 2;
  const before = (text) => [...text].reduce((all, letter) => all + STROKES[letter][1] * 1.5 * k + 18.5 * k, from);
  return { node, dots: [[before("f"), y - 49 * k], [before("fısh"), y - 50 * k]] };
}

/** A float, `r` pixels from its middle to its edge. Its middle is the middle of
 *  the picture. */
export function float(r) {
  const size = r * 2 + 18;
  const node = canvas(size, size);
  const c = node.getContext("2d");
  const m = Math.floor(size / 2);
  const box = (color, x, y, w = 1, h = 1) => { c.fillStyle = color; c.fillRect(m + x, m + y, w, h); };
  const rim = r + (r > 5 ? 2 : 1);
  for (let y = -rim; y <= rim + 2; y++) {
    for (let x = -rim; x <= rim; x++) if (x * x + Math.min(y * y, (y - 2) ** 2, y >= 0 && y <= 2 ? 0 : Infinity) <= rim * rim + 2) box(EDGE, x, y);
  }
  box(EDGE, -1, -r - 7, 3, 8);
  box("#FFF0C4", 0, -r - 6, 1, 7);
  for (let y = -r; y <= r; y++) {
    for (let x = -r; x <= r; x++) {
      if (x * x + y * y > r * r + 2) continue;
      const shade = x + y > r * 0.75;
      box(y < 0 ? (shade ? "#CF4660" : "#F2656F") : y < 1 ? "#8E2F55" : shade ? "#F0B9C6" : "#FFF8EC", x, y);
    }
  }
  const s = Math.round(r / 2);
  for (const [x, y] of [[0, 0], [1, 0], [0, 1]]) box("#FFD9D2", x - s, y - s);
  return node;
}

/** Words in the letters of the title. `null` if one of them was never drawn. */
export function written(text, k, { ink = "#FFF8E6", shade = "#2F6A63" } = {}) {
  if ([...text].some((letter) => !STROKES[letter])) return null;
  const hand = { k, thick: 8.3 * k, gap: 11.8 * k };
  const mask = new Mask(Math.ceil(lineWidth(text, k, hand.gap) + 14 * k), Math.ceil(62 * k));
  mask.write(text, mask.w / 2, 42 * k, hand);
  const node = canvas(mask.w, mask.h);
  paint(node.getContext("2d"), mask, { tone: () => ink, edge: shade, drop: 1 });
  return node;
}

/** A lily pad and the rings around it. Both pictures have the same size and the
 *  same middle. `turn` is where its cut is. */
export function pad(rx, ry, turn = 0) {
  const [w, h] = [rx * 2 + 32, ry * 2 + 22];
  const [x, y] = [w / 2, h / 2 - 1];
  const leaf = canvas(w, h);
  const wide = Math.PI * 2;
  // The cut is a wedge from the rim to a point before the middle.
  const spot = (at, far = 1) => [Math.cos(at) * far, Math.sin(at) * far];
  const [tip, one, two] = [spot(turn - 0.6, 0.35), spot(turn - 0.76), spot(turn - 0.42)];
  const side = (to, a, b) => (to[0] - tip[0]) * (b - tip[1]) - (to[1] - tip[1]) * (a - tip[0]);
  const mask = new Mask(w, h).fill((px, py) => {
    const [a, b] = [(px - x) / rx, (py - y) / ry];
    if (a * a + b * b > 1) return false;
    return side(one, a, b) < 0 || side(two, a, b) > 0;
  });
  paint(leaf.getContext("2d"), mask, {
    ring: 2, drop: 3, edge: WATER_EDGE,
    tone: (px, py) => {
      if (!mask.has(px, py - 1)) return "#B9DB93";
      if (under(mask, px, py, 3)) return "#2F6A63";
      const [a, b] = [(px - x) / rx, (py - y) / ry];
      const far = Math.hypot(a, b);
      const spoke = Math.abs(((((Math.atan2(b, a) * 8) / wide) % 1) + 1) % 1 - 0.5);
      if (far > 0.55 && spoke < 0.035 / far) return "#63A878";
      return ramp(["#85BF7E", "#6FB07C", "#559A76"], (b + 1) / 2, px, py);
    },
  });
  const rings = canvas(w, h);
  const c = rings.getContext("2d");
  c.fillStyle = "#F6C9E6";
  for (const [more, alpha] of [[7, 0.6], [13, 0.3]]) {
    c.globalAlpha = alpha;
    const seen = new Set();
    for (let t = 0; t < wide; t += 0.004) {
      const [px, py] = [Math.round(x + Math.cos(t) * (rx + more)), Math.round(y + 3 + Math.sin(t) * (ry + more * 0.5))];
      if (Math.sin(t * 5 + more) < -0.35 || seen.has(py * w + px)) continue;
      seen.add(py * w + px);
      c.fillRect(px, py, 1, 1);
    }
  }
  return { leaf, rings };
}

/** A water lily. */
export function lily() {
  const node = canvas(26, 22);
  const c = node.getContext("2d");
  const petals = [[0, -5, 3, 6], [-6, -3, 3, 5], [6, -3, 3, 5], [-4, 1, 4, 3], [4, 1, 4, 3], [0, 1, 3, 4]];
  const upper = ["#FFE9EC", "#FFD3DF", "#FFD3DF", "#FFF4F0", "#FFF4F0", "#FFFFFF"];
  const lower = ["#F9BDD0", "#F2A3BA", "#F2A3BA", "#FFD3DF", "#FFD3DF", "#FFE3E6"];
  const petal = ([a, b, w, h], color) => {
    for (let y = -9; y <= 9; y++) {
      for (let x = -9; x <= 9; x++) {
        if ((x / w) ** 2 + (y / h) ** 2 > 1) continue;
        c.fillStyle = color(y);
        c.fillRect(13 + a + x, 13 + b + y, 1, 1);
      }
    }
  };
  for (const [a, b, w, h] of petals) petal([a, b, w + 1.4, h + 1.4], () => "#5B2F78");
  petals.forEach((p, n) => petal(p, (y) => (y < 0 ? upper[n] : lower[n])));
  c.fillStyle = "#FFCB66";
  c.fillRect(11, 12, 5, 3);
  return node;
}

/** A wooden sign that hangs `high` pixels below the dock on two ropes. */
export function hanging(w, h, high) {
  const node = canvas(w + 8, h + high + 8);
  const c = node.getContext("2d");
  const box = (color, x, y, bw = 1, bh = 1) => { c.fillStyle = color; c.fillRect(x, y, bw, bh); };
  const [x, y] = [4, high];
  for (const rope of [x + Math.round(w * 0.22), x + Math.round(w * 0.78)]) {
    box("#3A2150", rope - 1, 0, 3, high);
    for (let n = 0; n < high; n++) box(n % 3 ? "#F0DBAE" : "#B98F6B", rope, n);
  }
  const mask = new Mask(w + 8, h + high + 8).fill((px, py) => {
    const [a, b] = [Math.min(px - x, x + w - px), Math.min(py - y, y + h - py)];
    return a > 0 && b > 0 && a + b > 3.5;
  });
  const half = y + Math.floor(h / 2);
  paint(c, mask, {
    ring: 2, drop: 3, edge: "#3A2150",
    tone: (px, py) => {
      if (!mask.has(px, py - 1)) return "#F7BE86";
      if (under(mask, px, py, 3)) return "#8A4353";
      if (py === half) return "#9C4F54";
      if (py === half + 1) return "#EDA56F";
      const row = py - y;
      const grain = Math.sin(px * 0.06 + Math.floor(row / 5) * 2.1) * 1.6 + row;
      return Math.abs(grain % 7) < 0.9 && Math.sin(px * 0.11 + row) > -0.2 ? "#CF7C5C" : "#DE8F65";
    },
  });
  for (const nx of [x + 6, x + w - 8]) for (const ny of [y + 6, y + h - 9]) { box("#5D2C48", nx, ny, 2, 2); box("#FFD39A", nx, ny - 1); }
  return node;
}
