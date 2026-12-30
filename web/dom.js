// Small helpers for building the interface. Text always goes in as text,
// never as HTML, because names and messages come from other players.

import { RARITY_COLORS } from "./skin.js";

export const $ = (selector, root = document) => root.querySelector(selector);

/** el("button.main", { onclick }, "Save") */
export function el(what, props = {}, ...children) {
  const [tag, ...classes] = what.split(".");
  const node = document.createElement(tag || "div");
  if (classes.length) node.className = classes.join(" ");
  for (const [key, value] of Object.entries(props)) {
    if (key === "style") node.style.cssText = value;
    else if (key.includes("-") || key === "role") node.setAttribute(key, value);
    else node[key] = value;
  }
  node.append(...children.flat(Infinity).filter((c) => c != null && c !== false));
  return node;
}

const COLORS = {
  k: "#3A2342", w: "#FFFDF4", r: "#EC7867", o: "#D9903C", y: "#FFD062", g: "#86C566",
  b: "#4F86D6", l: "#A9DDEA", t: "#E0AE74", n: "#96623F", p: "#F29BB2", s: "#A79BB5",
  R: "#AC4453", v: "#5D4F9F", V: "#8C80D6", G: "#4C8A50",
};

const ICONS = {
  paw: "...kk..kk.../..kttkkttk../..kttkkttk../.k.kk..kk.k./kttk....kttk/kttk.kk.kttk/.kk.kttk.kk./...kttttk.../..kttttttk../..kttttttk../..kttkkttk../...kk..kk...",
  fish: "............/....kkkk..../..kkooookk.k/.kooooooookk/kowkoooyooko/kowkooyooook/koooooyoooko/.kooooooookk/..kkooookk.k/....kkkk..../............/............",
  people: "............/..kk...kk.../.kttk.kssk../.kttk.kssk../..kk...kk.../.kttk.kssk../kttttkssssk./kttttkssssk./kttttkssssk./.kkkk.kkkk../............/............",
  sound: "............/....kk...k../...kwk.k..k./.kkkwk..k.k./.kwwwk..k.k./.kwwwk..k.k./.kwwwk..k.k./.kkkwk..k.k./...kwk.k..k./....kk...k../............/............",
  silent: "............/....kk....../...kwk.r..r./.kkkwk.rr.rr/.kwwwk..rrr./.kwwwk...r../.kwwwk..rrr./.kkkwk.rr.rr/...kwk.r..r./....kk....../............/............",
  gear: "....kkkk..../.kk.kssk.kk./ksskksskkssk/.kssssssssk./..ksskkssk../kksk....kskk/kksk....kskk/..ksskkssk../.kssssssssk./ksskksskkssk/.kk.kssk.kk./....kkkk....",
  coin: "............/...kkkkkk.../..kyyyyyyk../.kywyyyyyok./.kywykkyyok./.kyyykyyyok./.kyyykyyyok./.kyyykkyyok./.kyyyyyyook./..kooooook../...kkkkkk.../............",
  smile: "...kkkkkk.../..kyyyyyyk../.kyyyyyyyyk./kyykyyyykyyk/kyykyyyykyyk/kyyyyyyyyyyk/kyykyyyykyyk/kyyykkkkyyyk/.kyyyyyyyyk./..kyyyyyyk../...kkkkkk.../............",
  sit: "............/...kk...kk../..kttk.kttk./..kttttttttk/..kttkttkttk/..ktttkkttk./...kttttttk./.k.kttttttk./ktkkttttttk./.kttttkttkk./..kkkkkkkk../............",
  dice: "............/.kkkkkkkkkk./.kwwwwwwwwk./.kwrrwwrrwk./.kwrrwwrrwk./.kwwwwwwwwk./.kwwwwwwwwk./.kwrrwwrrwk./.kwrrwwrrwk./.kwwwwwwwwk./.kkkkkkkkkk./............",
  undo: "............/....k......./...kk......./..kkkkkkk.../.kkkkkkkkk../..kkkkkkkkk./...kk...kkk./....k....kk./.........kk./.......kkk../............/............",
  redo: "............/.......k..../.......kk.../...kkkkkkk../..kkkkkkkkk./.kkkkkkkkk../.kkk...kk.../.kk....k..../.kk........./..kkk......./............/............",
  left: "............/......kk..../.....kkk..../....kkk...../...kkk....../..kkk......./..kkk......./...kkk....../....kkk...../.....kkk..../......kk..../............",
  right: "............/....kk....../....kkk...../.....kkk..../......kkk.../.......kkk../.......kkk../......kkk.../.....kkk..../....kkk...../....kk....../............",
  close: "............/............/..kk....kk../..kkk..kkk../...kkkkkk.../....kkkk..../....kkkk..../...kkkkkk.../..kkk..kkk../..kk....kk../............/............",
  lock: "............/....kkkk..../...ks..sk.../...k....k.../..kkkkkkkk../..kyyyyyyk../..kyykkyyk../..kyykkyyk../..koooooook./..kkkkkkkk../............/............".replace("koooooook.", "kooooook.."),
  star: ".....kk...../.....kk...../....kyyk..../kkkkkyykkkkk/kyyyyyyyyyyk/.kyyyyyyyyk./..kyyyyyyk../..kyyyyyyk../.kyyyyyyyyk./.kyyykkyyyk./.kykk..kkyk./..k......k..",
  dawn: "............/.....yy...../..y..yy..y../...y....y.../.....yy...../....yyyy..../...yyyyyy.../oooooooooooo/............/..oooooooo../............/....oooo....",
  day: "............/.....yy...../..y......y../....yyyy..../...yyyyyy.../.y.yyyyyy.y./.y.yyyyyy.y./...yyyyyy.../....yyyy..../..y......y../.....yy...../............",
  dusk: "............/............/............/....oooo..../...oooooo.../..oooooooo../..oooooooo../rrrrrrrrrrrr/............/..rrrrrrrr../............/....rrrr....",
  night: "............/....www...../...www....y./..www......../..www....y.../..www......../..wwww......./...wwww...w../...wwwwwwww../....wwwwww../......ww..../............",
  rain: "............/....www...../..wwwwwww.../.wwwwwwwwww./.wwwwwwwwww./..ssssssss../............/..l..l..l.../.l..l..l..../.....l..l.../....l..l..../............",
  float: "............/.....kk...../.....kk...../....krrk..../...krwrrk.../...krrrrk.../..kkkkkkkk../...kwwwwk.../...kwwwwk.../....kwwk..../.....kk...../............",
  ball: "............/...kkkkkk.../..kwwwrrrk../.kwwwrrrrrk./.kwwwrrrrlk./.kwwwkkrllk./.kyywkkllwk./.kyyyllwwwk./.kyyylwwwwk./..kyylwwwk../...kkkkkk.../............",
  tape: "............/............/kkkkkkkkkkkk/kooooooooook/kowwwwwwwwok/kowkkwwkkwok/kowkkwwkkwok/kowwwwwwwwok/koookkkkoook/kookssssskok/kkkkkkkkkkkk/............".replace("kookssssskok", "kooksssskook"),
  pups: "................/.......kk.....kk/.......kskkkkksk/kk.....kkssssssk/ktkkkkktkksssksk/ktttttttkssksssk/ktktttktksssssk./ktttktttkkkkkk../.ktttttk.ksssk../..kkkkk.ksssssk./..ktttk.ksssssk./.ktttttkkkkkkkk./.ktttttk......../.kkkkkkk......../................/................",
  cog: ".......kk......./.......kk......./...k..kssk..k.../..kskksssskksk../...kssskksssk.../...kssk..kssk.../..kssk....kssk../kkssk......ksskk/kkssk......ksskk/..kssk....kssk../...kssk..kssk.../...kssskksssk.../..kskksssskksk../...k..kssk..k.../.......kk......./.......kk.......",
  book: "................/..kkkkkkkkkkkk../.kvVVVVVVVVVVkk./.kvVVVVVVVVVVkwk/.kvVVVyyyVVVVkwk/.kvVVyyyyyVyVkwk/.kvVykyyyyyyVkwk/.kvVVyyyyyVyVkwk/.kvVVVyyyVVVVkwk/.kvVVVVVVVVVVkwk/.kvVVVVVVVVVVkwk/.kvkkkkkkkkkkkwk/.kkwwwwwwwwwwwwk/..kkkkkkkkkkkkkk/................/................",
  toys: "................/.....kkkkkk...../...kkwwwrrrkk.../..kwwwwwrrrrRk../..kwwwwwrrrrRk../.kwwwwwwrrrrrRk./.kbbwwwkkrrrrRk./.kbbbbbkkyyyyok./.kbbbbwwwwyyyok./.kbbbwwwwwwyyok./..kbbwwwwwwwyk../..kkbwwwwwwwkk../...kkwwwwwwkk.../.....kkkkkk...../................/................",
  horn: "................/.......kk...k.../......kyk....k../.....kyyk..k..k./.kkkkyyyk...k.k./.kyyyyyyk...k.k./.kyyyyyyk...k.k./.kyyyyyyk...k.k./.kooooook...k.k./.kkkkoook...k.k./.....kook..k..k./......kok....k../.......kk...k.../................/................/................",
  hush: "................/.......kk......./......ksk......./.....kssk..r..r./.kkkkwssk..rrrr./.kwwwwssk...rr../.kwwwwssk...rr../.kwwwwssk..rrrr./.kssssssk..r..r./.kkkksssk......./.....kssk......./......ksk......./.......kk......./................/................/................",
  cast: "......kk......../......kk......../.....kkkk......./....krrrRk....../...krwrrRRk...../..krwrrrrRRk..../..krrrrrrRRk..../..kkkkkkkkkk..../..kwwwwwwssk..../...kwwwwssk...../....kwwssk....../lll..kkkk..lll../...lll.kk.ll..ll/.ll...llll...l../...lll....lll.../................",
  reel: "......kkkk....../......kyyk....../......kyyk....../......kyyk....../......kyyk....../......kyyk....../......kyyk....../......kyyk....../......kyyk....../......kook....../......kkkk....../................/......kkkk....../......kyyk....../......kook....../......kkkk......",
  pull: "............/.....kkk..../....kk.kk.../....k...k.../........k.../........k.../...k....k.../..kk....k.../.kkkk...k.../...k...kk.../...kkkkk..../............",
  sparkle: "...kk.../...yk.../kkkyykkk/kyyyyyyk/.kyyyyk./.kyyyyk./kyykkyyk/kkk..kkk",
  soft: "............/.....kkk..../...kkwwwkk../..kwwwwwwwk./.kwwwwwwwwwk/.kwwwwwwwwwk/kwwwwwwwwwwk/kwwwwwwwwwsk/kswwwwwwwssk/.ksssssssskk/..kkkkkkkk../............",
  chirpy: "............/....kkkk..../...kyyyyk.../..kyyykyyk../ookyyyyyyk../ookyyyyyykkk/..kyyoooyyyk/..kyoooooyk./...kyyyyyk../....kkkkk.../.....k.k..../............",
  airy: "............/......lll.../.....l...l../.........l../.llllllll.../............/.lllllllllll/...........l/.........ll./.lllllll..../.......l..../.....ll.....",
  gruff: "............/.kk......kk./knnk.kk.knnk/knnnknnknnnk/.knnnnnnnnk./.knkknnkknk./.knnnttnnnk./.knntkkttnk./.knnttttnnk./..knnnnnnk../...kkkkkk.../............",
  kazoo: "............/............/......kkk.../.....krrrk../kkkkkrwrrkkk/kbbbbkrrkbbk/kbbbbbkkbbbk/klbbbbbbbbbk/kkkkkkkkkkkk/............/............/............",
  squeaky: "............/.kkk....kkk./ksssk..ksssk/kspsk..kspsk/kssskkkkssk./.kssssssssk./.kskksskksk./.kssssssssk./.kssspsssk../..kkssskk.../....kkk...../............",
  note: "............/.....kkkkkk./.....kvvvvk./.....kkkkvk./.....k..kvk./.....k..kvk./..kkkk..kvk./.kvvvk.kkvk./.kvvvkkvvvk./..kkk.kvvvk./.......kkk../............",
  tree: "............/....kkkk..../..kkggggkk../.kggggggggk./.kgggggggGk./.kggggggGGk./..kGGGGGGk../...kknnkk.../....knnk..../....knnk..../...kknnkk.../............",
  spark: "............/.....kk...../.....yk...../....kyyk..../..kkyyyykk../.yyyyyyyyyyk/.kkkyyyykkk./....kyyk..../....kyyk..../.....yk...../.....kk...../............",
  talk: "............/.kkkkkkkkkk./kwwwwwwwwwwk/kwwwwwwwwwwk/kwkkwkkwkkwk/kwkkwkkwkkwk/kwwwwwwwwwwk/.kkkwwkkkkk./...kwk....../...kk......./............/............",
  shirt: "............/..kk....kk../.kbbkkkkbbk./kbbbbllbbbbk/kbkbbllbbkbk/.kkbbllbbkk./..kbbbbbbk../..kbbbbbbk../..kbbbbbbk../..kbbbbbbk../..kkkkkkkk../............",
  brush: "............/........kkk./.......kwwk./......kwwk../.....kwwk.../....kttk..../...kttk...../..krrk....../.krrrk....../.krrk......./.kkk......../............",
  chest: "............/............/..kkkkkkkk../.ktttttttnk./.kttttttnnk./.kkkkyykkkk./.kttkyyktnk./.kttttttnnk./.kttttttnnk./.kkkkkkkkkk./............/............",
  heart: "............/............/..kkk..kkk../.krrrkkrrrk./.krwrrrrrrk./.krrrrrrrrk./..krrrrrrk../...krrrrk.../....krrk..../.....kk...../............/............",
};

