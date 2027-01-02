// The game in the page: the drawing loop, the keys and the mouse, and the
// buttons, names and messages laid over the world.

import "./feel.js";
import { catalog, face, fishPicture, pup, put, take, view } from "./wasm.js";
import {
  $, EMOTES, RARITY, ask, copy, cursor, el, fill, icon, length, liftToasts, lower, number, offer, printed, raise, saved, setIcon, toast,
} from "./dom.js";
import * as net from "./net.js";
import * as profile from "./profile.js";
import * as creator from "./creator.js";
import * as book from "./book.js";
import * as options from "./options.js";
import * as sound from "./sound.js";
import * as jukebox from "./jukebox.js";
import * as isles from "./isles.js";
import * as boats from "./boats.js";
import * as build from "./build.js";
import * as plank from "./plank.js";
import * as rooms from "./rooms.js";
import * as together from "./together.js";
import * as toys from "./toys.js";
import * as shore from "./start.js";
import { TRADERS } from "./traders.js";
import { plan } from "./voice.js";

const world = $("#world");
const tags = $("#tags");
const start = document.body.classList;

const state = {
  /** `who` stays the same in every visit, `me` does not. */
  me: 0, who: 0, raining: false, playing: false,
  /** `alone`: the pup fishes by itself, because nobody answered its bites. */
  line: false, bite: false, reel: false, alone: false,
  /** How rare the fish on the hook is, from 0 to 4, and whether it took the
   *  line from another one. */
  rarity: 0,
  pulled: false,
  /** { who, name } of the pup whose float that fish has, or null. */
  whose: null,
  /** Whether a fish has the float of the player's own pup. */
  floatOut: false,
  /** id: { who, name, voice, about, tag, label, bubbles, saying, writes, byname, fresh },
   *  the last two are the title under the name and one that is just being written. */
  pups: new Map(),
  /** The `who` of pups that are not to be heard; `id` changes every visit. */
  muted: new Set(saved.get("muted", [])),
  /** What was caught while nobody was looking. */
  away: null,
  /** How many messages came while the page was hidden. */
  unread: 0,
};

const isMuted = (id) => state.muted.has(state.pups.get(id)?.who);
/** Whether somebody plays with a finger, without keys to be told about. */
const touch = matchMedia("(pointer: coarse)");

for (const node of document.querySelectorAll("[data-icon]")) setIcon(node, node.dataset.icon);

// --- drawing ---------------------------------------------------------------

let context;
let image = null;
/** How many pictures of the screen pass before the next one is drawn. */
let left = 0;
/** `w` and `h` count pixels of the art, `dots` how many of the screen's pixels
 *  one of them is wide, and `scale` how many of the page's. */
let size = { w: 480, h: 270, scale: 2, dots: 2 };

function fit() {
  const dpr = window.devicePixelRatio || 1;
  const [w, h] = [innerWidth * dpr, innerHeight * dpr];
  // Whole numbers only, so that every pixel of the art has the same size.
  const dots = Math.max(1, Math.round(Math.max(w / 560, h / 320)));
  // An emptied canvas must not wait for its next picture.
  left = 0;
  // One more each way: the world moves by less than a pixel of the art.
  size = { w: Math.ceil(w / dots) + 1, h: Math.ceil(h / dots) + 1, scale: dots / dpr, dots };
  world.width = size.w;
  world.height = size.h;
  world.style.width = `${size.w * size.scale}px`;
  world.style.height = `${size.h * size.scale}px`;
  context = world.getContext("2d", { alpha: false });
  for (const { canvas } of walkers) stretch(canvas);
  for (const p of state.pups.values()) p.wide = p.title = null;
  pup.resize(size.w, size.h);
  // Counted in pixels of the page after its zoom, which no media query knows.
  const wide = innerWidth / (Number(document.documentElement.style.getPropertyValue("--zoom")) || 1);
  document.body.classList.toggle("narrow", wide <= 1420);
  document.body.classList.toggle("slim", wide <= 1280);
  tags.style.setProperty("--tall", `${36 * size.scale}px`);
  shore.fit({ ...size, w: innerWidth / size.scale, h: innerHeight / size.scale });
}

/** Moves a node to a place counted in pixels of the art, but always onto whole
 *  pixels of the screen. It stays where it is until it is clearly off, or it
 *  would tremble while the camera walks along with it. */
function moveTo(it, x, y) {
  const near = (old, want) => (Math.abs(old - want) < 0.7 ? old : Math.round(want));
  const [left, top] = [near(it.left, x * size.dots), near(it.top, y * size.dots)];
  if (left === it.left && top === it.top) return;
  [it.left, it.top] = [left, top];
  const page = size.scale / size.dots;
  it.node.style.transform = `translate(${left * page}px, ${top * page}px)`;
}

const ground = { node: world, left: 0, top: 0 };

/** Pictures of the pups that are walking, laid over the world. */
const walkers = [];

function stretch(canvas) {
  canvas.style.width = `${canvas.width * size.scale}px`;
  canvas.style.height = `${canvas.height * size.scale}px`;
}

function walker(n) {
  if (!walkers[n]) {
    const canvas = el("canvas", { width: catalog.walker[0], height: catalog.walker[1] });
    stretch(canvas);
    $("#walkers").append(canvas);
    walkers[n] = { canvas, node: canvas, context: canvas.getContext("2d"), left: NaN, top: NaN };
  }
  return walkers[n];
}

/** Whether the picture as a whole is moving, and should do so smoothly. */
let moving = false;
let shift = [0, 0];

function drawFrame(now) {
  const address = pup.frame(now);
  // The picture stays in one place until the window or the memory grows.
  const old = image?.data;
  if (old?.buffer !== pup.memory.buffer || old.byteOffset !== address || image.width !== size.w || image.height !== size.h) {
    image = new ImageData(view(address, size.w * size.h * 4), size.w, size.h);
  }
  context.putImageData(image, 0, 0);
  const at = pup.places();
  const [x, y, count] = new Float32Array(pup.memory.buffer, at, 3);
  moving = count > 0 || x !== shift[0] || y !== shift[1];
  shift = [x, y];
  const places = new Float32Array(pup.memory.buffer, at + 12, count * 2).slice();
  for (let n = 0; n < Math.max(count, walkers.length); n++) {
    const it = walker(n);
    if (it.canvas.hidden !== n >= count) it.canvas.hidden = n >= count;
    if (n >= count) continue;
    const { width, height } = it.canvas;
    it.context.putImageData(new ImageData(view(pup.walker(n), width * height * 4), width, height), 0, 0);
    moveTo(it, places[n * 2], places[n * 2 + 1]);
  }
  moveTo(ground, -x, -y);
  if (document.body.classList.contains("starting")) shore.drift();
  net.pump();
}

function placeTags() {
  const labels = new Int32Array(take(pup.labels()).buffer);
  const seen = new Set();
  for (let n = 0; n < labels.length; n += 4) {
    const p = state.pups.get(labels[n]) ?? (labels[n] === rooms.TRADER && keeper);
    if (!p) continue;
    seen.add(labels[n]);
    moveTo(p.at, labels[n + 1] / 256, labels[n + 2] / 256);
    [p.x, p.y] = [p.at.left, p.at.top].map((v) => v * size.scale / size.dots);
    if (labels[n + 3]) p.walked = performance.now();
  }
  let talking = false;
  if (keeper.tag.hidden === seen.has(rooms.TRADER)) keeper.tag.hidden = !keeper.tag.hidden;
  if (keeper.saying) {
    spell(keeper);
    talking = true;
  }
  const now = performance.now();
  for (const [id, p] of state.pups) {
    if (p.tag.hidden === seen.has(id)) p.tag.hidden = !seen.has(id);
    if (p.saying) spell(p);
    if (p.fresh) writeTitle(id, p);
    if (p.writes && now > p.writes.until) stopsWriting(p);
    talking ||= !!(p.saying || p.writes);
  }
  spreadNames();
  const box = placeSpeech();
  if (rooms.isInside()) placeAnswers();
  if (talking) stackBubbles(box);
  if (state.bite || state.reel) placeCall();
  if (together.isOpen()) together.place();
  boats.place();
}

/** The trader of the shop where the player is. It talks like a pup, but it is
 *  none of those who are counted, named and muted. */
const keeper = { bubbles: [], saying: null, writes: null, x: 0, y: 0, voice: TRADERS[0].voice };
keeper.tag = el("div.tag.trader", { hidden: true });
keeper.at = { node: keeper.tag, left: NaN, top: NaN };
tags.append(keeper.tag);

/** What the player can answer the trader stands below the pup and its name. */
function placeAnswers() {
  const me = state.pups.get(state.me);
  if (performance.now() - room.at > 150) measureRoom();
  const seen = me && !me.tag.hidden && me.wide;
  rooms.place(seen && { x: me.x, y: me.y, down: me.wide.height * (1 + me.row * 0.8) + 2, half: 12 * size.scale }, room);
}

/** Names of pups that stand close together go below each other. */
function spreadNames() {
  const placed = [];
  const seen = [...state.pups].filter(([, p]) => !p.tag.hidden);
  // The player's own name keeps its place, then whoever stands higher.
  seen.sort(([a, p], [b, q]) => (b === state.me) - (a === state.me) || p.y - q.y || a - b);
  for (const [, p] of seen) {
    p.wide ??= p.label.getBoundingClientRect();
    const { width, height } = p.wide;
    const line = height * 0.8;
    let row = 0;
    const covered = () => placed.some((o) => Math.abs(o.x - p.x) < (o.width + width) / 2 && Math.abs(o.y - p.y - row * line) < line * 0.95);
    while (row < 6 && covered()) row++;
    placed.push({ x: p.x, y: p.y + row * line, width, height });
    if (p.row !== row) p.label.style.setProperty("--row", row);
    p.row = row;
  }
  // Names never move for a title. It is there only if it has room right below
  // its own name, and while the pup stays where it is. What was earned just now
  // is always there.
  const now = performance.now();
  seen.sort(([, p], [, q]) => !!q.fresh - !!p.fresh);
  for (const [, p] of seen) {
    const wanted = p.byname.textContent !== "" && (p.fresh || now - (p.walked ?? 0) > TITLE_WAITS_MS);
    let fits = false;
    if (wanted) {
      // Measured only after its words changed.
      p.title ??= p.byname.getBoundingClientRect();
      const { width, height } = p.title;
      const down = p.row * p.wide.height * 0.8 + p.wide.height * 0.9;
      const at = { x: p.x, y: p.y + down, width, height };
      const covers = (o) => Math.abs(o.x - at.x) < (o.width + width) / 2 + 2 && o.y < at.y + height * 0.8 && at.y < o.y + o.height * 0.8;
      fits = Boolean(p.fresh) || !placed.some(covers);
      if (fits) placed.push(at);
      if (p.down !== down) p.byname.style.setProperty("--down", `${down}px`);
      p.down = down;
    }
    if (p.byname.classList.contains("out") === fits) p.byname.classList.toggle("out", !fits);
  }
}

