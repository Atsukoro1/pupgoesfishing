// Listening together: the little screen that hangs over the lake while the
// headphones are on, and the list of songs. The server tells which song plays
// since when (crates/server/src/game/jukebox.rs); the song itself comes from
// YouTube, in a frame of its own. Nothing is loaded from there before the
// player puts headphones on.

import { pup, put } from "./wasm.js";
import { $, el, icon, refill, saved, toast } from "./dom.js";
import * as sound from "./sound.js";

const HOST = "https://www.youtube-nocookie.com";
/** On an address that is only a number the frame sits in a page of its own, see
 *  tv.html. */
const LENT = location.hostname === "127.0.0.1" && `http://localhost:${location.port}`;
const FROM = LENT || HOST;
/** So many seconds a browser may be beside the others. */
const DRIFT = 1;

const box = $("#jukebox");
/** Set by main.js: { me, run(name, ...values), leave(), isJukebox(owner), news(who, text) }. */
let game;
/** What the server said last: { owner, mine, name, songs: [[n, video, by, may]], pups }. */
let room = null;
/** When the first song began, on the clock of this page. */
let since = 0;
let open = false;
/** The next news opens the list, because the player asked for it. */
let wants = false;

// --- what YouTube calls its songs ------------------------------------------------

/** The number of the video in whatever somebody copies there, or "". */
export function videoIn(words) {
  const link = /(?:https?:\/\/)?(?:[\w-]+\.)*(?:youtube(?:-nocookie)?\.com|youtu\.be)\/\S+/i.exec(words)?.[0];
  if (!link) return "";
  const url = new URL(/^https?:/i.test(link) ? link : `https://${link}`);
  const [, first, second] = url.pathname.split("/");
  const id = /(^|\.)youtu\.be$/i.test(url.hostname) ? first
    : ["shorts", "embed", "live", "v"].includes(first) ? second : url.searchParams.get("v");
  return /^[\w-]{11}$/.test(id ?? "") ? id : "";
}

/** The names of songs by their number: { title, by }, or null if YouTube does
 *  not give them away. */
const names = new Map();
function nameOf(video) {
  if (!names.has(video)) {
    const link = encodeURIComponent(`https://www.youtube.com/watch?v=${video}`);
    names.set(video, fetch(`https://www.youtube.com/oembed?format=json&url=${link}`, { credentials: "omit" })
      .then(async (answer) => {
        if (!answer.ok) return { gone: answer.status < 500 && answer.status !== 429 };
        const { title, author_name: by } = await answer.json();
        return { title: String(title), by: String(by).replace(/ - Topic$/, "") };
      })
      .catch(() => ({})));
    names.get(video).then((name) => { if (!name.title && !name.gone) setTimeout(() => names.delete(video), 20_000); });
  }
  return names.get(video);
}

/** Writes the name of a song into a node as soon as it is known. */
function title(node, video, otherwise = "A song") {
  if (node.dataset.video === video) return;
  node.dataset.video = video;
  node.textContent = "…";
  nameOf(video).then((name) => { if (node.dataset.video === video) node.textContent = name.title ?? otherwise; });
}

// --- the frame ---------------------------------------------------------------------

const screen = el("div.screen");
let frame = null;
/** The song in the frame: { n, video, told, failed, moved }. */
let now = null;
let ready = false;
let plays = false;
let hello = 0;

const say = (message) => frame?.contentWindow?.postMessage(JSON.stringify({ id: 1, channel: "widget", ...message }), FROM);
const order = (func, ...args) => say({ event: "command", func, args });
const loud = () => (sound.isOn() ? saved.get("jukebox", 60) : 0);
const at = () => Math.max(0, (performance.now() - since) / 1000);

