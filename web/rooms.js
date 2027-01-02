// Inside the shops of the harbour: what the trader says and when, and the
// answers that come up at the pup in front of the counter. The words themselves
// are in traders.js.

import { pup } from "./wasm.js";
import { $, el, saved } from "./dom.js";
import { pump } from "./net.js";
import { once } from "./toys.js";
import { TRADERS } from "./traders.js";

/** The number of the trader among the pups, as in app/rooms.rs. */
export const TRADER = -2;
/** The shop where nothing is sold. */
const TEA = 4;
const answers = $("#answers");

/** Set by main.js: { me(), name(id), isMuted(id), moment(), speak(text), isSpeaking(),
 *  open(shop, part), isBusy(), focus() }. `speak` tells how long it takes. */
let game;
export function connect(it) { game = it; }

/** The number of the shop, or -1 outside. */
let shop = -1;
/** Whether the pup stands at the counter, and until when the trader has the word. */
let asked = false;
let waits = 0;
/** Something was bought, and the trader has not said anything to it yet. */
let pleased = false;
/** The question that is up next, and what was said already. */
let turn = 0;
const told = new Set();
/** Whether this is the first visit, and when the trader greeted the player. */
let fresh = false;
let greeted = -Infinity;

const trader = () => TRADERS[shop];
export const isInside = () => shop >= 0;
/** What to do in a shop, until the pup has stood at a counter once. */
export const hint = (touch) => (saved.get("traded") ? "" : `${touch ? "Tap" : "Click"} the trader to talk, or the door to leave.`);
/** "Pups at the tailor's", for the signs of windows. */
export const placeName = (n) => `at ${TRADERS[n].place}`;
/** The shop behind the number of a place, or -1. As in room.rs. */
export const shopOf = (place) => (place >= 0xFFFFFFF0 && place < 0xFFFFFFF0 + TRADERS.length ? place - 0xFFFFFFF0 : -1);

export function arrive(n) {
  shop = n;
  asked = pleased = false;
  waits = 0;
  turn = 0;
  greeted = -Infinity;
  fresh = false;
  hide();
}

// --- what it says ----------------------------------------------------------------------

/** "An" before a vowel that is heard as one. */
const article = (text) => text.replace(/\b([Aa]) (?=[aeio]|u(?!ni|s[ei]))(?!eu|one)/gi, "$1n ");

function fill(line, now) {
  return article(line.replace(/\{(\w+)\}/g, (_, what) => now[what]));
}

const any = (list) => list[Math.floor(Math.random() * list.length)];

/** One of them that was not said yet, and something for the moment rather than
 *  something for always. */
function choose(says, now) {
  const fits = (list) => list.filter((line) => !told.has(line));
  if (fresh) {
    fresh = false;
    return says.first[0];
  }
  const moments = Object.keys(says).filter((when) => when !== "any" && now[when]);
  const special = fits(moments.flatMap((when) => says[when]));
  let always = fits(says.any);
  if (!special.length && !always.length) {
    // All over again, but not with what it just said.
    const last = [...told].at(-1);
    for (const list of Object.values(says)) for (const line of list) told.delete(line);
    told.add(last);
    always = fits(says.any);
  }
  return any(special.length && (!always.length || Math.random() < 0.55) ? special : always);
}

function say(line, now = { ...game.moment(), pup: game.name(game.me()) }) {
  told.delete(line);
  told.add(line);
  const text = fill(line, now);
  waits = performance.now() + game.speak(text) + 350;
  hide();
}

/** Everybody in the shop hears the same hello, apart from a pup that is here
 *  for the first time. */
