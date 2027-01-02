// Options and help: loudness, the pup's voice, the keys and the recovery code.

import { catalog, face, pup } from "./wasm.js";
import { $, copy, el, fill, icon, refill, saved } from "./dom.js";
import { online, pump } from "./net.js";
import { plan } from "./voice.js";
import * as sound from "./sound.js";

const dialog = $("#options");
/** What to do and with which keys; words stand between them. */
const KEYS = [
  ["Menu", "Tab", "or the paw"],
  ["Walk", "W", "A", "S", "D", "or a click"],
  ["Cast and reel in", "Space", "or a click"],
  ["Pull the line in", "R"],
  ["Sit or stand", "X"],
  ["Chat", "Enter"],
  ["Emotes", "1", "to", "8"],
  ["Pup beside you", "E", "or a click"],
  ["The sleeper's ear", "E", "or a click"],
  ["Answer a pup", "Y", "or", "N"],
  ["Slip out, or let go", "L"],
  ["Your pup, book", "C", "B"],
  ["Toys, who is here", "T", "P"],
  ["Isles, building", "I", "H"],
  ["Sound, options", "M", "O"],
];
const BUILDING = [
  ["Drawers", "1", "to", "7"],
  ["Hand, broom", "V", "X"],
  ["Turn it, wider brush", "R", "B"],
  ["Another look", "the wheel"],
  ["Move the view", "W", "A", "S", "D"],
  ["Drag the view", "right button"],
  ["Empty the hand", "Esc", "or right click"],
  ["Undo, redo", "Ctrl", "Z", "Y"],
  ["Copy, take away", "Ctrl", "D", "Del"],
  ["Done", "H"],
];
const isKey = (word) => word.length === 1 || ["Space", "Enter", "Tab", "Ctrl", "Esc", "Del"].includes(word);
const table = (keys) => el("dl.keys", {}, keys.map(([what, ...how]) => [
  el("dt", {}, what), el("dd", {}, how.map((word) => el(isKey(word) ? "kbd" : "span", {}, word)))]));
/** The pictures of the voices, in the order of `KINDS` in voice.rs. */
const LOOKS = ["soft", "chirpy", "airy", "gruff", "kazoo", "squeaky"];

const SAYINGS = [
  "Hello! Is this seat free?",
  "Ooh, something bites!",
  "Nice evening, isn't it?",
  "One more fish and then I work. Really.",
  "Who wants to play chess?",
];

let voice = [0, 50, 50, 50];
let timer = 0;
let hush = null;
let saying = 0;
let said = 0;
let me = 0;
const mouth = el("div.porthole");
/** The tab that is open, and was when the window was closed. */
let leaf = 0;

export function setMe(id) {
  me = id;
}

/** The voice was changed while nobody could hear about it. */
let untold = false;
/** It was the voice of another pup. */
export const forgetVoice = () => { untold = false; };

export function setVoice(next) {
  if (untold) return save();
  // While the window is open, the sliders know better.
  if (!dialog.open) voice = next;
}

function hear(text = SAYINGS[said++ % SAYINGS.length]) {
  hush?.();
  const spoken = plan(text, voice);
  hush = sound.say(spoken, voice);
  const mine = ++saying;
  const since = performance.now();
  // The pup in the window moves its mouth with every syllable.
  const move = () => {
    if (mine !== saying) return;
    const at = (performance.now() - since) / 1000;
    mouth.replaceChildren(face(me, spoken.notes.some((n) => at >= n.at && at < n.at + n.long * 0.6) ? 1 : 0));
    if (at < spoken.long && dialog.open) setTimeout(move, 50);
  };
  move();
}

function save() {
  clearTimeout(timer);
  timer = 0;
  untold = !online();
  if (untold) return;
  pup.set_voice(...voice);
  pump();
}

/** Everybody hears the change, but not every step of a slider. */
function change(at, value) {
  voice = voice.with(at, value);
  clearTimeout(timer);
  timer = setTimeout(save, 600);
}

function slider(label, value, oninput, onchange, picture) {
  return el(picture ? "label.slider" : "label.slider.plainer", {}, picture && icon(picture), label, el("input", {
    type: "range", min: 0, max: 100, value,
    oninput: (e) => oninput(Number(e.target.value)), onchange,
  }));
}

