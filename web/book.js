// The fish book: ten chapters of a hundred fish, with what the player caught.

import { catalog, fishPicture, pup } from "./wasm.js";
import { $, RARITY, el, fill, icon, length, number, refill, stars } from "./dom.js";
import * as sound from "./sound.js";

const dialog = $("#book");
const TIMES = [["dawn", "At dawn"], ["day", "By day"], ["dusk", "At dusk"], ["night", "At night"]];
const ZONES = ["by the shore", "among the reeds", "in deep water"];
const SHOW = ["All", "Missing", "Biting now"];
const CHAPTER = 100;
const PAGE = 20;
const CHAPTERS = catalog.chapters.map(([title, home, verse, mascot], n) => ({ title, home, verse, mascot, first: n * CHAPTER }));
/** The words a fish can be found by, besides its name. */
const TAGS = catalog.fish.map((fish, id) => [
  RARITY[fish.rarity], ...["dawn", "day", "dusk", "night"].filter((_, n) => fish.times & (1 << n)),
  ...["shore", "reeds", "deep"].filter((_, n) => fish.zones & (1 << n)), ["", "clear", "rain"][fish.weather],
  CHAPTERS[Math.floor(id / CHAPTER)].title,
].join(" ").toLowerCase());

/** species: { count, best, shinies } */
const log = new Map();
/** The open chapter, or null for the list of all. */
let chapter = null;
let show = "All";
let query = "";
/** The fish on the right page, or null for the sheet of the chapter. */
let chosen = null;
let page = 0;
/** Fish that were caught for the first time since the book was last open. */
const fresh = new Set();

/** Set by main.js: { raining(), onNews(whether there are new fish) }. */
let game;
export function connect(it) { game = it; }

const own = (n) => {
  let have = 0;
  for (let id = n * CHAPTER; id < (n + 1) * CHAPTER; id++) have += log.has(id);
  return have;
};
export const caught = () => log.size;
/** The species that can be shown on an isle, the rarest first. */
export const mine = () => [...log.keys()].sort((a, b) => catalog.fish[b].rarity - catalog.fish[a].rarity || a - b);
export const chapterOf = (species) => {
  const n = Math.floor(species / CHAPTER);
  return { title: CHAPTERS[n].title, have: own(n), line: CHAPTERS[n].verse[own(n) / 25 - 1] };
};

export function record([species, count, best, shinies], first) {
  log.set(species, { count, best, shinies });
  if (first) fresh.add(species);
  if (dialog.open) render();
  else if (first) game.onNews(true);
}