const TITLE_WAITS_MS = 1000;
/** How long a new title is shown, and how long each of its letters takes. */
const FRESH_MS = 12_000;
const LETTER_MS = 60;

/** Puts the title under the name that the pup wears. */
function dressTitle(id) {
  const p = state.pups.get(id);
  if (!p || p.fresh) return;
  const text = isMuted(id) ? "" : profile.framed(profile.titleOf(p.about));
  if (p.byname.textContent === text) return;
  p.byname.textContent = text;
  p.title = null;
}

/** Writes a new title letter by letter. The time during which nobody could see
 *  it, as in the middle of a reel, does not count. */
function writeTitle(id, p) {
  const now = performance.now();
  if (!p.tag.hidden && !(id === state.me && document.body.classList.contains("hooked"))) p.fresh.age += Math.min(100, now - p.fresh.at);
  p.fresh.at = now;
  if (p.fresh.age > FRESH_MS) {
    p.fresh = null;
    return dressTitle(id);
  }
  const shown = Math.min(p.fresh.text.length, Math.floor(p.fresh.age / LETTER_MS));
  if (shown === p.fresh.shown) return;
  p.fresh.shown = shown;
  p.byname.replaceChildren(p.fresh.text.slice(0, shown), el("span.unsaid", {}, p.fresh.text.slice(shown)));
}

/** The bubble to write in, over the head of the player's own pup. */
const speech = { node: $("#speech"), left: NaN, top: NaN, width: 0, height: 0 };
// Its size is known without asking for it in every picture.
new ResizeObserver(() => Object.assign(speech, { width: speech.node.offsetWidth, height: speech.node.offsetHeight })).observe(speech.node);
/** How much of the page the keyboard of a phone covers. */
let keyboard = 0;

/** What the bubble may not cover: where the lowest things on the page begin, and
 *  a board at the right. Asked for now and then, as it costs a layout. */
const room = { at: -1000, zoom: 1, low: 0, right: 0 };
function measureRoom() {
  room.at = performance.now();
  room.zoom = Number(document.documentElement.style.getPropertyValue("--zoom")) || 1;
  // Beside a board the questions hang at the upper edge, in nobody's way.
  const above = ["side", "sheet"].includes(document.body.dataset.toy);
  const tops = [plank.isOpen() && $("#plank"), !above && $("#asks")].filter((node) => node && node.childElementCount).map((node) => node.getBoundingClientRect().top);
  room.low = Math.min(innerHeight - keyboard, ...tops);
  room.right = document.body.dataset.toy === "beside" ? $("#toy").getBoundingClientRect().left : innerWidth;
}

/** Keeps that bubble over the pup, and on the screen. Returns its place, or null
 *  while nobody writes. */
function placeSpeech() {
  if (!speech.width) return null;
  const me = state.pups.get(state.me);
  if (performance.now() - room.at > 150) measureRoom();
  const { zoom, low, right } = room;
  const [width, height] = [speech.width * zoom, speech.height * zoom];
  const seen = me && !me.tag.hidden;
  // What tells of a bite is over the head too.
  const head = seen ? me.y - (state.bite ? 58 : 38) * size.scale : innerHeight * 0.6;
  const bottom = Math.max(height + 8, Math.min(low - 16 * zoom, head));
  // Where even the edge of the screen leaves no room, the menu comes first.
  const tight = !start.contains("talking") && bottom > low - 8;
  if (tight !== speech.tight) speech.node.style.visibility = tight ? "hidden" : "";
  const mid = seen ? me.x : innerWidth / 2;
  const x = Math.max(width / 2 + 8, Math.min(right - width / 2 - 8, mid));
  const [left, top] = [Math.round((x - width / 2) / zoom), Math.round((bottom - height) / zoom)];
  if (left !== speech.left || top !== speech.top) speech.node.style.transform = `translate(${left}px, ${top}px)`;
  const tail = Math.round(Math.max(18, Math.min(speech.width - 18, speech.width / 2 + (mid - x) / zoom)));
  if (tail !== speech.tail) speech.node.style.setProperty("--tail", `${tail}px`);
  // What was said stands above it on a phone.
  if (top !== speech.top) document.body.style.setProperty("--speech", `${top}px`);
  Object.assign(speech, { left, top, tail, tight });
  // Bubbles are counted from the feet of their pups.
  return { x, bottom: bottom + 36 * size.scale, width, height };
}

/** Newer bubbles are right over the heads, older ones of the same pup stand on
 *  top of them. Where pups sit close together they make room for each other, and
 *  all of them for the one that is being written. */
function stackBubbles(box) {
  const placed = box ? [box] : [];
  const all = [keeper, ...state.pups.values()].filter((p) => !p.tag.hidden)
    .flatMap((p) => [...(p.writes ? [p.writes] : []), ...p.bubbles].map((it, n) => ({ p, it, n })));
  /** Where the next bubble of a pup ends at the lowest. */
  const over = new Map();
  for (const { p, it, n } of all.sort((a, b) => b.it.since - a.it.since)) {
    const { width, height } = it.box;
    // Only the lowest has a tail, which needs some room.
    const gap = n ? 3 : 8;
    const inTheWay = (bottom) => placed.find((o) => Math.abs(o.x - p.x) < (o.width + width) / 2 + 4
      && bottom > o.bottom - o.height - gap && bottom - height - 8 < o.bottom);
    // The highest place where the whole bubble is still on the screen.
    const highest = height + 36 * size.scale + 6;
    // And the lowest, for a pup right below the edge.
    let bottom = over.get(p) ?? Math.max(Math.min(p.y, innerHeight + 36 * size.scale - 14), highest);
    for (let o = inTheWay(bottom); o; o = inTheWay(bottom)) bottom = o.bottom - o.height - gap;
    // An older one without any room left can still be read in the log.
    const full = bottom < highest;
    if (it.full !== full) it.node.style.visibility = full ? "hidden" : "";
    it.full = full;
    if (it.older !== n > 0) it.node.classList.toggle("older", n > 0);
    it.older = n > 0;
    over.set(p, bottom - height - 3);
    if (full) continue;
    placed.push({ x: p.x, bottom, width, height });
    if (it.up !== p.y - bottom) it.node.style.setProperty("--up", `${p.y - bottom}px`);
    it.up = p.y - bottom;
    const half = width / 2 + 6;
    const aside = Math.round(Math.max(0, half - p.x) - Math.max(0, p.x + half - innerWidth));
    if (it.aside !== aside) it.node.style.setProperty("--over", `${aside}px`);
    it.aside = aside;
  }
}

/** The mouse pointer shows what a click would do. */
const CURSORS = ["default", cursor("paw"), cursor("float"), cursor("sit"), cursor("ball"), cursor("heart"), cursor("heart")];
let mouse = null;
let aimed = -1;

function aim() {
  if (build.isOn()) build.aim(Boolean(mouse && pup.pointing(...mouse)));
  if (!mouse || build.isOn()) {
    aimed = -1;
    return;
  }
  let what = state.bite || state.reel ? 2 : pup.pointing(...mouse);
  if (what < 5 && !state.bite && !state.reel && isOwn(mouse[0] * size.scale, mouse[1] * size.scale)) what = 5;
  if (what !== aimed) world.style.cursor = CURSORS[what];
  aimed = what;
}

let clockShown = "";

function showClock() {
  const minute = Math.floor(pup.minute());
  const hour = Math.floor(minute / 60);
  // Everybody shares the time of Prague. It is named where clocks differ.
  const here = new Date();
  const same = Math.abs(here.getHours() * 60 + here.getMinutes() - minute) <= 2;
  const time = `${hour}:${String(minute % 60).padStart(2, "0")}${same ? "" : " Prague"}`;
  const part = hour < 5 || hour >= 20 ? "night" : hour < 8 ? "dawn" : hour < 17 ? "day" : "dusk";
  const now = `${time} ${part} ${state.raining}`;
  if (now === clockShown) return;
  clockShown = now;
  // What lies over the lake is in the same light.
  document.body.dataset.part = part;
  $("#clock").textContent = time;
  $("#clock").title = `Time in Prague, for everybody here: ${part}${state.raining ? ", raining" : ""}`;
  sound.setMood({ night: part === "night", dusk: part === "dusk", raining: state.raining });
}

let hours = 0;

/** What the pup hears depends on where it stands. */
setInterval(() => {
  if (document.hidden) {
    pup.idle(performance.now());
    net.pump();
  }
  sound.setMood({ warm: pup.surroundings(0), whale: pup.surroundings(2), harbour: pup.surroundings(3), side: pup.surroundings(4) });
  // Under the star whale other fish are awake.
  if (pup.hours() !== hours) {
    hours = pup.hours();
    showGoal();
  }
  jukebox.tune();
  sound.setBoombox(toys.boombox((id) => !net.online() || isMuted(id)));
}, 500);

let broken = false;
let lastInput = 0;
// How many milliseconds a frame takes to draw.
let effort = 0;
// The time between two pictures of the screen, and the last such times.
let beat = 1000 / 60;
let lastBeat = 0;
const beats = [];
// Every how many pictures of the screen the game draws. Counting them is
// always even; watching the time is not.
let every = 1;

/** Screens differ: 60, 75, 100, 144 or more pictures a second. */
function feelBeat(now) {
  beats.push(now - lastBeat);
  lastBeat = now;
  if (beats.length < 21) return;
  const middle = beats.sort((a, b) => a - b)[10];
  beats.length = 0;
  if (middle > 2 && middle < 40) beat = middle;
}

