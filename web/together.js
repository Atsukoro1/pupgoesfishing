// High fives, kisses, leashes and the like: the menu that opens over a pup, the
// cards with which one pup asks another, and the signs of who holds whom.

import { catalog, picture, pup } from "./wasm.js";
import { $, el, icon, length, lower, offer, refill, saved, toast } from "./dom.js";
import { pump } from "./net.js";
import { fishButton } from "./profile.js";
import * as sound from "./sound.js";
import { once } from "./toys.js";
import { plan } from "./voice.js";

/** What the other pup reads, and what the one who asked reads. */
const WORDS = [
  [(who) => `${who} holds up a paw.`, (who) => `You hold up a paw for ${who}.`, "High five!"],
  [(who) => `${who} would like a kiss.`, (who) => `You asked ${who} for a kiss.`, "Kiss"],
  [(who) => `${who} would like a hug.`, (who) => `You asked ${who} for a hug.`, "Hug"],
  [(who) => `${who} wants to boop your nose.`, (who) => `You want to boop ${who}.`, "Boop!"],
  [(who) => `${who} wants to pat your head.`, (who) => `You offered ${who} a head pat.`, "Pat me"],
  [(who) => `${who} asks you to dance.`, (who) => `You asked ${who} to dance.`, "Dance"],
  [(who) => `${who} wants to put you on a leash.`, (who) => `You hold out a leash to ${who}.`, "Put it on"],
  [(who) => `${who} wants to put you in a cage.`, (who) => `You asked ${who} into a cage.`, "Go in"],
  // `takes`: it is the one who asks that has the boat.
  [(who, takes) => (takes ? `${who} has a seat for you in the boat.` : `${who} would like to come along in your boat.`),
    (who, takes) => (takes ? `You keep a seat in your boat for ${who}.` : `You asked ${who} for a seat in the boat.`), "All aboard!"],
  [(who) => `${who} holds out headphones. Listen along?`, (who) => `You hold out headphones to ${who}.`, "Put them on"],
];
/** The two deeds that go on until somebody ends them. */
const [LEASH, CAGE] = [6, 7];
/** One sits in the boat of the other. */
const RIDE = 8;
/** Both hear the same songs, see jukebox.js. */
const LISTEN = 9;

const menu = $("#meet");
const cards = $("#asks");

/** Where the menu is a sheet at the lower edge instead of over the pup. */
const narrow = matchMedia("(max-width: 760px), (max-height: 520px)");

/** Set by main.js: { me, name(id), about(id), change(), moves(), isMuted(id), mute(id), focus(), closeWindows(), news(text),
 *  more(id, hide) }, the last one for a button below the deeds. */
let game;
export function connect(it) { game = it; }

/** Whose menu is open, 0 for nobody's. */
let open = 0;
export const isOpen = (id) => (id ? open === id : open > 0);

/** The two pups in the picture play their part while `node` is pointed at.
 *  `asked` if the other one began. */
function still(deed, id, node, asked = 0) {
  const size = catalog.deeds[deed][2];
  const canvas = picture(pup.draw_deed(deed, id, -1, asked), size);
  canvas.classList.toggle("tall", deed === CAGE || deed === RIDE);
  let since = 0;
  const step = () => {
    if (!since) return;
    const age = performance.now() - since;
    const lasts = catalog.deeds[deed][1];
    const next = picture(pup.draw_deed(deed, id, Math.floor(age % (lasts + 500)), asked), size);
    const c = canvas.getContext("2d");
    c.clearRect(0, 0, canvas.width, canvas.height);
    c.drawImage(next, 0, 0);
    if (canvas.isConnected) setTimeout(step, 70);
  };
  const begin = () => { if (!since) { since = performance.now(); step(); } };
  const end = () => { since = 0; };
  node?.addEventListener("pointerenter", begin);
  node?.addEventListener("focus", begin);
  node?.addEventListener("pointerleave", end);
  node?.addEventListener("blur", end);
  return { canvas, begin };
}

/** The line a pup said last, by its `who`, so that it says it only once. */
const heard = new Map();
/** Ends what the pup in the menu is saying. */
let quiet = () => {};

