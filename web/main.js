// The game in the page: the drawing loop, the keys and the mouse, and the
// buttons, names and messages laid over the world.

import "./feel.js";
import { catalog, face, fishPicture, pup, put, take, view } from "./wasm.js";
import { $, EMOTES, RARITY, copy, cursor, el, fill, icon, length, number, raise, saved, setIcon, stars } from "./dom.js";
import * as net from "./net.js";
import * as creator from "./creator.js";
import * as book from "./book.js";
import * as options from "./options.js";
import * as sound from "./sound.js";
import * as toys from "./toys.js";
import { plan } from "./voice.js";

const world = $("#world");
const tags = $("#tags");
const start = document.body.classList;

const state = {
  me: 0, coins: 0, raining: false, playing: false,
  line: false, bite: false, reel: false,
  /** id: { name, voice, tag, label, bubble, saying } */
  pups: new Map(),
  muted: new Set(),
  away: null,
};

for (const node of document.querySelectorAll("[data-icon]")) setIcon(node, node.dataset.icon);

// --- drawing ---------------------------------------------------------------

let context;
let image = null;
let size = { w: 480, h: 270, scale: 2 };

function fit() {
  const dpr = window.devicePixelRatio || 1;
  const [w, h] = [innerWidth * dpr, innerHeight * dpr];
  // Whole numbers only, so that every pixel of the art has the same size.
  const scale = Math.max(1, Math.round(Math.max(w / 560, h / 320)));
  size = { w: Math.ceil(w / scale), h: Math.ceil(h / scale), scale: scale / dpr };
  world.width = size.w;
  world.height = size.h;
  world.style.width = `${size.w * size.scale}px`;
  world.style.height = `${size.h * size.scale}px`;
  context = world.getContext("2d", { alpha: false });
  pup.resize(size.w, size.h);
  tags.style.setProperty("--tall", `${36 * size.scale}px`);
}

function drawFrame(now) {
  const address = pup.frame(now);
  // The picture stays in one place until the window or the memory grows.
  const old = image?.data;
  if (old?.buffer !== pup.memory.buffer || old.byteOffset !== address || image.width !== size.w || image.height !== size.h) {
    image = new ImageData(view(address, size.w * size.h * 4), size.w, size.h);
  }
  context.putImageData(image, 0, 0);
  net.pump();
}

function placeTags() {
  const labels = new Int32Array(take(pup.labels()).buffer);
  const seen = new Set();
  for (let n = 0; n < labels.length; n += 3) {
    const p = state.pups.get(labels[n]);
    if (!p) continue;
    seen.add(labels[n]);
    const x = Math.round(labels[n + 1] * size.scale);
    const y = Math.round(labels[n + 2] * size.scale);
    if (p.x === x && p.y === y) continue;
    p.tag.style.transform = `translate(${x}px, ${y}px)`;
    [p.x, p.y] = [x, y];
  }
  let talking = false;
  for (const [id, p] of state.pups) {
    if (p.tag.hidden === seen.has(id)) p.tag.hidden = !seen.has(id);
    if (p.saying) spell(p);
    talking ||= !!p.saying;
  }
  if (talking) stackBubbles();
}

/** Where pups sit close together, older bubbles make room for new ones. */
function stackBubbles() {
  const placed = [];
  const talking = [...state.pups.values()].filter((p) => p.saying && !p.tag.hidden);
  for (const p of talking.sort((a, b) => b.saying.since - a.saying.since)) {
    const { width, height } = p.saying.box;
    const inTheWay = (bottom) => placed.find((o) => Math.abs(o.x - p.x) < (o.width + width) / 2 + 4
      && bottom > o.bottom - o.height - 8 && bottom - height - 8 < o.bottom);
    let bottom = p.y;
    for (let o = inTheWay(bottom); o; o = inTheWay(bottom)) bottom = o.bottom - o.height - 8;
    placed.push({ x: p.x, bottom, width, height });
    if (p.saying.up !== p.y - bottom) p.bubble.style.setProperty("--up", `${p.y - bottom}px`);
    p.saying.up = p.y - bottom;
  }
}