function pace(now) {
  // Half as many when nobody has touched anything for a while: the game is
  // meant to stay open next to work.
  const calm = now - lastInput > 60_000 && !state.bite && !state.reel;
  // As many as the screen can show while the camera moves, as long as that is
  // no hard work; otherwise about 60 are plenty.
  const lively = (moving || state.bite || state.reel) && effort < beat * 0.45;
  // The lake is dark behind an open window, which needs the time itself.
  const covered = !state.bite && !state.reel && document.querySelector("dialog:modal");
  const wanted = covered ? 50 : calm ? 33 : lively ? beat : 16;
  // A computer that cannot keep up gets fewer, evenly, instead of hiccups. But
  // hiccups are still better than less than 40 a second.
  let least = Math.ceil((effort * (every > 1 ? 1.25 : 1.05)) / beat);
  if (least * beat > 25 && effort < beat * (least - 1) * (every < least ? 1.3 : 1.1)) least -= 1;
  return Math.max(1, Math.round(wanted / beat), least);
}

function loop(now) {
  if (broken) return;
  requestAnimationFrame(loop);
  feelBeat(now);
  if (--left > 0) return;
  left = every = pace(now);
  const started = performance.now();
  try {
    drawFrame(now);
  } catch (error) {
    broken = true;
    net.stop();
    tellOffline("The game stopped working. Please reload the page.");
    throw error;
  }
  placeTags();
  aim();
  showClock();
  effort += (performance.now() - started - effort) * 0.03;
}

// --- events from the game --------------------------------------------------

const chatlog = $("#chatlog");
const atEnd = () => chatlog.scrollHeight - chatlog.scrollTop - chatlog.clientHeight < 8;

function toEnd() {
  chatlog.scrollTop = chatlog.scrollHeight;
  $("#newer").hidden = true;
}

/** A line of the log. `kind` is "news", or "place" for where the pup went. */
function addChat(name, message, kind = "") {
  // Whoever reads what was said before is not pulled away from it.
  const follow = !start.contains("talking") || atEnd();
  const line = el(`li.${kind || "said"}`, {}, name && el("b", {}, name), ` ${message}`);
  chatlog.append(line);
  fade(line);
  while (chatlog.children.length > 200) chatlog.firstChild.remove();
  if (follow) toEnd();
  else $("#newer").hidden = false;
}

/** A line goes away once somebody had the time to read it. All of them are back
 *  while one writes. */
const READ_MS = 14_000;
function fade(line) {
  setTimeout(() => (nobodyThere() ? fade(line) : line.classList.add("old")), READ_MS);
}

$("#newer").onclick = toEnd;
chatlog.addEventListener("scroll", () => { if (atEnd()) $("#newer").hidden = true; });

/** The title of the page tells what happened while it was hidden. */
function showTitle() {
  const news = !document.hidden ? ""
    : state.turn ? "Your move! "
      : together.waiting() ? `${together.waiting()} is waiting for you! `
        : isles.waiting() ? `${isles.waiting()} invites you! `
          : state.unread ? `(${state.unread}) `
            : state.away?.fish ? `(${state.away.fish} fish) ` : "";
  document.title = `${news}Pup goes fishing`;
}

const offline = $("#offline");

/** Says above everything else that something is wrong; "" when it is over. */
function tellOffline(text) {
  if (offline.matches(":popover-open")) offline.hidePopover();
  offline.textContent = text;
  if (text) offline.showPopover();
}

// A window that opens would cover the messages, and nobody lets go of a
// walking key in front of it.
new MutationObserver((list) => {
  const opened = list.map((it) => it.target).find((it) => it.matches("dialog:modal"));
  if (!list.some((it) => it.target.matches("dialog[open]"))) return;
  if (opened && !opened.matches(".question")) build.closeShop();
  // The window itself gets the keyboard, or Space would press its first button.
  if (opened && !opened.matches(".question") && !document.activeElement?.matches("input, textarea")) opened.focus({ preventScroll: true });
  liftToasts();
  tellOffline(offline.textContent);
  releaseKeys();
}).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["open"] });

/** What is explained only once, as soon as it is needed. */
const explained = new Set();
function explain(what, text) {
  if (explained.has(what)) return;
  explained.add(what);
  toast(text);
}

/** News of the toys with which everybody plays who is around. */
function playAlong(news, e) {
  const [STICK, FIREFLY] = [5, 8];
  const name = (id) => (id === state.me ? "You" : state.pups.get(id)?.name ?? "Somebody");
  if (news === "held" && e.kind === STICK) explain("stick", touch.matches ? "Tap your pup to throw the stick." : "Press Space to throw the stick.");
  if (news === "held" && e.kind === FIREFLY) explain("held", "You have the firefly. Run!");
  if (news === "opened") explain("firefly", "Catch the firefly! Whoever has it when it falls asleep wins.");
  if (news === "sings") explain("song", `Listen, then ${touch.matches ? "tap" : "click"} the mushrooms in the same order.`);
  if (news === "won") {
    addChat(name(e.won), "kept the firefly until it fell asleep.", "news");
    if (e.won === state.me) toast("It fell asleep on you. You win!");
  }
  if (news === "sung" && e.notes > 0) {
    toast(`${e.notes} ${e.notes === 1 ? "note" : "notes"}! ${e.notes >= e.best ? "That is the longest song so far." : `The longest song here had ${e.best}.`}`);
  }
}

/** So many messages of one pup can be read over its head at once. */
const MOST_BUBBLES = 3;

/** Shows a message over the pup, which babbles it letter by letter. */
function speak(id, message) {
  const p = id === rooms.TRADER ? keeper : state.pups.get(id);
  if (!p) return 0;
  // A trader says one thing at a time. Others may go on before all is read.
  if (p === keeper) hush(p);
  else finish(p);
  const spoken = plan(message, p.voice);
  const stop = !p.tag.hidden && sound.say(spoken, p.voice, {
    pan: Math.max(-0.7, Math.min(0.7, (p.x / innerWidth - 0.5) * 1.4)),
    level: id === state.me ? 0.8 : 1,
  });
  // The whole message takes its place at once, so that the bubble does not
  // jump about; the letters still to come are only invisible.
  const [said, rest] = [el("span"), el("span.unsaid", {}, message)];
  const node = el("span.bubble", {}, said, rest);
  p.tag.prepend(node);
  const since = performance.now();
  const until = since + spoken.long * 1000 + 3500 + message.length * 45;
  p.saying = {
    node, box: node.getBoundingClientRect(), letters: [...message], times: spoken.times, shown: 0, said, rest, stop, since,
    // They go in the order in which they came.
    until: Math.max(until, (p.bubbles[0]?.until ?? 0) + 400),
  };
  p.bubbles.unshift(p.saying);
  for (const old of p.bubbles.splice(MOST_BUBBLES)) old.node.remove();
  pup.talk(id, spoken.long * 1000);
  // Somebody out of sight is only heard writing.
  if (!stop && id !== state.me) sound.play("chat");
  return spoken.long * 1000;
}

function spell(p) {
  const now = performance.now();
  while (p.bubbles.at(-1)?.until < now) p.bubbles.pop().node.remove();
  if (!p.bubbles.length) return hush(p);
  const { letters, times, said, rest, since } = p.saying;
  let shown = p.saying.shown;
  while (shown < letters.length && times[shown] * 1000 <= now - since) shown++;
  if (shown === p.saying.shown) return;
  p.saying.shown = shown;
  said.textContent = letters.slice(0, shown).join("");
  rest.textContent = letters.slice(shown).join("");
}

/** The pup stops babbling, and what it was about to say can be read at once. */
function finish(p) {
  if (!p.saying) return;
  const { stop, letters, said, rest } = p.saying;
  // Nobody hears pups that are out of sight, so there may be nothing to stop.
  if (stop) stop();
  p.saying.shown = letters.length;
  said.textContent = letters.join("");
  rest.textContent = "";
}

/** Takes the bubbles away and stops the voice. */
function hush(p) {
  finish(p);
  for (const { node } of p.bubbles) node.remove();
  p.bubbles = [];
  p.saying = null;
  stopsWriting(p);
}

/** Three dots over a pup that writes, as long as it was heard of lately. */
const WRITING_MS = 6000;
function writing(p) {
  const since = performance.now();
  if (!p.writes) {
    const node = el("span.bubble.writes", { "aria-hidden": "true" }, el("i"), el("i"), el("i"));
    p.tag.prepend(node);
    p.writes = { node, box: node.getBoundingClientRect(), since };
  }
  p.writes.until = since + WRITING_MS;
}

function stopsWriting(p) {
  p?.writes?.node.remove();
  if (p) p.writes = null;
}

/** The moon comes up behind the fish, right over the pup that caught it, and
 *  what there is to say stands below. A rare one gets a larger moon, and an
 *  epic or legendary one is only a shadow at first. */
function showCatch(species, { shiny, title, lights }, ...lines) {
  const { rarity } = catalog.fish[species];
  const [full, grand] = [rarity >= 2 || shiny, rarity >= 3];
  // At the edge of the map the pup does not stand in the middle.
  const zoom = Number(document.documentElement.style.getPropertyValue("--zoom")) || 1;
  const mid = innerWidth / 2;
  const room = Math.max(0, mid - 360 * zoom);
  const aside = Math.max(-room, Math.min(room, (state.pups.get(state.me)?.x ?? mid) - mid)) / zoom;
  for (const old of document.querySelectorAll(".catch")) lower(old);
  const seconds = [5, 5, 6, 7.5, 9][rarity];
  const stars = Array.from({ length: [0, 0, 10, 18, 28][rarity] || (shiny ? 18 : 0) }, (_, n) => {
    const [turn, far] = [n * 2.4, 175 + (n * 47) % 90];
    return el("i.spark", { style: `--x:${Math.round(Math.cos(turn) * far / 2) * 2}px;--y:${Math.round(Math.sin(turn) * far / 2) * 2}px;--late:${((n * 7) % 20) / 10}s` });
  });
  const card = raise(el(`div.catch.r${rarity}${full ? ".full" : ""}${grand ? ".reveal" : ""}`, { style: `--stay:${seconds - 0.4}s;--aside:${Math.round(aside / 2) * 2}px` },
    el("div.moon", {}, stars, fishPicture(species)),
    el("div.words", {}, el("h2", {}, title), lines.filter(Boolean).map((line) => el("p", {}, line)), lights)), seconds);
  // A window that opens in front of it does not make it a secret again.
  setTimeout(() => card.classList.add("shown"), 2600);
  return card;
}

