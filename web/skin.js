// Everything the interface is built of: driftwood frames, signs, buttons,
// slots, ropes and floats. All of it is painted here, pixel by pixel, in the
// colours of the lake, and handed to style.css as images in CSS variables.

const C = {
  ink: "#3A2342", deep: "#261732",
  wood: "#D9986E", woodHi: "#F4C79A", woodLo: "#A8685C", woodDark: "#7B4752", cap: "#FFE6C8",
  rope: "#F0DBAE", ropeLo: "#B98F6B",
  paper: "#FFF3DA", paperMid: "#F6E2BE", paperLo: "#E6C89B", paperDark: "#C99F78",
  teal: "#3C9A92", tealHi: "#74CDBB", tealLo: "#27696F",
  leaf: "#86C566", leafHi: "#C2EB93", leafLo: "#4C8A50",
  sun: "#FFD062", sunHi: "#FFF0AE", sunLo: "#CC8A34",
  coral: "#EC7867", coralHi: "#FFB39B", coralLo: "#AC4453",
  sky: "#8C80D6", skyLo: "#5D4F9F",
};

/** A small canvas to paint whole pixels on. */
function art(w, h, paint) {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  const c = canvas.getContext("2d");
  const box = (color, x, y, bw = 1, bh = 1) => { c.fillStyle = color; c.fillRect(x, y, bw, bh); };
  paint(box, c, canvas);
  return canvas;
}

/** The same numbers every time, so that the grain never changes. */
function dice(seed) {
  let s = seed;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s / 2 ** 32;
  };
}

/** How far each row next to a rounded corner is moved in. */
const ROUND = [[], [1], [2, 1], [3, 1, 1], [4, 2, 1, 1], [5, 3, 2, 1, 1], [7, 5, 3, 2, 2, 1, 1]];

/** Whether a pixel belongs to a box with rounded corners. */
function rounded(x0, y0, w, h, r, { top = true, bottom = true } = {}) {
  const cut = ROUND[r];
  return (x, y) => {
    const [i, k] = [x - x0, y - y0];
    if (i < 0 || k < 0 || i >= w || k >= h) return false;
    const inset = Math.max((top && cut[k]) || 0, (bottom && cut[h - 1 - k]) || 0);
    return i >= inset && i < w - inset;
  };
}

/**
 * A raised or sunken piece. `rim` is its outline, `hi` the light on the upper
 * edge, `lo` the side below, which is `lip` pixels high.
 */
function piece(w, h, { r = 3, rim = C.ink, face, hi, lo, lip = 2, down = 0, open = false, sunken = false }) {
  return art(w, h, (box) => {
    const inside = rounded(0, down, w, h - down, r, { bottom: !open });
    const edge = (x, y) => inside(x, y)
      && (!inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || (!open && !inside(x, y + 1)));
    for (let y = 0; y < h; y++) {
      for (let x = 0; x < w; x++) {
        if (!inside(x, y)) continue;
        let color = face;
        if (edge(x, y)) color = rim;
        else if (sunken) {
          if (edge(x, y - 1) || edge(x, y - 2)) color = lo;
          else if (edge(x, y + 1)) color = hi;
        } else {
          for (let k = 1; k <= lip && !open; k++) if (edge(x, y + k)) color = lo;
          if (color === face && edge(x, y - 1)) color = hi;
        }
        box(color, x, y);
      }
    }
  });
}

/** Wood along x, between two outlines: `y` to `y + h`. */
function plank(box, x, y, w, h, seed, along = "x") {
  const rnd = dice(seed);
  const put = along === "x" ? box : (color, a, b, aw = 1, bh = 1) => box(color, b, a, bh, aw);
  put(C.ink, x, y, w, h);
  put(C.wood, x, y + 1, w, h - 2);
  put(C.woodHi, x, y + 1, w, 1);
  put(C.woodLo, x, y + h - 3, w, 2);
  for (let n = 0; n < w / 9; n++) {
    const at = x + Math.floor(rnd() * (w - 8));
    put(rnd() < 0.7 ? C.woodLo : C.woodHi, at, y + 3 + Math.floor(rnd() * (h - 7)), 3 + Math.floor(rnd() * 6), 1);
  }
}