/** The pup says its line in its own voice, letter by letter. */
function speak(id, { who, says, voice }, body, said) {
  quiet();
  said.textContent = says;
  if (!says || heard.get(who) === says) return;
  heard.set(who, says);
  const { times, long, ...rest } = plan(says, voice);
  const stop = sound.say({ times, long, ...rest }, voice, { pan: 0, level: 0.9 });
  const letters = [...says];
  const since = performance.now();
  const end = () => {
    clearInterval(tick);
    quiet = () => {};
    said.textContent = says;
    paint(body, id, 0);
  };
  const tick = setInterval(() => {
    const at = (performance.now() - since) / 1000;
    // The last sound rings on a little longer, and may.
    if (at > long + 0.5) return end();
    const shown = times.filter((time) => time <= at).length;
    said.replaceChildren(letters.slice(0, shown).join(""), el("span.unsaid", {}, letters.slice(shown).join("")));
    paint(body, id, at < long && Math.floor(at * 10) % 2);
  }, 50);
  said.replaceChildren(el("span.unsaid", {}, says));
  quiet = () => {
    if (stop) stop();
    end();
  };
}

function paint(canvas, id, talking) {
  const c = canvas.getContext("2d");
  c.clearRect(0, 0, canvas.width, canvas.height);
  c.drawImage(picture(pup.draw_player(id, talking), catalog.pup), 0, 0);
}

/** Brings the top of the menu up to date, and leaves the buttons below alone. */
let update = () => {};

/** The top of the menu: the whole pup, and what it shows of itself. */
function pockets(id) {
  const [width, height] = catalog.pup;
  const body = el("canvas.whole", { width, height });
  paint(body, id, 0);
  const header = el("header");
  const title = el("p.byline");
  const said = el("p.line");
  const fish = el("div.trophies");
  const which = el("p.quiet", { hidden: true });
  let before = {};
  const show = (e, [species, best]) => {
    which.textContent = `${catalog.fish[species].name}, ${length(best)}`;
    which.hidden = false;
    const picture = e.currentTarget;
    picture.classList.remove("flop");
    void picture.offsetWidth;
    picture.classList.add("flop");
    place();
  };
  update = () => {
    const about = game.about(id);
    const name = game.name(id);
    const muted = game.isMuted(id);
    refill(header, el("strong", {}, name),
      id !== game.me() && el("button.tool", {
        type: "button", "data-key": "mute", title: muted ? `Listen to ${name} again` : `Mute ${name}`, onclick: () => game.mute(id),
      }, icon(muted ? "hush" : "horn")),
      el("button.tool.coral", { type: "button", "data-key": "close", "aria-label": "Close", onclick: hide }, icon("close")));
    title.textContent = about.title;
    title.hidden = !about.title;
    said.hidden = !about.says;
    if (String(about.shows) !== String(before.shows)) {
      refill(fish, about.shows.map((it) => fishButton(it, (e) => show(e, it))));
      fish.hidden = !about.shows.length;
      which.hidden = true;
    }
    if (about.says !== before.says) speak(id, about, body, said);
    before = about;
    place();
  };
  return el("div.pockets", {}, body, el("div", {}, header, title, said, fish, which));
}

/** Somebody shows something else now, or is muted. */
export const refresh = (id) => open === id && update();

