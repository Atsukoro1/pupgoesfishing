// The pup creator. The pup being made lives in the WebAssembly module (the
// "draft"); this window changes it piece by piece and shows the result.

import { catalog, picture, pup, put, take } from "./wasm.js";
import { $, copy, el, fill, icon, number, saved, toast } from "./dom.js";
import { pickColor } from "./picker.js";
import { pump } from "./net.js";

const dialog = $("#creator");
const SHARE = "PUP1-";
const MAX_SAVED = 30;
/** The sides a thumbnail shows best, by body part: 0 front, 1 side, 2 back. */
const PART_SIDE = [0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 0];
/** Cut-outs for the thumbnails: left, top, width, height and enlargement. */
const HEAD = [4, 14, 28, 22, 3];
const TRUNK = [2, 14, 32, 31, 3];
const WHOLE = [2, 14, 32, 31, 3];
const PART_CUT = [WHOLE, HEAD, HEAD, HEAD, HEAD, HEAD, TRUNK, HEAD, TRUNK, TRUNK, TRUNK];
const SLOT_CUT = [[3, 11, 30, 25, 3], HEAD, [3, 15, 30, 27, 3], [3, 15, 30, 29, 3], WHOLE];
const SLOT_SIDE = [0, 0, 0, 0, 1];
const DYE_NAMES = [["Main", "Second", "Detail"], ["Rod", "Handle", "Bobber"]];

let owned = new Set();
let coins = 0;
let playing = false;
let name = "";
let onName = () => {};
let oldName = "";
let tab = "Breeds";
const place = { Body: 1, Clothes: 0 };
let ink = 4;

let past = [];
let future = [];
let lastChange = { key: "", at: 0 };
/** Functions that bring the visible part of the window up to date. */
let updates = [];

// --- the draft ---------------------------------------------------------------

const read = () => take(pup.edit_get());
const hex = (bytes, at) => (bytes[at] << 16) | (bytes[at + 1] << 8) | bytes[at + 2];
const wear = (bytes, slot) => bytes[59 + slot];
const color = (bytes, area) => hex(bytes, 11 + area * 3);
const dye = (bytes, slot, n) => hex(bytes, 64 + slot * 9 + n * 3);
const mark = (bytes, n) => bytes[109 + n];

