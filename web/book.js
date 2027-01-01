// The fish book: ten chapters of a hundred fish, with what the player caught.

import { catalog, fishPicture, pup } from "./wasm.js";
import { $, RARITY, el, fill, icon, length, number, rarityName, refill } from "./dom.js";
import * as profile from "./profile.js";
import * as sound from "./sound.js";

const dialog = $("#book");
const TIMES = [["dawn", "At dawn"], ["day", "By day"], ["dusk", "At dusk"], ["night", "At night"]];
const ZONES = ["by the shore", "among the reeds", "in deep water"];
const SHOW = ["All", "Missing", "Biting now"];
const NOTHING = { All: "No fish like that.", Missing: "Nothing here is missing.", "Biting now": "Nothing new bites right now." };
const CHAPTER = 100;
/** How many fish are on a page. The smallest phones have room for two in a row. */
const small = matchMedia("(max-width: 359px)");
const perPage = () => (small.matches ? 8 : 12);
const CHAPTERS = catalog.chapters.map(([title, home, verse, mascot], n) => ({ title, home, verse, mascot, first: n * CHAPTER }));
const LEVELS = RARITY.map((name) => name.toLowerCase());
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
/** The fish on the left page, or null for the sheet of the chapter. */
let chosen = null;
let page = 0;
/** Whether the search field is open. */
let finding = false;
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

/** The fish beside this one in its chapter, in the order of the book. */
export const around = (species, far) => {
  const first = Math.floor(species / CHAPTER) * CHAPTER;
  const from = Math.max(first, Math.min(first + CHAPTER - 2 * far - 1, species - far));
  return Array.from({ length: 2 * far + 1 }, (_, n) => ({ id: from + n, have: log.has(from + n) }));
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
  return `Bites ${place}${["", ", never in the rain", ", only in the rain"][fish.weather]}.`;
}

/** The parts of the day as pictures; faded when the fish sleeps. */
const when = (fish) => el("div.when", {}, TIMES.map(([picture, name], n) => {
  const node = icon(picture);
  const awake = fish.times & (1 << n);
  node.title = awake ? name : `Not ${name.toLowerCase()}`;
  node.classList.toggle("off", !awake);
  return node;
}));

/** The parts of the day whose fish bite now, as in `awake` of rules.rs. */
const now = () => pup.hours();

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
    // Or "common" would find the uncommon ones too.
    return words.every((w) => name.includes(w) || (LEVELS.includes(w) ? LEVELS[fish.rarity] === w : TAGS[id].includes(w)));
  });
}

/** What is still missing in the water around the float and bites there now, the
 *  rarest last: { chapter, title, missing }. Null without a line in the water. */
export function goal() {
  const at = pup.waters();
  if (at < 0) return null;
  const [n, zone] = [at & 255, at >> 8];
  const [time, wet] = [now(), game.raining()];
  const missing = catalog.fish.slice(n * CHAPTER, (n + 1) * CHAPTER).map((fish, row) => ({ fish, id: n * CHAPTER + row }))
    .filter(({ fish, id }) => !log.has(id) && fish.zones & zone && fish.times & time && fish.weather !== (wet ? 1 : 2));
  return { chapter: n, title: CHAPTERS[n].title, missing: missing.map(({ id }) => id).sort((a, b) => catalog.fish[a].rarity - catalog.fish[b].rarity) };
}

/** Opens the book at a fish. */
export function openFish(species) {
  [chapter, query, show, chosen, finding] = [Math.floor(species / CHAPTER), "", "All", species, false];
  page = Math.floor(species % CHAPTER / perPage());
  render();
  dialog.showModal();
}

/** Opens the book where a fish is that can be caught right now. */
export function openAt(n, species) {
  fresh.clear();
  game.onNews(false);
  [chapter, query, show, chosen, page, finding] = [n, "", "Biting now", species, 0, false];
  page = Math.floor(Math.max(0, found().indexOf(species)) / perPage());
  render();
  dialog.showModal();
}

// --- pictures of fish ------------------------------------------------------------

const VIOLET = "#8D7186";

/** A canvas of this size, painted by `paint`. */
function drawn(width, height, paint) {
  const canvas = el("canvas", { width, height });
  paint(canvas.getContext("2d"));
  return canvas;
}

/** A fish that was not caught yet is only a soft shape in one colour. */
const shape = (fish, color) => drawn(fish.width, fish.height, (c) => {
  c.drawImage(fish, 0, 0);
  c.globalCompositeOperation = "source-in";
  c.fillStyle = color;
  c.fillRect(0, 0, fish.width, fish.height);
});

const picture = (id) => (log.has(id) ? fishPicture(id) : shape(fishPicture(id), VIOLET));

/** The same picture three times as large. Slanted edges get steps of their own
 *  (the rules are known as Scale3x), so that its pixels stay those of the book. */
