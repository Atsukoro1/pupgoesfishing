// Building: the workbench at the lower edge of the screen, with everything that
// can be put on an isle, its tools and its keys. The shop for home and garden
// at the harbour shows the same drawers, without the tools.

import { catalog, fishPicture, picture, pup } from "./wasm.js";
import { $, el, goes, icon, number, saved, setIcon, toast } from "./dom.js";
import { online, pump } from "./net.js";
import { isle, sky } from "./isleart.js";
import * as book from "./book.js";
import * as sound from "./sound.js";
import * as plank from "./plank.js";
import * as strokes from "./strokes.js";
import { once } from "./toys.js";

const { groups, climates, itemSize, itemSlot, maxThings } = catalog.isle;
const ITEMS = catalog.isle.items
  .map(([name, price, group, looks, kind], row) => ({ row, name, price, group, looks, kind }));
const GROUP_ICONS = ["soil", "fence", "flower", "lamp", "house", "can", "crystal"];
const CLIMATE_ICONS = ["golden", "lilac", "frosty"];
/** The tools as the engine counts them. */
const [HAND, PUT, TAKE, DOOR] = [0, 1, 2, 3];
const NO_FISH = 65535;
const bench = $("#workbench");
const fullness = $("#fullness");
const touch = matchMedia("(pointer: coarse)");

/** Set by main.js: { world, spot(e), scale(), focus(), clear(), toEnd(), home(),
 *  left() }. `clear` puts away whatever would be in the way of building, `left`
 *  hears that the shop is closed. */
let game;

/** Whether the workbench is out, and whether the player may build here. */
let on = false;
let may = false;
/** Whether the drawers are those of the shop. */
let shop = false;
/** What was last looked at in the shop, for the way home: { row, look }. */
let carried = null;
/** Where the player builds: { owner, name, mine }. */
let place = { owner: 0, name: "", mine: false };
/** The rows of `ITEMS` that the player has bought. */
const bought = new Set();
/** What the owner of the isle has bought. Whoever builds there can use it. */
const stock = new Set();
let coins = 0;

let tool = HAND;
/** What is in the hand and what is picked on the isle: { row, look, flip, fish }. */
let held = null;
let picked = null;
/** Something on the counter that has to be bought first: { row, look }. */
let wanted = null;
/** The row that is being bought at the moment. */
let ordered = -1;
let brush = 1;
let climate = 0;
/** The look and the fish that were used last. */
const looks = new Map();
let fish = saved.get("tankfish", null);

function run(name, ...values) {
  pup[name](...values);
  pump();
}

export const isOn = () => on;
export const isShop = () => shop;

const isFree = ({ row, price }) => !price || (place.mine || shop ? bought : stock).has(row);
const write = (node, text) => { if (node.textContent !== text) node.textContent = text; };
const press = (node, yes) => node.setAttribute("aria-pressed", yes);

// --- pictures ----------------------------------------------------------------------

const pictures = new Map();
function pictureOf(row, look) {
  const key = `${row} ${look}`;
  if (!pictures.has(key)) pictures.set(key, picture(pup.draw_item(row, look), itemSize));
  return pictures.get(key);
}

/** What will be painted on a canvas once it comes into view. */
const waiting = new WeakMap();
const eye = new IntersectionObserver((list) => {
  for (const { isIntersecting, target } of list) {
    if (!isIntersecting) continue;
    eye.unobserve(target);
    target.getContext("2d").drawImage(waiting.get(target)(), 0, 0);
  }
}, { rootMargin: "80px" });

function later([width, height], paint) {
  const canvas = el("canvas", { width, height, "aria-hidden": "true" });
  waiting.set(canvas, paint);
  eye.observe(canvas);
  return canvas;
}

// --- rows that are longer than the bench ----------------------------------------------

/** The arrow keys walk along buttons that stand next to each other. */
function walk(e, buttons, then) {
  const at = buttons.indexOf(document.activeElement);
  const to = { ArrowLeft: at - 1, ArrowRight: at + 1, Home: 0, End: buttons.length - 1 }[e.key];
  if (at < 0 || to === undefined) return;
  e.preventDefault();
  if (!buttons[to]) return;
  for (const button of buttons) button.tabIndex = button === buttons[to] ? 0 : -1;
  buttons[to].focus();
  then?.(to);
}