function voiceSection() {
  const section = el("section");
  const render = () => {
    mouth.replaceChildren(face(me));
    refill(section,
      el("h3", {}, "Your voice"),
      el("div.kinds", {}, catalog.voices.map((name, n) => el("button.slot", {
        type: "button", "aria-pressed": voice[0] === n,
        onclick: () => { change(0, n); render(); hear(); },
      }, icon(LOOKS[n]), name))),
      el("div.singer", {}, mouth,
        el("div", {}, [["Pitch", 1], ["Speed", 2], ["Melody", 3]].map(([label, at]) =>
          slider(label, voice[at], (value) => change(at, value), () => hear("Hello there!"))))),
      el("div.row", {},
        el("button.sun", { type: "button", onclick: () => hear() }, icon("talk"), "Hear it"),
        el("button", {
          type: "button",
          onclick: () => {
            const some = (low, high) => Math.round(low + Math.random() * (high - low));
            change(0, some(0, catalog.voices.length - 1));
            [[1, 10, 95], [2, 25, 85], [3, 15, 95]].forEach(([at, low, high]) => change(at, some(low, high)));
            render();
            hear();
          },
        }, icon("dice"), "Surprise me")),
    );
  };
  render();
  return section;
}

/** Pups that want to be left alone say no by themselves, see together.js. */
function askSwitch() {
  const node = el("button.switch", {
    type: "button", "aria-pressed": !saved.get("alone", false),
    onclick: () => {
      saved.set("alone", !saved.get("alone", false));
      node.setAttribute("aria-pressed", !saved.get("alone", false));
    },
  }, "Pups may ask me for hugs, leashes and the like, or to visit");
  return node;
}

export function open({ onSound, askCode }) {
  const loud = (label, name, picture, after) => slider(label, sound.volume(name) * 100, (value) => {
    sound.setVolume(name, value / 100);
    onSound();
  }, after, picture);
  const code = el("output.secret", {}, "Hidden");
  const leaves = [
    ["Sound", "horn", () => [
      el("section", {}, el("h3", {}, "How loud"),
        loud("Music", "music", "note"), loud("Nature", "nature", "tree"),
        loud("Effects", "effects", "spark", () => sound.play("hit")), loud("Voices", "voices", "talk", () => hear("Hello there!"))),
      voiceSection()]],
    ["Keys", "keys", () => [
      el("section", {}, el("h3", {}, "At the lake"), table(KEYS)),
      el("section", {}, el("h3", {}, "At the workbench"), table(BUILDING))]],
    ["Your pup", "paw", () => [
      el("section", {}, el("h3", {}, "Other pups"), askSwitch()),
      el("section", {}, el("h3", {}, "Recovery code"),
        el("p", {}, "Brings your pup to another browser. Whoever has it can play as you."),
        el("div.row", {}, code,
          el("button", { type: "button", onclick: () => { code.textContent = saved.get("code", "No code is saved here"); } }, "Show"),
          el("button", { type: "button", onclick: () => copy(saved.get("code", "")) }, "Copy")),
        el("div.row", {}, el("button", { type: "button", onclick: askCode }, "Use another code")))]],
  ];
  const panel = el("div.panel");
  const tabs = leaves.map(([name, picture], n) => el(name === "Keys" ? "button.forkeys" : "button", { type: "button", onclick: () => turnTo(n) }, icon(picture), el("span", {}, name)));
  function turnTo(n) {
    leaf = n;
    tabs.forEach((tab, k) => {
      tab.setAttribute("aria-pressed", k === n);
      tab.tabIndex = k === n ? 0 : -1;
    });
    panel.replaceChildren(el("div.columns.scroll", {}, leaves[n][2]()));
  }
  const nav = el("nav.tabs", {
    "aria-label": "Options",
    onkeydown(e) {
      const by = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -1, ArrowDown: 1 }[e.key];
      if (!by) return;
      e.preventDefault();
      const seen = tabs.filter((tab) => tab.offsetParent);
      const to = seen[seen.indexOf(tabs[leaf]) + by];
      if (!to) return;
      turnTo(tabs.indexOf(to));
      to.focus();
    },
  }, tabs);
  fill(dialog, "Options", el("div.leaf", {}, nav, panel));
  turnTo(leaf);
  dialog.showModal();
}

dialog.addEventListener("close", () => {
  if (timer) save();
});