/** The fish beside this one in the book, each a lantern that burns once it was
 *  caught. The new one is lit while you look. */
const lanterns = (species) => el("div.lanterns", { "aria-hidden": "true" }, book.around(species, 3).map(({ id, have }) =>
  el(`i${have ? `.l${catalog.fish[id].rarity}` : ""}${id === species ? ".new" : ""}`)));

/** A fish that the star whale has woken shows when it is awake, as in the book. */
const woken = (e) => e.hour !== undefined && icon(["dawn", "day", "dusk", "night"][e.hour]);

/** Whether anybody is there to see it. */
const AWAY_MS = 3 * 60_000;
const nobodyThere = () => document.hidden || performance.now() - lastInput > AWAY_MS;

function caughtCard(e) {
  const fish = catalog.fish[e.species];
  const name = `${e.shiny ? "Shiny " : ""}${fish.name}`;
  // The usual fish, and any fish while a window is open, make no fuss.
  if (fish.rarity < 3 && (document.querySelector("dialog:modal") || !(e.first || e.record || e.shiny || fish.rarity >= 2))) {
    return raise(el(`div.toast.small.r${fish.rarity}`, {}, el("span.disc", {}, fishPicture(e.species)), el("span.gem", {}, name), woken(e), e.first && el("em", {}, "New!"),
      el("span.row", {}, icon("coin"), `+${e.coins}`)), 3);
  }
  const { line } = book.chapterOf(e.species);
  return showCatch(e.species, { shiny: e.shiny, title: name, lights: e.first && lanterns(e.species) },
    [el("span.row", {}, el("span.gem", {}, RARITY[fish.rarity]), woken(e)), e.record ? `${length(e.size)}, your biggest!` : length(e.size), el("span.row", {}, icon("coin"), `+${e.coins}`)],
    // Every quarter of a chapter has a verse of its own.
    e.first && line && [el("span.soft", {}, `"${line}"`)],
    e.whose && [el("span.soft", {}, e.whose.who === state.who ? "And your float is back!" : `And ${floatOf(e.whose)} is back!`)]);
}

/** Fish that others landed with the float of this pup, until somebody is there
 *  to hear of them. */
const homes = [];

function onHome(e) {
  book.record(e.entry, e.first);
  homes.push(e);
  if (homes.length === 1) tellHome();
}

function tellHome() {
  const busy = !state.playing || state.bite || state.reel || nobodyThere() || told || document.querySelector(".catch, dialog:modal");
  if (busy) return void setTimeout(tellHome, 1000);
  const e = homes[0];
  const fish = catalog.fish[e.species];
  const by = state.muted.has(e.who) ? "Somebody" : e.by;
  // It may be gone again by now.
  const news = `${by} brought in your ${fish.name}${state.floatOut ? "" : ", and your float is back"}!`;
  addChat("", news, "news");
  sound.play(["catch", "catch", "rare", "epic", "legendary"][fish.rarity]);
  showCatch(e.species, { shiny: e.shiny, title: `${e.shiny ? "Shiny " : ""}${fish.name}`, lights: e.first && lanterns(e.species) },
    [el("span.gem", {}, RARITY[fish.rarity]), length(e.size)],
    [`${by} brought it in${state.floatOut ? "" : ", and your float is back"}!`]);
  homes.shift();
  if (homes.length) setTimeout(tellHome, 1000);
}

function onCaught(e) {
  const fish = catalog.fish[e.species];
  if (!fish) return;
  const mine = e.id === state.me;
  const smeller = state.pups.get(e.id);
  if (smeller) {
    smeller.about.smells = e.smells;
    // The name does not tell before the moon does.
    smeller.secret = mine && fish.rarity >= 3;
    if (smeller.secret) setTimeout(() => { smeller.secret = false; showAbout(e.id); }, REVEAL_MS);
    else showAbout(e.id);
  }
  if (mine) {
    Object.assign(state, { bite: false, reel: false, alone: e.alone ?? state.alone });
    const novice = !book.caught();
    e.whose = state.whose;
    state.whose = null;
    state.last = e.species;
    book.record(e.entry, e.first);
    // Not in front of the fish.
    setTimeout(remindOfCode, 9500);
    showActions();
    if (novice) addChat("", "Your first fish! A new kind always pays triple, and rare ones pay the most.", "news");
    if (nobodyThere()) {
      state.away ??= { fish: 0, coins: 0, fresh: [], best: e };
      const away = state.away;
      away.fish += 1;
      away.coins += e.coins;
      if (e.first) away.fresh.push(e.species);
      if (fish.rarity > catalog.fish[away.best.species].rarity) away.best = e;
      showTitle();
    }
    lastCard = document.hidden ? null : { node: caughtCard(e), at: performance.now() };
  } else if (isMuted(e.id)) {
    return;
  }
  // The moon has told the player already.
  if (!mine && (e.shiny || fish.rarity >= 3)) {
    addChat(state.pups.get(e.id)?.name ?? "Somebody", `caught ${e.shiny ? "a shiny one: " : ""}"${fish.name}" (${RARITY[fish.rarity]}, ${length(e.size)})`, "news");
  }
}

/** So long the moon keeps an epic or legendary fish to itself. */
const REVEAL_MS = 1400;

/** What a pup shows of itself has changed. */
function showAbout(id) {
  const p = state.pups.get(id);
  if (!p || p.secret) return;
  dressTitle(id);
  if (id === state.me) profile.update(p.about);
  together.refresh(id);
}

/** The card of the last catch. */
let lastCard = null;

/** Something happened, and now it stands under a name. */
function onEarned(e) {
  const p = state.pups.get(e.id);
  const mine = e.id === state.me;
  if (mine) {
    const first = profile.earn(e);
    const words = [`${first ? "Your first title" : "New title"}: "${e.text}"${first ? "." : ""}`,
      e.row === profile.SMELLS && "It changes with every fish.", first && 'You find your titles in "My pup", under "Me".'];
    setTimeout(() => addChat("", words.filter(Boolean).join(" "), "news"), p?.secret ? REVEAL_MS : 0);
    // It came with the fish, so the card of the fish tells it.
    if (lastCard?.node.isConnected && performance.now() - lastCard.at < 300) {
      const words = $(".words", lastCard.node);
      const line = el(words ? "p.earned" : "span.earned", {}, `"${e.text}"`);
      if (words) words.insertBefore(line, $(".lanterns", words));
      else lastCard.node.append(line);
      return;
    }
  }
  if (!p || isMuted(e.id)) return;
  const text = profile.framed(e.text);
  p.byname.replaceChildren(el("span.unsaid", {}, text));
  p.title = null;
  p.fresh = { text, age: 0, shown: 0, at: performance.now() };
  if (mine && !document.hidden) sound.play("titled");
}

function onProfile(e) {
  const p = state.pups.get(e.id);
  if (!p) return;
  p.about = e;
  showAbout(e.id);
}

/** Few people look for the recovery code before they need it. */
function remindOfCode() {
  if (book.caught() < 10 || saved.get("reminded", false) || nobodyThere() || document.querySelector("dialog:modal")) return;
  saved.set("reminded", true);
  offer("Ten kinds of fish already! Keep your recovery code, it brings your pup to other browsers.", "Copy it", () => copy(saved.get("code", "")));
}

/** The card that tells it: { away, end }, until the player goes on. */
let told = null;

/** Tells what the pup did in the meantime, until the player goes on. */
function backAgain() {
  if (document.hidden) return;
  Object.assign(state, { unread: 0, turn: false });
  showTitle();
  const { away } = state;
  state.away = null;
  if (!away) return;
  if (told) {
    // Nobody has touched the last card, so this one tells it all.
    const before = told.away;
    told.end();
    away.fish += before.fish;
    away.coins += before.coins;
    away.fresh.unshift(...before.fresh);
    if (catalog.fish[before.best.species].rarity > catalog.fish[away.best.species].rarity) away.best = before.best;
  }
  if (away.fish === 1) return caughtCard(away.best);
  // The rarest are what one wants to see, and the newest of those.
  const shown = away.fresh.toReversed().sort((a, b) => catalog.fish[b].rarity - catalog.fish[a].rarity).slice(0, 6);
  const better = !away.fresh.length || catalog.fish[away.best.species].rarity > catalog.fish[shown[0]].rarity;
  const card = raise(el("div.meanwhile", {},
    el("h2.sign", {}, "While you were away"),
    el("div.paper", {},
      el("p.row.centre", {}, `${number(away.fish)} fish`, el("span.row", {}, icon("coin"), `+${number(away.coins)}`)),
      shown.length > 0 && el("div.row.centre", {}, shown.map((id) => el("figure", {}, fishPicture(id), el("figcaption", {}, catalog.fish[id].name)))),
      away.fresh.length > 0 && el("p.quiet", {}, away.fresh.length > shown.length ? `${away.fresh.length} of them are new in your book.` : "New in your book!"),
      better && el("p.quiet", {}, `The best was "${catalog.fish[away.best.species].name}".`))), 0);
  const since = performance.now();
  const end = () => {
    told = null;
    lower(card);
    for (const type of ["pointerdown", "keydown"]) removeEventListener(type, goOn, { capture: true });
  };
  const goOn = () => { if (performance.now() - since > 1500) end(); };
  told = { away, end };
  for (const type of ["pointerdown", "keydown"]) addEventListener(type, goOn, { capture: true });
}

/** The player touched something. */
function awake() {
  const now = performance.now();
  const slept = now - lastInput > AWAY_MS;
  lastInput = now;
  if (slept) backAgain();
}

function onPlayer(e) {
  let p = state.pups.get(e.id);
  if (!p) {
    const name = el("span.name");
    const byname = el("span.byname.out");
    p = { tag: el("div.tag", { hidden: true }, name, byname), label: name, byname, bubbles: [], saying: null, writes: null, fresh: null, x: 0, y: 0 };
    p.at = { node: p.tag, left: NaN, top: NaN };
    tags.append(p.tag);
    state.pups.set(e.id, p);
  }
  p.who = e.who;
  p.name = e.name;
  p.voice = e.voice;
  p.label.textContent = e.name;
  p.wide = null;
  p.about = e;
  dressTitle(e.id);
  p.tag.classList.toggle("me", e.me);
  if (e.me) {
    state.who = e.who;
    profile.update(e, true);
    saved.set("name", e.name);
    options.setVoice(e.voice);
    options.setMe(e.id);
    plank.setFace(e.id);
    creator.remember();
  }
  showPeople();
}

