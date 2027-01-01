// The game in the page: the drawing loop, the keys and the mouse, and the
// buttons, names and messages laid over the world.

import "./feel.js";
import { catalog, face, fishPicture, pup, put, take, view } from "./wasm.js";
import {
  $, EMOTES, RARITY, ask, copy, cursor, el, fill, icon, length, liftToasts, lower, number, offer, printed, raise, saved, setIcon, toast,
} from "./dom.js";
import * as net from "./net.js";
import * as creator from "./creator.js";
import * as book from "./book.js";
import * as options from "./options.js";
import * as sound from "./sound.js";
import * as isles from "./isles.js";
import * as build from "./build.js";
import * as together from "./together.js";
import * as toys from "./toys.js";
import * as shore from "./start.js";
import { plan } from "./voice.js";

const world = $("#world");
const tags = $("#tags");
const start = document.body.classList;

const state = {
  /** `who` stays the same in every visit, `me` does not. */
  me: 0, who: 0, coins: 0, raining: false, playing: false,
  /** `alone`: the pup fishes by itself, because nobody answered its bites. */
  line: false, bite: false, reel: false, alone: false,
  /** How rare the fish on the hook is at least, from 0 to 4. */
  least: 0,
  /** id: { who, name, voice, tag, label, bubble, saying } */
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
  for (const p of state.pups.values()) p.wide = null;
  pup.resize(size.w, size.h);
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
  for (let n = 0; n < labels.length; n += 3) {
    const p = state.pups.get(labels[n]);
    if (!p) continue;
    seen.add(labels[n]);
    moveTo(p.at, labels[n + 1] / 256, labels[n + 2] / 256);
    [p.x, p.y] = [p.at.left, p.at.top].map((v) => v * size.scale / size.dots);
  }
  let talking = false;
  for (const [id, p] of state.pups) {
    if (p.tag.hidden === seen.has(id)) p.tag.hidden = !seen.has(id);
    if (p.saying) spell(p);
    talking ||= !!p.saying;
  }
  spreadNames();
  if (talking) stackBubbles();
  if (state.bite || state.reel) placeCall();
  if (together.isOpen()) together.place();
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
    placed.push({ x: p.x, y: p.y + row * line, width });
    if (p.row !== row) p.label.style.setProperty("--row", row);
    p.row = row;
  }
}

/** Where the menu is a column, or null. */
let menuBox = null;

/** Where pups sit close together, older bubbles make room for new ones. */
function stackBubbles() {
  const placed = [];
  const talking = [...state.pups.values()].filter((p) => p.saying && !p.tag.hidden);
  for (const p of talking.sort((a, b) => b.saying.since - a.saying.since)) {
    const { width, height } = p.saying.box;
    const inTheWay = (bottom) => placed.find((o) => Math.abs(o.x - p.x) < (o.width + width) / 2 + 4
      && bottom > o.bottom - o.height - 8 && bottom - height - 8 < o.bottom);
    // The highest place where the whole bubble is still on the screen.
    const highest = height + 36 * size.scale + 6;
    let bottom = Math.max(p.y, highest);
    for (let o = inTheWay(bottom); o; o = inTheWay(bottom)) bottom = o.bottom - o.height - 8;
    placed.push({ x: p.x, bottom, width, height });
    if (p.saying.up !== p.y - bottom) p.bubble.style.setProperty("--up", `${p.y - bottom}px`);
    p.saying.up = p.y - bottom;
    const half = width / 2 + 6;
    // On a phone the round buttons hang down the right side.
    const edge = menuBox && bottom - height < menuBox.bottom ? menuBox.left : innerWidth;
    const over = Math.round(Math.max(0, half - p.x) - Math.max(0, p.x + half - edge));
    if (p.saying.over !== over) p.bubble.style.setProperty("--over", `${over}px`);
    p.saying.over = over;
  }
}