/** The mouse pointer shows what a click would do. */
const CURSORS = ["default", cursor("paw"), cursor("float"), cursor("sit"), cursor("ball")];
let mouse = null;
let aimed = -1;

function aim() {
  if (!mouse) return;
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
  $("#clock").title = `Time at the lake (Prague time): ${part}${state.raining ? ", raining" : ""}`;
  sound.setMood({ night: part === "night", dusk: part === "dusk", raining: state.raining });
}

/** What the pup hears depends on where it stands. */
setInterval(() => {
  sound.setMood({ warm: pup.surroundings(0), fire: pup.surroundings(1), whale: pup.surroundings(2) });
  sound.setBoombox(toys.boombox((id) => state.muted.has(id)));
}, 500);

let broken = false;
let lastInput = 0;
let lastDrawn = 0;
// How many milliseconds a frame takes to draw, and whether that is too long
// for even 45 a second.
let effort = 0;
let slow = false;

function loop(now) {
  if (broken) return;
  requestAnimationFrame(loop);
  // Half as many frames when nobody has touched anything for a while: the
  // game is meant to stay open next to work.
  const calm = now - lastInput > 60_000 && !state.bite && !state.reel;
  // Screens with more than 100 pictures a second get every second one: pixel
  // art does not look any smoother, and the computer stays cool.
  // A computer that is far too slow gets 30, evenly, instead of hiccups.
  if (now - lastDrawn < (calm || slow ? 30 : 10)) return;
  lastDrawn = now;
  const started = performance.now();
  try {
    drawFrame(now);
  } catch (error) {
    broken = true;
    net.stop();
    $("#offline").hidden = false;
    $("#offline").textContent = "The game stopped working. Please reload the page.";
    throw error;
  }
  placeTags();
  aim();
  showClock();
  effort += (performance.now() - started - effort) * 0.03;
  slow = effort > (slow ? 18 : 22);
}

// --- events from the game --------------------------------------------------

function addChat(name, message, kind = "") {
  const log = $("#chatlog");
  log.append(el(`li.${kind || "said"}`, {}, name && el("b", {}, name), ` ${message}`));
  while (log.children.length > 60) log.firstChild.remove();
  log.scrollTop = log.scrollHeight;
}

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
  p.saying?.stop?.();
  p.saying = null;
  p.bubble.hidden = true;
}

/** A fish in a burst of light, over a sign with its name. */
function showCatch(species, { shiny, badge, title }, ...line) {
  const { rarity } = catalog.fish[species];
  raise(el(`div.catch.r${rarity}${shiny ? ".shiny" : ""}`, {},
    fishPicture(species), badge && el("em", {}, badge), el("h2.sign", {}, title), el("p", {}, line)));
}

function caughtCard(e) {
  const fish = catalog.fish[e.species];
  showCatch(e.species, {
    shiny: e.shiny,
    badge: e.first ? "New!" : e.record ? "Biggest yet!" : "",
    title: `${e.shiny ? "Shiny " : ""}${fish.name}`,
  }, stars(fish.rarity), length(e.size), el("span.row", {}, icon("coin"), `+${e.coins}`));
}

function onCaught(e) {
  const fish = catalog.fish[e.species];
  if (!fish) return;
  const mine = e.id === state.me;
  if (mine) {
    state.bite = state.reel = false;
    book.record(e.entry);
    showActions();
    if (document.hidden) {
      const away = state.away ?? { fish: 0, coins: 0, first: 0, best: e };
      away.fish += 1;
      away.coins += e.coins;
      away.first += e.first ? 1 : 0;
      if (fish.rarity > catalog.fish[away.best.species].rarity) away.best = e;
      state.away = away;
      document.title = `(${away.fish}) Pup goes fishing`;
    } else {
      caughtCard(e);
    }
  }
  if (e.shiny || fish.rarity >= 3) {
    const who = mine ? "You" : state.pups.get(e.id)?.name ?? "Somebody";
    addChat(who, `caught a ${e.shiny ? "shiny " : ""}${fish.name}! (${RARITY[fish.rarity]}, ${length(e.size)})`, "news");
  }
}