function forgetPups() {
  for (const p of state.pups.values()) {
    hush(p);
    p.tag.remove();
  }
  state.pups.clear();
  hush(keeper);
  together.clear();
  boats.clear();
}

function onWelcome(e) {
  forgetPups();
  jukebox.greet();
  const typed = net.joined();
  lastTyped = "";
  if (e.code || (typed && typed !== saved.get("code"))) options.forgetVoice();
  Object.assign(state, { me: e.id, raining: e.raining, playing: true, line: false, bite: false, reel: false, alone: false });
  if (typed && typed !== saved.get("code")) {
    if (saved.get("code")) saved.set("before", KEPT.map((key) => saved.get(key)));
    saved.set("code", typed);
  }
  tellOffline("");
  $("#starterror").textContent = "";
  creator.setOwned(e.owned);
  toys.start(e.id, e.owned);
  isles.start(e.owned);
  build.start(e.owned);
  book.setLog(e.log);
  profile.start(e.bynames);
  setCoins(e.coins);
  // Before the first message, or the log has no size to scroll.
  start.remove("starting");
  plank.close();
  if (e.code) {
    // A new pup: wear what was made on the start screen.
    saved.set("code", e.code);
    net.playAs(e.code);
    pup.edit_save();
    net.pump();
    addChat("", "Welcome to the lake! Fish along, or just let your pup do it while you work.", "news");
  }
  isles.followLink();
  world.focus();
  showActions();
}

function setCoins(n) {
  $("#coins span").textContent = number(n);
  creator.setCoins(n);
  toys.setCoins(n);
  isles.setCoins(n);
  build.setCoins(n);
}

/** Somewhere else nobody and nothing is left of what was around the pup. Who
 *  and what is there is told next. */
function onPlace(e) {
  build.leave();
  forgetPups();
  sound.setMood({ isle: e.owner !== 0 && e.room < 0, inside: e.room >= 0 });
  rooms.arrive(e.room);
  if (e.room >= 0) Object.assign(keeper, { shop: e.room, voice: TRADERS[e.room].voice });
  toys.clear();
  Object.assign(state, { line: false, bite: false, reel: false, alone: false });
  const title = isles.arrive(e);
  if (title) {
    addChat("", title, "place");
    // Whatever was open belonged to the place before.
    closeWindows();
    toEnd();
  }
  world.setAttribute("aria-label", e.room >= 0 ? `You are ${rooms.placeName(e.room)}. Click the trader to talk, click the door to leave.`
    : `${title ?? "The lake"}. Click water to cast, click land to walk.`);
  build.allow(e);
  showActions();
}

const { itemSlot, landSlot } = catalog.isle;

function onOwned({ slot, row }) {
  // That the first trip was made is nothing to wear.
  if (slot === catalog.boatSlot) return;
  if (slot === toys.SLOT) toys.addOwned(row);
  else if (slot === itemSlot) build.addOwned(row);
  else if (slot === landSlot) isles.addLand(row);
  else creator.addOwned(slot, row);
  rooms.onBought(slot === toys.SLOT ? 2 : slot === itemSlot ? 3 : slot === 4 ? 1 : 0);
}

/** What was said last, so that many wrong clicks make only one message. */
let noticed = { text: "", until: 0 };

function onNotice({ who, text: said }) {
  if (state.muted.has(who)) return;
  const text = build.refused(said);
  if (noticed.text === text && performance.now() < noticed.until) return;
  noticed = { text, until: performance.now() + 2500 };
  toast(text);
}

/** A sound from where a pup is, louder if the player is one of the two. */
function heardAt(id, name, other) {
  const p = state.pups.get(id);
  if (!p || !state.pups.has(other) || p.tag.hidden) return;
  const mine = id === state.me || other === state.me;
  sound.play(name, { pan: Math.max(-0.7, Math.min(0.7, (p.x / innerWidth - 0.5) * 1.4)), level: mine ? 1 : 0.45 });
}

/** The shops of the harbour, by their number in the world. */
const SHOPS = [
  (slot) => creator.open({ ...mine(), slots: [0, 1, 2, 3], slot, title: "The tailor" }),
  () => creator.open({ ...mine(), slots: [4], title: "The rod maker" }),
  () => toys.open("The toy shop"),
  () => build.openShop(),
];

/** Shows what the trader has, beginning with what the pup looks at. */
function openWares(n, part) {
  together.hide();
  plank.close();
  if (!document.querySelector("dialog:modal")) SHOPS[n](part);
}

/** What traders can talk about. */
function moment() {
  const part = document.body.dataset.part;
  const [hat, glasses, scarf, clothes, rod] = creator.outfit();
  const best = book.mine()[0];
  return {
    [part]: true, rain: state.raining, hat, glasses, scarf, clothes, bare: !clothes, rod, early: !book.caught(),
    last: catalog.fish[state.last]?.name, rare: catalog.fish[best]?.rarity >= 2 && catalog.fish[best].name, many: state.pups.size >= 4,
  };
}

rooms.connect({
  me: () => state.me,
  name: (id) => state.pups.get(id)?.name,
  isMuted,
  moment,
  speak(text) {
    addChat(TRADERS[keeper.shop].name, text, "trader");
    return speak(rooms.TRADER, text);
  },
  isSpeaking: () => keeper.saying?.shown < keeper.saying?.letters.length,
  open: openWares,
  isBusy: () => build.isShop() || together.isOpen() || plank.isOpen() || start.contains("talking") || Boolean(document.querySelector("dialog:modal")),
  focus: () => world.focus(),
});

/** How far away one hears the bells, and how loud they are from there on. */
const BELLS = { shopbell: [260, 0], bell: [1500, 0.2] };

/** A bell rings somewhere, louder the nearer it is. */
function onHeard({ name, x, y }) {
  const [far, least] = BELLS[name];
  const level = Math.max(least, 1 - pup.far_from(x, y) / far);
  if (level > 0.02) sound.play(name, { pan: Math.max(-0.7, Math.min(0.7, pup.side_of(x) / 320)), level });
}

const handlers = {
  welcome: onWelcome,
  player: onPlayer,
  caught: onCaught,
  home: onHome,
  float(e) { state.floatOut = e.out; },
  earned: onEarned,
  profile: onProfile,
  refused(e) {
    net.stop();
    jukebox.clear();
    build.lost();
    isles.forgetInvitations();
    forgetPups();
    state.playing = false;
    for (const d of document.querySelectorAll("dialog[open]")) d.close();
    start.add("starting");
    tellOffline("");
    showStart(true);
    $("#starterror").textContent = e.text;
  },
  left(e) {
    const p = state.pups.get(e.id);
    if (p) hush(p);
    p?.tag.remove();
    together.forget(e.id);
    state.pups.delete(e.id);
    showPeople();
  },
  notice: onNotice,
  sound: (e) => sound.play(e.name),
  /** It answers when somebody lands a fish in its pool. */
  whale: (e) => sound.answer(e),
  line(e) {
    Object.assign(state, { line: e.out, bite: false, reel: false, alone: false });
    showActions();
  },
  bite({ rarity, whose, name }) {
    Object.assign(state, { bite: true, rarity, pulled: false, whose: whose === undefined ? null : { who: whose, name } });
    if (!state.alone) navigator.vibrate?.([30, 60, 30]);
    showActions();
    if (!state.alone && document.querySelector("dialog:modal")) {
      called = offer(biteCall(), "Reel it in", reelNow);
    }
  },
  biteover(e) {
    Object.assign(state, { bite: false, reel: false, alone: e.alone, whose: null });
    showActions();
  },
  reel() {
    // The next fish needs the room.
    for (const card of document.querySelectorAll(".catch")) lower(card);
    Object.assign(state, { bite: false, reel: true, alone: false });
    showActions();
  },
  pulls({ rarity }) {
    Object.assign(state, { rarity, pulled: true });
    navigator.vibrate?.(60);
    showActions();
  },
  coins: (e) => setCoins(e.n),
  owned: onOwned,
  place: onPlace,
  isles: isles.onIsles,
  invited(e) {
    isles.onInvited(e);
    showTitle();
  },
  door: () => isles.open(),
  trader: rooms.onTrader,
  ware: rooms.onWare,
  heard: onHeard,
  maybuild: build.allow,
  stock: build.onStock,
  building: (e) => build.onBuilding(e),
  built(e) {
    isles.keepLooks(e);
    build.onBuilt(e);
  },
  picked: build.onPicked,
  held: build.onHeld,
  tool: build.onTool,
  chat(e) {
    if (isMuted(e.id)) return;
    addChat(state.pups.get(e.id)?.name ?? "Somebody", e.text);
    stopsWriting(state.pups.get(e.id));
    speak(e.id, e.text);
    if (document.hidden) state.unread += 1;
    showTitle();
  },
  writes(e) {
    const p = state.pups.get(e.id);
    if (!p || isMuted(e.id)) return;
    if (e.on) writing(p);
    else stopsWriting(p);
  },
  toy(e) {
    const news = toys.onToy(e);
    if (news === "rolled" && toys.isNear(e) && !isMuted(e.by)) {
      const who = e.by === state.me ? "You" : state.pups.get(e.by)?.name ?? "Somebody";
      // Not before the dice have come to rest.
      setTimeout(() => addChat(who, `rolled ${e.faces[0]} and ${e.faces[1]}.`, "news"), 750);
    }
    if (news && news !== "turn" && toys.isNear(e)) playAlong(news, e);
    if (news === "turn" && document.hidden) state.turn = true;
    showTitle();
  },
  pup: (e) => together.show(e.id),
  offer(e) {
    together.onOffer(e);
    showTitle();
  },
  offerover(e) {
    together.onOver(e);
    showTitle();
  },
  holds: (e) => together.onHeld(e),
  freed(e) {
    together.onFreed(e);
    heardAt(e.id, e.kind === 7 ? "opened" : "unclip", e.by);
  },
  /** The moment when paws or noses meet. */
  deed(e) {
    heardAt(e.a, ["highfive", "kiss", "hug", "boop", "pat", "dance", "clip", "cage"][e.deed], e.b);
  },
  boatkeeper: boats.onKeeper,
  afloat(e) {
    boats.onAfloat(e);
    together.hide();
  },
  sleeper(e) {
    const far = pup.far_from(e.x, e.y);
    const level = Math.min(1, 1.3 - far / 330);
    if (level > 0.05) sound.play(`sleeper_${e.what}`, { pan: Math.max(-0.7, Math.min(0.7, pup.side_of(e.x) / 260)), level });
  },
  toygone: (e) => toys.onGone(e.owner),
  toyopen: (e) => jukebox.press(e.owner) || toys.show(e.owner),
  room: (e) => jukebox.onRoom(e),
  weather(e) {
    state.raining = e.raining;
    showGoal();
  },
};