function begin(song) {
  const [n, video] = song;
  now = { n, video, told: false, failed: false, moved: performance.now() };
  if (frame && ready) return order("loadVideoById", { videoId: video, startSeconds: at() });
  stop();
  const ways = new URLSearchParams({
    autoplay: 1, controls: 0, disablekb: 1, fs: 0, iv_load_policy: 3, playsinline: 1, rel: 0, enablejsapi: 1, origin: LENT || location.origin, start: Math.floor(at()),
  });
  const src = `${HOST}/embed/${video}?${ways}`;
  frame = el("iframe", {
    title: "The song that plays", allow: "autoplay; encrypted-media", referrerPolicy: "strict-origin-when-cross-origin", src: LENT ? `${LENT}/tv.html#${encodeURIComponent(src)}` : src,
  });
  now = { n, video, told: false, failed: false, moved: performance.now() };
  screen.replaceChildren(frame);
  // The frame answers only after it was spoken to, and not before it is there.
  frame.addEventListener("load", () => {
    clearInterval(hello);
    if (!ready) hello = setInterval(() => say({ event: "listening" }), 250);
  });
}

function stop() {
  clearInterval(hello);
  frame?.remove();
  [frame, now, ready] = [null, null, false];
  playing(false);
}

function playing(on) {
  plays = on;
  sound.setHeadphones(on && loud() > 0);
  box.classList.toggle("plays", on);
}

addEventListener("message", ({ origin, source, data }) => {
  if (origin !== FROM || !frame || source !== frame.contentWindow) return;
  let news;
  try { news = JSON.parse(data); } catch { return; }
  if (!ready) {
    ready = true;
    clearInterval(hello);
    for (const what of ["onError", "onStateChange"]) order("addEventListener", what);
    tuned = loud();
    order("setVolume", tuned);
    order("unMute");
    // Another song may have begun while the frame was loading.
    const first = room?.songs[0];
    if (first && now && first[0] !== now.n) begin(first);
  }
  if (news.event === "onError") return fails();
  const info = news.info;
  if (!now || !info || typeof info !== "object") return;
  if (info.videoData?.video_id) now.shown = info.videoData.video_id;
  if (now.shown && now.shown !== now.video) return;
  if (info.videoData?.isLive) return fails();
  if (info.playerState !== undefined) playing(info.playerState === 1);
  if (info.duration > 0 && plays && !now.told) {
    now.told = true;
    game.run("juke", 1, now.n, Math.ceil(info.duration));
  }
  // Somebody who came later, or whose line was slow, catches up with the others.
  if (plays && info.currentTime !== undefined && Math.abs(info.currentTime - at()) > DRIFT && performance.now() - now.moved > 4000) {
    now.moved = performance.now();
    order("seekTo", at(), true);
  }
});

function fails() {
  if (!now || now.failed) return;
  now.failed = true;
  playing(false);
  under.textContent = "It does not play for you.";
  game.run("juke", 2, now.n, 0);
}

// Keys that go into the frame would never reach the pup.
addEventListener("blur", () => setTimeout(() => { if (frame && document.activeElement === frame) game.leave(); }, 300));

// --- the box -------------------------------------------------------------------------

const press = (what, label, picture, onclick) => el(what, { type: "button", "aria-label": label, title: label, onclick }, icon(picture));
const name = el("b.song");
const under = el("small");
const more = press("button.tool.fold", "The songs", "note", () => show(!open));
const off = press("button.tool.coral", "Take the headphones off", "close", () => { game.run("juke", 3, 0, 0); leave(); });
const field = el("input", { type: "text", placeholder: "Paste a YouTube Music link", "aria-label": "A link to a song", autocomplete: "off", spellcheck: false, maxLength: 400 });
const list = el("ol.songs");
const ears = el("div.ears");
const volume = el("input", {
  type: "range", min: 0, max: 100, "aria-label": "How loud", value: saved.get("jukebox", 60),
  oninput: () => { saved.set("jukebox", Number(volume.value)); tune(); },
});
const form = el("form.adds", { onsubmit: (e) => { e.preventDefault(); add(); } }, field, el("button.main", {}, "Add"));
box.append(screen, el("div.what", {}, el("div", {}, name, under), more, off),
  el("div.rest", {}, form, list, el("label.loud", {}, icon("sound"), volume), ears));

