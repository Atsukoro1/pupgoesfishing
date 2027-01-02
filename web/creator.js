// The pup creator. The pup being made lives in the WebAssembly module (the
// "draft"); this window changes it piece by piece and shows the result.

import { catalog, picture, pup, put, take, view as memory } from "./wasm.js";
import { $, copy, el, fill, goes, icon, lower, number, printed, raise, saved, toast } from "./dom.js";
import { box as picker, css, match, pickColor } from "./picker.js";
import { online, pump } from "./net.js";
import * as profile from "./profile.js";

const dialog = $("#creator");
const SHARE = "PUP1-";
const MAX_SAVED = 30;
/** The sides a thumbnail shows best, by body part: 0 front, 1 side, 2 back. */
const PART_SIDE = [0, 0, 1, 0, 0, 0, 1, 0, 0, 1, 0];
/** Cut-outs for the thumbnails: left, top, width, height and enlargement. */
const HEAD = [4, 14, 28, 22, 3];
const WHOLE = [2, 14, 32, 31, 3];
const PART_CUT = [WHOLE, HEAD, HEAD, HEAD, HEAD, HEAD, WHOLE, HEAD, WHOLE, WHOLE, WHOLE];
const SLOT_CUT = [[3, 11, 30, 25, 3], HEAD, [3, 15, 30, 27, 3], [3, 15, 30, 29, 3], WHOLE];
const SLOT_SIDE = [0, 0, 0, 0, 1];
const DYE_NAMES = [["Main", "Second", "Detail"], ["Rod", "Handle", "Bobber"]];
const ROD = 4;

let owned = new Set();
/** What was just paid for and is on its way. */
const ordered = new Set();
let coins = 0;
let playing = false;
/** In a shop, the rows of clothes that it sells. */
let sold = null;
let name = "";
let onName = () => {};

/** The pup as the server has it, or will have it in a moment. It is kept while
 *  there is no connection, when the draft cannot be started from the lake. */
let own = null;
/** Whether the server knows this pup on the connection there is now. */
let here = false;
const connected = () => (here &&= online());

/** The pup when the window opened. */
let before = null;
let oldName = "";
/** For each slot, the last thing in it that was free or paid for. */
const worn = [];

// --- the draft ---------------------------------------------------------------

const read = () => take(pup.edit_get());
const same = (a, b) => a.length === b.length && a.every((v, n) => v === b[n]);
const hex = (bytes, at) => (bytes[at] << 16) | (bytes[at + 1] << 8) | bytes[at + 2];
const wear = (bytes, slot) => bytes[59 + slot];
const color = (bytes, area) => hex(bytes, 11 + area * 3);
const dyeAt = (slot) => 64 + slot * 9;
const dye = (bytes, slot, n) => hex(bytes, dyeAt(slot) + n * 3);
const mark = (bytes, n) => bytes[109 + n];

/** The draft as bytes, up to date after every change. */
let now = read();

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

/** Takes everything off. A pup that starts anew owns nothing. */
export const undress = () => catalog.slots.forEach((_, slot) => pup.edit_wear(slot, 0));

/** Uses the draft for something else and puts it back. */
function borrow(make) {
  const old = read();
  const result = make();
  pup.edit_set(put(old));
  return result;
}

/** What a slot looks like with its free thing. */
const bare = borrow(() => catalog.slots.map((_, slot) => {
  pup.edit_wear(slot, 0);
  return read().slice(dyeAt(slot), dyeAt(slot + 1));
}));

let past = [];
let future = [];
let lastChange = { key: "", at: 0, press: 0 };
/** Counts the presses of a finger or button; `held` while one is down. */
let press = 0;
let held = false;
/** The look the window was left with. Its history is good for as long as the
 *  pup still looks like that. */
let left = null;

/** Changes the draft so that it can be undone. What is changed in one drag, or
 *  with keys shortly after each other, is one step. */
function change(key, make) {
  const at = performance.now();
  const goesOn = key === lastChange.key && press === lastChange.press && (held || at - lastChange.at < 800);
  make();
  if (same(read(), now)) return;
  if (!goesOn) {
    past.push(now);
    if (past.length > 100) past.shift();
    future = [];
  }
  lastChange = { key, at, press };
  refresh(goesOn);
}

function step(from, to) {
  if (!from.length) return;
  to.push(now);
  pup.edit_set(put(from.pop()));
  lastChange.key = "";
  refresh();
}

const undo = () => step(past, future);
const redo = () => step(future, past);

// --- what is paid for ----------------------------------------------------------

const isPaid = (slot, row) => catalog.slots[slot].items[row][1] === 0 || (playing && owned.has(`${slot},${row}`));
const isOwned = (slot, row) => isPaid(slot, row) || ordered.has(`${slot},${row}`);

function missing(bytes = now) {
  return catalog.slots
    .map((_, slot) => ({ slot, row: wear(bytes, slot) }))
    .filter(({ slot, row }) => !isOwned(slot, row))
    .map(({ slot, row }) => {
      const [label, price] = catalog.slots[slot].items[row];
      return { slot, row, label, price };
    });
}

function rememberWorn(bytes) {
  catalog.slots.forEach((_, slot) => {
    const row = wear(bytes, slot);
    if (isPaid(slot, row)) worn[slot] = { row, dyes: bytes.slice(dyeAt(slot), dyeAt(slot + 1)) };
    else worn[slot] ??= { row: 0, dyes: bare[slot] };
  });
}

/** The same look, but with what was worn before instead of unpaid things. */
function paidOnly(bytes = now, slots = missing(bytes).map(({ slot }) => slot)) {
  const look = bytes.slice();
  for (const slot of slots) {
    look[59 + slot] = worn[slot].row;
    look.set(worn[slot].dyes, dyeAt(slot));
  }
  return look;
}