net.listen(
  (e) => handlers[e.t]?.(e),
  () => {
    if (!state.playing) {
      net.stop();
      // The large button goes on with the typed code, not with a new pup.
      retry = net.tried();
      shore.say($(shore.atDock() ? "#play" : "#begin"), "Try again");
      $("#starterror").textContent = "The lake cannot be reached right now. Please try again.";
      $("#play").disabled = $("#begin").disabled = false;
      return;
    }
    build.lost();
    forgetPups();
    isles.forgetInvitations();
    Object.assign(state, { line: false, bite: false, reel: false, alone: false });
    showActions();
    tellOffline("Connection lost. Trying again...");
  },
);

// --- buttons ---------------------------------------------------------------

/** What the sign over the bar says, by how rare the fish is. */
const BITES = ["Something bites!", "Something bites!", "Something rare bites!", "Something epic bites!", "A legendary fish bites!"];

/** Whose float it is, in the words for a sign. */
const floatOf = ({ who, name }) => (who === state.who ? "your float" : state.muted.has(who) ? "a lost float" : `${name}'s float`);
const biteCall = () => (state.whose ? `It has ${floatOf(state.whose)}!` : BITES[state.rarity]);

/** What can be caught here and now that is not in the book yet. */
function showGoal() {
  const goal = $("#goal");
  const now = state.line && !state.bite && !state.reel && book.goal();
  const best = now && now.missing.at(-1);
  goal.hidden = !now || best === undefined;
  if (goal.hidden) return;
  const { chapter, title, missing } = now;
  // Painted only when it says something else.
  const key = `${chapter} ${missing.length} ${best}`;
  if (goal.dataset.shown === key) return;
  const tip = `${title}: ${missing.length} new fish bite${missing.length === 1 ? "s" : ""} here now`;
  Object.assign(goal.dataset, { shown: key, tip });
  goal.setAttribute("aria-label", tip);
  goal.onclick = () => { plank.close(); book.openAt(chapter, best); };
  const shadow = fishPicture(best);
  shadow.classList.add("shadow");
  goal.replaceChildren(shadow, el("b", {}, missing.length));
}
// The day goes on, and other fish wake up.
setInterval(showGoal, 20_000);

/** The message in front of an open window that something bites. */
let called = null;

/** While something bites, the button in the corner is there to reel it in. */
function showActions() {
  const now = state.bite || state.reel;
  // A last hasty tap must not open the menu.
  if (!now && start.contains("hooked")) plank.rest(800);
  const wait = state.line && !now;
  if (now) together.hide();
  // A pup that fishes by itself closes nothing.
  if (now && !state.alone) plank.close();
  toys.reeling(state.reel);
  if (!state.bite && called) called = void lower(called);
  document.body.classList.toggle("hooked", now);
  const name = state.reel ? "Now!" : "Reel in";
  $("#act").setAttribute("aria-label", name);
  $("#act b").textContent = name;
  // Until the first fish it says what to do.
  const learns = !book.caught();
  $("#hint").textContent = !state.playing || now ? "" : rooms.isInside() ? rooms.hint(touch.matches) : !learns ? "" : wait ? "Good! Now wait until something bites..."
    : touch.matches ? "Tap the water to throw your line in!" : "Click the water or press Space to throw your line in!";
  const press = touch.matches ? "Tap" : "Space or click";
  $("#call").textContent = state.reel ? state.pulled ? "Something rarer took the line!" : learns ? `${press} when the float is in the gold!` : "" : state.bite ? `${biteCall()}${learns ? ` ${press}!` : ""}` : "";
  document.body.classList.toggle("wanted", now && state.rarity >= 2);
  document.body.style.setProperty("--gem", `var(--rarity${state.rarity})`);
  showGoal();
}

/** The call to reel stands right above the bar. */
function placeCall() {
  const y = (pup.reel_top() - 22) * size.scale;
  $("#call").style.bottom = `calc(${Math.round(innerHeight - y)}px / var(--zoom))`;
}

function act() {
  pup.act();
  net.pump();
}

function closeWindows() {
  for (const d of document.querySelectorAll("dialog:modal")) d.close();
}

/** Out of any window, and start to reel. */
function reelNow() {
  closeWindows();
  if (state.bite) act();
}

function run(name, ...values) {
  pup[name](...values);
  net.pump();
}

// The bar moves on while a finger is lifted, so pressing counts.
$("#act").addEventListener("pointerdown", (e) => e.button === 0 && act());
$("#act").onclick = (e) => e.detail === 0 && act();

$("#emotebar").append(...EMOTES.map(({ name, url }, n) => el("button", {
  type: "button", title: `${name} (${n + 1})`, "aria-label": name,
  onclick: () => { run("emote", n); hushed(); },
}, el("img", { src: url, alt: "" }))));

const say = $("#say");

// A mouse click must not leave a button focused, or Space would press it.
for (const place of ["#hud", "#toy", "#meet", "#workbench", "#speech", "#answers"]) {
  $(place).addEventListener("mousedown", (e) => {
    if (!e.target.closest("button")) return;
    e.preventDefault();
    // Nor may the chat keep the keys, unless the button belongs to it.
    if (!e.target.closest("#chat, #speech")) say.blur();
  });
}

$("#speech").onsubmit = (e) => {
  e.preventDefault();
  if (say.value.trim()) {
    if (!net.online()) return void toast("Not connected. Your message waits here.");
    pup.say(put(say.value));
    net.pump();
    toEnd();
  }
  // On a phone the keyboard stays for the next message.
  const more = touch.matches && say.value.trim();
  say.value = "";
  // The message itself ended the writing for everybody else.
  wrote = 0;
  showSend();
  if (!more) hushed();
};

/** Not every phone has a key that sends. */
function showSend() {
  $("#send").hidden = !touch.matches || !say.value.trim();
  // The bubble grows with what is written, so that all of it can be read.
  say.style.height = "auto";
  say.style.height = `${say.scrollHeight}px`;
}
say.addEventListener("keydown", (e) => {
  if (e.key !== "Enter" || e.isComposing) return;
  e.preventDefault();
  $("#speech").requestSubmit();
});
say.addEventListener("input", () => {
  // A message is one line, also when it was copied from several.
  if (say.value.includes("\n")) say.value = say.value.replace(/\s*\n\s*/g, " ");
  showSend();
  tellWriting(Boolean(say.value.trim()));
});

/** When the others were last told that the player writes, 0 while they think
 *  it does not. They only learn that, and never what is written. */
let wrote = 0;
const TELL_MS = 2500;
function tellWriting(on) {
  const now = performance.now();
  if (!net.online() || (on ? wrote && now - wrote < TELL_MS : !wrote)) return;
  wrote = on ? now : 0;
  pup.writes(on);
  net.pump();
}
say.addEventListener("focus", () => {
  start.add("talking");
  // Who writes needs the room and not the menu.
  plank.close();
  together.hide();
  requestAnimationFrame(toEnd);
});

/** The player marks something in the log, which takes the keyboard. */
let marking = false;
chatlog.addEventListener("pointerdown", (e) => { marking = e.pointerType === "mouse"; });
function saidAll() {
  tellWriting(false);
  start.remove("talking");
  cover();
  requestAnimationFrame(toEnd);
}
$("#speech").addEventListener("focusout", (e) => {
  // The emotes belong to it as well.
  if (marking || e.relatedTarget?.closest("#speech")) return void (marking = false);
  saidAll();
});

/** The bubble over the pup opens, to write in. */
function talk() {
  // What is not shown cannot have the keyboard.
  start.add("talking");
  say.focus();
}

/** Everything is said, and the bubble is gone. */
function hushed() {
  document.activeElement?.blur();
  saidAll();
  plank.close();
}

// The keyboard of a phone covers the lower part of the page.
function cover() {
  const view = window.visualViewport;
  keyboard = view && start.contains("talking") ? Math.max(0, innerHeight - view.height - view.offsetTop) : 0;
  room.at = -1000;
  document.body.style.setProperty("--keyboard", `${Math.round(keyboard)}px`);
  start.toggle("covered", keyboard > 0);
}
visualViewport?.addEventListener("resize", cover);

const showSound = () => plank.setSound(sound.isOn());
function mutes() {
  sound.toggle();
  showSound();
  if (!plank.isOpen()) toast(sound.isOn() ? "Sound is on." : "Sound is off.");
}
showSound();

const openOptions = () => options.open({ onSound: showSound, askCode });
book.connect({ raining: () => state.raining, onNews: plank.setNews });
const windows = { creator: () => openCreator(), book: book.open, toys: toys.open, people: openPeople, isles: () => isles.open(), options: openOptions };
jukebox.connect({ me: () => state.me, run, leave: () => world.focus(), isJukebox: (owner) => toys.kindOf(owner) === 9, news: (who, text) => addChat(who, text, "news") });
toys.connect((id) => state.pups.get(id)?.name ?? "Somebody");
plank.connect({
  choose(name) {
    if (name === "mute") mutes();
    else if (name === "build") build.begin();
    else windows[name]();
  },
  // Its card and the bubble would stand in the same place.
  opened: () => { together.hide(); room.at = -1000; },
  closed: () => world.focus(),
});

profile.connect({
  openFish(species) {
    creator.close();
    if (!$("#creator").open) book.openFish(species);
  },
});