export function show(id) {
  if (!id || !game.name(id)) return;
  quiet();
  open = id;
  const top = pockets(id);
  if (id === game.me()) {
    menu.replaceChildren(top, el("div.moves", {}, game.moves().map(([picture, label, move]) => el("button", { type: "button", onclick: () => { hide(); move(); } }, icon(picture), label))),
      el("button.wide", { type: "button", onclick: () => { hide(); game.change(); } }, icon("brush"), "Change it"));
  } else {
    // A boat with a free seat comes first. Over the water nothing else can be
    // done, and in one boat nobody is tied to anything.
    const boat = pup.aboard(id);
    const words = boat & 1 ? "Hop in" : boat & 2 ? "Take along" : "";
    const shares = pup.listens(game.me()) && pup.listens(game.me()) !== pup.listens(id);
    const offered = catalog.deeds.map((_, n) => n).filter((n) => (n === LISTEN ? shares : n === RIDE ? words : boat & 4 ? false : boat & 8 ? n < LEASH : true));
    const buttons = offered.map((n) => {
      const [label] = catalog.deeds[n];
      if (n === RIDE) return el("button.slot.wide.all", { type: "button", onclick: () => choose(n) }, icon("boat"), el("span", {}, words), el("kbd", {}, 1));
      if (n === LISTEN) return el("button.slot.wide.all", { type: "button", onclick: () => choose(n) }, icon("phones"), el("span", {}, "Share headphones"), el("kbd", {}, n));
      if (n >= LEASH) return holdButton(n, label, id);
      const button = el("button.slot", { type: "button", onclick: () => choose(n) });
      button.append(still(n, id, button).canvas, el("span", {}, label), el("kbd", {}, n + 1));
      return button;
    });
    menu.replaceChildren(top, el("div.deeds", {}, buttons), game.more(id, hide));
  }
  menu.hidden = false;
  update();
}

/** Leash and cage, or how to get rid of them if these two have one. */
function holdButton(kind, label, id) {
  const held = holding(id, kind);
  return el(held ? "button.slot.wide.on" : "button.slot.wide", { type: "button", onclick: () => choose(kind) },
    icon(kind === CAGE ? "cage" : "leash"), el("span", {}, held ? ending(held) : label), el("kbd", {}, kind + 1));
}

export function hide() {
  quiet();
  open = 0;
  menu.hidden = true;
}