/** A row that the wheel, the mouse or a finger moves along. Arrows show on
 *  which side it goes on. */
function rail(kind, label) {
  const row = el(`${kind}.along`, { role: "group", "aria-label": label });
  const box = el("div.rail", {}, row, goes(row));
  const showRest = () => {
    box.classList.toggle("before", row.scrollLeft > 4);
    box.classList.toggle("after", row.scrollLeft < row.scrollWidth - row.clientWidth - 4);
  };
  row.addEventListener("scroll", showRest, { passive: true });
  new ResizeObserver(showRest).observe(row);
  row.addEventListener("wheel", (e) => {
    if (Math.abs(e.deltaY) < Math.abs(e.deltaX)) return;
    e.preventDefault();
    row.scrollLeft += e.deltaMode ? e.deltaY * 30 : e.deltaY;
  }, { passive: false });
  row.addEventListener("keydown", (e) => walk(e, [...row.children]));
  row.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "mouse" || e.button) return;
    const zoom = row.getBoundingClientRect().width / row.offsetWidth;
    const from = { x: e.clientX, left: row.scrollLeft };
    let moved = false;
    const go = (m) => {
      const far = (m.clientX - from.x) / zoom;
      moved ||= Math.abs(far) > 6;
      if (moved) row.scrollLeft = from.left - far;
    };
    // Whoever moved the row did not mean the button under the mouse.
    const eat = (c) => { if (moved) c.stopPropagation(); };
    const end = () => {
      removeEventListener("pointermove", go);
      row.addEventListener("click", eat, { capture: true, once: true });
      setTimeout(() => row.removeEventListener("click", eat, { capture: true }));
    };
    addEventListener("pointermove", go);
    addEventListener("pointerup", end, { once: true });
  });
  return {
    box, row,
    fill(nodes) {
      row.replaceChildren(...nodes);
      row.scrollLeft = 0;
      showRest();
    },
    /** Moves the row until a button of it can be seen. */
    reveal(node) {
      if (!node || !row.offsetWidth) return;
      const [out, at] = [row.getBoundingClientRect(), node.getBoundingClientRect()];
      const zoom = out.width / row.offsetWidth;
      const margin = 34 * zoom;
      if (at.left < out.left + margin) row.scrollLeft -= (out.left + margin - at.left) / zoom;
      else if (at.right > out.right - margin) row.scrollLeft += (at.right - out.right + margin) / zoom;
    },
  };
}

// --- the drawers with things --------------------------------------------------------------

let group = 0;
const tabs = groups.map((name, n) => el("button", {
  type: "button", title: `${name} (${n + 1})`, onclick: () => showGroup(n),
}, icon(GROUP_ICONS[n]), el("span", {}, name)));
const nav = el("nav.tabs", { "aria-label": "Things to build with", onkeydown: (e) => walk(e, tabs, showGroup) }, tabs);
const things = rail("div.things", "Things");

/** The buttons of a group are made when it is first looked at. */
const slots = groups.map(() => null);
function slotsOf(n) {
  slots[n] ??= ITEMS.filter((item) => item.group === n).map((item) => {
    const node = el("button.slot", { type: "button", title: item.name, onclick: () => choose(item.row) },
      later(itemSize, () => pictureOf(item.row, 0)),
      item.price > 0 && el("span.price", {}, number(item.price)), icon("lock"));
    return { ...item, node };
  });
  return slots[n];
}

function showGroup(n) {
  if (group === n && things.row.firstChild) return;
  group = n;
  things.fill(slotsOf(n).map(({ node }) => node));
  paintDrawers();
}

function paintDrawers() {
  tabs.forEach((button, n) => {
    press(button, n === group);
    button.tabIndex = n === group ? 0 : -1;
  });
  const row = shown()?.row;
  slotsOf(group).forEach((item, n) => {
    press(item.node, item.row === row);
    item.node.tabIndex = item.row === row || (n === 0 && ITEMS[row]?.group !== group) ? 0 : -1;
    const free = isFree(item);
    item.node.classList.toggle("dear", !free);
    item.node.classList.toggle("lacks", !free && !place.mine && !shop);
  });
}