/** Whom the window with the looks is about. */
const mine = () => ({ playing: true, name: state.pups.get(state.me)?.name ?? saved.get("name", "") });

function openCreator(tab) {
  creator.open({ ...mine(), tab });
}

// The view goes back to the pup. Where nothing was on show, this does nothing.
for (const id of ["#creator", "#toys"]) $(id).addEventListener("close", () => state.playing && run("leave_shop"));

function showPeople() {
  plank.rename("people", `Pups here: ${state.pups.size}`);
  if ($("#people").open) fillPeople();
}

/** Mutes a pup, or listens to it again. */
function mute(id) {
  const p = state.pups.get(id);
  if (!p) return;
  if (!state.muted.delete(p.who)) {
    state.muted.add(p.who);
    hush(p);
    together.shun(id);
    net.pump();
  }
  saved.set("muted", [...state.muted]);
  p.fresh = null;
  dressTitle(id);
  together.refresh(id);
}

together.connect({
  me: () => state.me,
  name: (id) => state.pups.get(id)?.name,
  about(id) {
    const { who, voice, about } = state.pups.get(id);
    return isMuted(id) ? { title: "", says: "", shows: [] } : { who, voice, title: profile.framed(profile.titleOf(about)), says: about.says, shows: about.shows };
  },
  change: () => openCreator("Me"),
  /** What the own pup can do, for whoever has no keys: [icon, words, what]. */
  moves: () => [boats.isAfloat() ? ["boat", "Back to the quay", () => run("get_out")] : ["sit", "Sit or stand", () => run("toggle_sit")], state.line && ["pull", "Pull the line in", () => run("pull_in")]].filter(Boolean),
  isMuted,
  mute,
  at(id) {
    const p = state.pups.get(id);
    return p && !p.tag.hidden ? { x: p.x, y: p.y, tall: 36 * size.scale } : null;
  },
  focus: () => world.focus(),
  closeWindows,
  news: (text) => addChat("", text, "news"),
  more: (id, hide) => isles.menuFor(state.pups.get(id).who, state.pups.get(id).name, hide),
});

boats.connect({
  /** Where the own pup stands, in pixels of the art. */
  me() {
    const p = state.pups.get(state.me);
    return p && !p.tag.hidden ? { x: p.at.left / size.dots, y: p.at.top / size.dots } : null;
  },
  moveTo,
  onPage: (it) => [it.left, it.top].map((v) => v * size.scale / size.dots),
  run(name, ...values) {
    run(name, ...values);
    world.focus();
  },
  touch: () => touch.matches,
});

/** The pup with this `who`, if it is here. */
const pupOf = (who) => [...state.pups].find(([, p]) => p.who === who);

isles.connect({
  who: () => state.who,
  name: () => state.pups.get(state.me)?.name ?? saved.get("name", ""),
  face: (who) => (pupOf(who) ? face(pupOf(who)[0]) : null),
  isMuted: (who) => state.muted.has(who),
  leave: (then) => mayLeave(then),
  build: () => build.isOn() || build.begin(),
  closeWindows,
});

build.connect({
  world, cursor, spot: (e) => spot(e), scale: () => size.scale,
  focus: () => world.focus(),
  clear() {
    together.hide();
    toys.close();
    releaseKeys();
    if (state.line) run("pull_in");
  },
  toEnd: () => requestAnimationFrame(toEnd),
  home: () => mayLeave(() => run("travel", state.who)),
  left: () => state.playing && run("leave_shop"),
});

function fillPeople() {
  const cards = [...state.pups].map(([id, p]) => {
    const muted = isMuted(id);
    return el(muted ? "li.hushed" : "li", {},
      el("button.bare", { type: "button", title: id === state.me ? "See what others see" : `Go to ${p.name}`, onclick: () => goTo(id) }, face(id)),
      el("span", {}, p.name),
      !muted && profile.titleOf(p.about) && el("small.byline", {}, profile.framed(profile.titleOf(p.about))),
      id === state.me ? el("small", {}, "you") : el("button.tool", {
        type: "button", title: muted ? `Listen to ${p.name} again` : `Mute ${p.name}`, "data-key": `mute ${id}`,
        onclick: () => { mute(id); fillPeople(); },
      }, icon(muted ? "hush" : "horn")));
  });
  fill($("#people"), isles.whereabouts("Pups"), el("ul.crowd.scroll", {}, cards),
    el("p.quiet", {}, "Press on a pup to say hello with a high five, a hug or a kiss, or to put it on a leash. Muting hides messages, voice and boombox, for you only."));
}

function goTo(id) {
  $("#people").close();
  if (id !== state.me && state.pups.get(id)?.tag.hidden) toast(`${state.pups.get(id).name} is somewhere else here. Take a walk!`);
  else together.show(id);
}

function openPeople() {
  fillPeople();
  $("#people").showModal();
}

// --- the recovery code -------------------------------------------------------

/** What belongs to one pup in this browser. */
const KEPT = ["code", "name", "look"];

const putBack = (values) => KEPT.forEach((key, n) => saved.set(key, values[n]));

function askNew() {
  const name = saved.get("name", "your pup");
  fill($("#code"), "Start a new pup",
    el("p", {}, `This browser will forget ${name}. Keep the recovery code if you want to come back to it.`),
    el("div.row", {},
      el("button", { type: "button", onclick: () => copy(saved.get("code", "")) }, "Copy the code"),
      el("button.main", {
        type: "button",
        onclick: () => {
          saved.set("before", KEPT.map((key) => saved.get(key)));
          putBack([null, null, null]);
          $("#code").close();
          creator.undress();
          showStart(true);
        },
      }, "Start a new pup")));
  $("#code").showModal();
}

/** Kept until it brought a pup back, or a typo would mean typing it all again. */
let lastTyped = "";

function askCode() {
  const input = el("textarea", {
    rows: 2, maxLength: 60, value: lastTyped, placeholder: "XXXX-XXXX-XXXX-\nXXXX-XXXX-XXXX", spellcheck: false, autocomplete: "off", autocapitalize: "characters", "aria-label": "Recovery code",
    onkeydown: (e) => { if (e.key === "Enter") { e.preventDefault(); form.requestSubmit(); } },
  });
  const join = (code) => {
    for (const d of document.querySelectorAll("dialog[open]")) d.close();
    net.stop();
    net.connect("", code);
  };
  const [code, name] = saved.get("before", []);
  const form = el("form", {
    onsubmit: (e) => {
      e.preventDefault();
      const typed = input.value.replace(/\s+/g, "");
      lastTyped = input.value;
      if (typed) join(typed);
    },
  },
    saved.get("code") && el("p", {}, "This browser already has a pup. Copy its code first in the options, or you will not get it back."),
    input, el("div.row", {}, el("button.main", {}, "Bring my pup back"),
      code && code !== saved.get("code") && el("button", { type: "button", onclick: () => join(code) }, `Back to ${name || "the last pup"}`)));
  fill($("#code"), "Recovery code", form);
  $("#code").showModal();
}

// --- the start screen --------------------------------------------------------

const stage = creator.stage($("#startstage canvas"), true);

/** The typed code that could not be tried because the lake was away. */
let retry = "";

/** The title, or the dock at once for somebody who has seen it and `makes` a
 *  new pup. Whoever has a pup goes to the lake right from the title. */
function showStart(makes = false) {
  retry = "";
  const known = Boolean(saved.get("code"));
  $("#called").hidden = !isles.cameByLink();
  $("#called span").textContent = "Somebody invites you to their isle!";
  $("#newpup").hidden = !known;
  for (const button of $("#start").querySelectorAll("button")) button.disabled = false;
  const look = saved.get("look");
  if (!look || !creator.load(look)) pup.edit_dice();
  shore.say($("#begin"), "Start");
  shore.say($("#play"), isles.cameByLink() ? "Go there" : "Go fishing");
  stepTo(makes && !known);
  stage.run(() => start.contains("starting"));
}

/** Enter goes on. A phone would only show its keyboard. */
function stepTo(dock) {
  shore.go(dock);
  if (!touch.matches) $(dock ? "#name" : "#begin").focus({ preventScroll: true });
}

function enter() {
  $("#play").disabled = $("#begin").disabled = true;
  $("#starterror").textContent = "";
  net.connect($("#name").value, retry);
}

$("#begin").onclick = () => {
  sound.unlock();
  if (saved.get("code") || retry) enter();
  else stepTo(true);
};
$("#startdice").onclick = () => pup.edit_dice();
$("#startmake").onclick = () => creator.open({ playing: false, name: $("#name").value, onName: (n) => { $("#name").value = n; } });
$("#usecode").onclick = askCode;
$("#newpup").onclick = askNew;
$("#join").onsubmit = (e) => {
  e.preventDefault();
  sound.unlock();
  enter();
};

// --- keys and mouse ----------------------------------------------------------

const WALK = {
  KeyW: 1, ArrowUp: 1, KeyS: 2, ArrowDown: 2, KeyA: 4, ArrowLeft: 4, KeyD: 8, ArrowRight: 8,
};
const held = new Set();
/** Keys that were held when a text field got the keyboard. */
const stale = new Set();
const sendKeys = () => pup.set_keys([...held].reduce((all, k) => all | WALK[k], 0));

/** The key or pointer that is held down to scratch the sleeper. */
let scratches = null;
function scratching(by) {
  scratches = by;
  pup.press(by !== null);
  net.pump();
}

function releaseKeys() {
  held.clear();
  scratching(null);
  sendKeys();
}

/** Asks before a game against somebody is left by a stray key or click. */
let asking = false;
async function mayLeave(then) {
  if (!toys.guard?.()) return then();
  if (asking) return;
  asking = true;
  releaseKeys();
  const go = await ask("Leave the game? The other pup is still playing.", "Leave", "Stay");
  asking = false;
  if (go) then();
}

/** Keys that open a window and close it again. */
const WINDOW_KEYS = { KeyC: "creator", KeyB: "book", KeyP: "people", KeyT: "toys", KeyI: "isles", KeyO: "options" };

/** Answers a pup that asks for a hug, or one that invites. */
const reply = (yes) => together.reply(yes) || boats.answer(yes) || isles.reply(yes);
const isAsked = () => together.waiting() || isles.waiting();

/** Closes a window as its X does. */
const shut = (dialog) => (dialog.requestClose ? dialog.requestClose() : dialog.close());