const takeOff = (slots) => change("undress", () => pup.edit_set(put(paidOnly(now, slots))));

/** What the player's pup wears, by slot, "" for nothing. */
export const outfit = () => catalog.slots.map(({ items }, slot) => {
  const row = own ? wear(own.look, slot) : 0;
  return row ? items[row][0].toLowerCase() : "";
});

export function setOwned(list) {
  owned = new Set(list.map(([slot, row]) => `${slot},${row}`));
  // Whatever was ordered before the connection broke is in the list or lost.
  ordered.clear();
  if (dialog.open) refresh();
}

let arrived = [];

export function addOwned(slot, row) {
  owned.add(`${slot},${row}`);
  ordered.delete(`${slot},${row}`);
  arrived.push(catalog.slots[slot].items[row][0]);
  if (!ordered.size) thank();
  if (dialog.open) refresh();
}

/** One message for everything that was bought together. */
function thank() {
  if (arrived.length) toast(`${arrived.length > 1 ? `${arrived.length} things` : arrived[0]}, all yours!`);
  arrived = [];
}

export function setCoins(n) {
  coins = n;
  if (!dialog.open) return;
  for (const update of prices) update();
  showTill();
}

/** Buys everything that is worn and saves the pup with it right away. */
function buyAll() {
  const wanted = missing();
  if (!wanted.length || !connected()) return;
  for (const { slot, row } of wanted) {
    ordered.add(`${slot},${row}`);
    pup.buy(slot, row);
  }
  post(now, own.name);
  refresh();
  // Whatever the server did not sell goes back to the shop.
  setTimeout(() => {
    const failed = wanted.filter(({ slot, row }) => ordered.delete(`${slot},${row}`));
    if (!failed.length) return;
    thank();
    if (!connected()) return;
    toast("The shop does not answer. Try it again in a moment.");
    if (dialog.open) refresh();
    else post(paidOnly(own.look, failed.map(({ slot }) => slot)), own.name);
  }, 4000);
}

// --- keeping the pup -------------------------------------------------------------

// A pup on its way to the server is noted in the browser under "draft" until
// the server shows it to everybody. So is one that is still being made. If the
// connection breaks or the page is closed, it is sent the next time.

let tries = 0;
let answer = 0;

function post(look, called) {
  if (!playing) {
    pup.edit_set(put(look));
    saved.set("look", pack(look));
    return onName(called);
  }
  const from = own;
  own = { look, name: called };
  tries = 0;
  send({ code: saved.get("code"), look: pack(look), name: called, sent: true }, from.name);
}

function send(note, oldName) {
  saved.set("draft", note);
  borrow(() => load(note.look) && pup.edit_save());
  if (note.name && note.name !== oldName) pup.rename(put(note.name));
  pump();
  clearTimeout(answer);
  answer = setTimeout(sendAgain, 3000);
}

/** The server skips messages when too many come at once. */
function sendAgain() {
  const note = saved.get("draft");
  if (note?.sent && connected() && ++tries <= 3) send(note);
}

/** The server showed the player's pup. It is remembered for the start screen
 *  and for times without a connection. */
export function remember() {
  here = true;
  // Made ahead of time, the window opens at once.
  (window.requestIdleCallback ?? setTimeout)(() => build());
  const draft = dialog.open && read();
  if (!dialog.open) playing = true;
  pup.edit_open();
  own = { look: read(), name: saved.get("name", "") };
  if (draft) pup.edit_set(put(draft));
  saved.set("look", pack(own.look));
  const note = saved.get("draft");
  if (!note) return;
  const isThere = note.look === pack(own.look) && (!note.name || note.name === own.name);
  if (isThere || note.code !== saved.get("code")) return saved.set("draft", null);
  if (dialog.open) return;
  if (!note.sent) {
    tries = 0;
    offerUndo("The pup you were making is saved.", own);
  }
  if (++tries > 3) return saved.set("draft", null);
  const from = own;
  worn.length = 0;
  rememberWorn(own.look);
  // What was still being paid for when the connection broke may not be owned.
  own = { look: paidOnly(unpack(note.look)), name: note.name || own.name };
  send({ ...note, look: pack(own.look), sent: true }, from.name);
}

/** The name as the server will write it. */
const called = () => name.replace(/\s+/g, " ").trim() || (playing ? oldName : "");
const differs = (it) => called() !== it.name || !same(paidOnly(), it.look);
const unsaved = () => (playing ? differs(own) : true);

/** Notes down what is being made, in case the page goes away. */
function noteDown() {
  clearTimeout(noting);
  noting = 0;
  if (!playing) return saved.set("look", pack(paidOnly()));
  if (unsaved()) saved.set("draft", { code: saved.get("code"), look: pack(paidOnly()), name: called(), sent: false });
  else if (!saved.get("draft")?.sent) saved.set("draft", null);
}

let noting = 0;
const noteSoon = () => { noting ||= setTimeout(noteDown, 400); };
addEventListener("pagehide", () => noting && noteDown());
document.addEventListener("visibilitychange", () => noting && noteDown());

/** The message with a way back to the pup from before. */
let offered = null;

function offerUndo(message, was) {
  const node = offered = raise(el("div.toast", {}, message, el("button.sun", {
    type: "button",
    onclick() {
      lower(node);
      // The game may have started since.
      playing = !document.body.classList.contains("starting");
      post(was.look, was.name);
      toast("Your pup is as it was before.");
    },
  }, "Undo")), 8);
}