// --- the counter: what is in the hand, picked, or about to be bought --------------------------

/** What lies on the counter, with `how` it came there. */
function shown() {
  if (wanted) return { ...wanted, how: shop && isFree(ITEMS[wanted.row]) ? "yours" : "wanted" };
  if (picked) return { ...picked, how: "picked" };
  return tool === PUT && held ? { ...held, how: "held" } : null;
}

/** Shown while the counter is empty: the tool itself. */
const holding = icon("paw");
const large = el("canvas.large", { width: itemSize[0], height: itemSize[1], "aria-hidden": "true" });
const label = el("strong");
const words = el("small");
const choices = rail("div.looks", "Looks");
const act = (picture, text, title, onclick, kind = "") =>
  el(`button${kind}`, { type: "button", title, onclick }, icon(picture), el("span", {}, text));
const showFish = el("button.fishy", { type: "button", title: "Which fish it shows", onclick: () => openFish() });
const buy = el("button.sun", { type: "button", onclick: order });
const homeIt = act("house", "To my isle", "Put it up at home", goHome, ".main");
const turnIt = act("turn", "Turn", "Turn it round (R)", () => run("build_turn"));
const copyIt = act("twins", "Copy", "Take another one like it (Ctrl D)", () => run("build_copy"));
const takeIt = act("broom", "Take away", "Take it away (Del)", () => run("build_take"), ".coral");
const counter = el("div.counter", {},
  el("div.naming", { role: "status" }, label, words), choices.box,
  el("div.acts", {}, showFish, buy, homeIt, turnIt, copyIt, takeIt));

let counted = "";
let lookNodes = [];

function paintLooks(row, look) {
  if (counted !== String(row)) {
    counted = String(row);
    lookNodes = row >= 0 && ITEMS[row].looks > 1 ? Array.from({ length: ITEMS[row].looks }, (_, n) => el("button.slot", {
      type: "button", "aria-label": `Look ${n + 1}`, onclick: () => setLook(n),
    }, later(itemSize, () => pictureOf(row, n)))) : [];
    choices.fill(lookNodes);
  }
  lookNodes.forEach((node, n) => {
    press(node, n === look);
    node.tabIndex = n === look ? 0 : -1;
  });
  choices.reveal(lookNodes[look]);
}

const EMPTY = [
  "Choose something, or press on what stands on the isle.", "",
  "It sweeps away whatever you press on.", "Press where pups shall arrive.",
];

/** What the counter says about what lies on it. */
function wordsAbout({ how: why }, short) {
  if (why === "held") return "In your hand";
  if (why === "picked") return "Picked on the isle";
  if (why === "yours") return "It lies ready on your isle.";
  if (!place.mine && !shop) return `${place.name} has not bought this yet.`;
  return short > 0 ? `${number(short)} more coins. Go fishing!` : "Buy it once, use it forever.";
}

function paintFishButton(it) {
  const now = String(it.fish);
  if (showFish.dataset.fish === now) return;
  showFish.dataset.fish = now;
  const none = it.fish === NO_FISH;
  showFish.replaceChildren(none ? icon("fish") : fishPicture(it.fish), el("span", {}, none ? "Choose a fish" : "Fish"));
}