function backAgain() {
  if (document.hidden) return;
  document.title = "Pup goes fishing";
  const away = state.away;
  state.away = null;
  if (!away) return;
  showCatch(away.best.species, { badge: "While you were away", title: `${away.fish} fish${away.first ? `, ${away.first} new` : ""}` },
    `Best: ${catalog.fish[away.best.species].name}`, el("span.row", {}, icon("coin"), `+${number(away.coins)}`));
}

function onPlayer(e) {
  let p = state.pups.get(e.id);
  if (!p) {
    const name = el("span.name");
    const said = el("span.bubble", { hidden: true });
    p = { tag: el("div.tag", { hidden: true }, said, name), label: name, bubble: said, saying: null, x: 0, y: 0 };
    tags.append(p.tag);
    state.pups.set(e.id, p);
  }
  p.name = e.name;
  p.voice = e.voice;
  p.label.textContent = e.name;
  p.tag.classList.toggle("me", e.me);
  if (e.me) {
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
}

function onWelcome(e) {
  forgetPups();
  net.joined();
  spare = null;
  Object.assign(state, { me: e.id, raining: e.raining, playing: true, line: false, bite: false, reel: false });
  $("#offline").hidden = true;
  $("#starterror").textContent = "";
  creator.setOwned(e.owned);
  toys.start(e.id, e.owned);
  book.setLog(e.log);
  setCoins(e.coins);
  if (e.code) {
    // A new pup: wear what was made on the start screen.
    saved.set("code", e.code);
    pup.edit_save();
    net.pump();
    addChat("", "Welcome to the lake! Click the water to cast. Then fish along, or just let your pup do it while you work.", "news");
  }
  start.remove("starting");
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
}

const handlers = {
  welcome: onWelcome,
  player: onPlayer,
  caught: onCaught,
  refused(e) {
    net.stop();
    forgetPups();
    state.playing = false;
    if (spare) putBack(spare);
    spare = null;
    for (const d of document.querySelectorAll("dialog[open]")) d.close();
    start.add("starting");
    $("#offline").hidden = true;
    showStart();
    $("#starterror").textContent = e.text;
  },
  left(e) {
    const p = state.pups.get(e.id);
    if (p) hush(p);
    p?.tag.remove();
    state.pups.delete(e.id);
    showPeople();
  },
  notice: (e) => raise(el("div.toast", {}, e.text)),
  sound: (e) => sound.play(e.name),
  line(e) {
    Object.assign(state, { line: e.out, bite: false, reel: false });
    showActions();
  },
  bite() {
    state.bite = true;
    showActions();
  },
  biteover() {
    state.bite = state.reel = false;
    showActions();
  },
  reel() {
    state.bite = false;
    state.reel = true;
    showActions();
  },
  coins: (e) => setCoins(e.n),
  owned: (e) => (e.slot === toys.SLOT ? toys.addOwned(e.row) : creator.addOwned(e.slot, e.row)),
  chat(e) {
    if (state.muted.has(e.id)) return;
    addChat(state.pups.get(e.id)?.name ?? "Somebody", e.text);
    speak(e.id, e.text);
  },
  toy(e) {
    const news = toys.onToy(e);
    if (news === "rolled" && toys.isNear(e) && !state.muted.has(e.by)) {
      const who = e.by === state.me ? "You" : state.pups.get(e.by)?.name ?? "Somebody";
      // Not before the dice have come to rest.
      setTimeout(() => addChat(who, `rolled ${e.faces[0]} and ${e.faces[1]}.`, "news"), 750);
    }
    if (news === "turn" && document.hidden) document.title = "Your move! Pup goes fishing";
  },
  toygone: (e) => toys.onGone(e.owner),
  toyopen: (e) => toys.show(e.owner),
  weather(e) {
    state.raining = e.raining;
  },
};

net.listen(
  (e) => handlers[e.t]?.(e),
  () => {
    if (!state.playing) {
      net.stop();
      $("#starterror").textContent = "The lake cannot be reached right now. Please try again.";
      $("#play").disabled = false;
      return;
    }
    forgetPups();
    $("#offline").hidden = false;
  },
);

// --- buttons ---------------------------------------------------------------

function showActions() {
  const act = $("#act");
  const now = state.bite || state.reel;
  setIcon($("#act i"), now ? "reel" : "cast");
  act.setAttribute("aria-label", state.reel ? "Now!" : state.bite ? "Reel in" : "Cast");
  act.hidden = state.line && !now;
  act.classList.toggle("hot", now);
  $("#pull").hidden = !state.line || now;
  const hint = $("#hint");
  hint.classList.toggle("calm", !now);
  hint.textContent = state.reel
    ? "Hit the green part three times!"
    : state.bite
      ? "Something bites!"
      : state.line
        ? "Your pup keeps fishing on its own."
        : "";
}

function act() {
  pup.act();
  net.pump();
}

function run(name, ...values) {
  pup[name](...values);
  net.pump();
}

$("#act").onclick = act;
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

// A mouse click must not leave a button focused, or Space would press it.
for (const place of ["#hud", "#toy"]) {
  $(place).addEventListener("mousedown", (e) => {
    if (e.target.closest("button")) e.preventDefault();
  });
}

const say = $("#say");
$("#chat form").onsubmit = (e) => {
  e.preventDefault();
  if (say.value.trim()) {
    pup.say(put(say.value));
    net.pump();
  }
  say.value = "";
  say.blur();
};

function showSound() {
  setIcon($("#mute i"), sound.isOn() ? "horn" : "hush");
  $("#mute").setAttribute("aria-pressed", !sound.isOn());
}
$("#mute").onclick = () => { sound.toggle(); showSound(); };
showSound();

const openOptions = () => options.open({ onSound: showSound, askCode });
const windows = { creator: openCreator, book: book.open, toys: toys.open, people: openPeople, options: openOptions };
toys.connect((id) => state.pups.get(id)?.name ?? "Somebody");
for (const button of document.querySelectorAll("[data-open]")) {
  button.onclick = () => windows[button.dataset.open]();
}

function openCreator() {
  creator.open({ playing: true, name: state.pups.get(state.me)?.name ?? "" });
}

function showPeople() {
  $("#online").textContent = state.pups.size;
  if ($("#people").open) fillPeople();
}

function fillPeople() {
  const cards = [...state.pups].map(([id, p]) => {
    const muted = state.muted.has(id);
    return el(muted ? "li.hushed" : "li", {}, face(id), el("span", {}, p.name),
      id === state.me ? el("small", {}, "you") : el("button.tool", {
        type: "button", title: muted ? `Listen to ${p.name} again` : `Mute ${p.name}`,
        onclick: () => {
          if (muted) state.muted.delete(id); else state.muted.add(id);
          if (!muted) hush(p);
          fillPeople();
        },
      }, icon(muted ? "hush" : "horn")));
  });
  fill($("#people"), "Pups at the lake", el("ul.crowd.scroll", {}, cards),
    el("p.quiet", {}, "Muting hides somebody's messages, voice and boombox, for you only."));
}

function openPeople() {
  fillPeople();
  $("#people").showModal();
}

// --- the recovery code -------------------------------------------------------

/** What belongs to one pup in this browser. */
const KEPT = ["code", "name", "look"];
/** The pup from before another recovery code was tried. */
let spare = null;

function putBack(values) {
  KEPT.forEach((key, n) => saved.set(key, values[n]));
}

function askNew() {
  const name = saved.get("name", "your pup");
  fill($("#code"), "Start a new pup",
    el("p", {}, `This browser will forget ${name}. Keep the recovery code if you want to come back to it.`),
    el("div.row", {},
      el("button", { type: "button", onclick: () => copy(saved.get("code", "")) }, "Copy the code"),
      el("button.main", {
        type: "button",
        onclick: () => { putBack([null, null, null]); $("#code").close(); showStart(); },
      }, "Start a new pup")));
  $("#code").showModal();
}

function askCode() {
  const input = el("input", { placeholder: "XXXX-XXXX-XXXX-XXXX-XXXX-XXXX", spellcheck: false, autocomplete: "off", "aria-label": "Recovery code" });
  const had = saved.get("code");
  const form = el("form", {
    onsubmit: (e) => {
      e.preventDefault();
      if (!input.value.trim()) return;
      for (const d of document.querySelectorAll("dialog[open]")) d.close();
      net.stop();
      spare = KEPT.map((key) => saved.get(key));
      saved.set("code", input.value.trim());
      net.connect("");
    },
  },
    had && el("p", {}, "This browser already has a pup. Copy its code first in the options, or you will not get it back."),
    input, el("div.row", {}, el("button.main", {}, "Bring my pup back")));
  fill($("#code"), "Recovery code", form);
  $("#code").showModal();
}

// --- the start screen --------------------------------------------------------

const stage = creator.stage($("#startstage canvas"), true);

function showStart() {
  const name = saved.get("name");
  const known = Boolean(saved.get("code"));
  $("#nameline").hidden = known;
  $("#startlook").hidden = known;
  $("#newpup").hidden = !known;
  $("#play").textContent = known && name ? `Go fishing as ${name}` : "Go fishing";
  $("#play").disabled = false;
  const look = saved.get("look");
  if (!look || !creator.load(look)) pup.edit_dice();
  stage.run(() => start.contains("starting"));
}

$("#startdice").onclick = () => pup.edit_dice();
$("#startmake").onclick = () => creator.open({ playing: false, name: $("#name").value, onName: (n) => { $("#name").value = n; } });
$("#usecode").onclick = askCode;
$("#newpup").onclick = askNew;
$("#join").onsubmit = (e) => {
  e.preventDefault();
  $("#play").disabled = true;
  $("#starterror").textContent = "";
  sound.unlock();
  net.connect($("#name").value);
};

// --- keys and mouse ----------------------------------------------------------

const WALK = {
  KeyW: 1, ArrowUp: 1, KeyS: 2, ArrowDown: 2, KeyA: 4, ArrowLeft: 4, KeyD: 8, ArrowRight: 8,
};
const held = new Set();
const sendKeys = () => pup.set_keys([...held].reduce((all, k) => all | WALK[k], 0));

function releaseKeys() {
  held.clear();
  sendKeys();
}

const SHORTCUTS = {
  Space: act,
  KeyR: () => run("pull_in"),
  KeyX: () => run("toggle_sit"),
  KeyC: openCreator,
  KeyB: () => book.open(),
  KeyP: openPeople,
  KeyT: () => toys.open(),
  KeyO: openOptions,
  KeyM: () => $("#mute").click(),
  Enter: () => say.focus(),
};

addEventListener("keydown", (e) => {
  lastInput = performance.now();
  if (!state.playing || e.ctrlKey || e.metaKey || e.altKey) return;
  // The panel of a toy stays open next to the game.
  if (document.querySelector("dialog:modal")) return;
  const typing = e.target.matches("input, textarea, select");
  if (e.code === "Escape") {
    showEmotes(false);
    toys.close();
    e.target.blur();
  }
  if (typing) return;
  if (WALK[e.code]) {
    held.add(e.code);
    sendKeys();
    e.preventDefault();
    return;
  }
  // Space and Enter keep working on a button reached with Tab.
  if (e.repeat || (e.target.matches("button") && (e.code === "Space" || e.code === "Enter"))) return;
  const digit = /^(?:Digit|Numpad)([1-8])$/.exec(e.code);
  if (digit) run("emote", digit[1] - 1);
  else if (SHORTCUTS[e.code]) SHORTCUTS[e.code]();
  else return;
  e.preventDefault();
});
addEventListener("keyup", (e) => {
  if (held.delete(e.code)) sendKeys();
});
addEventListener("blur", releaseKeys);
document.addEventListener("focusin", (e) => {
  if (e.target.matches("input")) releaseKeys();
});

world.addEventListener("pointerdown", (e) => {
  if (!state.playing || e.button !== 0) return;
  lastInput = performance.now();
  say.blur();
  showEmotes(false);
  run("click", Math.floor(e.clientX / size.scale), Math.floor(e.clientY / size.scale));
});
addEventListener("pointermove", (e) => {
  lastInput = performance.now();
  const over = e.target === world && e.pointerType === "mouse";
  mouse = over ? [Math.floor(e.clientX / size.scale), Math.floor(e.clientY / size.scale)] : null;
}, { passive: true });
addEventListener("pointerdown", () => sound.unlock(), { capture: true });
addEventListener("resize", fit);
document.addEventListener("visibilitychange", backAgain);

fit();
showStart();
showActions();
requestAnimationFrame(loop);