/** The mouse pointer shows what a click would do. */
const CURSORS = ["default", cursor("paw"), cursor("float"), cursor("sit"), cursor("ball"), cursor("heart")];
let mouse = null;
let aimed = -1;

function aim() {
  if (build.isOn()) build.aim(Boolean(mouse && pup.pointing(...mouse)));
  if (!mouse || build.isOn()) {
    aimed = -1;
    return;
  }
  const what = state.bite || state.reel ? 2 : pup.pointing(...mouse);
  if (what !== aimed) world.style.cursor = CURSORS[what];
  aimed = what;
}

const SKIES = {
  night: ["#2B2358", "#3D3277", "#544394"], dawn: ["#8F86D6", "#E3A6C4", "#FFD9B0"],
  day: ["#7FB2EC", "#A6CFF2", "#D3EAF6"], dusk: ["#5D4F9F", "#D0709A", "#FFB272"],
};

/** The little window on the clock: the sun or the moon on its way. */
function paintSky(canvas, minute, part) {
  const c = canvas.getContext("2d");
  const box = (color, x, y, w = 1, h = 1) => { c.fillStyle = color; c.fillRect(x, y, w, h); };
  SKIES[part].forEach((color, n) => box(color, 0, n * 5, 36, 6));
  const night = part === "night";
  if (night) for (const [x, y] of [[4, 3], [11, 7], [17, 2], [24, 5], [31, 3], [28, 9]]) box("#FFF0C8", x, y);
  // Both rise on the left and set on the right.
  const way = night ? ((minute + 240) % 1440) / 540 : (minute - 300) / 900;
  const x = Math.round(3 + way * 28);
  const y = Math.round(9 - Math.sin(Math.PI * Math.min(1, Math.max(0, way))) * 6);
  const color = night ? "#FFF6E2" : "#FFD062";
  box(color, x, y - 1, 3, 7);
  box(color, x - 2, y + 1, 7, 3);
  box(color, x - 1, y, 5, 5);
  if (night) box(SKIES.night[1], x + 2, y, 3, 3);
  if (state.raining) {
    box("#C9C3E2", 6, 3, 22, 4);
    box("#E6E1F4", 9, 1, 12, 4);
    for (let n = 0; n < 7; n++) box("#A9DDEA", 7 + n * 3, 8 + (n % 2) * 2, 1, 2);
  }
  box(night ? "#1E4A5C" : "#3C9A92", 0, 14, 36, 2);
  for (let n = 0; n < 6; n++) box("#74CDBB", 1 + n * 6, 14, 3, 1);
  // The frame, with its corners left out.
  for (const [a, b, w, h] of [[0, 0, 36, 1], [0, 15, 36, 1], [0, 0, 1, 16], [35, 0, 1, 16]]) box("#3A2342", a, b, w, h);
  for (const [a, b] of [[0, 0], [35, 0], [0, 15], [35, 15]]) c.clearRect(a, b, 1, 1);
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
  paintSky($("#clock canvas"), minute, part);
  $("#clock span").textContent = time;
  $("#clock").title = `Time in Prague, for everybody here: ${part}${state.raining ? ", raining" : ""}`;
  sound.setMood({ night: part === "night", dusk: part === "dusk", raining: state.raining });
}

/** What the pup hears depends on where it stands. */
setInterval(() => {
  if (document.hidden) {
    pup.idle(performance.now());
    net.pump();
  }
  sound.setMood({ warm: pup.surroundings(0), fire: pup.surroundings(1), whale: pup.surroundings(2) });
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
  const follow = atEnd();
  chatlog.append(el(`li.${kind || "said"}`, {}, name && el("b", {}, name), ` ${message}`));
  while (chatlog.children.length > 200) chatlog.firstChild.remove();
  if (follow) toEnd();
  else $("#newer").hidden = false;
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
  // The window itself gets the keyboard, or Space would press its first button.
  if (opened && !opened.matches(".question") && !document.activeElement?.matches("input, textarea")) opened.focus({ preventScroll: true });
  liftToasts();
  tellOffline(offline.textContent);
  releaseKeys();
}).observe(document.body, { subtree: true, attributes: true, attributeFilter: ["open"] });