/** Rope tied crosswise around two planks. */
function lashing(box, x, y) {
  for (let i = -1; i < 11; i++) {
    for (let k = -1; k < 11; k++) {
      for (const far of [Math.abs(i - k), Math.abs(i + k - 9)]) {
        if (far > 2) continue;
        const twist = (i + k + 40) % 3;
        box(far === 2 ? C.ink : twist === 0 ? C.ropeLo : far ? C.rope : C.cap, x + i, y + k);
      }
    }
  }
}

/** The frame of the windows: four planks tied together around paper. */
const board = () => art(112, 112, (box) => {
  const end = 111;
  box(C.paper, 14, 14, 84, 84);
  // The planks throw a shadow on the paper.
  box(C.paperLo, 14, 15, 84, 2);
  box(C.paperLo, 15, 14, 2, 84);
  box(C.paperMid, 17, 17, 81, 1);
  box(C.paperMid, 17, 17, 1, 81);
  plank(box, 3, 5, 106, 10, 5, "y");
  plank(box, 3, 97, 106, 10, 91, "y");
  plank(box, 1, 5, 110, 10, 17);
  plank(box, 1, 97, 110, 10, 33);
  // The sawn ends.
  for (const y of [6, 98]) for (const x of [1, end - 2]) { box(C.cap, x, y, 2, 8); box(C.ink, x === 1 ? 0 : end, y, 1, 8); }
  for (const x of [6, 98]) for (const y of [2, end - 3]) { box(C.cap, x, y, 8, 2); box(C.ink, x, y === 2 ? 1 : end - 1, 8, 1); }
  for (const x of [5, 97]) for (const y of [5, 97]) lashing(box, x, y);
  // Moss that has settled here and there.
  const moss = (x, y, w) => {
    for (let n = 0; n < w; n++) {
      const tall = 1 + ((n * 7) % 3 === 0 ? 1 : 0) + (n > 1 && n < w - 2 ? 1 : 0);
      box(C.leafLo, x + n, y - tall, 1, tall + 1);
      box(C.leaf, x + n, y - tall, 1, Math.max(1, tall - 1));
      if ((n * 5) % 4 === 0) box(C.leafLo, x + n, y + 1, 1, 1 + (n % 3));
    }
  };
  moss(18, 6, 11);
  moss(84, 98, 9);
  box(C.coralHi, 22, 2, 2, 2); box(C.sun, 22, 3, 1, 1);
  box(C.coralHi, 87, 94, 2, 2); box(C.sun, 88, 95, 1, 1);
});

/** The sign with the name of a window: painted wood on two nails. */
const sign = () => art(60, 22, (box) => {
  const inside = rounded(0, 0, 60, 22, 4);
  for (let y = 0; y < 22; y++) {
    for (let x = 0; x < 60; x++) {
      if (!inside(x, y)) continue;
      const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
      box(edge ? C.ink : y === 1 ? C.tealHi : y > 17 ? C.tealLo : C.teal, x, y);
    }
  }
  const rnd = dice(8);
  for (let n = 0; n < 9; n++) box(rnd() < 0.5 ? C.tealLo : "#56B0A3", 9 + Math.floor(rnd() * 38), 4 + Math.floor(rnd() * 12), 3 + Math.floor(rnd() * 5), 1);
  for (const x of [4, 53]) { box(C.ink, x, 8, 3, 3); box(C.sun, x, 8, 2, 2); box(C.sunHi, x, 8); }
});

/** A plank that hangs in the corner of the screen. Its middle is stretched
 * behind the writing, so the grain stays near the edges. */
const plate = () => art(40, 20, (box) => {
  box(C.ink, 0, 0, 40, 20);
  box(C.wood, 0, 1, 40, 18);
  box(C.woodHi, 0, 1, 40, 1);
  box(C.woodLo, 0, 16, 40, 3);
  for (const [x, y, w] of [[1, 5, 4], [36, 4, 3], [1, 15, 5], [35, 14, 4]]) box(C.woodLo, x, y, w, 1);
  for (const x of [0, 39]) { box(C.ink, x, 0, 1, 20); }
  for (const [x, y] of [[0, 0], [39, 0], [0, 19], [39, 19]]) box(C.ink, x, y);
  for (const x of [2, 36]) { box(C.ink, x, 2, 2, 2); box(C.sun, x, 2); }
});