const iconUrls = {};

/** Draws rows of letters, separated by slashes, and returns an image address. */
export function draw(rows, zoom = 1, colors = COLORS) {
  const lines = rows.split("/");
  const canvas = document.createElement("canvas");
  canvas.width = Math.max(...lines.map((l) => l.length)) * zoom;
  canvas.height = lines.length * zoom;
  const c = canvas.getContext("2d");
  lines.forEach((line, y) => [...line].forEach((letter, x) => {
    if (!colors[letter]) return;
    c.fillStyle = colors[letter];
    c.fillRect(x * zoom, y * zoom, zoom, zoom);
  }));
  return canvas.toDataURL();
}

export function iconUrl(name) {
  iconUrls[name] ??= draw(ICONS[name]);
  return iconUrls[name];
}

/** An icon as a mouse pointer that points with its middle. */
export const cursor = (name) => `url(${draw(ICONS[name], 2)}) 12 12, pointer`;

export function setIcon(node, name) {
  if (node.dataset.shown === name) return;
  node.dataset.shown = name;
  node.style.backgroundImage = `url(${iconUrl(name)})`;
}

export function icon(name, size = "") {
  const node = el(`i.icon${size && `.${size}`}`, { "aria-hidden": "true" });
  setIcon(node, name);
  return node;
}