/** Shows a message over the pup, which babbles it letter by letter. */
function speak(id, message) {
  const p = state.pups.get(id);
  if (!p) return;
  hush(p);
  const spoken = plan(message, p.voice);
  const stop = !p.tag.hidden && sound.say(spoken, p.voice, {
    pan: Math.max(-0.7, Math.min(0.7, (p.x / innerWidth - 0.5) * 1.4)),
    level: id === state.me ? 0.8 : 1,
  });
  // The whole message takes its place at once, so that the bubble does not
  // jump about; the letters still to come are only invisible.
  const [said, rest] = [el("span"), el("span.unsaid", {}, message)];
  p.bubble.replaceChildren(said, rest);
  p.bubble.hidden = false;
  const menu = $(".hang.right").getBoundingClientRect();
  menuBox = menu.height > menu.width ? menu : null;
  p.saying = {
    box: p.bubble.getBoundingClientRect(),
    letters: [...message], times: spoken.times, shown: 0, said, rest, stop,
    since: performance.now(), until: spoken.long * 1000 + 3500 + message.length * 45,
  };
  pup.talk(id, spoken.long * 1000);
  // Somebody out of sight is only heard writing.
  if (!stop && id !== state.me) sound.play("chat");
}

function spell(p) {
  const { letters, times, said, rest, since, until } = p.saying;
  const now = performance.now() - since;
  if (now > until) return hush(p);
  let shown = p.saying.shown;
  while (shown < letters.length && times[shown] * 1000 <= now) shown++;
  if (shown === p.saying.shown) return;
  p.saying.shown = shown;
  said.textContent = letters.slice(0, shown).join("");
  rest.textContent = letters.slice(shown).join("");
}

/** Takes the bubble away and stops the voice. */
function hush(p) {
  const stop = p.saying?.stop;
  p.saying = null;
  // Nobody hears pups that are out of sight, so there may be nothing to stop.
  if (stop) stop();
  p.bubble.hidden = true;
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
  // The small one leaves the buttons of the menu free.
  const free = full ? room : Math.max(0, $(".hang.right").getBoundingClientRect().left - 100 * zoom - mid);
  const aside = Math.max(-room, Math.min(room, free, (state.pups.get(state.me)?.x ?? mid) - mid)) / zoom;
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
}

/** The fish beside this one in the book, each a lantern that burns once it was
 *  caught. The new one is lit while you look. */
const lanterns = (species) => el("div.lanterns", { "aria-hidden": "true" }, book.around(species, 3).map(({ id, have }) =>
  el(`i${have ? `.l${catalog.fish[id].rarity}` : ""}${id === species ? ".new" : ""}`)));

/** Whether anybody is there to see it. */
const AWAY_MS = 3 * 60_000;
const nobodyThere = () => document.hidden || performance.now() - lastInput > AWAY_MS;

function caughtCard(e) {
  const fish = catalog.fish[e.species];
  const name = `${e.shiny ? "Shiny " : ""}${fish.name}`;
  // The usual fish, and any fish while a window is open, make no fuss.
  if (fish.rarity < 3 && (document.querySelector("dialog:modal") || !(e.first || e.record || e.shiny || fish.rarity >= 2))) {
    raise(el(`div.toast.small.r${fish.rarity}`, {}, el("span.disc", {}, fishPicture(e.species)), el("span.gem", {}, name), e.first && el("em", {}, "New!"),
      el("span.row", {}, icon("coin"), `+${e.coins}`)), 3);
    return;
  }
  const { line } = book.chapterOf(e.species);
  showCatch(e.species, { shiny: e.shiny, title: name, lights: e.first && lanterns(e.species) },
    [el("span.gem", {}, RARITY[fish.rarity]), e.record ? `${length(e.size)}, your biggest!` : length(e.size), el("span.row", {}, icon("coin"), `+${e.coins}`)],
    // Every quarter of a chapter has a verse of its own.
    e.first && line && [el("span.soft", {}, `"${line}"`)]);
}