function enlarged(from) {
  const [w, h] = [from.width, from.height];
  const old = new Uint32Array(from.getContext("2d").getImageData(0, 0, w, h).data.buffer);
  // Shades that are close to each other count as one, or no edge is ever smooth.
  const close = (p, q) => p === q || (p >>> 24 === q >>> 24 && Math.abs((p & 255) - (q & 255)) + Math.abs((p >> 8 & 255) - (q >> 8 & 255)) + Math.abs((p >> 16 & 255) - (q >> 16 & 255)) < 72);
  const at = (x, y) => old[Math.max(0, Math.min(h - 1, y)) * w + Math.max(0, Math.min(w - 1, x))];
  const data = new ImageData(w * 3, h * 3);
  const to = new Uint32Array(data.data.buffer);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
    const [a, b, c, d, e, f, g, i, k] = [-1, 0, 1].flatMap((v) => [-1, 0, 1].map((u) => at(x + u, y + v)));
    const nine = Array(9).fill(e);
    if (!close(b, i) && !close(d, f)) {
      const [db, bf, di, fi] = [close(d, b), close(b, f), close(d, i), close(i, f)];
      if (db) nine[0] = d;
      if ((db && !close(e, c)) || (bf && !close(e, a))) nine[1] = b;
      if (bf) nine[2] = f;
      if ((db && !close(e, g)) || (di && !close(e, a))) nine[3] = d;
      if ((bf && !close(e, k)) || (fi && !close(e, c))) nine[5] = f;
      if (di) nine[6] = d;
      if ((di && !close(e, k)) || (fi && !close(e, g))) nine[7] = i;
      if (fi) nine[8] = f;
    }
    nine.forEach((color, n) => { to[(y * 3 + Math.floor(n / 3)) * w * 3 + x * 3 + n % 3] = color; });
  }
  return drawn(w * 3, h * 3, (c) => c.putImageData(data, 0, 0));
}

/** The fish of a chapter, small enough for a ribbon: at most 20 by 12 pixels
 *  with a dark line around it. */
function tiny(id) {
  const fish = fishPicture(id);
  const { data, width } = fish.getContext("2d").getImageData(0, 0, fish.width, fish.height);
  const solid = [...data.keys()].filter((n) => n % 4 === 3 && data[n] > 99).map((n) => [(n >> 2) % width, Math.floor((n >> 2) / width), n - 3]);
  const [xs, ys] = [0, 1].map((n) => solid.map((it) => it[n]));
  const [left, right, top, end] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const by = Math.max((right - left + 1) / 18, (end - top + 1) / 11);
  const cells = new Map();
  for (const [x, y, n] of solid) {
    const key = `${Math.floor((x - left) / by)} ${Math.floor((y - top) / by)}`;
    cells.set(key, [...(cells.get(key) ?? []), n]);
  }
  const [w, h] = [Math.ceil((right - left + 1) / by) + 2, Math.ceil((end - top + 1) / by) + 2];
  return drawn(w, h, (c) => {
    const spots = [...cells].filter(([, all]) => all.length >= by * by * 0.45).map(([key, all]) => [key.split(" ").map(Number), all]);
    c.fillStyle = "#3A2342";
    for (const [[x, y]] of spots) { c.fillRect(x, y + 1, 3, 1); c.fillRect(x + 1, y, 1, 3); }
    if (!log.has(id)) return;
    for (const [[x, y], all] of spots) {
      // The brightest pixel of every cell, or the outline would darken it.
      const light = (n) => data[n] * 2 + data[n + 1] * 3 + data[n + 2];
      const n = all.reduce((best, it) => (light(it) > light(best) ? it : best));
      c.fillStyle = `rgb(${data[n]} ${data[n + 1]} ${data[n + 2]})`;
      c.fillRect(x + 1, y + 1, 1, 1);
    }
  });
}

/** A fish in its spot of water. Low screens show the smaller of the two. */
const pool = (id) => {
  const fish = picture(id);
  return el(`div.pool${log.has(id) ? "" : ".unknown"}`, {}, enlarged(fish), fish);
};

function go(to) {
  [chapter, chosen, page, query, finding] = [to, null, 0, "", false];
  sound.play("page");
  render(true);
}

/** All fish of a rarity, wherever they live. */
function look(rarity) {
  [chapter, chosen, page, query, show] = [null, null, 0, rarity, "All"];
  sound.play("page");
  render(true);
}

/** Leads back to where the open page was reached from. Large screens show both
 *  pages and have ribbons for this. */
const back = (title, onclick) => el("button.bare.back", { type: "button", title, onclick }, icon("left"));