/** The top of the workbench: planks from edge to edge, with nails where two of
 *  them meet. */
const bench = () => art(160, 48, (box) => {
  const rnd = dice(23);
  for (const [n, meet] of [[0, 118], [1, 38]]) {
    const y = n * 24;
    box(C.wood, 0, y, 160, 24);
    box(C.woodHi, 0, y, 160, 1);
    box(C.woodLo, 0, y + 21, 160, 2);
    box(C.woodDark, 0, y + 23, 160, 1);
    for (let k = 0; k < 17; k++) box(rnd() < 0.72 ? "#C98760" : "#E6AC80", Math.floor(rnd() * 150), y + 3 + Math.floor(rnd() * 16), 3 + Math.floor(rnd() * 9), 1);
    box(C.woodDark, meet, y, 1, 24);
    box(C.woodHi, meet + 1, y + 1, 1, 20);
    for (const x of [meet - 5, meet + 4]) for (const k of [4, 16]) { box(C.woodDark, x, y + k, 2, 2); box(C.cap, x, y + k); }
  }
});
/** Its front edge, seen by whoever stands before it. */
const benchEdge = () => art(80, 8, (box) => {
  box(C.ink, 0, 0, 80, 1);
  box(C.cap, 0, 1, 80, 1);
  box(C.woodHi, 0, 2, 80, 3);
  box(C.woodLo, 0, 5, 80, 2);
  box(C.woodDark, 0, 7, 80, 1);
  for (const [x, w] of [[7, 9], [30, 5], [51, 12], [70, 4]]) box(C.wood, x, 3, w, 1);
});

/** The book: a leather cover with golden corners around its pages. */
const book = () => art(96, 96, (box) => {
  const cover = rounded(0, 0, 96, 96, 4);
  for (let y = 0; y < 96; y++) {
    for (let x = 0; x < 96; x++) {
      if (!cover(x, y)) continue;
      const edge = !cover(x - 1, y) || !cover(x + 1, y) || !cover(x, y - 1) || !cover(x, y + 1);
      box(edge ? C.ink : y === 1 || x === 1 ? C.sky : y > 91 ? "#45397F" : C.skyLo, x, y);
    }
  }
  for (const [x, y, dx, dy] of [[1, 1, 1, 1], [94, 1, -1, 1], [1, 94, 1, -1], [94, 94, -1, -1]]) {
    for (let n = 0; n < 10; n++) for (let k = 0; k < 10 - n; k++) if (cover(x + dx * n, y + dy * k) && n + k > 1) box(n + k === 9 ? C.ink : n + k > 6 ? C.sunLo : C.sun, x + dx * n, y + dy * k);
  }
  // Many pages under the open ones.
  box(C.ink, 6, 5, 84, 85);
  box(C.paperDark, 7, 6, 82, 83);
  for (let n = 0; n < 3; n++) { box(C.cap, 7 + n * 2, 6, 1, 82 - n); box(C.cap, 88 - n * 2, 6, 1, 82 - n); }
  box(C.cap, 9, 86, 78, 1);
  box(C.cap, 9, 88, 78, 1);
  box(C.paper, 12, 6, 72, 79);
  box(C.paperMid, 12, 84, 72, 1);
});

const ropeTile = () => art(4, 6, (box) => {
  for (let y = 0; y < 6; y++) {
    box(C.ink, 0, y, 4, 1);
    box((y % 3) === 0 ? C.ropeLo : C.rope, 1, y);
    box((y % 3) === 1 ? C.ropeLo : (y % 3) === 0 ? C.cap : C.rope, 2, y);
  }
});

const paperTile = () => art(80, 80, (box) => {
  box(C.paper, 0, 0, 80, 80);
  const rnd = dice(77);
  for (let n = 0; n < 34; n++) box(n % 3 ? "#FBEBCB" : "#FFF9EA", Math.floor(rnd() * 76), Math.floor(rnd() * 80), 1 + Math.floor(rnd() * 4), 1);
});