function onCaught(e) {
  const fish = catalog.fish[e.species];
  if (!fish) return;
  const mine = e.id === state.me;
  if (mine) {
    Object.assign(state, { bite: false, reel: false, alone: e.alone ?? state.alone });
    const novice = !book.caught();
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
    if (!document.hidden) caughtCard(e);
  } else if (isMuted(e.id)) {
    return;
  }
  // The moon has told the player already.
  if (!mine && (e.shiny || fish.rarity >= 3)) {
    addChat(state.pups.get(e.id)?.name ?? "Somebody", `caught ${e.shiny ? "a shiny one: " : ""}"${fish.name}" (${RARITY[fish.rarity]}, ${length(e.size)})`, "news");
  }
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
  const shown = away.fresh.slice(-6);
  const card = raise(el("div.meanwhile", {},
    el("h2.sign", {}, "While you were away"),
    el("div.paper", {},
      el("p.row.centre", {}, `${number(away.fish)} fish`, el("span.row", {}, icon("coin"), `+${number(away.coins)}`)),
      shown.length > 0 && el("div.row.centre", {}, shown.map((id) => el("figure", {}, fishPicture(id), el("figcaption", {}, catalog.fish[id].name)))),
      el("p.quiet", {}, away.fresh.length > shown.length ? `${away.fresh.length} of them are new in your book.`
        : away.fresh.length ? "New in your book!" : `The best was "${catalog.fish[away.best.species].name}".`))), 0);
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
    const said = el("span.bubble", { hidden: true });
    p = { tag: el("div.tag", { hidden: true }, said, name), label: name, bubble: said, saying: null, x: 0, y: 0 };
    p.at = { node: p.tag, left: NaN, top: NaN };
    tags.append(p.tag);
    state.pups.set(e.id, p);
  }
  p.who = e.who;
  p.name = e.name;
  p.voice = e.voice;
  p.label.textContent = e.name;
  p.wide = null;
  p.tag.classList.toggle("me", e.me);
  if (e.me) {
    state.who = e.who;
    saved.set("name", e.name);
    options.setVoice(e.voice);
    options.setMe(e.id);
    $("#myface").replaceWith(Object.assign(face(e.id), { id: "myface" }));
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
  together.clear();
}