function paintCounter() {
  const it = shown();
  const item = it && ITEMS[it.row];
  paintLooks(it?.row ?? -1, it?.look ?? 0);
  const c = large.getContext("2d");
  c.setTransform(1, 0, 0, 1, 0, 0);
  c.clearRect(0, 0, large.width, large.height);
  if (it?.flip) c.setTransform(-1, 0, 0, 1, large.width, 0);
  if (it) c.drawImage(pictureOf(it.row, it.look), 0, 0);
  const short = it?.how === "wanted" ? item.price - coins : 0;
  homeIt.hidden = it?.how !== "yours";
  bench.dataset.shows = it?.how ?? "nothing";
  if (!it) setIcon(holding, shop ? "house" : CURSORS[tool] || "paw");
  write(label, item?.name ?? (shop ? SHOP : ["Your hand", "", "The broom", "The door"][tool]));
  write(words, it ? wordsAbout(it, short) : shop ? "Everything for your isle." : EMPTY[tool]);
  showFish.hidden = item?.kind !== "fish" || it.how === "wanted" || shop;
  if (!showFish.hidden) paintFishButton(it);
  buy.hidden = it?.how !== "wanted" || !(place.mine || shop);
  if (!buy.hidden && buy.dataset.price !== String(item.price)) {
    buy.dataset.price = item.price;
    buy.replaceChildren(el("span", {}, "Buy for"), icon("coin"), number(item.price));
  }
  buy.disabled = short > 0 || ordered === it?.row;
  for (const node of [turnIt, copyIt, takeIt]) node.hidden = it?.how !== "picked";
}

/** Takes something from the drawer into the hand, or shows what it costs. */
function choose(row, look = looks.get(row) ?? 0) {
  closeChooser();
  if (shop) {
    looks.set(row, look);
    wanted = { row, look };
    return paint();
  }
  const free = isFree(ITEMS[row]);
  wanted = free ? null : { row, look };
  if (free) hold({ row, look, flip: held?.row === row ? held.flip : false });
  else takeTool(HAND);
  paint();
}

function hold({ row, look, flip, fish: shows = favourite(row) }) {
  looks.set(row, look);
  held = { row, look, flip, fish: shows };
  tool = PUT;
  run("build_item", row, look, Number(flip), shows);
  run("build_tool", PUT);
}

function takeTool(n) {
  // Nothing stays picked when the tool changes, so the hand is taken anew.
  if (picked && n === HAND) run("build_tool", TAKE);
  tool = n;
  held = null;
  run("build_tool", n);
}

function setLook(look) {
  const it = shown();
  if (!it || it.look === look) return;
  looks.set(it.row, look);
  if (wanted) wanted.look = look;
  else if (picked) run("build_look", look);
  else hold({ ...it, look });
  paint();
}

function nextLook(by) {
  const it = shown();
  const many = it ? ITEMS[it.row].looks : 1;
  if (many < 2) return;
  setLook((it.look + by + many) % many);
  sound.play("tick");
}

function order() {
  if (!wanted || ordered === wanted.row) return;
  if (!online()) return toast("The lake cannot be reached right now.");
  ordered = wanted.row;
  run("buy", itemSlot, ordered);
  paintCounter();
}

// --- small windows over the bench ---------------------------------------------------------------

const chooser = el("div.chooser", { role: "dialog", hidden: true });
/** The button that opened it. */
let opener = null;

function closeChooser() {
  if (chooser.hidden) return false;
  if (chooser.contains(document.activeElement)) opener.focus({ preventScroll: true });
  chooser.hidden = true;
  chooser.replaceChildren();
  press(tools.light, false);
  paintHow();
  return true;
}

function openChooser(kind, title, from, ...content) {
  opener = from;
  chooser.className = `chooser ${kind}`;
  chooser.setAttribute("aria-label", title);
  chooser.replaceChildren(el("header", {}, el("strong", {}, title),
    el("button.tool.coral", { type: "button", "aria-label": "Close", onclick: closeChooser }, icon("close"))), ...content);
  chooser.hidden = false;
  chooser.querySelector('.slot[aria-pressed="true"], button').focus({ preventScroll: true });
  paintHow();
}

/** The fish that something new shows: the one that was chosen last, else the
 *  rarest one. */
function favourite(row) {
  if (ITEMS[row].kind !== "fish") return NO_FISH;
  const mine = book.mine();
  return mine.includes(fish) ? fish : mine[0] ?? NO_FISH;
}

function setFish(id) {
  if (id !== NO_FISH) saved.set("tankfish", fish = id);
  if (picked) run("build_fish", id);
  else if (held) hold({ ...held, fish: id });
  closeChooser();
  paint();
}

function fishSlot(id, now) {
  const none = id === NO_FISH;
  return el("button.slot", {
    type: "button", title: none ? "No fish" : catalog.fish[id].name, "aria-pressed": id === now, onclick: () => setFish(id),
  }, none ? icon("close") : later(catalog.fishSize, () => fishPicture(id)));
}

