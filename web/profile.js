// What a pup shows of itself: the title under its name, a line it says and its
// three best fish. This is the player's own; the "Me" tab of the creator is
// built here as well. In the Rust code a title is called a byname.

import { catalog, fishPicture, pup, put, text } from "./wasm.js";
import { el, icon, length, refill, toast } from "./dom.js";
import { online, pump } from "./net.js";

/** The title that follows the last fish. */
export const SMELLS = 0;
const NONE = 255;

/** `byname` is a row of `catalog.bynames`, `shows` a list of [species, best
 *  size, shiny]. */
let own = { byname: NONE, smells: "", says: "", shows: [] };
/** The titles the player has, by their row: { ms, friend }, newest last. */
const mine = new Map();

/** The title that stands under the name of a pup, or "". */
export const titleOf = ({ byname, smells }) => (byname === SMELLS ? smells : catalog.bynames[byname]?.[0] ?? "");
/** As it stands under a name. */
export const framed = (title) => title && `«${title}»`;
const textOf = (row) => titleOf({ byname: row, smells: own.smells });

/** Set by main.js: opens the fish book at a fish. */
let openFish = () => {};
export function connect(it) { openFish = it.openFish; }

const watchers = [];
/** Calls `update` whenever something here changed. */
export const watch = (update) => void watchers.push(update);
const changed = () => watchers.forEach((update) => update());

export function start(list) {
  mine.clear();
  for (const [row, ms, friend] of list.sort((a, b) => a[1] - b[1])) mine.set(row, { ms, friend });
}

/** The server told what the own pup shows. `joined` is true when the pup has
 *  just come to the lake. */
export function update({ byname, smells, says, shows }, joined) {
  own = { byname, smells, says, shows };
  // What was written without a connection is sent now.
  if (joined && wanted !== null) sendLine();
  else wanted = null;
  changed();
}

/** Returns whether it is the first title of all. */
export function earn({ row, ms, friend }) {
  mine.set(row, { ms, friend });
  changed();
  return mine.size === 1;
}

function tell(send) {
  if (!online()) return void toast("No connection. Try it again in a moment.");
  send();
  pump();
}

const wear = (row) => row !== own.byname && tell(() => pup.wear(row));

/** Whether others see this fish when they click the own pup. */
export const isShown = (species) => own.shows.some(([id]) => id === species);

/** One fish is always shown, so the last one cannot be taken away. */
export const isLast = (species) => own.shows.length === 1 && isShown(species);

/** Puts a fish in front of the others, or takes it away again. */
export function show(species) {
  const others = own.shows.map(([id]) => id).filter((id) => id !== species);
  const all = isShown(species) ? others : [species, ...others].slice(0, 3);
  tell(() => pup.show_fish(put(new Uint8Array(new Uint16Array(all).buffer))));
}

/** A fish with a glint if one of its kind was shiny. */
export function fishButton([species, best, shiny], onclick) {
  const { name } = catalog.fish[species];
  return el("button.bare.trophy", { type: "button", title: `${name}, ${length(best)}`, "data-key": `fish ${species}`, onclick },
    fishPicture(species), shiny && icon("sparkle"));
}

// --- the tab "Me" --------------------------------------------------------------

/** The line as it was written, until the server has it. */
let wanted = null;

function sendLine() {
  pup.set_says(put(wanted));
  pump();
}

const line = el("input", {
  maxLength: catalog.maxSays, placeholder: "ask me about the shark", autocomplete: "off", "aria-label": "What your pup says when somebody clicks it", enterKeyHint: "done",
  onchange: () => keep(),
  onkeydown(e) {
    if (e.key !== "Enter" || e.isComposing) return;
    e.preventDefault();
    line.blur();
  },
});

/** Sends the line once it is written. */
export function keep() {
  const says = line.value.replace(/\s+/g, " ").trim();
  if (!line.isConnected || says === (wanted ?? own.says)) return;
  wanted = says;
  if (online()) sendLine();
  else toast("No connection. Your line is kept until the lake is back.");
}

const when = ({ ms, friend }) => [
  ms > 0 && new Date(ms).toLocaleDateString("en-GB", { day: "numeric", month: "long" }), friend && `with ${friend}`,
].filter(Boolean).join(", ");

/** What could be earned next. It stays the same for the day. */
function riddle() {
  const open = catalog.bynames.map(([, hint, counts], row) => ({ hint: !counts && hint, row })).filter(({ hint, row }) => hint && !mine.has(row));
  return open[Math.floor(Date.now() / 86_400_000) % open.length]?.hint;
}

/** So many titles that come by counting are shown. */
const AHEAD = 6;

const list = el("div.aboutme");

function draw() {
  const plank = (row, name, note) => el("button.slot.choice.mytitle", {
    type: "button", "aria-pressed": own.byname === row, "data-key": `title ${row}`, onclick: () => wear(row),
  }, el("span", {}, name), note && el("small", {}, note));
  const next = JSON.parse(text(pup.milestones())).slice(0, AHEAD);
  const hint = riddle();
  refill(list,
    own.shows.length > 0 && el("div.trophies", {}, own.shows.map((fish) => fishButton(fish, () => openFish(fish[0]))),
      el("p.quiet", {}, "Others see these fish. Choose them in the fish book.")),
    mine.size > 0 && el("div.mytitles", {},
      [...mine].reverse().map(([row, it]) => plank(row, textOf(row), own.byname === row && when(it))),
      plank(NONE, "No title")),
    next.length > 0 && el("div.ahead", {}, el("h3", {}, "Titles ahead"), next.map(([row, has, needs]) => el("div.milestone", {},
      el("b", {}, textOf(row)), el("small", {}, catalog.bynames[row][1], el("span", {}, `${has} / ${needs}`)),
      el("i.way", { style: `--done: ${has / needs}` })))),
    hint && el("p.riddle", {}, mine.size ? "Another title: " : "Your first fish brings your first title. Another one: ", el("i", {}, hint)));
}
watch(() => {
  if (!list.isConnected) return;
  draw();
  if (document.activeElement !== line) line.value = wanted ?? own.says;
});

/** The parts of the tab, as the creator wants them. */
export function tab() {
  draw();
  line.value = wanted ?? own.says;
  return { side: 0, head: [el("label.tells", {}, icon("talk"), line)], list };
}
