// Travelling: the window with the own isle, its keys and the isles of others,
// the sign that says where one has arrived, and the cards of pups who invite.

import { catalog, pup, put } from "./wasm.js";
import { $, ask, copy, el, fill, icon, lower, number, offer, raise, refill, saved, setIcon, toast } from "./dom.js";
import { online, pump } from "./net.js";
import { isle, sky } from "./isleart.js";
import * as sound from "./sound.js";
import { placeName, shopOf } from "./rooms.js";
import { once } from "./toys.js";

const dialog = $("#isles");
const cards = $("#asks");
const { levels, landSlot, maxTitle } = catalog.isle;
/** What a pup may do on the own isle, as the server counts it. */
const KEYS = [
  { picture: "lock", give: "No key", away: "Send away, until you invite them again", may: "" },
  { picture: "key", give: "A visitor's key", may: ", may come" },
  { picture: "builder", give: "A builder's key", may: ", may build" },
  { may: ", sent away" },
];
/** The number of the last one, for which there is no button of its own. */
const AWAY = 3;
const hasKey = (trust) => trust === 1 || trust === 2;
/** How long a card with an invitation waits for an answer. */
const PATIENCE = 90_000;

/** Set by main.js: { who(), name(), face(who), isMuted(who), leave(then),
 *  closeWindows(), build() }. */
let game;
export function connect(it) { game = it; }

/** Where the player is: the lake is nobody's isle. */
const LAKE = { owner: 0, name: "", title: "", mine: false, build: false };
let here = LAKE;
/** The last `isles` event. */
let news = { title: "", open: true, link: "", friends: [], hosts: [] };
let coins = 0;
let level = 0;

function run(name, ...values) {
  if (!online()) return toast("The lake cannot be reached right now.");
  pup[name](...values);
  pump();
}

/** What an isle is called until its pup finds a better name. */
const plain = (name) => `${name}'s isle`;
const titleOf = ({ title, name }) => title || plain(name);
/** "At the lake", "at the tailor's" or "on Biscuit's isle". */
const placeOf = () => (here.room >= 0 ? placeName(here.room) : here.owner ? `on ${titleOf(here)}` : "at the lake");
/** The same with whoever is there, for the signs of windows. */
export const whereabouts = (who) => `${who} ${placeOf()}`;

const travel = (who) => game.leave(() => {
  dialog.close();
  run("travel", who);
});

// --- arriving --------------------------------------------------------------------

/** The sign with the name of the place. */
let sign = null;

/** Tells the title of a new place, or nothing when the player only came back
 *  to where it was. */
export function arrive(e) {
  const before = here;
  here = e.owner ? { ...e, mine: Boolean(e.mine) } : LAKE;
  if (here.mine) keepLooks(e);
  if (dialog.open) paint();
  // Whoever is there does not have to be asked any more.
  drop(here.owner);
  if (before.owner === here.owner) return null;
  sound.play("travel");
  // In a shop the trader says the rest.
  if (here.room >= 0 || before.room >= 0) return null;
  const title = here.owner ? titleOf(here) : "The lake";
  const whose = here.mine ? "Your own isle" : !here.owner ? "Everybody's favourite place"
    : title === plain(here.name) ? "Come in, make yourself at home" : `Made by ${here.name}`;
  sign = el("div.arrival", {}, el("h2.sign", {}, title), el("p", {}, whose));
  raise(sign, 3.2);
  return title;
}

/** How the own isle looks is only told there, but its picture is always shown. */
export function keepLooks({ level: size, climate }) {
  if (!here.mine) return;
  level = Math.max(level, size);
  if (saved.get("climate", 0) !== climate) saved.set("climate", climate);
  if (dialog.open) paint();
}

export function start(owned) {
  level = Math.max(0, ...owned.filter(([slot]) => slot === landSlot).map(([, row]) => row));
}

export function addLand(row) {
  level = Math.max(level, row);
  toast("Your isle has grown!");
  if (dialog.open) paint();
}

export function setCoins(n) {
  coins = n;
  if (dialog.open) paintLand();
}

// --- the way there -----------------------------------------------------------------