const pack = (bytes) => btoa(String.fromCharCode(...bytes)).replace(/\+/g, "-").replace(/\//g, "_");

function unpack(code) {
  try {
    const raw = atob(code.replace(/-/g, "+").replace(/_/g, "/"));
    return Uint8Array.from(raw, (c) => c.charCodeAt(0));
  } catch {
    return new Uint8Array();
  }
}

/** Shows a look saved with `pack`. Returns whether it was a valid one. */
export function load(code) {
  return pup.edit_set(put(unpack(code))) === 1;
}

/** Remembers how the player looks now, for the start screen. */
export function remember() {
  if (dialog.open) return;
  pup.edit_open();
  saved.set("look", pack(read()));
}

/** Changes the draft so that it can be undone. Changes with the same key
 * shortly after each other, like dragging in the colour picker, are one step. */
function change(key, make) {
  const at = performance.now();
  if (key !== lastChange.key || at - lastChange.at > 800) {
    past.push(read());
    if (past.length > 100) past.shift();
    future = [];
  }
  lastChange = { key, at };
  make();
  refresh();
}

function step(from, to) {
  if (!from.length) return;
  to.push(read());
  pup.edit_set(put(from.pop()));
  lastChange.key = "";
  refresh();
}

function refresh() {
  for (const update of updates) update();
}

const isOwned = (slot, row) => catalog.slots[slot].items[row][1] === 0 || owned.has(`${slot},${row}`);

function missing() {
  const bytes = read();
  return catalog.slots
    .map((s, slot) => ({ slot, row: wear(bytes, slot) }))
    .filter(({ slot, row }) => !isOwned(slot, row))
    .map(({ slot, row }) => {
      const [label, price] = catalog.slots[slot].items[row];
      return { slot, row, label, price };
    });
}

export function setOwned(list) {
  owned = new Set(list.map(([slot, row]) => `${slot},${row}`));
}

export function addOwned(slot, row) {
  owned.add(`${slot},${row}`);
  toast(`${catalog.slots[slot].items[row][0]} is yours!`);
  if (dialog.open) refresh();
}

export function setCoins(n) {
  coins = n;
  if (dialog.open) refresh();
}

// --- pictures ------------------------------------------------------------------

function paint(canvas, length, [x, y, w, h, times]) {
  canvas.width = w;
  canvas.height = h;
  canvas.style.width = `${w * times}px`;
  canvas.getContext("2d").drawImage(picture(length, catalog.pup), -x, -y);
}

/** The pup on the dock, with the big moon behind it. Without the sky and the
 * water when `bare`, for in front of the real lake. */
export function stage(canvas, bare = false) {
  const c = canvas.getContext("2d");
  const back = document.createElement("canvas");
  const [w, h] = [back.width, back.height] = [canvas.width, canvas.height];
  const b = back.getContext("2d");
  const box = (fill, x, y, bw, bh) => { b.fillStyle = fill; b.fillRect(x, y, bw, bh); };
  const disc = (fill, cx, cy, r, flat = 1) => {
    for (let y = -r; y <= r; y++) {
      const half = Math.round(Math.sqrt(r * r - y * y));
      if (y % flat === 0) box(fill, cx - half, cy + y / flat, half * 2, 1);
    }
  };
  const up = bare ? 0 : h - 60;
  const shore = 28 + up;
  if (!bare) ["#9FB0E6", "#B4BCEC", "#CFCBF1", "#EAD9F0", "#FBE3E6"].forEach((sky, n) => box(sky, 0, n * (6 + up / 4), w, 6 + up / 4));
  if (!bare) for (const [x, y, l] of [[2, 8, 12], [6, 6, 5], [w - 13, 14, 13], [w - 9, 12, 6]]) box("#FFF3EE", x, y, l, 2);
  // In front of the real lake the moon has come down to be a raft.
  const [my, mr] = bare ? [30, 27] : [20 + up, 17];
  if (bare) {
    for (let n = 0; n < 13; n++) {
      const half = 30 + 14 * Math.sin((n / 12) * Math.PI) - (n % 3) * 3;
      box(n % 2 ? "#D9C2EC" : "#8C80D6", Math.round(w / 2 - half + (n % 4)), 39 + n * 2, Math.round(half * 2 - 5), 1);
    }
    disc("#3A2342", w / 2, my, mr + 1);
  }
  disc("#F6DDF3", w / 2, my, mr);
  disc("#FFF6E2", w / 2, my, mr - 2);
  for (const [x, y, r] of [[-7, -5, 4], [6, -8, 2], [9, 2, 3], [-10, 5, 2]]) disc("#EBCFEE", w / 2 + Math.round((x * mr) / 17), my + Math.round((y * mr) / 17), Math.round((r * mr) / 17));
  if (!bare) {
    // Islands adrift, a warm one and a cold one.
    for (const [x, y, half, top, rock, tree] of [[8, 15 + up, 6, "#E48284", "#643A62", "#F8B09A"], [w - 9, 20 + up, 5, "#86ADD8", "#343B63", "#B7D8EE"]]) {
      for (let n = 0; n < half; n++) box(rock, x - half + n, y + n, (half - n) * 2, 1);
      box(top, x - half - 1, y - 1, half * 2 + 2, 2);
      box("#573460", x, y - 5, 1, 4);
      disc(tree, x + 0.5, y - 7, 3);
    }
    ["#A99BE4", "#9284D4", "#8674C8", "#7566BC"].forEach((water, n) => box(water, 0, shore + n * 6, w, h));
    for (let y = 0; y < 14; y++) {
      // The moon again, broken up by the waves.
      const half = 13 - y * 0.6 + ((y * 7) % 5);
      if (y % 3 !== 2) box("#D9C2EC", Math.round(w / 2 - half), shore + 1 + y, Math.round(half * 2), 1);
    }
    for (let n = 0; n < 16; n++) box(n % 3 ? "#B9A8EA" : "#F3B7D2", (n * 37) % w, shore + 3 + ((n * 23) % 28), 3 + (n % 4), 1);
  }
  if (!bare) {
    const dock = h - 18;
    box("#4A2A4E", 5, dock, w - 10, h);
    for (let y = dock + 1; y < h; y += 5) {
      box("#DB9C72", 6, y, w - 12, 4);
      box("#F2C296", 6, y, w - 12, 1);
      box("#A8685C", 6, y + 4, w - 12, 1);
    }
    for (const x of [8, w - 12]) {
      box("#4A2A4E", x - 1, dock - 7, 6, 14);
      box("#CD8B69", x, dock - 6, 4, 12);
      box("#FFE6C8", x, dock - 6, 4, 2);
    }
  }
  const foot = bare ? 47 : h - 10;
  const me = { side: 0, pose: 0, running: false, run };

  function draw(now) {
    const pose = me.pose === 2 ? 2 + (Math.floor(now / 130) % 4) : me.pose;
    const wag = now % 5000 < 2400 && Math.floor(now / 170) % 2;
    const art = picture(pup.draw_draft(me.side, pose, wag), catalog.pup);
    c.clearRect(0, 0, w, h);
    c.drawImage(back, 0, 0);
    c.fillStyle = "rgb(46 42 63 / 30%)";
    c.fillRect(w / 2 - 9, foot, 18, 3);
    c.fillRect(w / 2 - 7, foot - 1, 14, 5);
    c.drawImage(art, w / 2 - 18, foot - 40);
  }

  /** Keeps drawing for as long as `wanted` returns true. */
  function run(wanted) {
    if (me.running) return;
    me.running = true;
    const loop = (now) => {
      me.running = wanted();
      if (!me.running) return;
      draw(now);
      requestAnimationFrame(loop);
    };
    requestAnimationFrame(loop);
  }
  return me;
}

// --- parts of the window -------------------------------------------------------

/** A picture button that shows a choice; `length` draws it. */
function choice({ label, length, cut = WHOLE, chosen, pick, price, locked }) {
  const canvas = el("canvas", { "aria-hidden": "true" });
  const cost = el("span.price");
  const button = el("button.slot.choice", { type: "button", onclick: pick }, canvas, el("span", {}, label), cost);
  const update = () => {
    paint(canvas, length(), cut);
    if (chosen) button.setAttribute("aria-pressed", chosen());
    const isLocked = locked?.() ?? false;
    cost.hidden = !isLocked;
    if (isLocked) cost.textContent = number(price);
    button.disabled = isLocked && !playing;
  };
  update();
  updates.push(update);
  return button;
}

function swatch(label, get, set, key) {
  const chip = el("i");
  const button = el("button.swatch", {
    type: "button",
    onclick: () => pickColor(button, get(read()), usedColors(), (rgb) => change(key, () => set(rgb))),
  }, chip, label);
  const update = () => { chip.style.background = `#${get(read()).toString(16).padStart(6, "0")}`; };
  update();
  updates.push(update);
  return button;
}

/** The colours on the pup now, most used first. */
function usedColors() {
  const bytes = read();
  const count = new Map();
  for (let n = 0; n < 16; n++) count.set(color(bytes, n), (count.get(color(bytes, n)) ?? 0) + 1);
  for (let slot = 0; slot < 5; slot++) {
    if (wear(bytes, slot) === 0 && slot !== 4) continue;
    for (let n = 0; n < 3; n++) count.set(dye(bytes, slot, n), (count.get(dye(bytes, slot, n)) ?? 0) + 1);
  }
  return [...count].sort((a, b) => b[1] - a[1]).map(([rgb]) => rgb);
}

function subnav(names, group) {
  return el("nav.sub", { "aria-label": group }, names.map((label, n) => el("button", {
    type: "button", "aria-pressed": place[group] === n,
    onclick: () => { place[group] = n; render(); },
  }, label)));
}

const panels = {
  Breeds: () => [
    el("p.quiet", {}, "Pick a pup to start from, then change anything. Clothes and your mark stay."),
    el("div.choices", {}, catalog.presets.map((label, n) => choice({
      label, length: () => pup.draw_choice(2, n, 0, 0),
      pick: () => change(`preset${n}`, () => pup.edit_preset(n)),
    }))),
  ],

  Body() {
    const n = place.Body;
    const part = catalog.parts[n];
    view.side = PART_SIDE[n];
    return [
      subnav(catalog.parts.map((p) => p.name), "Body"),
      el("div.swatches", {}, part.tints.map(([area, label]) => swatch(
        label, (b) => color(b, area), (rgb) => pup.edit_color(area, rgb), `color${area}`)),
        part.tints.length === 2 && el("button.chip2", {
          type: "button", title: `Use the first colour for both`,
          onclick: () => change("same", () => pup.edit_color(part.tints[1][0], color(read(), part.tints[0][0]))),
        }, "Make both the same")),
      el("div.choices", {}, part.styles.map((label, style) => choice({
        label, cut: PART_CUT[n],
        length: () => pup.draw_choice(0, n, style, PART_SIDE[n]),
        chosen: () => read()[n] === style,
        pick: () => change(`part${n}`, () => pup.edit_part(n, style)),
      }))),
    ];
  },

  Clothes() {
    const slot = place.Clothes;
    view.side = SLOT_SIDE[slot];
    const names = DYE_NAMES[slot === 4 ? 1 : 0];
    const dyes = el("div.swatches", {}, names.map((label, n) => swatch(
      label, (b) => dye(b, slot, n), (rgb) => pup.edit_dye(slot, n, rgb), `dye${slot}${n}`)),
      el("button.chip2", {
        type: "button",
        onclick: () => change("undye", () => pup.edit_wear(slot, wear(read(), slot))),
      }, "Original"));
    updates.push(() => { dyes.style.visibility = slot !== 4 && wear(read(), slot) === 0 ? "hidden" : ""; });
    updates.at(-1)();
    return [
      !playing && el("p.quiet", {}, "Every pup starts with its fur and a trusty stick. Clothes and better rods cost coins, and coins come from fish."),
      subnav(catalog.slots.map((s) => s.name), "Clothes"),
      dyes,
      el("div.choices", {}, catalog.slots[slot].items.map(([label, price], row) => slot === 4
        ? rodChoice(label, price, row)
        : choice({
          label, price, cut: SLOT_CUT[slot],
          locked: () => !isOwned(slot, row),
          length: () => pup.draw_choice(1, slot, row, 0),
          chosen: () => wear(read(), slot) === row,
          pick: () => wear(read(), slot) !== row && change(`wear${slot}`, () => pup.edit_wear(slot, row)),
        }))),
    ];
  },

  Mark() {
    view.side = 1;
    let painting = false;
    const cells = Array.from({ length: 25 }, (_, n) => {
      const cell = el("button", {
        type: "button", "aria-label": `Pixel ${(n % 5) + 1}, ${Math.floor(n / 5) + 1}`,
        onclick: () => dab(n),
        onpointerdown: (e) => { painting = true; e.target.releasePointerCapture?.(e.pointerId); dab(n); },
        onpointerenter: () => painting && dab(n),
      });
      updates.push(() => { cell.style.background = mark(read(), n) ? catalog.marks[mark(read(), n)] : ""; });
      return cell;
    });
    const dab = (n) => mark(read(), n) !== ink && change("mark", () => pup.edit_mark(n, ink));
    const inks = catalog.marks.map((rgb, n) => el("button.ink", {
      type: "button", title: n ? rgb : "Eraser", "aria-label": n ? `Colour ${rgb}` : "Eraser",
      "aria-pressed": n === ink, style: n ? `background:${rgb}` : "",
      onclick: (e) => {
        ink = n;
        for (const b of e.target.parentNode.children) b.setAttribute("aria-pressed", b === e.target);
      },
    }));
    const grid = el("div.pixels", { onpointerleave: () => { painting = false; }, onpointerup: () => { painting = false; } }, cells);
    const edit = (label, move) => el("button", {
      type: "button",
      onclick: () => change(`all${label}`, () => {
        const old = read();
        for (let n = 0; n < 25; n++) pup.edit_mark(n, move(old, n % 5, Math.floor(n / 5)));
      }),
    }, label);
    return [
      el("p.quiet", {}, "Draw your own mark. It sits on the chest, the hip and the back."),
      el("div.row.top", {}, grid, el("div", {}, el("div.inks", {}, inks),
        el("div.row", {},
          edit("Mirror", (old, x, y) => mark(old, y * 5 + 4 - x)),
          edit("Turn", (old, x, y) => mark(old, (4 - x) * 5 + y)),
          edit("Clear", () => 0)))),
    ];
  },

  "My pups"() {
    const list = saved.get("pups", []);
    const keep = (next) => {
      if (saved.set("pups", next)) render();
      else toast("The browser did not allow saving.");
    };
    const code = el("input", { placeholder: "Paste a pup code", spellcheck: false, "aria-label": "Pup code" });
    return [
      el("div.row", {}, el("button", {
        type: "button",
        onclick: () => {
          if (list.length >= MAX_SAVED) return toast(`There is room for ${MAX_SAVED} pups. Remove one first.`);
          keep([...list, pack(read())]);
        },
      }, "Keep this pup"),
      el("button", { type: "button", onclick: () => copy(SHARE + pack(read())) }, "Copy its code")),
      el("div.row", {}, code, el("button", {
        type: "button",
        onclick: () => {
          const look = unpack(code.value.trim().replace(SHARE, ""));
          let ok = false;
          change("code", () => { ok = pup.edit_set(put(look)) === 1; });
          if (!ok) { past.pop(); toast("This is not a pup code."); }
        },
      }, "Use code")),
      list.length
        ? el("div.choices", {}, list.map((look, n) => el("div.kept", {}, choice({
          label: `Pup ${n + 1}`, cut: [2, 11, 32, 34, 3],
          length: () => {
            const now = read();
            load(look);
            const drawn = pup.draw_draft(0, 0, 0);
            const pixels = take(drawn);
            pup.edit_set(put(now));
            return put(pixels);
          },
          pick: () => change(`kept${n}`, () => load(look)),
        }), el("button.tool.coral", {
          type: "button", title: "Remove", "aria-label": `Remove pup ${n + 1}`,
          onclick: () => keep(list.filter((_, i) => i !== n)),
        }, icon("close")))))
        : el("p.quiet", {}, "Pups you keep are listed here, in this browser. A code brings a pup to a friend."),
    ];
  },
};

function rodChoice(label, price, row) {
  const colors = ["i", "i", "i"].map((tag) => el(tag));
  const cost = el("span.price");
  const button = el("button.slot.choice.rod", {
    type: "button",
    onclick: () => wear(read(), 4) !== row && change("wear4", () => pup.edit_wear(4, row)),
  }, el("span.rodart", {}, colors), el("span", {}, label), cost);
  const update = () => {
    const now = read();
    pup.edit_wear(4, row);
    const original = read();
    pup.edit_set(put(now));
    const shown = wear(now, 4) === row ? now : original;
    colors.forEach((c, n) => { c.style.background = `#${dye(shown, 4, n).toString(16).padStart(6, "0")}`; });
    button.setAttribute("aria-pressed", wear(now, 4) === row);
    const locked = !isOwned(4, row);
    cost.hidden = !locked;
    if (locked) cost.textContent = number(price);
    button.disabled = locked && !playing;
  };
  update();
  updates.push(update);
  return button;
}

// --- the window ------------------------------------------------------------------

const canvas = el("canvas", { width: 72, height: 76 });
const view = stage(canvas);
const POSES = ["Stand", "Sit", "Walk"];

function tool(name, title, onclick) {
  return el("button.tool", { type: "button", title, "aria-label": title, onclick }, icon(name));
}

/** What still has to be paid, and the button that keeps the pup. */
function till() {
  const shop = el("div.till");
  const update = () => {
    const wanted = missing();
    const done = el("button.main", {
      type: "button", disabled: wanted.length > 0, onclick: finish,
    }, playing ? "Save" : "Done");
    if (!wanted.length) return shop.replaceChildren(done);
    const undress = el("button", {
      type: "button",
      onclick: () => change("undress", () => wanted.forEach(({ slot }) => {
        // Back to what was worn before trying things on.
        const old = wear(before, slot);
        pup.edit_wear(slot, isOwned(slot, old) ? old : 0);
      })),
    }, "Take it off");
    shop.replaceChildren(undress, ...wanted.map(({ slot, row, label, price }) => el("button.sun", {
      type: "button", disabled: price > coins,
      onclick: () => { pup.buy(slot, row); pump(); },
    }, price > coins ? `${label}: ${number(price - coins)} coins short` : [`Buy ${label.toLowerCase()} `, icon("coin"), number(price)])), done);
  };
  update();
  updates.push(update);
  return shop;
}

const TABS = { Breeds: "paw", Body: "brush", Clothes: "shirt", Mark: "star", "My pups": "chest" };

function render() {
  updates = [];
  const undo = tool("undo", "Undo", () => step(past, future));
  const redo = tool("redo", "Redo", () => step(future, past));
  updates.push(() => { undo.disabled = !past.length; redo.disabled = !future.length; });
  const content = panels[tab]();
  const purse = playing && el("div.purse", {}, icon("coin"), el("span"));
  if (purse) updates.push(() => { purse.lastChild.textContent = number(coins); });
  const input = el("input", { value: name, maxLength: 16, placeholder: "Name", spellcheck: false, "aria-label": "Name", oninput: () => { name = input.value; } });
  fill(dialog, "My pup",
    el("div.workshop", {},
      el("div.side", {},
        el("div.stage", {}, canvas, purse,
          tool("left", "Turn left", () => { view.side = (view.side + 3) % 4; }),
          tool("right", "Turn right", () => { view.side = (view.side + 1) % 4; })),
        el("label.nameplate", {}, input),
        el("div.row.centre", {}, undo, redo,
          el("button", {
            type: "button", title: "Change the pose",
            onclick: (e) => { view.pose = (view.pose + 1) % 3; e.target.textContent = POSES[view.pose]; },
          }, POSES[view.pose])),
        el("button", { type: "button", onclick: () => change("dice", () => pup.edit_dice()) }, icon("dice"), "Surprise me")),
      el("div.bench", {},
        el("nav.tabs", {}, Object.keys(panels).map((label) => el("button", {
          type: "button", "aria-pressed": label === tab,
          onclick: () => { tab = label; render(); },
        }, icon(TABS[label]), el("span", {}, label)))),
        el("div.panel", {}, content))),
    till());
  refresh();
}

function finish() {
  name = name.trim();
  if (playing) {
    pup.edit_save();
    if (name && name !== oldName) pup.rename(put(name));
    pump();
  }
  saved.set("look", pack(read()));
  onName(name);
  finished = true;
  dialog.close();
}

let finished = false;
let before = null;

dialog.addEventListener("close", () => {
  // Closed without saving: on the start screen, go back to the pup before.
  if (!finished && !playing && before) pup.edit_set(put(before));
  updates = [];
});

export function open(options) {
  playing = options.playing;
  name = options.name;
  onName = options.onName ?? (() => {});
  oldName = options.name;
  if (playing) pup.edit_open();
  before = read();
  finished = false;
  past = [];
  future = [];
  render();
  dialog.showModal();
  view.run(() => dialog.open);
}