/** How rare it is, in words. */
const odds = (rarity) => catalog.odds[rarity][0] < 2 ? "Most catches" : `1 in ${number(catalog.odds[rarity][0])}`;
/** The least that a fish of a rarity pays. */
const worth = (rarity) => catalog.fish.find((fish) => fish.rarity === rarity).worth;

/** How much of something there is. Where that does not fit, the number alone. */
const part = (n, of) => [`${number(n)} `, el("span.of", {}, `of ${number(of)}`)];
/** A line of the contents: what it is, dots, and how much of it there is. */
const line = (what, n, of) => [el("span", {}, what), el("i.dots"), el("small", {}, n === of ? icon("sparkle") : `${number(n)} of ${number(of)}`)];

function contents() {
  return el("section.page.right", {},
    el("header", {}, el("span", {}, "Fish book"), el("span.quiet", {}, part(log.size, catalog.fish.length))),
    el("div.contents", {}, CHAPTERS.map((c, n) => el("button.bare.entry", { type: "button", onclick: () => go(n) }, line(c.title, own(n), CHAPTER)))));
}

/** What the left page shows while no fish is chosen. */
function sheet() {
  if (chapter === null || query) {
    return el("section.page.left", {}, el("h2.called", {}, "So far"),
      el("div.tally", {}, RARITY.map((name, r) => {
        const all = catalog.fish.filter((f) => f.rarity === r).length;
        const have = [...log.keys()].filter((id) => catalog.fish[id].rarity === r).length;
        return el("button.bare.entry", { type: "button", title: `Show the ${name.toLowerCase()} fish`, "data-key": name, onclick: () => look(name) },
          line(rarityName(r), have, all), el("span.quiet", {}, `${odds(r)}, from ${number(worth(r))} coins`));
      })),
      el("p.quiet", {}, `Hit the gold for rarer fish. After a perfect reel, 1 in ${number(catalog.odds[4][1])} is legendary. Far out on the harbour lake, rare fish bite three times as often.`));
  }
  const c = CHAPTERS[chapter];
  const have = own(chapter);
  return el(`section.page.left.about${have < 75 ? "" : ".told"}`, {},
    pool(c.mascot),
    el("h2.called", {}, c.title),
    el("p.quiet", {}, c.home),
    el("div.verse", {}, c.verse.map((text, n) => el("p", { className: have >= (n + 1) * 25 ? "" : "hidden" }, have >= (n + 1) * 25 ? text : `${"·".repeat(12)} at ${(n + 1) * 25}`))));
}

/** A size that is never torn apart at the end of a line. */
const size = (mm) => length(mm).replace(" ", "\u00a0");
/** From the smallest to the largest: "6.0 to 22.0 cm". */
const sizes = ({ min, max }) => {
  const [from, to] = [size(min), size(max)];
  return `${from.slice(-2) === to.slice(-2) ? from.split("\u00a0")[0] : from} to ${to}`;
};

function details() {
  const fish = catalog.fish[chosen];
  const mine = log.get(chosen);
  return el("section.page.left.chosen", {},
    back("Back to the fish", () => choose(null)),
    pool(chosen),
    el("h2.called", {}, mine ? fish.name : riddle(fish.name)),
    el("p.quiet", {}, where(fish)),
    el("div.level", {}, rarityName(fish.rarity), el("span.stars", { role: "img", "aria-label": `${fish.rarity + 1} of 5`, title: odds(fish.rarity) }, Array.from({ length: fish.rarity + 1 }, () => icon("sparkle")))),
    el("p.facts", {}, mine ? `${number(mine.count)} caught, biggest ${size(mine.best)}, ${mine.shinies ? number(mine.shinies) : "none"} shiny` : "Not caught yet"),
    el("p.facts", {}, mine ? `${sizes(fish)}, from ${number(fish.worth)} coins` : `The first one pays ${number(fish.worth * 3)} coins`),
    el("footer", {}, when(fish), mine && el("button.bare.word", {
      type: "button", "aria-pressed": profile.isShown(chosen), "data-key": "show", onclick: () => profile.show(chosen),
      disabled: profile.isLast(chosen), title: "Whoever clicks your pup sees three of your fish",
    }, profile.isShown(chosen) ? "Shown to others" : "Show to others")));
}

profile.watch(() => dialog.open && render());

function choose(id) {
  chosen = id;
  render();
}