/** Darkens the world behind a window like the night does, in a pattern. */
const dim = () => art(4, 4, (box) => {
  box("rgb(38 23 50 / 52%)", 0, 0, 4, 4);
  for (const [x, y] of [[0, 0], [2, 2]]) box("rgb(38 23 50 / 45%)", x, y);
  box("rgb(38 23 50 / 25%)", 1, 3); box("rgb(38 23 50 / 25%)", 3, 1);
});

/** Four golden corners around what is chosen. */
const corners = () => art(24, 24, (box) => {
  for (const [x, y, dx, dy] of [[0, 0, 1, 1], [23, 0, -1, 1], [0, 23, 1, -1], [23, 23, -1, -1]]) {
    const at = (color, a, b, w, h) => box(color, dx > 0 ? x + a : x - a - w + 1, dy > 0 ? y + b : y - b - h + 1, w, h);
    at(C.ink, 0, 0, 8, 4); at(C.ink, 0, 0, 4, 8);
    at(C.sun, 1, 1, 6, 2); at(C.sun, 1, 1, 2, 6);
    at(C.sunHi, 1, 1, 3, 1);
  }
});

/** The float on a slider. */
const float = () => art(12, 18, (box) => {
  const rows = [
    ".....kk.....", ".....kk.....", ".....kk.....", "....kkkk....", "...kcrrdk...", "..kcrrrrdk..", ".kccrrrrddk.", ".kcrrrrrrdk.", ".kkkkkkkkkk.",
    ".kwwwwwwpdk.".replace("d", "p"), ".kwwwwwwppk.", "..kwwwwppk..", "...kwwppk...", "....kkkk....", ".....kk.....", ".....kk.....", "............", "............",
  ];
  const colors = { k: C.ink, r: C.coral, c: C.coralHi, d: C.coralLo, w: "#FFFAEE", p: C.paperLo };
  rows.forEach((row, y) => [...row].forEach((l, x) => colors[l] && box(colors[l], x, y)));
});

/** A cassette with room for its name on the label. */
const cassette = (shell, band, turned) => art(74, 44, (box) => {
  const inside = rounded(0, 0, 74, 44, 2);
  const [hi, lo] = [lighter(shell, 0.35), darker(shell, 0.4)];
  for (let y = 0; y < 44; y++) for (let x = 0; x < 74; x++) {
    if (!inside(x, y)) continue;
    const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
    box(edge ? C.ink : y === 1 ? hi : y > 40 ? lo : shell, x, y);
  }
  for (const [x, y] of [[2, 3], [70, 3], [2, 38], [70, 38]]) box(C.ink, x, y, 2, 2);
  box(C.ink, 4, 4, 66, 30);
  box("#FFFBF0", 5, 5, 64, 28);
  box(band, 5, 18, 64, 8);
  box(lighter(band, 0.4), 5, 26, 64, 3);
  box(C.ink, 19, 17, 36, 13);
  box("#6B4A74", 20, 18, 34, 11);
  box(C.deep, 31, 19, 12, 9);
  box(C.woodDark, 31, 21, 5, 5);
  for (const x of [21, 44]) {
    box(C.cap, x + 1, 19, 7, 9);
    box(C.cap, x, 20, 9, 7);
    box(C.ink, x + 3, 22, 3, 3);
    for (const [i, k] of turned ? [[1, 20], [7, 20], [1, 26], [7, 26]] : [[4, 19], [4, 27], [0, 23], [8, 23]]) box(C.ink, x + i, k);
  }
  box(C.ink, 17, 35, 40, 8);
  box(lo, 18, 36, 38, 6);
  for (const x of [23, 36, 49]) box(C.ink, x, 38, 2, 2);
});

/** A price tag on a string. */
const tag = () => art(28, 14, (box) => {
  const inside = (x, y) => y >= 0 && y < 14 && x < 28 && x >= Math.max(0, 5 - y, y - 8) && (x < 27 || (y > 0 && y < 13));
  for (let y = 0; y < 14; y++) for (let x = 0; x < 28; x++) {
    if (!inside(x, y)) continue;
    const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
    box(edge ? C.ink : y > 11 ? C.sunLo : y === 1 ? C.sunHi : C.sun, x, y);
  }
  box(C.ink, 4, 6, 2, 2);
});