function hello(id) {
  if (game.isMuted(id) || !game.name(id)) return;
  const mine = id === game.me();
  // It does not turn away from somebody in the middle of a word.
  if (!mine && (game.isSpeaking() || asked)) return;
  const { hello: lines } = trader();
  const now = { ...game.moment(), pup: game.name(id) };
  const met = saved.get("met", []);
  const first = mine && !met.includes(shop);
  if (mine) fresh = first;
  if (first) saved.set("met", [...met, shop]);
  if (mine) greeted = performance.now();
  const fits = now.night ? [...lines.any, ...lines.night, ...lines.night] : now.rain ? [...lines.any, ...lines.rain, ...lines.rain] : lines.any;
  say(first ? lines.first[0] : fits[(id + Math.floor(Date.now() / 600_000)) % fits.length], now);
}

/** What happens between the pup and the trader, told by the game. */
export function onTrader({ what, id }) {
  if (shop < 0) return;
  if (what === "hello") hello(id);
  else if (what === "away") {
    asked = false;
    hide();
  } else if (what === "ask") {
    const before = asked;
    asked = true;
    saved.set("traded", 1);
    $("#hint").textContent = "";
    // Whoever was greeted just now has the word already.
    if (!before && !game.isSpeaking() && performance.now() - greeted > 9000) say(any(trader().asked));
  } else if (what === "tea" && id === game.me()) {
    asked = false;
    say(any(trader().poured));
  }
}

/** The pup stands in front of something on show. */
export function onWare({ n, part }) {
  if (n !== shop) return;
  if (shop === TEA) tea();
  else game.open(shop, part);
}

/** Something was bought in the shop where the pup is, of the kind it sells. */
export function onBought(from) {
  if (from === shop) pleased = true;
}

// --- what the pup answers ------------------------------------------------------------------

function tea() {
  if (!pup.have_tea()) say(any(trader().full));
  pump();
}

function chat() {
  const now = { ...game.moment(), pup: game.name(game.me()) };
  turn += 1;
  say(choose(trader().says, now), now);
}

function wares() {
  hide();
  if (shop === TEA) tea();
  else game.open(shop);
}

/** The answers as they stand there, or nothing: [words, what]. */
let shown = [];

/** Gives one of them, counted from 0. Returns whether there was one. */
export function answer(n) {
  if (!shown[n]) return false;
  once();
  shown[n][1]();
  game.focus();
  return true;
}

function hide() {
  if (!shown.length) return;
  shown = [];
  answers.replaceChildren();
  answers.hidden = true;
}

function show() {
  const { wares: words, chat: questions } = trader();
  shown = [[words, wares], [questions[turn % questions.length], chat]];
  answers.replaceChildren(...shown.map(([text], n) => el("button", { type: "button", onclick: () => answer(n) }, text, el("kbd", {}, n + 1))));
  answers.hidden = false;
  Object.assign(box, { width: answers.offsetWidth, height: answers.offsetHeight, left: NaN });
}

const box = { width: 0, height: 0, left: NaN, top: NaN };

/** Keeps the answers below the pup, in every picture of the game: `at` is where
 *  it stands, and how far down its name reaches. */
export function place(at, { zoom, low, right }) {
  if (shop < 0) return;
  const busy = game.isBusy();
  if (pleased && !busy) {
    pleased = false;
    pup.please_trader();
    say(any(trader().bought));
  }
  const may = asked && at && !busy && performance.now() > waits;
  if (!may) return hide();
  if (!shown.length) show();
  const [width, height] = [box.width * zoom, box.height * zoom];
  const x = Math.max(8, Math.min(right - width - 8, at.x - width / 2));
  const below = at.y + at.down + 10 * zoom;
  const fits = below + height < low - 6;
  // Without room below they stand beside the pup.
  const side = at.x + at.half + width + 8 < right ? at.x + at.half : at.x - at.half - width;
  const [left, top] = [(fits ? x : side) / zoom, (fits ? below : Math.max(8, Math.min(low - height - 6, at.y - height))) / zoom].map(Math.round);
  if (left === box.left && top === box.top) return;
  [box.left, box.top] = [left, top];
  answers.classList.toggle("beside", !fits);
  answers.style.transform = `translate(${left}px, ${top}px)`;
}