/** Keeps the menu over its pup. Small screens show it at the lower edge. */
export function place(at = game.at(open)) {
  if (!open) return;
  if (!at) return hide();
  if (narrow.matches) {
    menu.style.transform = "";
    return;
  }
  const { offsetWidth: w, offsetHeight: h } = menu;
  const zoom = Number(getComputedStyle(menu).zoom) || 1;
  const fit = (v, size, whole) => Math.max(12, Math.min(whole / zoom - size - 12, v));
  // Over the head if there is room, else under the feet.
  const above = at.y / zoom - at.tall / zoom - h - 18;
  const x = fit(at.x / zoom - w / 2, w, innerWidth);
  const y = above >= 12 ? above : fit(at.y / zoom + 34, h, innerHeight);
  menu.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`;
}

export function choose(deed) {
  if (!open || open === game.me() || !catalog.deeds[deed]) return;
  const id = open;
  const boat = pup.aboard(id);
  if (boat & 4 && deed !== LISTEN) {
    if (!(boat & 3)) return;
    deed = RIDE;
  }
  once();
  hide();
  const held = holding(id, deed);
  if (held) pup.let_go(held.id);
  else pup.ask(id, deed);
  pump();
  game.focus();
}

// --- asking and answering ------------------------------------------------------

/** What is being asked: { from, to, card }. */
const asks = [];

export function onOffer({ from, to, deed }) {
  const mine = from === game.me();
  // Whoever wants to be left alone does not have to say no every time.
  if (!mine && (game.isMuted(from) || saved.get("alone", false))) return answer(from, deed, false);
  const who = game.name(mine ? to : from) ?? "Somebody";
  const [told, mineTold, yes] = WORDS[deed];
  // With a seat in both boats, whoever asks changes into the other one.
  const takes = deed === RIDE && (pup.aboard(mine ? to : from) & 3) === (mine ? 2 : 1);
  const [theirs, ours] = [() => told(who, takes), () => mineTold(who, takes)];
  // In the picture the one who rows sits behind the other one.
  const { canvas, begin } = still(deed, mine ? to : from, null, Number(mine === takes));
  const card = el(mine ? "div.ask.mine" : "div.ask", { role: mine ? "status" : "alertdialog", "aria-label": theirs(who) },
    canvas,
    el("div", {}, el("p", {}, mine ? ours(who) : theirs(who)),
      !mine && el("div.row", {},
        el("button.main", { type: "button", onclick: () => { once(); answer(from, deed, true); } }, yes, el("kbd", {}, "Y")),
        el("button", { type: "button", onclick: () => { once(); answer(from, deed, false); } }, "No", el("kbd", {}, "N")))));
  onOver({ from, to });
  // The card lies under an open window, a message lies over it.
  const note = !mine && document.querySelector("dialog:modal")
    ? offer(theirs(who), yes, () => { game.closeWindows(); answer(from, deed, true); }, 0) : null;
  asks.push({ from, to, deed, card, note });
  cards.append(card);
  begin();
  if (!mine) {
    sound.play("asked");
  }
}

// Without a window in front the card is enough.
document.addEventListener("close", () => {
  if (document.querySelector("dialog:modal")) return;
  for (const it of asks) if (it.note) it.note = void lower(it.note);
}, { capture: true });

export function onOver({ from, to }) {
  const n = asks.findIndex((a) => a.from === from && a.to === to);
  if (n < 0) return;
  const [{ card, note }] = asks.splice(n, 1);
  card.remove();
  if (note) lower(note);
}

function answer(from, deed, yes) {
  pup.answer(from, deed, yes ? 1 : 0);
  pump();
}

/** The name of the one who has waited longest for an answer, or "". */
export const waiting = () => game?.name(asks.find((a) => a.to === game.me())?.from) ?? "";

/** Answers the one who has waited longest. Returns whether anybody asked. */
export function reply(yes) {
  const first = asks.find((a) => a.to === game.me());
  if (first) answer(first.from, first.deed, yes);
  return !!first;
}

// --- leashes and cages ---------------------------------------------------------

/** Who is held by whom, as far as this player is one of the two: by the pup
 *  that is held, { id, by, kind, sign }. */
const holds = new Map();

/** What is between the player and another pup. */
const holding = (id, kind) => [...holds.values()].find((h) => h.kind === kind && (h.id === id || h.by === id));

const ending = ({ id, kind }) => (id === game.me() ? "Slip out" : kind === CAGE ? "Open it" : "Let go");

export function onHeld({ id, by, kind, fresh }) {
  const me = game.me();
  if (id !== me && by !== me) return;
  holds.get(id)?.sign.remove();
  const mine = by === me;
  const who = game.name(mine ? id : by) ?? "Somebody";
  const cage = kind === CAGE;
  const text = mine ? `${who} is ${cage ? "in your cage" : "on your leash"}` : `${cage ? "In" : "On"} ${who}'s ${cage ? "cage" : "leash"}`;
  const hold = { id, by, kind };
  hold.sign = el("div.hold", { role: "status" }, icon(cage ? "cage" : "leash"), el("span", {}, text),
    el("button", { type: "button", onclick: () => { once(); pup.let_go(id); pump(); game.focus(); } }, ending(hold), el("kbd", {}, "L")));
  holds.set(id, hold);
  $("#holds").append(hold.sign);
  if (open) show(open);
  if (fresh && !mine) game.news(cage ? `${who} put you in a cage. You can slip out whenever you like.` : `${who} put you on a leash. You can slip out whenever you like.`);
}

export function onFreed({ id, by, kind, slipped }) {
  const me = game.me();
  holds.get(id)?.sign.remove();
  if (!holds.delete(id)) return;
  if (open) show(open);
  const cage = kind === CAGE;
  if (by === me && slipped) toast(`${game.name(id) ?? "Somebody"} slipped out of ${cage ? "your cage" : "your leash"}!`);
  // From the leash straight into the cage is no freedom.
  if (id === me && !slipped) setTimeout(() => holds.has(me) || toast(cage ? "The cage is open. You are free!" : "You are off the leash."), 200);
}

/** Ends what holds the player, or else what the player held last. */
export function letGo() {
  const last = holds.get(game.me()) ?? [...holds.values()].pop();
  if (last) pup.let_go(last.id);
}

/** Whoever is muted does not hold the player any longer. */
export function shun(id) {
  if (holds.get(game.me())?.by === id) pup.let_go(game.me());
}

export function forget(id) {
  if (open === id) hide();
}

export function clear() {
  hide();
  // Invitations to isles hang there too, and stay.
  for (const { card, note } of asks) {
    card.remove();
    if (note) lower(note);
  }
  asks.length = 0;
  holds.clear();
  $("#holds").replaceChildren();
}