/** An index tab on the side of the book. */
const flag = (face, hi, lo) => art(24, 18, (box) => {
  const inside = rounded(-8, 0, 32, 18, 3);
  for (let y = 0; y < 18; y++) for (let x = 0; x < 24; x++) {
    if (!inside(x, y)) continue;
    const edge = !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
    box(edge ? C.ink : y === 1 ? hi : y > 14 ? lo : x < 2 ? lo : face, x, y);
  }
});

/** A round piece, like the slice of a branch. */
const disc = (size, { face, hi, lo, rim = C.ink }, lip = 3) => art(size, size, (box) => {
  const r = size / 2;
  const at = (x, y, less = 0) => Math.hypot(x + 0.5 - r, y + 0.5 - (r - lip / 2)) <= r - lip / 2 - less;
  const inside = (x, y) => [...Array(lip + 1).keys()].some((k) => at(x, y - k));
  for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
    if (!inside(x, y)) continue;
    const edge = !inside(x - 1, y) || !inside(x + 1, y) || !inside(x, y - 1) || !inside(x, y + 1);
    box(edge ? rim : !at(x, y, 1) ? lo : !at(x, y - 1, 1) ? hi : face, x, y);
  }
});

/** Light and dusk fall in few dithered steps, as they do in the game. */
const DITHER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/** The moon as it lies in the lake, bent by the waves: no line around it, only
 *  a pale edge that fades into the water. A fish is held against it. */
const moon = (r) => {
  const size = r * 2 + 64;
  const mid = size / 2;
  // Never quite round, and a little different on every row.
  const bent = (turn, n, much) => 1 + much * (Math.sin(turn * 2 + n) * 0.5 + Math.sin(turn * 3 + n * 2.3) * 0.35 + Math.sin(turn * 7 + n * 4.1) * 0.15);
  const mix = (from, to, t) => [0, 1, 2].map((n) => from[n] + (to[n] - from[n]) * Math.max(0, Math.min(1, t)));
  const seas = [[-0.36, -0.46, 0.27], [0.34, -0.56, 0.2], [0.58, 0.14, 0.24], [-0.66, 0.16, 0.16], [0.06, 0.58, 0.21], [-0.38, 0.6, 0.11], [0.02, -0.72, 0.08]];
  return art(size, size, (box, c) => {
    const picture = c.createImageData(size, size);
    for (let y = 0; y < size; y++) for (let x = 0; x < size; x++) {
      const [dx, dy] = [x + 0.5 - mid + Math.round(Math.sin(y * 0.9) * 0.8), y + 0.5 - mid];
      const grain = (DITHER[(y & 3) * 4 + (x & 3)] + 0.5) / 16;
      const step = (v, steps) => (Math.floor(v * steps) + (v * steps % 1 > grain ? 1 : 0)) / steps;
      const turn = Math.atan2(dy, dx);
      const far = Math.hypot(dx, dy) / r;
      const edge = bent(turn, 1, 0.05);
      let [color, alpha] = [null, 1];
      if (far < edge) {
        // Warm in the middle, where the light comes through.
        color = mix([255, 244, 222], [240, 215, 226], step(Math.min(1, far * 1.05), 6));
        if (far > edge - 0.034 * bent(turn, 5, 0.7)) color = [226, 206, 242];
        else for (const [n, [sx, sy, sr]] of seas.entries()) {
          const [ax, ay] = [dx / r - sx, dy / r - sy];
          if (Math.hypot(ax, ay) < sr * bent(Math.atan2(ay, ax), n * 1.7, 0.22)) color = mix([236, 216, 238], [215, 192, 236], step(Math.min(1, far * 1.1), 5));
        }
      } else if (far < edge + 0.11 * bent(turn, 3, 0.5)) {
        [color, alpha] = [[196, 170, 240], 0.42];
      } else {
        const fade = Math.max(0, 1 - (far - edge) * r / 31);
        [color, alpha] = [[222, 196, 246], step(0.36 * fade ** 1.8, 9)];
      }
      if (alpha <= 0) continue;
      picture.data.set([...color, alpha * 255], (y * size + x) * 4);
    }
    c.putImageData(picture, 0, 0);
    // Waves run over it, as over everything in the lake.
    const rnd = dice(41);
    for (let n = 0; n < r * 0.7; n++) {
      const [x, y] = [rnd() * 2 - 1, rnd() * 2 - 1];
      const long = 4 + Math.floor(rnd() * 7);
      if (Math.hypot(x, y) < 0.98) box(n % 3 ? "#FFF3F4" : "#F3CFE8", Math.round(mid + x * r - long / 2), Math.round(mid + y * r), long, 1);
    }
  });
};