const SHORTCUTS = {
  Space: act,
  KeyR: () => run("pull_in"),
  KeyX: () => run("toggle_sit"),
  KeyE() {
    plank.close();
    if (together.isOpen()) return together.hide();
    if (pup.board()) return net.pump();
    if (pup.scratch()) return scratching("KeyE");
    const near = pup.neighbour();
    if (near) together.show(near);
    else if (pup.go_in()) net.pump();
  },
  KeyY: () => reply(true),
  KeyN: () => reply(false),
  KeyH: () => build.begin() || isles.open(),
  KeyL: () => { together.letGo(); net.pump(); },
  KeyM: mutes,
  Enter: talk,
  // Nothing comes between a pup and its fish.
  Tab: () => (state.bite || state.reel) && !state.alone || plank.open(true),
};

addEventListener("keydown", (e) => {
  awake();
  // Only walking goes by where the keys are.
  const key = printed(e);
  const typing = e.target.matches("input:not([type=range]), textarea, select");
  // The menu goes first, and everything else stays.
  if (e.code === "Escape" && plank.isOpen() && !typing && !document.querySelector("dialog:modal")) {
    plank.close();
    return e.preventDefault();
  }
  if (state.playing && !typing && !document.querySelector("dialog:modal") && build.onKey(e, key)) return e.preventDefault();
  if (!state.playing || e.ctrlKey || e.metaKey || e.altKey) return;
  if (typing && e.repeat && stale.has(e.code)) return e.preventDefault();
  // The panel of a toy stays open next to the game.
  const front = [...document.querySelectorAll("dialog:modal")].at(-1);
  if (front) {
    if (typing || e.repeat) return;
    if (e.code === "Space" && state.bite) reelNow();
    else if (key === "KeyY" && isAsked()) {
      closeWindows();
      reply(true);
    } else if (key === "KeyN" && isAsked()) reply(false);
    else if (WINDOW_KEYS[key] && !front.matches(".question, #code")) {
      shut(front);
      if (front.id !== WINDOW_KEYS[key] && !front.open) windows[WINDOW_KEYS[key]]();
    } else return;
    return e.preventDefault();
  }
  if (e.code === "Escape") {
    if (start.contains("talking")) return hushed();
    if (rooms.isInside() && !together.isOpen() && !typing) run("leave_room");
    together.hide();
    toys.close();
    e.target.blur();
  }
  if (typing) return;
  // With the menu open it goes from one button to the next, as everywhere.
  if (e.code === "Tab" && (plank.isOpen() || e.shiftKey || e.target.matches("button"))) return;
  // On the workbench only its own keys, the chat and the windows. The view
  // moves with the keys to walk.
  if (build.isOn() && !["KeyP", "KeyI", "KeyO", "KeyY", "KeyN", "KeyM", "KeyL", "Enter", "Tab"].includes(key) && !WALK[e.code]) return;
  if (WALK[e.code]) {
    e.preventDefault();
    if (held.has(e.code)) return;
    return mayLeave(() => {
      // The question may have taken longer than the key was held.
      if (document.querySelector("dialog:modal") || asking) return;
      held.add(e.code);
      sendKeys();
    });
  }
  // Space and Enter keep working on a button reached with Tab.
  const reels = e.code === "Space" && (state.bite || state.reel) && !state.alone;
  if (e.repeat || (e.target.matches("button") && !reels && (e.code === "Space" || e.code === "Enter"))) return;
  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(e.code);
  if (digit || WINDOW_KEYS[key] || key === "KeyH") plank.close();
  if (digit && together.isOpen() && !together.isOpen(state.me)) together.choose(digit[1] === "9" ? 9 : digit[1] - 1);
  else if (digit?.[1] < 9) rooms.answer(digit[1] - 1) || run("emote", digit[1] - 1);
  else if (WINDOW_KEYS[key]) windows[WINDOW_KEYS[key]]();
  else if (SHORTCUTS[key]) SHORTCUTS[key]();
  else return;
  e.preventDefault();
});
addEventListener("keyup", (e) => {
  stale.delete(e.code);
  if (held.delete(e.code)) sendKeys();
  if (scratches === printed(e)) scratching(null);
});
addEventListener("blur", releaseKeys);
document.addEventListener("focusin", (e) => {
  if (!e.target.matches("input, textarea")) return;
  for (const code of held) stale.add(code);
  releaseKeys();
});

/** A finger that opens or closes something would also press what lies there
 *  when it is lifted. Such a click is eaten. */
let eaten = false;
function eatClick(e) {
  eaten = true;
  // Nor does it put the keyboard into a text field.
  if (e.pointerType !== "mouse") e.preventDefault();
}
addEventListener("pointerdown", () => { eaten = false; }, { capture: true });
for (const type of ["mousedown", "click"]) {
  addEventListener(type, (e) => {
    if (!eaten || !e.detail) return;
    e.stopImmediatePropagation();
    e.preventDefault();
  }, { capture: true });
}

// A press beside a window closes it.
addEventListener("pointerdown", (e) => {
  if (!e.target.matches?.("dialog:modal") || e.target.matches(".question")) return;
  const { left, right, top, bottom } = e.target.getBoundingClientRect();
  if (e.clientX < left || e.clientX > right || e.clientY < top || e.clientY > bottom) {
    eatClick(e);
    shut(e.target);
    // The paw is still to be seen behind it, and leads right to another one.
    const at = $("#paw").getBoundingClientRect();
    if (!e.target.open && e.clientX >= at.left && e.clientX < at.right && e.clientY >= at.top && e.clientY < at.bottom) plank.open();
  }
});

/** Whether a place on the page is on the player's own pup, as in `pup_at`. */
function isOwn(x, y) {
  const me = state.pups.get(state.me);
  // In a shop the feet are on the mat that leads out again.
  const feet = rooms.isInside() ? -8 : 3;
  return Boolean(me) && !me.tag.hidden && Math.abs(x - me.x) < 11 * size.scale && y > me.y - 30 * size.scale && y < me.y + feet * size.scale;
}

const spot = (e) => [e.clientX / size.scale, e.clientY / size.scale];
/** The finger or button that is held on the ground: { id, at, walks }. */
let press = null;
const HOLD_MS = 450;

world.addEventListener("pointerdown", (e) => {
  if (!state.playing || build.isOn() || e.button !== 0) return;
  eatClick(e);
  // As beside every window, a press only closes it.
  if (build.isShop()) return build.closeShop();
  const wrote = start.contains("talking");
  document.activeElement?.blur();
  if (wrote) saidAll();
  // On a phone this only puts the keyboard away, and a click beside an open
  // menu only closes it, unless there is a fish to be caught.
  const waits = !state.bite && !state.reel;
  if (plank.isOpen()) {
    plank.close();
    if (waits) return;
  }
  // "Tap!" means anywhere.
  if (e.pointerType === "touch" && !waits && !state.alone) return act();
  if (wrote && e.pointerType === "touch") return;
  if (together.isOpen()) return together.hide();
  const at = spot(e);
  const what = pup.pointing(...at);
  if (what === 6 && !state.bite && !state.reel) {
    run("click", ...at);
    return scratching(e.pointerId);
  }
  if (waits && what !== 5 && isOwn(e.clientX, e.clientY)) return together.show(state.me);
  // On the water a tap casts, and a boat is rowed by holding, wherever that is.
  const taps = boats.rows() && waits && what === 2;
  if (!taps) {
    if (state.bite || state.reel || what === 2 || what >= 4) return run("click", ...at);
    mayLeave(() => run("click", ...at));
    if (what > 1) return;
  }
  // Held down, the pup keeps walking towards the finger.
  const mine = { id: e.pointerId, at, walks: false, taps: taps && at };
  press = mine;
  setTimeout(() => {
    if (press !== mine || asking) return;
    mine.walks = true;
    pup.steer(...mine.at);
  }, HOLD_MS);
});
addEventListener("pointermove", (e) => {
  awake();
  const over = e.target === world && e.pointerType === "mouse";
  mouse = over ? spot(e) : null;
  if (press?.id !== e.pointerId) return;
  press.at = spot(e);
  // A finger that wanders does not mean to cast.
  if (press.taps && Math.hypot(press.at[0] - press.taps[0], press.at[1] - press.taps[1]) > 7) press.walks = true;
  if (press.walks) pup.steer(...press.at);
}, { passive: true });
for (const type of ["pointerup", "pointercancel", "blur"]) {
  addEventListener(type, (e) => {
    if (scratches === e.pointerId) scratching(null);
    if (!press || (e.pointerId ?? press.id) !== press.id) return;
    const { walks, taps } = press;
    press = null;
    if (walks) pup.rest();
    else if (taps && type === "pointerup") run("click", ...taps);
  });
}
// The log lets clicks through to the world, but not the wheel.
world.addEventListener("wheel", (e) => {
  if (!start.contains("talking")) return;
  const { left, right, top, bottom } = chatlog.getBoundingClientRect();
  if (e.clientX > left && e.clientX < right && e.clientY > top && e.clientY < bottom) chatlog.scrollBy(0, e.deltaY);
}, { passive: true });
addEventListener("pointerdown", awake, { capture: true });
addEventListener("pointerdown", () => sound.unlock(), { capture: true });

// Messages lie above an open window, but the browser gives a press on their
// buttons to the window.
addEventListener("pointerdown", (e) => {
  if (e.button !== 0 || !document.querySelector("dialog:modal")) return;
  const under = (it) => {
    const { left, right, top, bottom } = it.getBoundingClientRect();
    return e.clientX >= left && e.clientX <= right && e.clientY >= top && e.clientY <= bottom;
  };
  const note = [...document.querySelectorAll("#toasts .toast:has(button)")].find(under);
  if (!note) return;
  // Beside the button nothing happens, or the window under it would close.
  e.stopImmediatePropagation();
  eatClick(e);
  [...note.querySelectorAll("button")].find(under)?.click();
}, { capture: true });
addEventListener("resize", () => { fit(); if (!start.contains("talking")) toEnd(); });
document.addEventListener("visibilitychange", () => {
  if (document.hidden) {
    releaseKeys();
    press = null;
    pup.halt();
    net.pump();
  }
  showTitle();
  backAgain();
});

fit();
showStart();
showActions();
requestAnimationFrame(loop);