export function setLog(entries) {
  log.clear();
  for (const [species, count, best, shinies] of entries) log.set(species, { count, best, shinies });
  if (dialog.open) render();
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

/** Which part of the day it is, as in `time_mask` of rules.rs. */
const now = () => {
  const hour = Math.floor(pup.minute() / 60);
  return hour < 5 ? 8 : hour < 8 ? 1 : hour < 17 ? 2 : hour < 20 ? 4 : 8;
};

/** The length of every word of a name that is not known yet. */
const riddle = (name) => name.replace(/[^ ]/g, "·");

function found() {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const [time, wet] = [now(), game.raining()];
  return catalog.fish.map((_, id) => id).filter((id) => {
    const fish = catalog.fish[id];
    if (!words.length && Math.floor(id / CHAPTER) !== chapter) return false;
    if (show !== "All" && log.has(id)) return false;
    if (show === "Biting now" && !(fish.times & time && fish.weather !== (wet ? 1 : 2))) return false;
    const name = log.has(id) ? fish.name.toLowerCase() : "";
    return words.every((w) => name.includes(w) || TAGS[id].includes(w));
  });
}

/** A line of a hundred with a mark at every quarter. */
const bar = (have, of = CHAPTER) => el("div.progress", { role: "img", "aria-label": `${have} of ${of}` },
  el("i", { style: `width:${have / of * 100}%` }), [25, 50, 75, 100].map((q) => el("b", { className: have >= of * q / 100 ? "on" : "", style: `left:${q}%` })));

const picture = (id) => {
  const canvas = fishPicture(id);
  if (!log.has(id)) canvas.classList.add("shadow");
  return canvas;
};

function go(to) {
  [chapter, chosen, page, query] = [to, null, 0, ""];
  sound.play("page");
  render(true);
}

/** Leads back to where the open page was reached from. Wide screens have flags
 *  for this. */
const back = (title, onclick) => el("button.tool.back", { type: "button", title, onclick }, icon("left"));

function contents() {
  return el("section.page", {},
    el("header", {}, el("strong", {}, "The fish book"), el("span.quiet", {}, `${number(log.size)} of ${number(catalog.fish.length)}`)),
    el("div.contents", {}, CHAPTERS.map((c, n) => el("button.entry", { type: "button", onclick: () => go(n) },
      picture(c.mascot), el("span", {}, c.title), bar(own(n)), el("small", {}, own(n) === CHAPTER ? icon("sparkle") : own(n))))));
}

/** What the right page shows while no fish is chosen. */
function sheet() {
  if (chapter === null || query) {
    return el("section.page", {}, el("header", {}, el("strong", {}, "So far")),
      el("div.tally", {}, RARITY.map((name, r) => {
        const all = catalog.fish.filter((f) => f.rarity === r).length;
        const have = [...log.keys()].filter((id) => catalog.fish[id].rarity === r).length;
        return el("div", {}, stars(r), bar(have, all), el("small", {}, `${have}/${all}`));
      })));
  }
  const c = CHAPTERS[chapter];
  const have = own(chapter);
  return el("section.page", {},
    el("header", {}, el("strong", {}, `Chapter ${chapter + 1}`), el("span.quiet", {}, have === CHAPTER ? "Complete!" : `${CHAPTER - have} to go`)),
    el("div.water", {}, picture(c.mascot)),
    bar(have),
    el("p", {}, c.home),
    el("div.verse", {}, c.verse.map((line, n) => el("p", { className: have >= (n + 1) * 25 ? "" : "hidden" }, have >= (n + 1) * 25 ? line : `${"·".repeat(18)} at ${(n + 1) * 25}`))));
}

function details() {
  const fish = catalog.fish[chosen];
  const mine = log.get(chosen);
  const fact = (what, value) => el("div", {}, el("dt", {}, what), el("dd", {}, value));
  return el("section.page.chosen", {},
    el("header", {}, back("Back to the fish", () => choose(null)), el("strong", {}, mine ? fish.name : riddle(fish.name)), stars(fish.rarity)),
    el(`div.water${mine ? "" : ".unknown"}`, {}, fishPicture(chosen)),
    el("div.row", {}, when(fish), el("p", { style: "flex:1" }, where(fish))),
    el("dl.facts", {},
      fact("Caught", mine ? number(mine.count) : "0"),
      fact("Biggest", mine ? length(mine.best) : "?"),
      fact("Shiny", mine ? number(mine.shinies) : "0")),
    el("p.quiet", {}, mine ? `Grows from ${length(fish.min)} to ${length(fish.max)}. ` : "Not caught yet. ", CHAPTERS[Math.floor(chosen / CHAPTER)].home));
}

function choose(id) {
  chosen = id;
  render();
}

const listing = () => chapter !== null || query !== "";
const pagesOf = (all) => Math.max(1, Math.ceil(all.length / PAGE));

function turnTo(want) {
  if (!listing()) return;
  const next = Math.min(pagesOf(found()) - 1, Math.max(0, want));
  if (next === page) return;
  page = next;
  sound.play("page");
  render(true);
}

function fishes(flipped) {
  const all = found();
  const pages = pagesOf(all);
  page = Math.min(page, pages - 1);
  const cards = all.slice(page * PAGE, page * PAGE + PAGE).map((id) => el(`button.slot.fish${log.has(id) ? "" : ".unknown"}`, {
    type: "button", "aria-pressed": id === chosen, "data-key": `fish ${id}`, title: log.has(id) ? catalog.fish[id].name : "Not caught yet",
    onclick: () => choose(id === chosen ? null : id),
  }, fishPicture(id), fresh.has(id) && el("em", {}, "New")));
  const arrow = (name, title, by) => el("button.tool", {
    type: "button", title, disabled: page + by < 0 || page + by >= pages, onclick: () => turnTo(page + by),
  }, icon(name));
  return el("section.page", {},
    el("header", {}, back("All chapters", () => go(null)), el("strong", {}, query ? "Found" : CHAPTERS[chapter].title), el("span.quiet", {}, query ? `${all.length} fish` : `${own(chapter)} of ${CHAPTER}`)),
    el("div.show", {}, SHOW.map((label) => el("button.chip2", {
      type: "button", "aria-pressed": label === show, onclick: () => { show = label; page = 0; render(true); },
    }, label))),
    el(`div.fishes${flipped ? ".flipped" : ""}`, {}, cards.length ? cards : el("p.quiet", {}, show === "All" ? "No fish like that." : "Nothing here is missing.")),
    el("div.pager", {}, arrow("left", "Back", -1), el("span.quiet", {}, `Page ${page + 1} of ${pages}`), arrow("right", "Next page", 1)));
}

/** The search field stays the same, or keyboards that put words together from
 *  several presses would lose their place in it. */
const search = el("input", {
  type: "search", placeholder: "Name, night, rain, rare", maxLength: 30, "aria-label": "Find fish",
  oninput: () => {
    query = search.value.trim();
    [chosen, page] = [null, 0];
    render();
  },
});
const find = el("label.find", {}, icon("search"), search);
const flags = el("nav.flags");

function render(flipped = false) {
  if (search.value.trim() !== query) search.value = query;
  const spread = el(`div.spread${chosen === null ? "" : ".reading"}`, {}, listing() ? fishes(flipped) : contents(), chosen === null ? sheet() : details());
  if (find.isConnected) refill($(".inside", dialog), spread);
  else {
    fill(dialog, "", spread);
    dialog.append(flags, find);
  }
  const flag = (n, title, face) => el("button", {
    type: "button", title, "aria-label": title, "aria-pressed": !query && chapter === n, style: `--flag:var(--flag${n === null ? 2 : [4, 1, 7, 6, 5][n % 5]})`, onclick: () => go(n),
  }, face);
  refill(flags, flag(null, "All chapters", icon("book")), CHAPTERS.map((c, n) => flag(n, c.title, picture(c.mascot))));
}

/** How far the wheel was turned since the last page. */
let wheel = 0;
let turned = 0;
dialog.addEventListener("wheel", (e) => {
  // Pages that do not fit are scrolled, not turned.
  if ([...dialog.querySelectorAll(".inside, .page")].some((it) => it.scrollHeight > it.clientHeight + 2)) return;
  if (e.timeStamp - turned < 250) return;
  wheel = Math.sign(wheel) === Math.sign(e.deltaY) ? wheel + e.deltaY : e.deltaY;
  if (Math.abs(wheel) < 60) return;
  turnTo(page + Math.sign(wheel));
  [wheel, turned] = [0, e.timeStamp];
}, { passive: true });

addEventListener("keydown", (e) => {
  if (!dialog.open || e.target.matches("input")) return;
  const to = { ArrowLeft: page - 1, PageUp: page - 1, ArrowRight: page + 1, PageDown: page + 1, Home: 0, End: Infinity }[e.key];
  if (to === undefined) return;
  turnTo(to);
  e.preventDefault();
});

dialog.addEventListener("close", () => {
  fresh.clear();
  game.onNews(false);
});

export function open() {
  // The newest catch is what one wants to see.
  if (fresh.size) {
    const id = [...fresh].at(-1);
    [chapter, query, show, chosen] = [Math.floor(id / CHAPTER), "", "All", id];
    page = Math.floor(id % CHAPTER / PAGE);
  }
  render();
  dialog.showModal();
}