/** The same drawings as in `bubble` in crates/client/src/scene.rs. */
export const EMOTES = [
  ["Love", "......./.rr.rr./rrrrrrr/rrrrrrr/.rrrrr./..rrr../...r..."],
  ["Smile", "......./.k...k./.k...k./......./k.....k/.k...k./..kkk.."],
  ["Laugh", "......./.k...k./k.k.k.k/......./.kkkkk./.krrrk./..kkk.."],
  ["Cry", "......./.k...k./.k...k./.b...b./.bkkkb./.k...k./......."],
  ["Wow", "..ooo../..ooo../..ooo../...o.../......./...o.../...o..."],
  ["What?", "..bbb../.b...b./.....b./...bb../...b.../......./...b..."],
  ["Sleepy", "bbbb.../..b..../.b...../bbbb.../....bbb/.....b./....bbb"],
  ["Bone", "......./tt...tt/ttttttt/.ttttt./ttttttt/tt...tt/......."],
].map(([name, rows]) => ({ name, url: draw(rows) }));

/** Values kept in this browser. Works without storage too, for one visit. */
export const saved = {
  get(key, otherwise = null) {
    try {
      return JSON.parse(localStorage.getItem(`pup.${key}`)) ?? otherwise;
    } catch {
      return otherwise;
    }
  },
  set(key, value) {
    try {
      localStorage.setItem(`pup.${key}`, JSON.stringify(value));
      return true;
    } catch {
      return false;
    }
  },
};