/** A paper lantern on the water, lit in one of five colours or dark. */
const lantern = (light) => art(18, 20, (box) => {
  const [hi, face, lo] = light ?? ["#5F539B", "#564A92", "#463B7C"];
  // Round like a small barrel, the light behind the paper in its middle.
  const wide = [5, 6, 7, 7, 8, 8, 8, 8, 8, 8, 7, 7, 6, 5];
  box(C.ink, 5, 0, 8, 2);
  wide.forEach((half, n) => {
    const y = n + 2;
    box(C.ink, 9 - half, y, half * 2, 1);
    box(lo, 10 - half, y, half * 2 - 2, 1);
    box(face, 11 - half, y, half * 2 - 4, 1);
    const glow = [0, 0, 0, 2, 3, 4, 5, 5, 5, 5, 4, 4, 3, 0][n];
    if (glow) box(hi, 9 - glow, y, glow * 2, 1);
    if (n === 4 || n === 9) box(light ? face : lo, 10 - half, y, half * 2 - 2, 1);
  });
  box(C.ink, 1, 16, 16, 4);
  box(light ? C.wood : "#6B5570", 2, 17, 14, 1);
  box(light ? C.woodLo : "#574360", 2, 18, 14, 1);
});
const LIGHTS = [["#FFF4D6", "#FFCB92", "#E59A6B"], ["#F7FBD2", "#B5D979", "#86AA5E"], ["#F4F8FF", "#9DBDF2", "#7690D0"], ["#FFF0FA", "#DE9FE6", "#B071C4"], ["#FFFBE0", "#FFD062", "#E09A3C"]];

export const RARITY_COLORS = ["#A79BB5", "#78BD62", "#5E9FE0", "#B871DB", "#F5B23C"];
RARITY_COLORS.forEach((color, n) => document.documentElement.style.setProperty(`--rarity${n}`, color));
const lighter = (hex, by) => `#${[1, 3, 5].map((n) => Math.round(parseInt(hex.slice(n, n + 2), 16) * (1 - by) + 255 * by).toString(16).padStart(2, "0")).join("")}`;
const darker = (hex, by) => `#${[[1, 58], [3, 35], [5, 66]].map(([n, to]) => Math.round(parseInt(hex.slice(n, n + 2), 16) * (1 - by) + to * by).toString(16).padStart(2, "0")).join("")}`;

const shades = {
  plain: { face: C.cap, hi: "#FFFAEC", lo: C.wood },
  main: { face: C.leaf, hi: C.leafHi, lo: C.leafLo },
  sun: { face: C.sun, hi: C.sunHi, lo: C.sunLo },
  coral: { face: C.coral, hi: C.coralHi, lo: C.coralLo },
  off: { face: C.paperMid, hi: C.paperMid, lo: C.paperLo, rim: C.paperDark },
};