const listing = () => chapter !== null || query !== "";
const pagesOf = (all) => Math.max(1, Math.ceil(all.length / perPage()));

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
  const cards = all.slice(page * perPage(), (page + 1) * perPage()).map((id) => el(`button.bare.fish.r${catalog.fish[id].rarity}`, {
    type: "button", "aria-pressed": id === chosen, "data-key": `fish ${id}`, title: log.has(id) ? catalog.fish[id].name : "Not caught yet",
    onclick: () => choose(id === chosen ? null : id),
  }, picture(id), fresh.has(id) && el("em", {}, "New")));
  const arrow = (name, title, by) => el("button.bare", {
    type: "button", title, disabled: page + by < 0 || page + by >= pages, onclick: () => turnTo(page + by),
  }, icon(name));
  return el("section.page.right", {},
    el("header", {}, back("All chapters", () => go(null)), !query && el("span", {}, CHAPTERS[chapter].title), el("span.quiet", {}, query ? `${number(all.length)} fish` : own(chapter) === CHAPTER ? icon("sparkle") : part(own(chapter), CHAPTER))),
    el(`div.shoal${flipped ? ".flipped" : ""}`, {}, cards.length ? cards : el("p.quiet", {}, NOTHING[show])),
    el("footer", {},
      el("div.show", {}, SHOW.map((label) => el("button.bare.word", {
        type: "button", "aria-pressed": label === show, onclick: () => { show = label; page = 0; render(true); },
      }, label))),
      el("div.pager", {}, arrow("left", "Back", -1), el("span.quiet", { "aria-label": `Page ${page + 1} of ${pages}` }, `${page + 1} of ${pages}`), arrow("right", "Next page", 1))));
}

/** The search field stays the same, or keyboards that put words together from
 *  several presses would lose their place in it. */
const search = el("input", {
  type: "search", placeholder: "Name, night, rain", maxLength: 30, "aria-label": "Find fish",
  oninput: () => {
    query = search.value.trim();
    [chosen, page] = [null, 0];
    render();
  },
  onkeydown: (e) => {
    if (e.key !== "Escape" || e.isComposing) return;
    // The first press only puts the field away, the next one closes the book.
    e.preventDefault();
    e.stopPropagation();
    seek(false);
  },
  // Nothing is drawn anew here, or the press that took the keyboard away would
  // miss its button.
  onblur: () => {
    if (!query) finding = false;
    find.classList.toggle("on", finding || query !== "");
  },
});
const glass = el("button.bare", { type: "button", title: "Find fish", onpointerdown: (e) => e.preventDefault(), onclick: () => seek(!finding && !query) }, icon("search"));
const find = el("div.find", {}, search, glass);
const flags = el("nav.flags", { "aria-label": "Chapters" });

/** Opens or puts away the search field. */
function seek(on) {
  const searched = query !== "";
  [finding, query] = [on, ""];
  if (searched) {
    // A fish that was found is shown in its own chapter.
    if (chosen !== null) chapter = Math.floor(chosen / CHAPTER);
    page = chosen === null ? 0 : Math.floor(Math.max(0, found().indexOf(chosen)) / perPage());
  }
  render();
  (on ? search : glass).focus();
}

function render(flipped = false) {
  if (search.value.trim() !== query) search.value = query;
  // Small screens show only one of the two pages.
  dialog.classList.toggle("reading", chosen !== null);
  find.classList.toggle("on", finding || query !== "");
  glass.setAttribute("aria-expanded", finding || query !== "");
  const spread = el("div.spread", {}, chosen === null ? sheet() : details(), listing() ? fishes(flipped) : contents());
  if (find.isConnected) refill($(".inside", dialog), spread);
  else {
    fill(dialog, "", spread);
    dialog.append(find, flags);
  }
  const at = chapter ?? 0;
  const flag = (n, title, face) => el(`button.bare${n === null || Math.abs(n - at) < 2 ? "" : ".far"}`, {
    type: "button", title, "aria-label": title, "aria-pressed": !query && chapter === n, onclick: () => go(n),
  }, face);
  refill(flags, flag(null, "All chapters", icon("book", "big")), CHAPTERS.map((c, n) => {
    const fish = tiny(c.mascot);
    fish.classList.toggle("dark", !log.has(c.mascot));
    fish.style.cssText = `width:${fish.width * 2}px;height:${fish.height * 2}px`;
    return flag(n, c.title, fish);
  }));
}

// A phone that is turned keeps its place in the book.
small.addEventListener("change", () => {
  page = Math.floor(page * (small.matches ? 12 : 8) / perPage());
  if (dialog.open) render();
});

/** How far the wheel was turned since the last page. */
let wheel = 0;
let turned = 0;
dialog.addEventListener("wheel", (e) => {
  // Pages that do not fit are scrolled, not turned.
  if ([...dialog.querySelectorAll(".page")].some((it) => it.scrollHeight > it.clientHeight + 2)) return;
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
  finding = false;
  fresh.clear();
  game.onNews(false);
});

export function open() {
  // The newest catch is what one wants to see.
  if (fresh.size) {
    const id = [...fresh].at(-1);
    [chapter, query, show, chosen] = [Math.floor(id / CHAPTER), "", "All", id];
    page = Math.floor(id % CHAPTER / perPage());
  }
  render();
  dialog.showModal();
}