const pictures = new Map();
/** A picture of somebody's isle, always the same one. */
function portrait(who, half, climate = who % CLIMATE_COUNT, lake = false) {
  const key = `${who} ${half} ${climate} ${lake}`;
  if (!pictures.has(key)) pictures.set(key, isle(half, { climate, seed: who * 7 + 3, lake }));
  const from = pictures.get(key);
  const { width, height } = from;
  const canvas = el("canvas", { width, height, "aria-hidden": "true", style: `width:${width * 2}px;height:${height * 2}px` });
  canvas.getContext("2d").drawImage(from, 0, 0);
  return canvas;
}
const CLIMATE_COUNT = catalog.isle.climates.length;
const ownPicture = (half) => portrait(game.who(), half, saved.get("climate", 0));

const small = matchMedia("(max-width: 760px), (max-height: 520px)");
const voyage = {
  sky: el("div.sky"),
  words: el("p"),
  go: el("button.main.big", { type: "button", onclick: () => travel(here.owner ? 0 : game.who()) }),
  more: el("button.sun.big", { type: "button", onclick: () => (here.mine ? (dialog.close(), game.build()) : travel(game.who())) }),
};

const write = (node, text) => { if (node.textContent !== text) node.textContent = text; };

/** Names of pups that are on the own isle now. */
const company = () => news.friends.filter(([, , , at]) => at === game.who()).map(([, name]) => name);

function paintVoyage() {
  const look = `${here.owner ? "lake" : `${saved.get("climate", 0)} ${level}`} ${small.matches}`;
  if (voyage.sky.dataset.look !== look) {
    voyage.sky.dataset.look = look;
    const back = sky(380, 84, here.owner ? 0 : saved.get("climate", 0));
    const half = small.matches ? 23 : [34, 40, 46][level];
    voyage.sky.replaceChildren(back, here.owner ? portrait(1, half, 0, true) : ownPicture(half));
  }
  const there = company();
  const visitors = there.length > 2 ? `${there.length} pups are` : `${there.join(" and ")} ${there.length > 1 ? "are" : "is"}`;
  write(voyage.words, here.mine ? "This is your own isle." : here.owner ? `You are ${placeOf()}.`
    : there.length ? `${visitors} on your isle right now!` : "Your own isle in the sky awaits you.");
  write(voyage.go, here.owner ? "Back to the lake" : "To my isle");
  write(voyage.more, here.mine ? "Build" : "To my isle");
  voyage.more.hidden = !here.owner;
}

// --- the own isle --------------------------------------------------------------------

const title = el("input", {
  maxLength: maxTitle, "aria-label": "The name of your isle", spellcheck: false, enterKeyHint: "done",
  onkeydown: (e) => { if (e.key === "Enter") title.blur(); },
  onblur: () => { if (title.value.trim() !== news.title) tell({ title: title.value.trim() }); },
});

/** Shown at once; the next `isles` event brings what the server made of it. */
function tell(change) {
  news = { ...news, ...change };
  run("set_isle", news.open ? 1 : 0, put(news.title));
  run("ask_isles");
  paint();
}

const gate = [["door", "Everybody", true], ["key", "Guests only", false]].map(([picture, label, open]) => el("button.slot", {
  type: "button", onclick: () => tell({ open }),
}, icon(picture), label));
const gateWords = el("p.quiet");

const linkOf = (code) => `${location.origin}${location.pathname}?isle=${code}`;
const link = el("output.secret");
const copyLink = el("button.main", { type: "button", onclick: () => copy(linkOf(news.link)) }, icon("twins"), "Copy");
const newLink = el("button", {
  type: "button", onclick: async () => {
    const yes = await ask("The old link will stop working for everybody who has it. Make a new one?", "New link", "Keep it");
    if (yes) run("new_link");
    if (yes) run("ask_isles");
  },
}, "New link");

const lands = levels.map(([name, price, w, h]) => el("div.land", {},
  el("span.price", {}, number(price)), el("div.view"), el("span", {}, name), el("small", {}, `${w} x ${h}`)));
const landWords = el("p.quiet");
const grow = el("button.sun", { type: "button", onclick: () => { once(); run("buy", landSlot, level + 1); } });

function paintLand() {
  const climate = saved.get("climate", 0);
  lands.forEach((node, n) => {
    node.classList.toggle("here", n === level);
    node.classList.toggle("later", n > level);
    const view = $(".view", node);
    if (view.dataset.look === String(climate)) return;
    view.dataset.look = climate;
    view.replaceChildren(ownPicture([13, 18, 24][n]));
  });
  const next = levels[level + 1];
  const short = next ? next[1] - coins : 0;
  write(landWords, !next ? "As large as an isle can be!" : short > 0 ? `${number(short)} coins to go` : "More room to build");
  grow.hidden = !next;
  if (next && grow.dataset.level !== String(level)) {
    grow.dataset.level = level;
    grow.replaceChildren("Grow for", icon("coin"), number(next[1]));
  }
  grow.disabled = short > 0;
}