function onWelcome(e) {
  forgetPups();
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
  setCoins(e.coins);
  // Before the first message, or the log has no size to scroll.
  start.remove("starting");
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

$("#coins").addEventListener("animationend", (e) => e.currentTarget.classList.remove("gain"));

function setCoins(n) {
  const had = state.coins;
  state.coins = n;
  $("#coins span").textContent = number(n);
  $("#coins").classList.toggle("gain", n > had);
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
  sound.setMood({ isle: e.owner !== 0 });
  toys.clear();
  Object.assign(state, { line: false, bite: false, reel: false, alone: false });
  const title = isles.arrive(e);
  if (title) {
    addChat("", title, "place");
    // Whatever was open belonged to the place before.
    closeWindows();
    toEnd();
  }
  world.setAttribute("aria-label", `${title ?? "The lake"}. Click water to cast, click land to walk.`);
  build.allow(e);
  showActions();
}

const { itemSlot, landSlot } = catalog.isle;

function onOwned({ slot, row }) {
  if (slot === toys.SLOT) toys.addOwned(row);
  else if (slot === itemSlot) build.addOwned(row);
  else if (slot === landSlot) isles.addLand(row);
  else creator.addOwned(slot, row);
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

const handlers = {
  welcome: onWelcome,
  player: onPlayer,
  caught: onCaught,
  refused(e) {
    net.stop();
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
  line(e) {
    Object.assign(state, { line: e.out, bite: false, reel: false, alone: false });
    showActions();
  },
  bite({ least }) {
    Object.assign(state, { bite: true, least });
    if (!state.alone) navigator.vibrate?.([30, 60, 30]);
    showActions();
    if (!state.alone && document.querySelector("dialog:modal")) {
      called = offer(BITES[least], "Reel it in", reelNow);
    }
  },
  biteover(e) {
    Object.assign(state, { bite: false, reel: false, alone: e.alone });
    showActions();
  },
  reel() {
    // The next fish needs the room.
    for (const card of document.querySelectorAll(".catch")) lower(card);
    Object.assign(state, { bite: false, reel: true, alone: false });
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
    speak(e.id, e.text);
    if (document.hidden) state.unread += 1;
    showTitle();
  },
  toy(e) {
    const news = toys.onToy(e);
    if (news === "rolled" && toys.isNear(e) && !isMuted(e.by)) {
      const who = e.by === state.me ? "You" : state.pups.get(e.by)?.name ?? "Somebody";
      // Not before the dice have come to rest.
      setTimeout(() => addChat(who, `rolled ${e.faces[0]} and ${e.faces[1]}.`, "news"), 750);
    }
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
  toygone: (e) => toys.onGone(e.owner),
  toyopen: (e) => toys.show(e.owner),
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

/** What the sign over the bar says, by how rare the fish is at least. */
const BITES = ["Something bites!", "Something bites!", "Something rare bites!", "Something epic bites!", "A legendary fish bites!"];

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
  goal.onclick = () => book.openAt(chapter, best);
  const shadow = fishPicture(best);
  shadow.classList.add("shadow");
  goal.replaceChildren(shadow, el("b", {}, missing.length));
}
// The day goes on, and other fish wake up.
setInterval(showGoal, 20_000);

/** The message in front of an open window that something bites. */
let called = null;

/** The three round buttons keep their places, whatever they do. */
function showActions() {
  const act = $("#act");
  const now = state.bite || state.reel;
  const wait = state.line && !now;
  if (now) together.hide();
  toys.reeling(state.reel);
  if (!state.bite && called) called = void lower(called);
  document.body.classList.toggle("hooked", now);
  setIcon($("#act i"), wait && !state.alone ? "float" : now || state.alone ? "reel" : "cast");
  const name = state.reel ? "Now!" : state.bite ? "Reel in" : wait ? "Fish along" : "Cast";
  act.setAttribute("aria-label", name);
  act.removeAttribute("title");
  $("#act b").textContent = state.reel ? "Now!" : state.bite ? "Reel in" : !wait ? "Cast" : state.alone ? "Join in" : "Waiting";
  // While it matters what to do, the sign over the bar says it.
  act.dataset.tip = now ? "" : wait && !state.alone ? "Your line is out" : state.alone && wait ? "Your pup fishes by itself. Join in (Space)" : `${name} (Space)`;
  act.classList.toggle("hot", now);
  act.classList.toggle("waits", wait && !state.alone);
  $("#pull").classList.toggle("away", !wait);
  $("#pull").disabled = !wait;
  // Until the first fish it says more, and louder.
  const novice = state.playing && !now && !book.caught();
  $("#hint").classList.toggle("guide", novice);
  $("#hint").textContent = !novice ? "" : wait ? "Good! Now wait until something bites..."
    : touch.matches ? "Tap the water to throw your line in!" : "Click the water or press Space to throw your line in!";
  const press = touch.matches ? "Tap" : "Space or click";
  const learns = !book.caught();
  $("#call").textContent = state.reel ? learns ? `${press} on the green part, three times!` : "" : state.bite ? `${BITES[state.least]}${learns ? ` ${press}!` : ""}` : "";
  document.body.classList.toggle("wanted", now && state.least >= 2);
  document.body.style.setProperty("--gem", `var(--rarity${state.least})`);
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
$("#pull").onclick = () => run("pull_in");
$("#sit").onclick = () => run("toggle_sit");

const emotebar = $("#emotebar");

function showEmotes(open) {
  emotebar.hidden = !open;
  $("#emotes").setAttribute("aria-expanded", open);
}

emotebar.append(...EMOTES.map(({ name, url }, n) => el("button", {
  type: "button", title: `${name} (${n + 1})`, "aria-label": name,
  onclick: () => { run("emote", n); showEmotes(false); },
}, el("img", { src: url, alt: "" }))));
$("#emotes").onclick = () => showEmotes(emotebar.hidden);

const say = $("#say");

// A mouse click must not leave a button focused, or Space would press it.
for (const place of ["#hud", "#toy", "#meet", "#workbench"]) {
  $(place).addEventListener("mousedown", (e) => {
    if (!e.target.closest("button")) return;
    e.preventDefault();
    // Nor may the chat keep the keys, unless the button belongs to it.
    if (!e.target.closest("#chat")) say.blur();
  });
}

$("#chat form").onsubmit = (e) => {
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
  showSend();
  if (!more) say.blur();
};

if (touch.matches) say.placeholder = "Say something";

/** Phones have no Enter key that says "send". */
function showSend() {
  const ready = touch.matches && say.value.trim().length > 0;
  $("#send").hidden = !ready;
  $("#emotes").hidden = ready;
}
say.addEventListener("input", showSend);
say.addEventListener("focus", () => { showEmotes(false); requestAnimationFrame(toEnd); });
say.addEventListener("blur", () => {
  start.remove("talking");
  requestAnimationFrame(toEnd);
});

/** The line to write in is put away while somebody builds. */
function talk() {
  start.add("talking");
  say.focus();
}
$("#talk").onclick = talk;

// The keyboard of a phone covers the lower part of the page.
visualViewport?.addEventListener("resize", () => {
  const covered = document.activeElement === say ? innerHeight - visualViewport.height - visualViewport.offsetTop : 0;
  document.body.style.setProperty("--keyboard", `${Math.max(0, Math.round(covered))}px`);
});

function showSound() {
  setIcon($("#mute i"), sound.isOn() ? "horn" : "hush");
  $("#mute").setAttribute("aria-pressed", !sound.isOn());
}
$("#mute").onclick = () => { sound.toggle(); showSound(); };
showSound();

const openOptions = () => options.open({ onSound: showSound, askCode });
book.connect({ raining: () => state.raining, onNews: (news) => $('[data-open="book"]').classList.toggle("news", news) });
const windows = { creator: openCreator, book: book.open, toys: toys.open, people: openPeople, isles: () => isles.open(), options: openOptions };
toys.connect((id) => state.pups.get(id)?.name ?? "Somebody");
for (const button of document.querySelectorAll("[data-open]")) {
  button.onclick = () => windows[button.dataset.open]();
}

function openCreator() {
  creator.open({ playing: true, name: state.pups.get(state.me)?.name ?? saved.get("name", "") });
}

function showPeople() {
  $("#online").textContent = state.pups.size;
  $('[data-open="people"]').setAttribute("aria-label", `Pups here: ${state.pups.size}`);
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
}

together.connect({
  me: () => state.me,
  name: (id) => state.pups.get(id)?.name,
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
    showEmotes(false);
    together.hide();
    toys.close();
    releaseKeys();
    if (state.line) run("pull_in");
  },
  toEnd: () => requestAnimationFrame(toEnd),
});

function fillPeople() {
  const cards = [...state.pups].map(([id, p]) => {
    const muted = isMuted(id);
    return el(muted ? "li.hushed" : "li", {},
      id === state.me ? face(id) : el("button.bare", { type: "button", title: `Go to ${p.name}`, onclick: () => goTo(id) }, face(id)),
      el("span", {}, p.name),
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
  if (state.pups.get(id)?.tag.hidden) toast(`${state.pups.get(id).name} is somewhere else here. Take a walk!`);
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

function releaseKeys() {
  held.clear();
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
const reply = (yes) => together.reply(yes) || isles.reply(yes);
const isAsked = () => together.waiting() || isles.waiting();

/** Closes a window as its X does. */
const shut = (dialog) => (dialog.requestClose ? dialog.requestClose() : dialog.close());

const SHORTCUTS = {
  Space: act,
  KeyR: () => run("pull_in"),
  KeyX: () => run("toggle_sit"),
  KeyE: () => (together.isOpen() ? together.hide() : together.show(pup.neighbour())),
  KeyY: () => reply(true),
  KeyN: () => reply(false),
  KeyH: () => build.begin() || isles.open(),
  KeyL: () => { together.letGo(); net.pump(); },
  KeyM: () => $("#mute").click(),
  Enter: talk,
};

addEventListener("keydown", (e) => {
  awake();
  // Only walking goes by where the keys are.
  const key = printed(e);
  const typing = e.target.matches("input:not([type=range]), textarea, select");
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
    showEmotes(false);
    together.hide();
    toys.close();
    e.target.blur();
  }
  if (typing) return;
  // On the workbench only its own keys, the chat and the windows. The view
  // moves with the keys to walk.
  if (build.isOn() && !["KeyP", "KeyI", "KeyO", "KeyY", "KeyN", "KeyM", "KeyL", "Enter"].includes(key) && !WALK[e.code]) return;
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
  if (e.repeat || (e.target.matches("button") && (e.code === "Space" || e.code === "Enter"))) return;
  const digit = /^(?:Digit|Numpad)([1-8])$/.exec(e.code);
  if (digit && together.isOpen()) together.choose(digit[1] - 1);
  else if (digit) run("emote", digit[1] - 1);
  else if (WINDOW_KEYS[key]) windows[WINDOW_KEYS[key]]();
  else if (SHORTCUTS[key]) SHORTCUTS[key]();
  else return;
  e.preventDefault();
});
addEventListener("keyup", (e) => {
  stale.delete(e.code);
  if (held.delete(e.code)) sendKeys();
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
    // The menu is still to be seen behind it, and leads right to another one.
    const next = [...document.querySelectorAll(".charm[data-open]")].find((button) => {
      const at = button.getBoundingClientRect();
      return e.clientX >= at.left && e.clientX < at.right && e.clientY >= at.top && e.clientY < at.bottom;
    })?.dataset.open;
    if (next && next !== e.target.id && !e.target.open) windows[next]();
  }
});

// Nor does the row of emotes stay open behind what one does next.
addEventListener("pointerdown", (e) => { if (!e.target.closest?.("#chat")) showEmotes(false); }, { capture: true });

const spot = (e) => [e.clientX / size.scale, e.clientY / size.scale];
/** The finger or button that is held on the ground: { id, at, walks }. */
let press = null;
const HOLD_MS = 450;

world.addEventListener("pointerdown", (e) => {
  if (!state.playing || build.isOn() || e.button !== 0) return;
  eatClick(e);
  showEmotes(false);
  const wrote = document.activeElement === say;
  document.activeElement?.blur();
  // On a phone this only puts the keyboard away, and a click beside an open
  // menu only closes it.
  if (wrote && e.pointerType === "touch") return;
  if (together.isOpen()) return together.hide();
  const at = spot(e);
  const what = pup.pointing(...at);
  if (state.bite || state.reel || what === 2 || what >= 4) return run("click", ...at);
  mayLeave(() => run("click", ...at));
  if (what > 1) return;
  // Held down, the pup keeps walking towards the finger.
  const mine = { id: e.pointerId, at, walks: false };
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
  if (press.walks) pup.steer(...press.at);
}, { passive: true });
for (const type of ["pointerup", "pointercancel", "blur"]) {
  addEventListener(type, (e) => {
    if (!press || (e.pointerId ?? press.id) !== press.id) return;
    if (press.walks) pup.rest();
    press = null;
  });
}
// The log lets clicks through to the world, but not the wheel.
world.addEventListener("wheel", (e) => {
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
addEventListener("resize", fit);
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