/** Keeps what was made, except for things that are not paid for. */
function settle() {
  settled = true;
  const unpaid = missing();
  const stays = unpaid.length > 0 && `Back in the shop: ${unpaid.length > 1 ? `${unpaid.length} things` : unpaid[0].label.toLowerCase()}.`;
  // As a change, so that Undo in the window puts them on again next time.
  if (unpaid.length) takeOff();
  clearTimeout(noting);
  noting = 0;
  left = now;
  const was = { look: before, name: oldName };
  const isNew = differs(was);
  if (unsaved()) post(now, called());
  if (isNew) offerUndo(stays ? `Saved. ${stays}` : "Saved.", was);
  else if (stays) toast(stays);
}

let settled = true;

/** Closes the window and keeps the pup. Without a connection it stays open,
 *  unless there is nothing to lose. */
export function close() {
  if (!dialog.open) return;
  if (playing && !connected() && unsaved()) return knock();
  settle();
  dialog.close();
  closedAt = performance.now();
}

// The second half of a double click on Save or the X must not cast the line
// or walk off, now that there is only the lake under it.
let closedAt = -1000;
let stray = false;
for (const type of ["pointerdown", "mousedown", "click"]) {
  addEventListener(type, (e) => {
    if (type === "pointerdown") stray = performance.now() - closedAt < 450 && !e.target.closest?.("#toasts, dialog");
    // A click without `detail` comes from the keyboard.
    if (stray && (type !== "click" || e.detail)) e.stopPropagation();
  }, { capture: true });
}

dialog.addEventListener("close", () => {
  profile.keep();
  closePicker();
  if (settled) return;
  // Something else than this window closed it.
  if (!playing || connected() || !unsaved()) return settle();
  noteDown();
  if (document.body.classList.contains("starting")) return toast("Your changes are kept. They come back with your pup.");
  show();
  knock();
});

// Escape, the back gesture of a phone, a press beside the window or its key.
dialog.addEventListener("cancel", (e) => {
  if (e.target !== dialog) return;
  e.preventDefault();
  if (dyeing) closePicker(true);
  else close();
});

dialog.addEventListener("pointerdown", () => { press++; held = true; }, { capture: true });
for (const type of ["pointerup", "pointercancel"]) addEventListener(type, () => { held = false; }, { capture: true });

// Not on the window alone: Undo loses the keyboard when nothing is left to undo.
addEventListener("keydown", (e) => {
  if (!dialog.open || e.target.matches("input:not([type=range])")) return;
  // The keys of the windows close this one, not only the colours.
  if (!e.ctrlKey && !e.metaKey && /^Key[CBTPO]$/.test(printed(e))) return closePicker();
  if (!e.ctrlKey && !e.metaKey) return;
  if (printed(e) === "KeyZ") (e.shiftKey ? redo : undo)();
  else if (printed(e) === "KeyY") redo();
  else return;
  e.preventDefault();
}, { capture: true });

// --- pictures ------------------------------------------------------------------

/** Pictures on buttons: { node, paint, still, drawn }. A `still` one does not
 *  depend on the draft. */
let thumbs = [];
/** Counts the changes of the draft; `drawn` is the count a picture shows. */
let version = 0;
let painting = 0;

/** Paints those in view, for a few milliseconds; the rest in the next frames. */
function paintThumbs() {
  cancelAnimationFrame(painting);
  painting = 0;
  const until = performance.now() + 12;
  const area = list.getBoundingClientRect();
  if (!area.height) return;
  for (const it of thumbs) {
    if (it.drawn === version || (it.still && it.drawn >= 0)) continue;
    const at = it.node.getBoundingClientRect();
    if (at.bottom < area.top - 60 || at.top > area.bottom + 60) continue;
    if (performance.now() > until) return void (painting = requestAnimationFrame(paintThumbs));
    it.paint();
    it.drawn = version;
  }
}

let waiting = 0;

/** While a colour is being dragged, only the big pup follows at once. */
function paintSoon(later) {
  clearTimeout(waiting);
  if (later) waiting = setTimeout(paintThumbs, 140);
  else if (!painting) painting = requestAnimationFrame(paintThumbs);
}

/** A canvas for a cut-out of a pup. */
function frame([, , w, h, times]) {
  return el("canvas", { width: w, height: h, style: `width:${w * times}px;height:${h * times}px`, "aria-hidden": "true" });
}

function paint(canvas, length, [x, y]) {
  const [w, h] = catalog.pup;
  if (length !== w * h * 4) return;
  canvas.getContext("2d").putImageData(new ImageData(memory(pup.buffer(length), length), w, h), -x, -y);
}