function paintHome() {
  if (document.activeElement !== title && title.value !== news.title) title.value = news.title;
  title.placeholder = `${game.name()}'s isle`;
  gate.forEach((button, n) => button.setAttribute("aria-pressed", Boolean(news.open) === (n === 0)));
  write(gateWords, news.open ? "Every pup finds your isle in the list and may walk in."
    : "Only pups with a key, and those who follow your link.");
  write(link, news.link ? linkOf(news.link).replace(/^https?:\/\//, "") : "...");
  copyLink.disabled = newLink.disabled = !news.link;
  paintLand();
}

const home = el("div.home.scroll", {},
  el("section.naming", {}, el("h3", {}, "Its name"), el("label.titleplate", {}, icon("brush"), title)),
  el("section.gate", {}, el("h3", {}, "Who may come?"), el("div.choices2", {}, gate), gateWords),
  el("section.lands", {}, el("h3", {}, "The land"), el("div.views", {}, lands), el("div.row.growing", {}, landWords, grow)),
  el("section.linking", {}, el("h3", {}, "Invitation link"), el("div.linkline", {}, link, copyLink, newLink),
    el("p.quiet", {}, "Send it to a friend. It leads them right to your isle, also when they are new here.")));

// --- keys for pups ----------------------------------------------------------------------

/** who: the row in the list. They keep their places while the window is open,
 *  so that nothing moves away from under the mouse. */
const guests = new Map();
/** who: until when the button says that the invitation was sent. */
const sent = new Map();

export const isInvited = (who) => (sent.get(who) ?? 0) > performance.now();

export function invite(who) {
  sent.set(who, performance.now() + 12_000);
  run("invite", who);
}

function where([who, , , at]) {
  if (at < 0) return "Not here today";
  if (!at) return "At the lake";
  if (at === game.who()) return "On your isle";
  if (at === who) return "On their own isle";
  if (shopOf(at) >= 0) return `${placeName(shopOf(at)).replace("at", "At")}`;
  const host = [...news.friends, ...news.hosts].find(([owner]) => owner === at);
  return host ? `On ${host[1]}'s isle` : "On another isle";
}

function setKey(who, name, trust) {
  const friend = news.friends.find((it) => it[0] === who);
  const [, , before, at] = friend;
  // A key that is pressed again is taken back. Without this the link would
  // bring the pup back at once.
  const back = !trust || before === trust;
  const next = !back ? trust : before === AWAY ? 0 : AWAY;
  if (!before && back && at !== game.who()) return;
  friend[2] = next;
  // Another invitation is all that brings the pup back.
  if (next === AWAY) sent.delete(who);
  run("set_trust", who, next);
  sound.play(back ? "tick" : "key");
  paintGuests();
}

/** The number of the shop where a friend is, for a pup that can follow it there
 *  right away, else 0. */
function doorTo(who) {
  const at = news.friends.find((it) => it[0] === who)?.[3] ?? 0;
  return shopOf(at) >= 0 && at !== here.owner && !here.mine ? at : 0;
}

function guestRow(who) {
  const face = el("div.face");
  const name = el("strong");
  const place = el("small", { "aria-live": "polite" });
  const keys = KEYS.slice(0, AWAY).map(({ picture, give }, trust) => el("button.tool", {
    type: "button", title: give, "data-key": `${who} ${trust}`, onclick: () => setKey(who, name.textContent, trust),
  }, icon(picture)));
  const onclick = () => {
    const to = doorTo(who);
    if (to) return void travel(to);
    invite(who);
    paintGuests();
  };
  const call = el("button.call", { type: "button", onclick }, icon("letter"), el("span", {}, "Invite"));
  const node = el("li.guest", {}, face, el("div.who", {}, name, place),
    el("div.ring", { role: "group", "aria-label": "Key to your isle" }, keys), call);
  return { node, face, name, place, keys, call };
}

function paintGuests() {
  const sorted = [...news.friends].sort((a, b) => (b[3] >= 0) - (a[3] >= 0) || b[2] % AWAY - a[2] % AWAY || a[1].localeCompare(b[1]));
  const list = $(".guests", pupsTab);
  const gone = [...guests.keys()].filter((who) => !news.friends.some((it) => it[0] === who));
  for (const who of gone) {
    guests.get(who).node.remove();
    guests.delete(who);
  }
  for (const friend of sorted) {
    const [who, name, trust, at] = friend;
    if (!guests.has(who)) {
      guests.set(who, guestRow(who));
      list.append(guests.get(who).node);
    }
    const it = guests.get(who);
    const face = game.face(who);
    if (face || !it.face.firstChild) it.face.replaceChildren(face ?? icon("paw"));
    write(it.name, name);
    write(it.place, where(friend) + KEYS[trust].may);
    it.node.classList.toggle("away", at < 0);
    it.keys.forEach((key, n) => {
      key.setAttribute("aria-pressed", trust % AWAY === n);
      // Only a pup who is here can be handed a key.
      key.disabled = at < 0 && !hasKey(trust) && n > 0;
    });
    const sends = hasKey(trust) || !trust && at === game.who();
    it.keys[0].title = trust === AWAY ? "Let them come again" : sends ? KEYS[0].away : KEYS[0].give;
    const [there, asked] = [at === game.who(), isInvited(who)];
    const goes = doorTo(who) > 0;
    it.call.disabled = !goes && (at < 0 || there || asked);
    setIcon(it.call.firstChild, goes ? "door" : "letter");
    write(it.call.lastChild, goes ? "Follow" : there ? "Is here" : asked ? "Invited" : "Invite");
  }
  $(".guests", pupsTab).hidden = !sorted.length;
  $(".legend", pupsTab).hidden = !sorted.length;
  $(".empty", pupsTab).hidden = sorted.length > 0;
}

const nobody = (words) => el("div.empty", {},
  el("div.sky.small", {}, sky(190, 60, 1), isle(22, { climate: 1, seed: 11 })), el("p.quiet", {}, words));
const pupsTab = el("div.scroll", {},
  el("p.legend.quiet", {}, icon("key"), "may come whenever they like, ", icon("builder"), "may build with you as well."),
  el("ul.guests"),
  nobody("Nobody else is here at the moment. Pups you have met can be invited from this page."));

// --- isles to visit ------------------------------------------------------------------------

let shownHosts = "";

function hostRow([who, name, label, pups, open]) {
  const title = titleOf({ title: label, name });
  const many = pups > 1 ? `${pups} pups` : pups ? "1 pup" : "Nobody";
  return el("li", {},
    portrait(who, matchMedia("(max-width: 760px)").matches ? 15 : 22),
    el("div.about", {}, el("strong", {}, title), el("small", {}, `by ${name}`), el("small.row", {}, icon("people"), many,
      !open && el("span", { title: "Only for pups with a key. You have one!" }, icon("key")))),
    who === here.owner ? el("span.quiet", { title: "You are here" }, "Here") : el("button.main", {
      type: "button", "data-key": `visit ${who}`, "aria-label": `Visit ${title}`, onclick: () => travel(who),
    }, "Visit"));
}

function paintHosts() {
  const hosts = news.hosts.filter(([who]) => who !== game.who() && !game.isMuted(who));
  const now = JSON.stringify([hosts, here.owner]);
  if (now === shownHosts) return;
  shownHosts = now;
  hosts.sort((a, b) => b[3] - a[3] || a[1].localeCompare(b[1]));
  refill(visitTab, hosts.length ? el("ul.hosts", {}, hosts.map(hostRow))
    : nobody("No other isle is open right now. Open yours to everybody, and somebody will drop in."));
}
const visitTab = el("div.scroll");

// --- the window -------------------------------------------------------------------------------

const TABS = [
  ["house", "My isle", home, paintHome], ["people", "Pups", pupsTab, paintGuests], ["door", "Visit", visitTab, paintHosts],
];
let tab = 0;
const tabs = TABS.map(([picture, name], n) =>
  el("button", { type: "button", onclick: () => showTab(n) }, icon(picture), el("span", {}, name)));
const panel = el("div.panel");
const nav = el("nav.tabs", {
  "aria-label": "Isles",
  onkeydown: (e) => {
    const to = tab + ({ ArrowLeft: -1, ArrowRight: 1 }[e.key] ?? 0);
    if (to === tab || !TABS[to]) return;
    e.preventDefault();
    showTab(to);
    tabs[to].focus();
  },
}, tabs);

function showTab(n) {
  tab = n;
  tabs.forEach((button, k) => {
    button.setAttribute("aria-pressed", k === tab);
    button.tabIndex = k === tab ? 0 : -1;
  });
  panel.replaceChildren(TABS[tab][2]);
  TABS[tab][3]();
}

function paint() {
  paintVoyage();
  TABS[tab][3]();
}

export function onIsles(e) {
  news = { ...e, friends: e.friends.filter(([who]) => who !== game.who()) };
  // What is being typed counts more than what the server knows.
  if (dialog.open) paint();
}

/** While the window is open, it keeps asking who is where. */
setInterval(() => { if (dialog.open && online()) run("ask_isles"); }, 4000);

export function open(which = tab) {
  if (dialog.open) return;
  if (!dialog.firstChild) {
    fill(dialog, "Isles",
      el("div.voyage", {}, voyage.sky, el("div.ticket", {}, voyage.words, el("div.row", {}, voyage.go, voyage.more))),
      el("div.leaf", {}, nav, panel));
  }
  guests.clear();
  $(".guests", pupsTab).replaceChildren();
  shownHosts = "";
  showTab(which);
  paintVoyage();
  // It would hang right over the way to go on.
  sign?.remove();
  dialog.showModal();
  dialog.focus({ preventScroll: true });
  if (online()) run("ask_isles");
}

export const openKeys = () => open(1);

// --- being invited ------------------------------------------------------------------------------

/** Who is waiting for an answer: { who, name, card, note, timer }. */
const invitations = [];
/** Until when nobody hears from a pup whose invitation was turned down. */
const declined = new Map();
const LEAVE_ALONE = 10 * 60_000;

export function onInvited({ who, name, title: label }) {
  // Whoever wants to be left alone is not asked here either.
  if (game.isMuted(who) || saved.get("alone", false) || here.owner === who) return;
  if (performance.now() < declined.get(who)) return;
  const again = drop(who);
  const words = `${name} invites you to ${label && label !== plain(name) ? `"${label}"` : "their isle"}.`;
  const go = () => answer(who, true);
  const card = el("div.ask.invited", { role: "alertdialog", "aria-label": words }, portrait(who, small.matches ? 17 : 24),
    el("div", {}, el("p", {}, words), el("div.row", {},
      el("button.main", { type: "button", onclick: () => { once(); go(); } }, "Go there", el("kbd", {}, "Y")),
      el("button", { type: "button", onclick: () => { once(); answer(who, false); } }, "Not now", el("kbd", {}, "N")))));
  const note = document.querySelector("dialog:modal") ? offer(words, "Go there", go, 0) : null;
  invitations.push({ who, name, card, note, timer: setTimeout(() => drop(who), PATIENCE) });
  cards.append(card);
  if (!again) sound.play("invited");
}

/** Takes a card away. Returns whether there was one. */
function drop(who) {
  const n = invitations.findIndex((it) => it.who === who);
  if (n < 0) return false;
  const [{ card, note, timer }] = invitations.splice(n, 1);
  clearTimeout(timer);
  card.remove();
  if (note) lower(note);
  return true;
}

function answer(who, yes) {
  drop(who);
  if (!yes) return void declined.set(who, performance.now() + LEAVE_ALONE);
  game.closeWindows();
  game.leave(() => run("travel", who));
}

document.addEventListener("close", () => {
  if (document.querySelector("dialog:modal")) return;
  for (const it of invitations) if (it.note) it.note = void lower(it.note);
}, { capture: true });

export const waiting = () => invitations[0]?.name ?? "";

/** Answers the first invitation. Returns whether there was one. */
export function reply(yes) {
  const first = invitations[0];
  if (first) answer(first.who, yes);
  return !!first;
}

export function forgetInvitations() {
  for (const { who } of [...invitations]) drop(who);
}

/** What the menu over a pup offers besides hugs and kisses. */
export function menuFor(who, name, hide) {
  if (here.mine) return el("button.wide", { type: "button", onclick: () => { hide(); openKeys(); } }, icon("key"), `A key for ${name}`);
  return el("button.wide", {
    type: "button", disabled: isInvited(who), onclick: () => { hide(); invite(who); },
  }, icon("letter"), isInvited(who) ? "Invited" : "Invite to my isle");
}

// --- the link ---------------------------------------------------------------------------------------

/** The code of the invitation that brought the player here, until it was used. */
let code = new URLSearchParams(location.search).get("isle")?.trim().slice(0, 64) ?? "";
export const cameByLink = () => code !== "";

export function followLink() {
  if (!code) return;
  run("follow_link", put(code));
  code = "";
  // A reload must not travel again.
  history.replaceState(null, "", location.pathname + location.hash);
}