const toasts = $("#toasts");

/** Shows a short message above everything else, open windows included. */
export function toast(message, ...more) {
  return raise(el("div.toast", {}, message, ...more));
}

export function raise(node) {
  toasts.append(node);
  while (toasts.children.length > 3) toasts.firstChild.remove();
  // Showing it again moves it above a window that opened in the meantime.
  if (toasts.matches(":popover-open")) toasts.hidePopover();
  toasts.showPopover();
  const seconds = 2.5 + node.textContent.length / 18;
  setTimeout(() => {
    node.remove();
    if (!toasts.children.length && toasts.matches(":popover-open")) toasts.hidePopover();
  }, seconds * 1000);
  return node;
}

/** Fills a window with its sign, a close button and content. */
export function fill(dialog, title, ...content) {
  dialog.replaceChildren(
    el("button.close.coral", { type: "button", "aria-label": "Close", onclick: () => dialog.close() }, icon("close")),
    ...(title ? [el("h2.sign", {}, title)] : []),
    el("div.inside", {}, content),
  );
}

export const RARITY = ["Common", "Uncommon", "Rare", "Epic", "Legendary"];

/** One to five stars, in the colours of the flags in the book. */
export function stars(rarity) {
  const color = RARITY_COLORS[rarity];
  const on = draw(ICONS.sparkle, 1, { k: "#3A2342", y: color });
  const off = draw(ICONS.sparkle, 1, { k: "#D9B98F", y: "#F6E2BE" });
  return el("span.stars", { role: "img", "aria-label": RARITY[rarity] },
    RARITY.map((_, n) => el("i.icon", { style: `background-image:url(${n <= rarity ? on : off})` })));
}

export const number = (n) => n.toLocaleString("en-US");

export function length(mm) {
  if (mm < 1000) return `${(mm / 10).toFixed(1)} cm`;
  return `${(mm / 1000).toFixed(2)} m`;
}

export async function copy(value) {
  try {
    await navigator.clipboard.writeText(value);
    toast("Copied.");
  } catch {
    toast("The browser did not allow copying. Select the text and copy it yourself.");
  }
}