function pieces() {
  const all = {
    board: board(), sign: sign(), plate: plate(), book: book(), rope: ropeTile(), paper: paperTile(), dim: dim(),
    corners: corners(), float: float(), tag: tag(), planks: bench(), "planks-edge": benchEdge(),
    charm: disc(30, { face: C.cap, hi: "#FFFAEC", lo: C.wood }), "charm-hover": disc(30, { face: "#FFF6D8", hi: "#FFFFFF", lo: C.wood }),
    porthole: disc(30, { face: "#BFD9F2", hi: "#E4F1FB", lo: "#8FA6DA" }, 1),
    slot: piece(20, 20, { r: 3, rim: C.paperDark, face: C.paperMid, hi: "#FFFAEC", lo: C.paperLo, sunken: true }),
    "slot-on": piece(20, 20, { r: 3, rim: C.sunLo, face: "#FFE9A8", hi: "#FFFAEC", lo: "#F5CF78", sunken: true }),
    field: piece(20, 20, { r: 2, rim: C.woodDark, face: "#FFFBF0", hi: "#FFFFFF", lo: C.paperLo, sunken: true }),
    dark: piece(20, 20, { r: 3, rim: C.deep, face: C.ink, hi: "#6B4A74", lo: C.deep, lip: 1 }),
    bubble: piece(20, 20, { r: 4, face: "#FFFBF0", hi: "#FFFFFF", lo: "#EAD9E4", lip: 1 }),
    key: piece(16, 16, { r: 2, face: "#FFFBF0", hi: "#FFFFFF", lo: "#CDB9CF", lip: 3 }),
    tab: piece(20, 20, { r: 4, face: C.paperLo, hi: C.cap, lo: C.paperLo, open: true }),
    "tab-on": piece(20, 20, { r: 4, face: C.paper, hi: "#FFFFFF", lo: C.paper, open: true }),
    sheet: piece(20, 20, { r: 2, face: C.paper, hi: C.paper, lo: C.paperMid, lip: 1 }),
    thumb: piece(10, 20, { r: 2, face: C.wood, hi: C.woodHi, lo: C.woodLo, lip: 2 }),
    shelf: art(40, 12, (box) => { plank(box, 0, 0, 40, 9, 12); box("rgb(38 23 50 / 18%)", 0, 9, 40, 3); }),
    moon: moon(80), "moon-small": moon(46),
    "lantern-off": lantern(),
  };
  [["#7FA9D8", "#F0A35E"], ["#5D4F9F", "#EC7867"], ["#D9986E", "#86C566"], ["#4F7F92", "#A99DEB"]].forEach(([shell, band], n) => {
    all[`tape${n}`] = cassette(shell, band, false);
    all[`tape${n}-turned`] = cassette(shell, band, true);
  });
  LIGHTS.forEach((light, n) => { all[`lantern${n}`] = lantern(light); });
  [C.teal, C.leaf, C.paperDark, ...RARITY_COLORS].forEach((color, n) => { all[`flag${n}`] = flag(color, lighter(color, 0.45), darker(color, 0.35)); });
  for (const [name, shade] of Object.entries(shades)) {
    all[`button-${name}`] = piece(20, 20, { r: 4, lip: 3, ...shade });
    all[`button-${name}-hover`] = piece(20, 20, { r: 4, lip: 3, ...shade, face: shade.hi, hi: "#FFFFFF" });
    all[`button-${name}-down`] = piece(20, 20, { r: 4, lip: 1, down: 2, ...shade });
    all[`round-${name}`] = disc(44, shade, 4);
    all[`round-${name}-hover`] = disc(44, { ...shade, face: shade.hi, hi: "#FFFFFF" }, 4);
  }
  return all;
}

const sheet = document.createElement("style");
const images = pieces();
// Naming them all at once makes the browser load them before they are needed.
const ready = `body::after{content:${Object.keys(images).map((name) => `var(--${name})`).join(" ")};position:fixed;width:0;height:0;overflow:hidden;visibility:hidden}`;
sheet.textContent = `${ready}:root{${Object.entries(images).map(([name, canvas]) => `--${name}:url(${canvas.toDataURL()});`).join("")}}`;
document.head.append(sheet);
document.documentElement.classList.add("painted");

/** How large the interface is drawn: whole pixels, more of them on big screens. */
export function scale() {
  const zoom = Math.max(2, Math.min(6, Math.floor(Math.min(innerWidth / 600, innerHeight / 300)))) / 2;
  document.documentElement.style.setProperty("--zoom", zoom);
  // Media queries know nothing of the zoom.
  document.documentElement.classList.toggle("low", innerHeight / zoom <= 720);
  return zoom;
}
scale();
addEventListener("resize", scale);
