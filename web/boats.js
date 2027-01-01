// The boats of the harbour: what the boatkeeper says, and the answer to it.

import { catalog, pup, take } from "./wasm.js";
import { $, el, icon } from "./dom.js";
import * as sound from "./sound.js";
import { plan } from "./voice.js";

/** An old, deep voice. */
const VOICE = [3, 14, 62, 40];
/** What is said without a question goes away after this time. */
const SAID_MS = 6500;

/** Set by main.js: { me() gives where the own pup is or null, moveTo, run, touch() }. */
let game;

const bubble = el("span.bubble");
const keeper = { node: el("div.tag", { id: "boatkeeper", hidden: true }, bubble), left: NaN, top: NaN };
const reply = el("div.bubble", { role: "group", "aria-label": "Rent a boat" });
const mine = { node: el("div.tag", { id: "boarding", hidden: true }, reply), left: NaN, top: NaN };

export function connect(it) {
  game = it;
  $("#tags").append(keeper.node);
  $("#tags").after(el("div", { id: "quay" }, mine.node));
}

/** What is being said: { letters, times, shown, since, until, stop }. */
let saying = null;
/** Whether the boatkeeper waits for an answer, and whether the pup is in a boat. */
let asks = false;
const afloat = { on: false, rows: false };
/** Whether this player rows, and so holds the water to get on. */
export const rows = () => afloat.rows;
export const isAfloat = () => afloat.on;

function say(text, long = Infinity) {
  quiet();
  const spoken = plan(text, VOICE);
  const [said, rest] = [el("span"), el("span.unsaid", {}, text)];
  bubble.replaceChildren(said, rest);
  const since = performance.now();
  const stop = sound.say(spoken, VOICE, { pan: 0, level: 0.8 });
  saying = { letters: [...text], times: spoken.times, shown: 0, said, rest, since, until: since + long, stop };
}

function quiet() {
  if (saying?.stop) saying.stop();
  saying = null;
  keeper.node.hidden = true;
}

/** The pup stands at the boats, or has gone again. */
export function onKeeper({ on, price, can }) {
  asks = on && can;
  mine.node.hidden = !asks;
  if (!on) return quiet();
  const text = !price ? "Ahoy! Your first trip is on me." : can ? "Out on the lake? Stay as long as you like." : `A trip is ${price} coins. The fish here bite well!`;
  say(text, can ? Infinity : SAID_MS);
  if (!can) return;
  reply.replaceChildren(
    el("button.main", { type: "button", onclick: () => answer(true) }, "Row out", price > 0 && el("span.row", {}, icon("coin"), price), el("kbd", {}, "Y")),
    el("button", { type: "button", onclick: () => answer(false) }, "Not now", el("kbd", {}, "N")));
  first = !price;
}

/** The trip that begins now is the very first one. */
let first = false;

/** Answers the boatkeeper. Returns whether there was a question. */
export function answer(yes) {
  if (!asks) return false;
  if (!yes) first = false;
  game.run("rent", yes ? 1 : 0);
  return true;
}

export function onAfloat({ on, rows = false }) {
  const began = on && !afloat.on;
  Object.assign(afloat, { on, rows });
  if (began && rows && first) {
    say(`${game.touch() ? "Hold the water to row, tap it to fish." : "Row just as you walk, and click to fish."} The rare ones live far out!`, SAID_MS * 1.3);
    first = false;
  }
}

/** Nothing of it is left, as in another place. */
export function clear() {
  asks = first = false;
  Object.assign(afloat, { on: false, rows: false });
  mine.node.hidden = true;
  quiet();
}

/** How far a bubble has to move to stay on the screen. */
function shift(node, x) {
  const half = node.getBoundingClientRect().width / 2 + 8;
  const over = Math.round(Math.max(0, half - x) - Math.max(0, x + half - innerWidth));
  node.style.setProperty("--over", `${over}px`);
}

/** Keeps both bubbles where they belong, in every picture. */
export function place() {
  if (!saying && !asks) return;
  const now = performance.now();
  if (saying) {
    if (now > saying.until) return quiet();
    const { letters, times, since } = saying;
    let { shown } = saying;
    while (shown < letters.length && times[shown] * 1000 <= now - since) shown++;
    if (shown !== saying.shown) {
      saying.shown = shown;
      saying.said.textContent = letters.slice(0, shown).join("");
      saying.rest.textContent = letters.slice(shown).join("");
    }
    const [x, y, seen] = new Int32Array(take(pup.boatkeeper()).buffer);
    keeper.node.hidden = !seen;
    if (seen) {
      game.moveTo(keeper, x / 256, y / 256);
      const [left, top] = game.onPage(keeper);
      shift(bubble, left);
      // On small screens his head is near the edge.
      const over = top - (parseFloat(getComputedStyle(bubble).getPropertyValue("--tall")) || 108) - bubble.getBoundingClientRect().height - 10;
      bubble.style.setProperty("--up", `${Math.round(Math.min(0, Math.max(-150, over)))}px`);
    }
  }
  const me = asks && game.me();
  mine.node.hidden = !me;
  if (me) {
    game.moveTo(mine, me.x, me.y);
    shift(reply, game.onPage(mine)[0]);
  }
}