/** The sound of the game was turned on or off, or the slider moved. */
let tuned = null;
export function tune() {
  if (!frame || loud() === tuned) return;
  tuned = loud();
  order("setVolume", loud());
  playing(plays);
}

function leave() {
  show(false);
  game.leave();
}

async function add() {
  const words = field.value.trim();
  if (!words) return field.focus();
  const video = videoIn(words);
  if (!video) return void toast(/list=/.test(words) ? "That is a whole playlist. Copy the link of one song." : "That is no link to a song on YouTube.");
  field.value = "";
  const known = await nameOf(video);
  if (known.gone) return void toast("YouTube does not let that song be played here.");
  if (room) game.run("add_song", put(video));
}
// A link that is pasted is a song that is wanted.
field.addEventListener("paste", () => setTimeout(() => { if (videoIn(field.value)) add(); }));
field.addEventListener("keydown", (e) => {
  e.stopPropagation();
  if (e.code === "Escape") leave();
});

function show(on) {
  open = on;
  box.classList.toggle("open", on);
  more.setAttribute("aria-expanded", on);
  if (!on && box.contains(document.activeElement)) document.activeElement.blur();
}

function paint() {
  const [first, ...next] = room.songs;
  box.classList.toggle("silent", !first);
  if (first) title(name, first[1]);
  else {
    delete name.dataset.video;
    name.textContent = "Nothing plays yet";
  }
  under.textContent = first ? `from ${first[2]}` : room.mine ? "Your jukebox" : `${room.name}'s jukebox`;
  const row = ([n, video, by, may], k) => {
    const words = el("b");
    title(words, video);
    return el(k ? "li" : "li.on", {},
      el("img", { src: `https://i.ytimg.com/vi/${video}/default.jpg`, alt: "", loading: "lazy", referrerPolicy: "no-referrer" }),
      el("div", {}, words, el("small", {}, k ? by : `${by}, playing now`)),
      may && press("button.tool", k ? "Take it out" : "Skip it", k ? "close" : "right", () => game.run("juke", 0, n, 0)));
  };
  refill(list, first ? [first, ...next].map(row) : el("li.quiet", {}, "Copy a link in YouTube Music and paste it above. Everybody with headphones hears it."));
  refill(ears, icon("phones"), room.pups.map(([id, who]) => el("span", {}, id === game.me() ? "You" : who,
    room.mine && id !== game.me() && press("button.out", `Take the headphones from ${who}`, "close", () => game.run("juke", 4, id, 0)))));
}

/** News from the server. `owner` is 0 when the headphones are off. */
export function onRoom(e) {
  heard = performance.now();
  if (!e.owner) return clear();
  const before = room?.owner === e.owner ? room : null;
  room = e;
  since = performance.now() - (e.at ?? 0);
  box.hidden = false;
  document.body.classList.add("listens");
  paint();
  if (before) {
    for (const [id, who] of e.pups) if (!before.pups.some((it) => it[0] === id)) game.news(who, "listens along.");
  }
  if (!before || wants) show(wants || !e.songs.length);
  wants = false;
  const first = e.songs[0];
  if (!first) stop();
  else if (now?.n !== first[0]) begin(first);
}

/** When the server last told of the room. */
let heard = 0;
/** The connection is new. The song goes on, if the headphones are still there. */
export function greet() {
  const then = performance.now();
  setTimeout(() => { if (room && heard < then) clear(); }, 3000);
}

export function clear() {
  stop();
  room = null;
  show(false);
  box.hidden = true;
  document.body.classList.remove("listens");
}

/** The pup stands before a toy. Returns whether it is a jukebox. */
export function press_(owner) {
  if (!game.isJukebox(owner)) return false;
  wants = true;
  game.run("take_headphones", owner);
  return true;
}
export { press_ as press };

export function connect(it) { game = it; }
