// The fish book: every fish of the lake, with what the player caught.

import { catalog, fishPicture } from "./wasm.js";
import { $, RARITY, el, fill, icon, length, number, stars } from "./dom.js";
import * as sound from "./sound.js";

const dialog = $("#book");
const TIMES = [["dawn", "At dawn"], ["day", "By day"], ["dusk", "At dusk"], ["night", "At night"]];
const ZONES = ["by the shore", "among the reeds", "in deep water"];
const FILTERS = ["All", "Caught", "Missing", ...RARITY];

/** species: { count, best, shinies } */
const log = new Map();
let filter = "All";
let chosen = 0;
let page = 0;
const PAGE = 20;

export function record([species, count, best, shinies]) {
  log.set(species, { count, best, shinies });
  if (dialog.open) render();
}

export function setLog(entries) {
  log.clear();
  for (const e of entries) record(e);
}

const names = (mask, words) => {
  const list = words.filter((_, n) => mask & (1 << n));
  return list.length > 1 ? `${list.slice(0, -1).join(", ")} or ${list.at(-1)}` : list[0];
};

function where(fish) {
  const place = fish.zones === 7 ? "anywhere" : names(fish.zones, ZONES);
  return `Bites ${place}${["", ", but never in the rain", ", and only in the rain"][fish.weather]}.`;
}

/** The parts of the day as pictures; faded when the fish sleeps. */
const when = (fish) => el("div.when", {}, TIMES.map(([picture, name], n) => {
  const node = icon(picture);
  const awake = fish.times & (1 << n);
  node.title = awake ? name : `Not ${name.toLowerCase()}`;
  node.classList.toggle("off", !awake);
  return node;
}));

function shown(fish, id) {
  if (filter === "All") return true;
  if (filter === "Caught") return log.has(id);
  if (filter === "Missing") return !log.has(id);
  return RARITY[fish.rarity] === filter;
}

function details() {
  const fish = catalog.fish[chosen];
  const mine = log.get(chosen);
  const fact = (what, value) => el("div", {}, el("dt", {}, what), el("dd", {}, value));
  return el("section.page", {},
    el("header", {}, el("strong", {}, mine ? fish.name : "Not caught yet"), stars(fish.rarity)),
    el(`div.water${mine ? "" : ".unknown"}`, {}, fishPicture(chosen)),
    el("div.row", {}, when(fish), el("p", { style: "flex:1" }, where(fish))),
    el("dl.facts", {},
      fact("Caught", mine ? number(mine.count) : "0"),
      fact("Biggest", mine ? length(mine.best) : "?"),
      fact("Shiny", mine ? number(mine.shinies) : "0")),
    mine && el("p.quiet", {}, `Grows from ${length(fish.min)} to ${length(fish.max)}.`));
}

/** The fish the open tab shows, and the page they are on. */
const found = () => catalog.fish.map((fish, id) => [fish, id]).filter(([fish, id]) => shown(fish, id));
const pages = () => Math.max(1, Math.ceil(found().length / PAGE));

function turn(by) {
  const next = Math.min(pages() - 1, Math.max(0, page + by));
  if (next === page) return;
  page = next;
  sound.play("page");
  render(true);
}

function render(flipped = false) {
  page = Math.min(page, pages() - 1);
  const cards = found().slice(page * PAGE, page * PAGE + PAGE).map(([fish, id]) => el(`button.slot.fish${log.has(id) ? "" : ".unknown"}`, {
    type: "button", "aria-pressed": id === chosen,
    onclick: () => { chosen = id; render(); $(`[data-id="${id}"]`, dialog).focus(); },
    "data-id": id, title: log.has(id) ? fish.name : "Not caught yet",
  }, fishPicture(id)));
  const arrow = (name, title, by) => el("button.tool", {
    type: "button", title, disabled: page + by < 0 || page + by >= pages(), onclick: () => turn(by),
  }, icon(name));
  fill(dialog, "", el("div.spread", {},
    el("section.page", {},
      el("header", {}, el("strong", {}, "The lake"), el("span.quiet", {}, `${log.size} of ${catalog.fish.length} caught`)),
      el(`div.fishes${flipped ? ".flipped" : ""}`, {}, cards.length ? cards : el("p.quiet", {}, "Nothing here yet.")),
      el("div.pager", {}, arrow("left", "Back", -1), el("span.quiet", {}, `Page ${page + 1} of ${pages()}`), arrow("right", "Next page", 1))),
    details()));
  dialog.append(el("nav.flags", {}, FILTERS.map((label, n) => el("button", {
    type: "button", "aria-pressed": label === filter, style: `--flag:var(--flag${n})`,
    onclick: () => { filter = label; page = 0; sound.play("page"); render(true); },
  }, label))));
}

dialog.addEventListener("wheel", (e) => Math.abs(e.deltaY) > 20 && turn(Math.sign(e.deltaY)), { passive: true });
dialog.addEventListener("keydown", (e) => {
  const by = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
  if (by) turn(by);
});

export function open() {
  // Rather a fish that was caught than a shadow.
  if (!log.has(chosen) && log.size) chosen = Math.min(...log.keys());
  render();
  dialog.showModal();
}