function openFish() {
  if (!chooser.hidden) return closeChooser();
  const now = shown()?.fish;
  const mine = book.mine();
  openChooser("aquarium", "Which fish?", showFish, mine.length
    ? el("div.fishes.scroll", {}, [NO_FISH, ...mine].map((id) => fishSlot(id, now)))
    : el("p.quiet", {}, "Every kind of fish that you catch can live here. Go fishing first!"));
}

function openLight() {
  if (!chooser.hidden) return closeChooser();
  openChooser("lights", "The light of the isle", tools.light, el("div.climates", {}, climates.map((name, n) => {
    const view = sky(64, 48, n);
    const land = isle(19, { climate: n, seed: 3 });
    view.getContext("2d").drawImage(land, 8, 4);
    const onclick = () => {
      run("build_climate", n);
      closeChooser();
    };
    return el("button.slot", { type: "button", "aria-pressed": n === climate, onclick }, view, name);
  })));
  press(tools.light, true);
}

// --- the tools ---------------------------------------------------------------------------------------

const setTool = (n) => {
  closeChooser();
  wanted = null;
  // Pressed again, a tool goes back to its place.
  takeTool(tool === n ? HAND : n);
  paint();
};

function setBrush() {
  brush = (brush % 3) + 1;
  run("build_brush", brush);
  paintTools();
}

const TOOLS = [
  ["hand", "paw", "Hand", "Pick and move things (V)", () => setTool(HAND)],
  ["take", "broom", "Broom", "Sweep things away (X)", () => setTool(TAKE)],
  ["door", "door", "Door", "Move the door", () => setTool(DOOR)],
  ["turn", "turn", "Turn", "Turn it round (R)", () => run("build_turn")],
  ["brush", "brush1", "Brush", "How wide the brush paints (B)", setBrush],
  ["light", "golden", "Light", "The light of the isle", openLight],
  ["undo", "undo", "Undo", "Undo (Ctrl Z)", () => run("build_undo")],
  ["redo", "redo", "Redo", "Do it again (Ctrl Y)", () => run("build_redo")],
  ["done", "check", "Done", "Put it away (H)", () => { once(); shop ? closeShop() : end(); }],
];
const tools = Object.fromEntries(TOOLS.map(([id, picture, text, title, onclick]) => {
  const node = act(picture, text, title, onclick, id === "done" ? ".main" : "");
  node.dataset.tool = id;
  return [id, node];
}));

function paintTools() {
  press(tools.hand, tool === HAND && !wanted);
  press(tools.take, tool === TAKE);
  press(tools.door, tool === DOOR);
  tools.turn.disabled = !(picked || (held && !["ground", "wall"].includes(ITEMS[held.row].kind)));
  setIcon(tools.brush.firstChild, `brush${brush}`);
  setIcon(tools.light.firstChild, CLIMATE_ICONS[climate]);
}

const CURSORS = ["paw", "", "broom", "door"];
let aimed = "";

function paint() {
  if (!on && !shop) return;
  paintDrawers();
  paintCounter();
  if (shop) return;
  paintTools();
  paintHow();
  aim();
}

/** The paw shows only over what it can pick. */
export function aim(over = false) {
  const name = tool === HAND && !over ? "" : CURSORS[tool];
  const image = name ? game.cursor(name) : "default";
  if (image !== aimed) game.world.style.cursor = image;
  aimed = image;
}

// --- a line that tells how it is done -------------------------------------------------------------------

/** What one does with the mouse and with a finger. Each line has been read
 *  after it was followed a few times. */
const HOW = {
  hand: ["Click on a thing to pick it, or drag it somewhere else.", "Tap on a thing to pick it, or drag it somewhere else."],
  ground: ["Hold the button and paint. (B) makes the brush wider.", "Paint with one finger. Two fingers move the view."],
  wall: ["Hold the button and draw a wall.", "Draw a wall with one finger. Two fingers move the view."],
  thing: ["(R) turns it, the wheel changes its look, a right click empties your hand.",
    "Hold your finger down to see where it will stand."],
  take: ["Click on whatever shall go. Undo brings it back.", "Tap on whatever shall go. Undo brings it back."],
  door: ["Click where the door shall stand.", "Tap where the door shall stand."],
};
const VIEW = ["The right button or (W)(A)(S)(D) move the view.", "Two fingers move the view."];
const TIMES = 4;
const how = el("p.how", { hidden: true });
const learned = saved.get("learned", {});