/** The pup on the dock, with the big moon behind it. Only the pup and its shadow
 * when `bare`, for in front of the real lake. */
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
  // A wide stage only shows more of the water at both sides.
  if (!bare) {
    const mid = w / 2;
    const up = h - 64;
    const shore = 28 + up;
    ["#9FB0E6", "#B4BCEC", "#CFCBF1", "#EAD9F0", "#FBE3E6"].forEach((sky, n) => box(sky, 0, n * (6 + up / 4), w, 6 + up / 4));
    for (const [x, y, l] of [[mid - 26, 31, 12], [mid - 22, 29, 5], [mid + 2, 35, 13], [mid + 6, 33, 6]]) box("#FFF3EE", x, y, l, 2);
    const [my, mr] = [20 + up, 17];
    disc("#F6DDF3", w / 2, my, mr);
    disc("#FFF6E2", w / 2, my, mr - 2);
    for (const [x, y, r] of [[-7, -5, 4], [6, -8, 2], [9, 2, 3], [-10, 5, 2]]) disc("#EBCFEE", w / 2 + Math.round((x * mr) / 17), my + Math.round((y * mr) / 17), Math.round((r * mr) / 17));
    // Islands adrift, a warm one and a cold one.
    for (const [x, y, half, top, rock, tree] of [[mid - 22, 8 + up, 6, "#E48284", "#643A62", "#F8B09A"], [mid + 22, 9 + up, 5, "#86ADD8", "#343B63", "#B7D8EE"]]) {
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
    for (let n = 0; n < 24; n++) box(n % 3 ? "#B9A8EA" : "#F3B7D2", (n * 37) % w, shore + 3 + ((n * 23) % 28), 3 + (n % 4), 1);
    const dock = h - 22;
    box("#4A2A4E", mid - 31, dock, 62, h);
    for (let y = dock + 1; y < h; y += 5) {
      box("#DB9C72", mid - 30, y, 60, 4);
      box("#F2C296", mid - 30, y, 60, 1);
      box("#A8685C", mid - 30, y + 4, 60, 1);
    }
    for (const x of [mid - 28, mid + 24]) {
      box("#4A2A4E", x - 1, dock - 7, 6, 14);
      box("#CD8B69", x, dock - 6, 4, 12);
      box("#FFE6C8", x, dock - 6, 4, 2);
    }
  }
  const foot = bare ? 47 : h - 14;
  /** `holds`: whether the pup shows its rod. */
  const me = { side: 0, pose: 0, holds: false, running: false, run };
  let drawn = [];

  function draw(now) {
    const pose = me.pose === 2 ? 2 + (Math.floor(now / 130) % 4) : me.pose;
    const wag = now % 5000 < 2400 && Math.floor(now / 170) % 2;
    const look = read();
    const wanted = [me.side, pose, wag, me.holds, ...look];
    if (same(wanted, drawn)) return;
    drawn = wanted;
    const art = picture(pup.draw_draft(me.side, pose, wag), catalog.pup);
    c.clearRect(0, 0, w, h);
    c.drawImage(back, 0, 0);
    c.fillStyle = "rgb(46 42 63 / 30%)";
    if (bare) c.fillRect(w / 2 - 10, foot, 20, 2);
    else c.fillRect(w / 2 - 9, foot, 18, 3);
    c.fillRect(w / 2 - 7, foot - 1, 14, 5);
    if (me.holds) drawRod(look);
    c.drawImage(art, w / 2 - 18, foot - 40);
  }

  /** The rod, on the side of the pup's nose and behind its paws. */
  function drawRod(look) {
    paintRod(rodInHand, rodColors(look));
    c.save();
    c.translate(w / 2, foot - 26);
    if (me.side === 3) c.scale(-1, 1);
    c.drawImage(rodInHand, 5, 0);
    c.restore();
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

/** Functions that bring the visible part of the window up to date: `updates`
 *  after a change of the pup, `prices` after the coins changed. */
let updates = [];
let prices = [];

/** Runs now and after every change. */
function follow(update, on = updates) {
  update();
  on.push(update);
}

function shownPrice(slot, row, price) {
  const tag = el("span.price", {}, number(price));
  follow(() => { tag.hidden = isOwned(slot, row); });
  if (playing) follow(() => tag.classList.toggle("dear", price > coins), prices);
  return tag;
}

/** A picture button that shows a choice; `length` draws it. */
function choice({ label, length, cut = WHOLE, chosen, pick, tag, still }) {
  const art = frame(cut);
  const button = el("button.slot.choice", { type: "button", onclick: pick }, art, el("span", {}, label), tag);
  if (chosen) follow(() => button.setAttribute("aria-pressed", chosen()));
  thumbs.push({ node: button, still, drawn: -1, paint: () => paint(art, length(), cut) });
  return button;
}

/** Something to wear. Pressed again, an unpaid thing goes back to the shop. */
function garment(slot, row, make) {
  const [label, price] = catalog.slots[slot].items[row];
  const key = `wear${slot}`;
  const button = make({
    label, tag: price > 0 && shownPrice(slot, row, price),
    chosen: () => wear(now, slot) === row,
    pick() {
      if (wear(now, slot) !== row) return change(key, () => pup.edit_wear(slot, row));
      // Not on the second half of a double click.
      if (!isOwned(slot, row) && performance.now() - lastChange.at > 500) takeOff([slot]);
    },
  });
  if (!playing) button.disabled = price > 0;
  return button;
}

const ROD_ART = "...................k..../..................krk.../.................krrk.../................krrkl.../...............krrk.l.../..............krrk..l.../.............krrk...l.../............krrk....l.../...........krrk.....l.../..........krrk......l.../.........krrk.......l.../........krrk.......kk.../......kkrrk.......kbbk../.....khrrk.......kbwbbk./....khhhk........kbbbbk./...khhhk..........kbbk../..khhhk............kk.../.khhhk................../khhhk.................../khhk..................../.kk.....................".split("/");

function paintRod(canvas, [stick, grip, float]) {
  const c = canvas.getContext("2d");
  const colors = { k: "#3A2342", l: "#85657E", w: "#FFFDF4", r: css(stick), h: css(grip), b: css(float) };
  ROD_ART.forEach((line, y) => [...line].forEach((letter, x) => {
    if (!colors[letter]) return;
    c.fillStyle = colors[letter];
    c.fillRect(x, y, 1, 1);
  }));
}

const rodColors = (look) => [0, 1, 2].map((n) => dye(look, ROD, n));
const rodInHand = el("canvas", { width: ROD_ART[0].length, height: ROD_ART.length });

function rod({ label, tag, chosen, pick }, row) {
  const original = borrow(() => { pup.edit_wear(ROD, row); return read(); });
  const art = frame([0, 0, ROD_ART[0].length, ROD_ART.length, 3]);
  const button = el("button.slot.choice", { type: "button", onclick: pick }, art, el("span", {}, label), tag);
  let drawn = "";
  follow(() => {
    button.setAttribute("aria-pressed", chosen());
    const colors = rodColors(chosen() ? now : original);
    if (drawn === colors.join()) return;
    drawn = colors.join();
    paintRod(art, colors);
  });
  return button;
}

/** The colours on the pup now, most used first. */
function usedColors() {
  const count = new Map();
  const add = (rgb) => count.set(rgb, (count.get(rgb) ?? 0) + 1);
  for (let n = 0; n < 16; n++) add(color(now, n));
  for (let slot = 0; slot < 5; slot++) {
    if (wear(now, slot) === 0 && slot !== ROD) continue;
    for (let n = 0; n < 3; n++) add(dye(now, slot, n));
  }
  return [...count].sort((a, b) => b[1] - a[1]).map(([rgb]) => rgb);
}

/** The swatch whose colour is being changed. */
let dyeing = null;

function openPicker(swatch) {
  if (dyeing === swatch) return closePicker();
  const wasOpen = dyeing;
  dyeing = swatch;
  pickColor({
    now: swatch.get(now), used: usedColors(), extra: swatch.extra,
    onPick: (rgb) => change(swatch.key, () => swatch.set(rgb)),
    onDone: () => closePicker(true),
  });
  if (!wasOpen) $(".inside", dialog).classList.add("picking");
  markSwatch();
  paintSoon();
}

/** When the picker went away: under it lies the button that closes the window. */
let pickedAt = 0;

function closePicker(focus = false) {
  if (!dyeing) return;
  if (focus) dyeing.node.focus({ preventScroll: true });
  dyeing = null;
  pickedAt = performance.now();
  $(".inside", dialog).classList.remove("picking");
  markSwatch();
  paintSoon();
}

function markSwatch() {
  for (const node of dialog.querySelectorAll(".swatch")) node.setAttribute("aria-pressed", dyeing?.node === node);
}

function swatch(label, { get, set, key, extra }) {
  const chip = el("i");
  const node = el("button.swatch", { type: "button", "aria-pressed": "false", onclick: () => openPicker(it) }, chip, el("span", {}, label));
  const it = { node, get, set, key, extra };
  follow(() => { chip.style.background = css(get(now)); });
  return node;
}

/** A row of names; the arrow keys walk along it. */
function row(kind, label, names, chosen, pick, due = () => false) {
  const buttons = names.map((text, n) => el("button", { type: "button", "aria-label": text, onclick: () => pick(n) }, kind === "nav.tabs" && icon(TABS[text]), el("span", {}, text)));
  const nav = el(kind, { "aria-label": label }, buttons);
  const update = () => buttons.forEach((button, n) => {
    button.setAttribute("aria-pressed", chosen() === n);
    button.tabIndex = chosen() === n ? 0 : -1;
    button.classList.toggle("due", due(n));
  });
  nav.onkeydown = (e) => {
    const at = buttons.indexOf(document.activeElement);
    const to = aim(e.key, at, buttons.filter((button) => !button.hidden).length, 1);
    if (at < 0 || to === null) return;
    e.preventDefault();
    if (to === at) return;
    pick(to);
    buttons[to].focus();
  };
  return { nav, update, buttons };
}

/** Where an arrow key leads from one of `count` things in rows of `wide`. */
function aim(key, at, count, wide) {
  const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -wide, ArrowDown: wide }[key];
  const to = key === "Home" ? 0 : key === "End" ? count - 1 : step && at + step;
  if (to === undefined) return null;
  return to >= 0 && to < count ? to : at;
}

/** The arrow keys walk over the pictures as well, but do not choose. */
function walkGrid(e) {
  const buttons = [...list.querySelectorAll(".choice:not(:disabled)")];
  const at = buttons.indexOf(document.activeElement);
  if (at < 0) return;
  const top = buttons[0].getBoundingClientRect().top;
  const wide = buttons.filter((b) => Math.abs(b.getBoundingClientRect().top - top) < 4).length;
  const to = aim(e.key, at, buttons.length, wide);
  if (to === null) return;
  e.preventDefault();
  buttons[to].focus();
}

/** The names of the parts of a tab, on one line that can be longer than the
 *  window on a phone. */
function subnav(group, names, due) {
  const line = row("nav.sub", group, names, () => place[group], (n) => {
    place[group] = n;
    line.update();
    showPart();
    reveal(line.nav, line.buttons[n]);
  }, due);
  follow(line.update);
  line.nav.onscroll = showRest;
  requestAnimationFrame(() => {
    reveal(line.nav, line.buttons[place[group]]);
    showRest();
  });
  return [line.nav, ...goes(line.nav)];
}

/** Marks the sides on which the line of names goes on. */
function showRest() {
  const line = sub.firstChild;
  if (!line) return;
  sub.classList.toggle("before", line.scrollLeft > 4);
  sub.classList.toggle("after", line.scrollLeft < line.scrollWidth - line.clientWidth - 4);
}

/** Scrolls a box, and nothing around it, so that a thing in it is seen. */
function reveal(box, node) {
  const [out, at] = [box.getBoundingClientRect(), node.getBoundingClientRect()];
  if (!out.height) return;
  const zoom = out.height / box.offsetHeight;
  box.scrollLeft += (at.left + at.width / 2 - out.left - out.width / 2) / zoom;
  if (at.top < out.top) box.scrollTop -= (out.top - at.top) / zoom + 8;
  else if (at.bottom > out.bottom) box.scrollTop += (at.bottom - out.bottom) / zoom + 8;
}

let tab = "Breeds";
const place = { Body: 1, Clothes: 0 };
let ink = 4;

/** The bodies of the breeds, to tell which one the pup has. */
let breeds = null;
const body = (bytes) => bytes.slice(0, 59);
const breedBodies = () => borrow(() => catalog.presets.map((_, n) => { pup.edit_preset(n); return body(read()); }));

/** What is in a part of the window: `head` stays in place, `list` scrolls, and
 *  the big pup turns to `side`. */
const parts = {
  Breeds() {
    breeds ??= breedBodies();
    return {
      head: [el("p.quiet", {}, "Pick a breed. Clothes and mark stay.")],
      list: el("div.choices", {}, catalog.presets.map((label, n) => choice({
        label, still: true, length: () => pup.draw_choice(2, n, 0, 0),
        chosen: () => same(body(now), breeds[n]),
        pick: () => same(body(now), breeds[n]) || change(`preset${n}`, () => pup.edit_preset(n)),
      }))),
    };
  },

  Body() {
    const n = place.Body;
    const part = catalog.parts[n];
    const areas = part.tints.map(([area]) => area);
    const both = () => {
      const from = dyeing ? dyeing.get(now) : color(now, areas[0]);
      change("same", () => areas.forEach((area) => pup.edit_color(area, from)));
    };
    const extra = areas.length === 2 && ["Both the same", both];
    return {
      side: PART_SIDE[n],
      head: [el("div.swatches", {},
        part.tints.map(([area, label]) => swatch(label, {
          key: `color${area}`, extra, get: (b) => color(b, area), set: (rgb) => pup.edit_color(area, rgb),
        })),
        extra && el("button.chip2", { type: "button", onclick: both }, "Make both the same"))],
      list: el("div.choices", {}, part.styles.map((label, style) => choice({
        label, cut: PART_CUT[n],
        length: () => pup.draw_choice(0, n, style, PART_SIDE[n]),
        chosen: () => now[n] === style,
        pick: () => now[n] === style || change(`part${n}`, () => pup.edit_part(n, style)),
      }))),
    };
  },

  Clothes() {
    const slot = place.Clothes;
    const extra = ["Original", () => change("undye", () => pup.edit_wear(slot, wear(now, slot)))];
    const dyes = el("div.swatches", {}, DYE_NAMES[slot === ROD ? 1 : 0].map((label, n) => swatch(label, {
      key: `dye${slot}${n}`, extra, get: (b) => dye(b, slot, n), set: (rgb) => pup.edit_dye(slot, n, rgb),
    })), el("button.chip2", { type: "button", title: "The colours it has in the shop", onclick: extra[1] }, extra[0]));
    const hint = el("p.quiet.swatches", {}, playing ? "Put something on to change its colours." : "Clothes cost coins, and coins come from fish.");
    follow(() => {
      hint.hidden = slot === ROD || wear(now, slot) !== 0;
      dyes.hidden = !hint.hidden;
      if (dyes.hidden) closePicker();
    });
    return {
      side: SLOT_SIDE[slot],
      head: [dyes, hint],
      list: el("div.choices", {}, catalog.slots[slot].items.map((_, row) => garment(slot, row, (it) => slot === ROD
        ? rod(it, row)
        : choice({ ...it, cut: SLOT_CUT[slot], length: () => pup.draw_choice(1, slot, row, 0) })))),
    };
  },

  Mark() {
    let pressed = false;
    const dab = (n) => mark(now, n) !== ink && change("mark", () => pup.edit_mark(n, ink));
    const cells = Array.from({ length: 25 }, (_, n) => {
      const cell = el("button", {
        type: "button", "aria-label": `Pixel ${(n % 5) + 1}, ${Math.floor(n / 5) + 1}`,
        onclick: () => dab(n),
        onpointerdown: (e) => { pressed = true; e.target.releasePointerCapture?.(e.pointerId); dab(n); },
        onpointerenter: () => pressed && dab(n),
      });
      follow(() => { cell.style.background = mark(now, n) ? catalog.marks[mark(now, n)] : ""; });
      return cell;
    });
    const stop = () => { pressed = false; };
    const inks = catalog.marks.map((rgb, n) => el("button.ink", {
      type: "button", title: n ? rgb : "Eraser", "aria-label": n ? `Colour ${rgb}` : "Eraser",
      "aria-pressed": n === ink, style: n ? `background:${rgb}` : "",
      onclick: (e) => {
        ink = n;
        for (const b of e.currentTarget.parentNode.children) b.setAttribute("aria-pressed", b === e.currentTarget);
      },
    }));
    const edit = (label, move) => el("button", {
      type: "button",
      onclick: () => change(`all${label}${performance.now()}`, () => {
        for (let n = 0, old = now; n < 25; n++) pup.edit_mark(n, move(old, n % 5, Math.floor(n / 5)));
      }),
    }, label);
    return {
      side: 1,
      head: [el("p.quiet", {}, "Draw a mark for chest, hip and back.")],
      list: el("div.easel", {},
        el("div.pixels", { onpointerleave: stop, onpointerup: stop, onpointercancel: stop }, cells),
        el("div.inks", {}, inks),
        el("div.row", {},
          edit("Mirror", (old, x, y) => mark(old, y * 5 + 4 - x)),
          edit("Turn", (old, x, y) => mark(old, (4 - x) * 5 + y)),
          edit("Clear", () => 0))),
    };
  },

  Kept() {
    const pups = saved.get("pups", []).map((look) => ({ look, gone: false }));
    const kept = () => pups.filter((it) => !it.gone).map((it) => it.look);
    const store = () => saved.set("pups", kept()) || void toast("The browser did not allow saving.");
    const none = el("p.quiet", {}, "Pups you keep are listed here, in this browser. A code brings a pup to a friend.");
    const card = (it, n) => {
      const look = unpack(it.look);
      const drop = (gone) => {
        it.gone = gone;
        store();
        node.classList.toggle("gone", gone);
        $(gone ? ".back" : ".tool", node).focus({ preventScroll: true });
      };
      const node = el("div.kept", {},
        choice({
          label: `Pup ${n + 1}`, cut: [2, 11, 32, 34, 3], still: true,
          length: () => put(borrow(() => { load(it.look); return take(pup.draw_draft(0, 0, 0)); })),
          pick: () => same(now, look) || change(`kept${n}`, () => load(it.look)),
          chosen: () => same(now, look),
        }),
        el("button.tool.coral", { type: "button", title: "Remove", "aria-label": `Remove pup ${n + 1}`, onclick: () => drop(true) }, icon("close")),
        el("button.slot.back", { type: "button", onclick: () => drop(false) }, el("span", {}, "Removed"), icon("undo"), el("span", {}, "Bring back")));
      return node;
    };
    const cards = el("div.choices", {}, none, pups.map(card));
    const keep = () => {
      if (kept().length >= MAX_SAVED) return toast(`There is room for ${MAX_SAVED} pups. Remove one first.`);
      if (kept().includes(pack(now))) return toast("This pup is kept already.");
      const it = { look: pack(now), gone: false };
      pups.push(it);
      if (!store()) return pups.pop();
      none.hidden = true;
      cards.append(card(it, pups.length - 1));
      list.scrollTop = list.scrollHeight;
      paintSoon();
    };
    const code = el("input", { placeholder: "Paste a pup code", spellcheck: false, autocomplete: "off", "aria-label": "Pup code" });
    const use = () => {
      const look = code.value.trim().replace(SHARE, "");
      if (!look || !borrow(() => load(look))) return toast("This is not a pup code.");
      code.value = "";
      change(`code${look}`, () => load(look));
    };
    code.onkeydown = (e) => { if (e.key === "Enter") use(); };
    none.hidden = pups.length > 0;
    return {
      side: 0,
      head: [
        el("div.row", {}, el("button", { type: "button", onclick: keep }, "Keep this pup"),
          el("button", { type: "button", onclick: () => copy(SHARE + pack(now)) }, "Copy its code")),
        el("div.row", {}, code, el("button", { type: "button", onclick: use }, "Use code")),
      ],
      list: cards,
    };
  },

  // Kept at once and by itself, so it is no part of the draft.
  Me: profile.tab,
};

// --- the window ------------------------------------------------------------------

const TABS = { Breeds: "paw", Body: "brush", Clothes: "shirt", Mark: "star", Kept: "chest", Me: "talk" };
const POSES = ["Stand", "Sit", "Walk"];

const canvas = el("canvas.big", { width: 120, height: 104, title: "Drag to turn" });
const head = el("div.head");
const list = el("div.list", { onscroll: () => paintSoon(), onkeydown: walkGrid });
const sub = el("div.subs");
let view = null;
let tabs = null;

function tool(name, icons, title, onclick) {
  return el(`button.tool.${name}`, { type: "button", title, "aria-label": title, onclick }, icon(icons));
}

const turn = (by) => { view.side = (view.side + by + 4) % 4; };

function nextPose() {
  view.pose = (view.pose + 1) % 3;
  tools.pose.textContent = POSES[view.pose];
}

const tools = {
  undo: tool("undo", "undo", "Undo (Ctrl+Z)", undo),
  redo: tool("redo", "redo", "Redo (Ctrl+Y)", redo),
  pose: el("button.pose", { type: "button", title: "Change the pose", onclick: nextPose }, POSES[0]),
  dice: el("button.dice", { type: "button", title: "Roll the dice", "aria-label": "Surprise me", onclick: () => change(`dice${performance.now()}`, () => pup.edit_dice()) }, icon("dice"), el("span", {}, "Surprise me")),
};

const input = el("input", {
  maxLength: 16, placeholder: "Name your pup", spellcheck: false, autocomplete: "off", "aria-label": "Name", enterKeyHint: "done",
  oninput() {
    name = input.value;
    if (!playing) onName(name);
    showTill();
    noteSoon();
  },
  onkeydown(e) {
    if (e.key !== "Enter" || e.isComposing) return;
    // Or it would also press the button that gets the keyboard back.
    e.preventDefault();
    // On a phone it only puts the keyboard away; the name is kept anyway.
    if (matchMedia("(pointer: coarse)").matches) input.blur();
    else close();
  },
});

/** The line at the bottom. Its parts keep their places, whatever they say. */
const till = {
  coins: el("span"),
  count: el("span"),
  cost: el("span"),
  short: el("span.error"),
  off: el("button.off", { type: "button", onclick: () => takeOff() }, "Take off"),
  buy: el("button.sun.buy", { type: "button", onclick: buyAll }),
  done: el("button.main", { type: "button", onclick: () => performance.now() - pickedAt > 500 && close() }),
  lost: el("p.lost", { role: "alert" }, "No connection. Your pup waits here until the lake is back."),
};
const purse = el("div.purse", { title: "Your coins" }, icon("coin"), till.coins);
const bill = el("p.bill", { role: "status" }, till.count, " ", el("span.cost", {}, icon("coin", "small"), till.cost, el("span.word", {}, " coins")), " ", till.short);
const line = el("div.till", {}, purse, bill, till.off, till.buy, till.done, till.lost);

const write = (node, text) => { if (node.textContent !== text) node.textContent = text; };

function showTill() {
  const wanted = playing ? missing() : [];
  const price = wanted.reduce((sum, it) => sum + it.price, 0);
  line.classList.toggle("due", wanted.length > 0);
  line.classList.toggle("free", !playing);
  // The X closes as well. This one is for what is to be kept.
  line.classList.toggle("same", playing && !wanted.length && !unsaved());
  line.classList.toggle("away", playing && !connected());
  write(till.coins, number(coins));
  write(till.count, wanted.length === 1 ? "1 thing," : `${wanted.length} things,`);
  write(till.cost, number(price));
  write(till.short, price > coins ? `${number(price - coins)} short` : "");
  write(till.buy, wanted.length === 1 ? "Buy and wear it" : "Buy and wear all");
  write(till.done, !playing ? "Done" : unsaved() ? "Save" : "Close");
  bill.dataset.tip = wanted.map((it) => `${it.label} ${number(it.price)}`).join(", ");
  till.buy.disabled = price > coins || ordered.size > 0;
  const has = document.activeElement;
  if (wanted.length || (has !== till.off && has !== till.buy)) return;
  // The button with the keyboard is about to be hidden.
  ($('.choice[aria-pressed="true"]', list) ?? dialog).focus({ preventScroll: true });
}

/** Draws attention to why the window does not close. */
function knock() {
  showTill();
  till.lost.classList.remove("knock");
  void till.lost.offsetWidth;
  till.lost.classList.add("knock");
}

function refresh(goesOn = false) {
  now = read();
  version++;
  rememberWorn(now);
  for (const update of updates) update();
  tabs.update();
  tools.undo.disabled = !past.length;
  tools.redo.disabled = !future.length;
  if (dyeing) match(dyeing.get(now));
  showTill();
  paintSoon(goesOn);
  noteSoon();
}

/** Shows the part of the tab that is chosen now. */
function showPart() {
  profile.keep();
  closePicker();
  updates = updates.slice(0, sub.firstChild ? 1 : 0);
  [prices, thumbs] = [[], []];
  const part = parts[tab]();
  head.replaceChildren(...part.head);
  list.replaceChildren(part.list);
  list.scrollTop = 0;
  if ("side" in part) view.side = part.side;
  view.holds = tab === "Clothes" && place.Clothes === ROD;
  const chosen = $('.choice[aria-pressed="true"]', list);
  if (chosen) reveal(list, chosen);
  paintThumbs();
}

const dueTab = (slot) => missing().some((it) => it.slot === slot);

function showTab() {
  updates = [];
  sub.replaceChildren(...(tab === "Body" ? subnav("Body", catalog.parts.map((p) => p.name))
    : tab === "Clothes" ? subnav("Clothes", catalog.slots.map((s) => s.name), dueTab) : []));
  if (sold) [...$("nav", sub).children].forEach((button, slot) => { button.hidden = !sold.includes(slot); });
  sub.hidden = !sub.firstChild || sold?.length === 1;
  tabs.update();
  showPart();
}

/** Dragging turns the pup, and a click makes it sit down or walk. */
function gripPup() {
  let from = null;
  let turned = false;
  canvas.onpointerdown = (e) => {
    [from, turned] = [e.clientX, false];
    canvas.setPointerCapture(e.pointerId);
  };
  canvas.onpointermove = (e) => {
    if (from === null || Math.abs(e.clientX - from) < 32) return;
    turn(e.clientX > from ? 1 : -1);
    [from, turned] = [e.clientX, true];
  };
  canvas.onpointerup = () => {
    if (from !== null && !turned) nextPose();
    from = null;
  };
  canvas.onpointercancel = () => { from = null; };
}

/** Builds the window once; later only its parts change. */
function build() {
  if (view) return;
  view = stage(canvas);
  const names = Object.keys(parts);
  tabs = row("nav.tabs", "What to change", names, () => names.indexOf(tab), (n) => { tab = names[n]; showTab(); },
    (n) => names[n] === "Clothes" && playing && missing().length > 0);
  gripPup();
  fill(dialog, "My pup",
    el("div.side", {},
      el("div.stage", {}, canvas,
        tool("turnleft", "left", "Turn left", () => turn(-1)), tool("turnright", "right", "Turn right", () => turn(1))),
      el("label.nameplate", {}, icon("brush"), input),
      el("div.tools", {}, Object.values(tools))),
    el("div.bench", {}, tabs.nav, el("div.panel", {}, sub, head, el("div.below", {}, list, picker))),
    line);
  $(".close", dialog).onclick = close;
  new ResizeObserver(() => { paintSoon(); showRest(); }).observe(list);
}

function show() {
  settled = false;
  dialog.showModal();
  let wasConnected = connected();
  // Behind the window it cannot be pressed; Undo in the window does the same.
  if (offered) lower(offered);
  view.run(() => {
    if (wasConnected !== connected()) showTill();
    wasConnected = here;
    return dialog.open;
  });
}

export function open(options) {
  // The own pup comes a moment after the welcome.
  if (dialog.open || (options.playing && !own)) return;
  build();
  playing = options.playing;
  onName = options.onName ?? (() => {});
  here = playing && online() && Boolean(options.name);
  // Without a connection the lake does not know the pup, but this page does.
  if (playing && own) pup.edit_set(put(own.look));
  oldName = name = (playing && own?.name) || options.name;
  input.value = name;
  before = now = read();
  worn.length = 0;
  if (!left || !same(left, before)) [past, future] = [[], []];
  lastChange.key = "";
  updates = [];
  // A pup that is not at the lake yet has nothing to tell.
  tabs.buttons.at(-1).hidden = !playing;
  if (options.tab) tab = options.tab;
  sold = options.slots ?? null;
  dialog.classList.toggle("shop", Boolean(sold));
  tabs.nav.hidden = Boolean(sold);
  if (sold) {
    // In a shop there is only what it sells, and one goes on where one was.
    tab = "Clothes";
    if (sold.includes(options.slot)) place.Clothes = options.slot;
    else if (!sold.includes(place.Clothes)) [place.Clothes] = sold;
  }
  const title = options.title ?? "My pup";
  $(".sign", dialog).textContent = title;
  dialog.setAttribute("aria-label", title);
  if (!playing && tab === "Me") tab = "Breeds";
  refresh();
  show();
  showTab();
}