function lesson() {
  if (tool !== PUT || !held) return { [TAKE]: "take", [DOOR]: "door" }[tool] ?? "hand";
  const { kind } = ITEMS[held.row];
  return kind === "fish" ? "thing" : kind;
}

function paintHow() {
  const about = lesson();
  const n = touch.matches ? 1 : 0;
  const line = (learned[about] ?? 0) < TIMES ? HOW[about][n] : (learned.view ?? 0) < TIMES ? VIEW[n] : "";
  how.hidden = !line || !chooser.hidden;
  if (how.dataset.line === line) return;
  how.dataset.line = line;
  how.replaceChildren(...line.split(/\((\w)\)/).map((part, k) => (k % 2 ? el("kbd", {}, part) : part)));
}

function learn(what) {
  if ((learned[what] ?? 0) >= TIMES) return;
  learned[what] = (learned[what] ?? 0) + 1;
  saved.set("learned", learned);
  paintHow();
}

// --- keys ---------------------------------------------------------------------------------------------------

/** These move the view. The engine hears about them as it does when walking. */
const WAYS = /^(Arrow(Up|Down|Left|Right)|Key[WASD])$/;

/** One step back: the small window, what is in the hand, what is picked, and
 *  at last the workbench itself. */
function stepBack() {
  if (closeChooser()) return;
  if (wanted || tool !== HAND || picked) return setTool(HAND);
  end();
}

const KEYS = {
  KeyV: () => setTool(HAND),
  KeyX: () => setTool(TAKE),
  KeyR: () => { if (!tools.turn.disabled) run("build_turn"); },
  KeyB: setBrush,
  KeyH: () => end(),
  Delete: () => { if (picked) run("build_take"); },
  Backspace: () => { if (picked) run("build_take"); },
  Escape: stepBack,
};
const WITH_CTRL = {
  KeyZ: (e) => run(e.shiftKey ? "build_redo" : "build_undo"),
  KeyY: () => run("build_redo"),
  KeyD: () => { if (picked) run("build_copy"); },
};

/** From the drawers down to the way out, for the arrow keys in the shop. */
function climb(by) {
  const stops = [tabs[group], slotsOf(group).find(({ node }) => node.tabIndex === 0)?.node, lookNodes.find((it) => it.tabIndex === 0),
    [buy, homeIt].find((it) => !it.hidden && !it.disabled), tools.done].filter((it) => it?.offsetParent);
  const at = stops.findIndex((it) => it === document.activeElement || it.parentNode === document.activeElement?.parentNode);
  stops[Math.max(0, Math.min(stops.length - 1, at + by))].focus({ preventScroll: true });
}

/** In the shop one only looks around and buys. Whoever walks leaves it. */
function onShopKey(e, key) {
  if (e.defaultPrevented) return true;
  if (e.altKey || e.ctrlKey || e.metaKey) return false;
  if (/^Arrow/.test(e.code) && bench.contains(document.activeElement)) {
    if (/Up|Down/.test(e.code)) climb(e.code === "ArrowUp" ? -1 : 1);
    return true;
  }
  if (WAYS.test(e.code)) {
    closeShop();
    return false;
  }
  const digit = /^(?:Digit|Numpad)([1-7])$/.exec(e.code);
  if (e.repeat) return true;
  if (digit) showGroup(digit[1] - 1);
  else if (["Escape", "KeyH", "KeyE"].includes(key)) closeShop();
  else return e.code === "Space" && !e.target.matches("button");
  return true;
}

/** Returns whether the key belongs to the workbench. */
export function onKey(e, key) {
  if (shop) return onShopKey(e, key);
  if (!on || e.altKey) return false;
  // One of the rows has walked on already.
  if (e.defaultPrevented) return true;
  if (e.ctrlKey || e.metaKey) {
    WITH_CTRL[key]?.(e);
    return key in WITH_CTRL;
  }
  if (WAYS.test(e.code)) {
    if (!e.repeat) learn("view");
    return false;
  }
  const digit = /^(?:Digit|Numpad)([1-7])$/.exec(e.code);
  if (e.repeat) return true;
  if (digit) showGroup(digit[1] - 1);
  else if (KEYS[key]) KEYS[key](e);
  // The pup neither casts nor reels while it builds.
  else return e.code === "Space" && !e.target.matches("button");
  return true;
}

// --- beginning and ending -------------------------------------------------------------------------------------

/** Takes the workbench out, or puts it away. Returns false where nobody may
 *  build. */
export function begin() {
  if (on) end();
  else if (!may || !online()) return false;
  else {
    game.clear();
    run("build", 1);
  }
  return true;
}

function end() {
  strokes.cancel();
  run("build", 0);
  // Without the engine's answer the bench is put away as well.
  putAway();
}

function takeOut() {
  if (shop) closeShop();
  on = true;
  [picked, wanted, ordered] = [null, null, -1];
  takeTool(HAND);
  dropWelcome();
  saved.set("built", true);
  document.body.classList.add("building");
  plank.setBuilding(true);
  bench.hidden = false;
  run("build_brush", brush);
  const from = place.mine ? carried : null;
  carried = null;
  showGroup(from ? ITEMS[from.row].group : group);
  // What was looked at in the shop comes along.
  if (from) choose(from.row, from.look);
  paint();
  game.toEnd();
  // The pup stays in the middle of what the bench leaves free.
  run("build_pan", 0, bench.getBoundingClientRect().height / 2 / game.scale());
}

function putAway() {
  if (!on) return;
  on = false;
  closeChooser();
  bench.hidden = true;
  document.body.classList.remove("building");
  plank.setBuilding(false);
  game.world.style.cursor = aimed = "";
  game.focus();
}

const SHOP = "Home and garden";

/** The drawers of the shop. Buying is the same as at home, and there everything
 *  lies ready. */
export function openShop() {
  if (on || shop || !online()) return false;
  game.clear();
  shop = true;
  [held, picked, wanted, ordered] = [null, null, null, -1];
  tool = HAND;
  carried = null;
  document.body.classList.add("building", "shopping");
  bench.setAttribute("aria-label", SHOP);
  bench.hidden = false;
  how.hidden = true;
  showGroup(group);
  paint();
  game.toEnd();
  tabs[group].focus({ preventScroll: true });
  run("look_over_wares", bench.getBoundingClientRect().height / 2 / game.scale());
  return true;
}

export function closeShop() {
  if (!shop) return;
  shop = false;
  wanted = null;
  bench.hidden = true;
  bench.setAttribute("aria-label", "Building");
  document.body.classList.remove("building", "shopping");
  game.left();
  game.focus();
}

/** Home with what lies on the counter, right into the hand. */
function goHome() {
  const it = wanted;
  closeShop();
  carried = it;
  once();
  game.home();
}

export function onBuilding(e) {
  if (e.on && !on) takeOut();
  else if (!e.on) putAway();
}

export function onBuilt(e) {
  climate = e.climate;
  tools.undo.disabled = !e.undo;
  tools.redo.disabled = !e.redo;
  write(fullness.lastElementChild, `${e.things} / ${maxThings}`);
  fullness.classList.toggle("full", e.things > maxThings * 0.95);
  paintTools();
}

export function onTool({ n }) {
  tool = n;
  if (n !== PUT) held = null;
  if (n !== HAND) wanted = null;
  paint();
}

export function onHeld({ item, look, flip, fish: shows }) {
  held = item < 0 ? null : { row: item, look, flip, fish: shows };
  if (held) {
    wanted = null;
    // A copy of something may come from another drawer.
    if (on && ITEMS[item].group !== group) showGroup(ITEMS[item].group);
    things.reveal(slotsOf(group).find(({ row }) => row === item)?.node);
  }
  paint();
}

export function onPicked({ id, item, look, flip, fish: shows }) {
  picked = id ? { row: item, look, flip, fish: shows } : null;
  if (picked) wanted = null;
  paint();
}

/** The pup is at a place, or was given or lost the right to build there. */
export function allow(e) {
  if (e.t === "place") {
    place = { owner: e.owner, name: e.name, mine: Boolean(e.mine) };
    stock.clear();
  }
  may = Boolean(e.build);
  plank.allowBuilding(may);
  // The server says why.
  if (on && !may) end();
  if (!place.mine && e.t === "place" && place.owner) carried = null;
  if (may && place.mine && carried) return void begin();
  if (may && place.mine && !saved.get("built", false)) welcome();
  else dropWelcome();
}

export function onStock({ rows }) {
  stock.clear();
  rows.forEach((row) => stock.add(row));
  if (!on || place.mine) return;
  if (wanted && isFree(ITEMS[wanted.row])) choose(wanted.row, wanted.look);
  else paint();
}

/** The pup goes somewhere else. */
export function leave() {
  if (on) end();
  if (shop) closeShop();
  may = false;
  plank.allowBuilding(false);
  dropWelcome();
}

export function lost() {
  leave();
  ordered = -1;
}

export function start(list) {
  bought.clear();
  ordered = -1;
  for (const [slot, row] of list) if (slot === itemSlot) bought.add(row);
}

export function setCoins(n) {
  coins = n;
  if (on || shop) paintCounter();
}

export function addOwned(row) {
  bought.add(row);
  if (ordered === row) ordered = -1;
  toast(`${ITEMS[row].name}, all yours!`);
  // Whatever was bought is in the hand at once.
  if (on && wanted?.row === row) choose(row, wanted.look);
  else paint();
}

/** Whether something was refused since the last press. */
let turnedDown = false;

/** The server or the engine said no to something. Returns what the player is
 *  told. */
export function refused(text) {
  turnedDown = true;
  ordered = -1;
  if (shop) paintCounter();
  if (!on) return text;
  if (place.mine || !held || !text.startsWith("That has to be bought")) {
    paintCounter();
    return text;
  }
  return `${place.name} has not bought this yet.`;
}

// --- the first time on the own isle ------------------------------------------------------------------------------

let card = null;

/** After the sign with the name of the isle. */
function welcome() {
  if (card) return;
  card = el("div.ask.welcome", { role: "status" }, icon("house"),
    el("div", {}, el("p", {}, "This isle is all yours! Plant it, paint it and make yourself at home."),
      el("div.row", {},
        el("button.main", { type: "button", onclick: () => { once(); begin(); } }, "Start building", el("kbd", {}, "H")),
        el("button", { type: "button", onclick: () => { once(); saved.set("built", true); dropWelcome(); } }, "Later"))));
  const mine = card;
  setTimeout(() => { if (card === mine) $("#asks").append(mine); }, 2600);
}

function dropWelcome() {
  card?.remove();
  card = null;
}

// --- putting it together -------------------------------------------------------------------------------------------

export function connect(it) {
  game = it;
  bench.append(how, chooser, el("div.planks", {},
    el("div.drawers", {}, nav, el("div.drawer", {}, large, holding, things.box, counter)),
    el("div.rack", { role: "group", "aria-label": "Tools" }, Object.values(tools))));
  new ResizeObserver(() => document.body.style.setProperty("--bench", `${bench.offsetHeight}px`)).observe(bench);
  strokes.connect({
    ...it,
    isOn: () => on,
    panned: () => learn("view"),
    lifts: () => tool === PUT && !!held && !["ground", "wall"].includes(ITEMS[held.row].kind),
    /** The first press after writing only puts the keyboard of a phone away. */
    wake(e) {
      const wrote = document.activeElement?.matches("input, textarea");
      document.activeElement?.blur();
      return closeChooser() || (wrote && e.pointerType === "touch");
    },
    acted() {
      learn(lesson());
      // There is only one door to move. Where it cannot stand, it is tried again.
      if (tool === DOOR && !turnedDown) setTool(HAND);
      turnedDown = false;
    },
    emptied: () => { if (tool !== HAND || picked) setTool(HAND); },
    nextLook,
  });
}
