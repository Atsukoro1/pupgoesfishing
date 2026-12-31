// Toys: the shelf in the shop, the panel of a toy that is out, and the sign that
// stays when a board is folded away. The games run on the server; this file
// shows them and passes moves on.

import { catalog, picture, pup, take } from "./wasm.js";
import { $, ask, draw, el, fill, icon, number, toast } from "./dom.js";
import { HASTY, chessBoard, discUrl, fourBoard, pieceUrl, still, zoom } from "./pieces.js";
import { online, pump } from "./net.js";

export const SLOT = 5;
const [FOUR, BOOMBOX, CHESS] = [2, 3, 4];
const GAMES = { [FOUR]: "Four in a row", [CHESS]: "Chess" };
const shop = $("#toys");
const panel = $("#toy");
const say = $("#say");

/** The last news of every toy that is out, by its owner. */
const out = new Map();
const owned = new Set();
let coins = 0;
let me = 0;
let nameOf = () => "";
/** The owner of the toy in the panel. */
let shown = 0;
/** A move on its way to the server, with the board as it is after it. */
let sent = null;

function run(name, ...values) {
  if (!online()) return toast("The lake cannot be reached right now.");
  pup[name](...values);
  pump();
}

const pressed = { x: 0, y: 0, until: 0 };
/** The second press at the same place is not meant for what comes to light when
 *  the first one took a window or a board away. */
export const once = () => { pressed.until = performance.now() + HASTY; };
// Every window, however it was closed. The board folds itself away while a fish
// is reeled in, where every press counts.
document.addEventListener("close", (e) => { if (e.target !== panel && !document.body.classList.contains("hooked")) once(); }, { capture: true });
for (const type of ["pointerdown", "click"]) {
  addEventListener(type, (e) => {
    const near = Math.hypot(e.clientX - pressed.x, e.clientY - pressed.y) < 24;
    if (near && performance.now() < pressed.until) {
      e.stopPropagation();
      e.preventDefault();
    } else if (type === "pointerdown") [pressed.x, pressed.y] = [e.clientX, e.clientY];
  }, { capture: true });
}

export function connect(names) { nameOf = names; }

export function start(id, list) {
  const game = seated();
  if (game?.started && game.outcome === null) toast("The connection was lost, and the game with it.");
  me = id;
  owned.clear();
  for (const [slot, row] of list) if (slot === SLOT) owned.add(row);
  clear();
}

/** Somewhere else there are other toys, or none. */
export function clear() {
  out.clear();
  forget();
  close();
  paintSign();
  paintShop();
}

// --- who plays with whom ---------------------------------------------------------

const seatOf = (toy) => (toy.seats ? toy.seats.indexOf(me) : -1);
const freeSeat = (toy) => toy.seats?.includes(0);
const rivalOf = (toy) => nameOf(toy.seats[1 - seatOf(toy)]);
/** Whether two pups are in the middle of a game. */
const isRunning = (toy) => !!toy.seats && !freeSeat(toy) && toy.started && toy.outcome === null;
/** Whoever sits alone plays both sides. */
const mayPlay = (toy) => seatOf(toy) >= 0 && toy.outcome === null && (seatOf(toy) === toy.turn || freeSeat(toy));
/** The board the player sits at. */
const seated = () => [...out.values()].find((toy) => seatOf(toy) >= 0);

/** Whether walking off now would end a game with somebody else. */
export function guard() {
  const toy = seated();
  return !!toy && isRunning(toy);
}

/** Asks. A second press neither answers at once nor goes through to the lake. */
async function sureOf(...question) {
  once();
  const yes = await ask(...question);
  once();
  return yes;
}

/** Asks before a game with somebody else is lost. */
async function mayLeave() {
  return !guard() || sureOf(`Leave the game with ${rivalOf(seated())}?`, "Leave", "Stay");
}

// --- news from the server ----------------------------------------------------------

/** When somebody left a game. Whoever goes home takes the board along, which
 *  is no second piece of news. */
let left = -HASTY;

/** Tells the player what the other one does. */
function tell(before, now) {
  if (!before?.seats || seatOf(before) < 0) return;
  if (before.kind !== now.kind) return void (now.owner !== me && toast(`${nameOf(now.owner)} packed the board up.`));
  if (seatOf(now) < 0) return;
  const [had, has] = [before, now].map((toy) => toy.seats[1 - seatOf(toy)]);
  if (had && !has && before.outcome === null && before.started) {
    left = performance.now();
    toast(`${nameOf(had)} left the game.`);
  }
  if (has && !had) toast(`${nameOf(has)} sits down to play.`);
  if (!has || !had) return;
  const same = String(before.cells) === String(now.cells);
  if (before.outcome === null && now.outcome === seatOf(now) && same) toast(`${nameOf(has)} gave up.`);
  if (before.outcome !== null && now.outcome === null) toast("A new game begins!");
}

/** Returns what happened if it is worth telling. */
export function onToy(e) {
  const before = out.get(e.owner);
  out.set(e.owner, e);
  if (sent?.owner === e.owner && (before?.kind !== e.kind || String(before.cells) !== String(e.cells) || e.outcome !== null)) forget();
  if (e.owner === me && before?.kind !== e.kind) paintShop();
  tell(before, e);
  // Nobody wants to sit down to a game that somebody else has lost.
  if (seatOf(e) >= 0 && e.outcome !== null && before?.kind === e.kind && seatOf(before) < 0) run("toy_act", e.owner, 2);
  if (panel.open && shown === e.owner) {
    const stoodUp = before?.seats && seatOf(before) >= 0 && seatOf(e) < 0;
    if (before?.kind !== e.kind || stoodUp) close();
    else paintPanel();
  }
  const turn = e.seats && mayPlay(e) && !freeSeat(e) && (before?.turn !== e.turn || freeSeat(before) || before.outcome !== null);
  const ended = seatOf(e) >= 0 && e.outcome !== null && before?.outcome === null;
  paintSign(turn || ended);
  // A new boombox asks for a tape.
  if (e.owner === me && e.kind === BOOMBOX && before?.kind !== BOOMBOX) show(me);
  if (e.rolls !== undefined && before?.kind === e.kind && before.rolls !== e.rolls) return "rolled";
  if (turn) return "turn";
}

export function onGone(owner) {
  const toy = out.get(owner);
  if (toy && owner !== me && seatOf(toy) >= 0 && performance.now() - left > HASTY) toast(`${nameOf(owner)} packed the board up.`);
  out.delete(owner);
  if (sent?.owner === owner) forget();
  if (panel.open && shown === owner) close();
  if (owner === me) paintShop();
  paintSign();
}

/** The boombox that is heard here, for sound.js. */
export function boombox(isMuted) {
  let best = { tape: -1, loud: 0, pan: 0 };
  for (const toy of out.values()) {
    if (toy.kind !== BOOMBOX || toy.tape < 0 || isMuted(toy.owner)) continue;
    const far = pup.far_from(toy.x, toy.y);
    const loud = Math.max(0, Math.min(1, (340 - far) / 270));
    if (loud > best.loud) best = { tape: toy.tape, loud, pan: Math.max(-0.7, Math.min(0.7, pup.side_of(toy.x) / 260)) };
  }
  return best;
}

export const isNear = (toy) => pup.far_from(toy.x, toy.y) < 260;

// --- the shelf -----------------------------------------------------------------------

/** The drawing of a toy in the middle of its canvas. */
function portrait(kind) {
  const [w, h] = catalog.toySize;
  const from = picture(pup.draw_toy(kind), [w, h]);
  const { data } = from.getContext("2d").getImageData(0, 0, w, h);
  const rows = Array.from({ length: h }, (_, y) => y).filter((y) => data.subarray(y * w * 4, (y + 1) * w * 4).some((v) => v));
  const canvas = el("canvas", { width: w, height: h, "aria-hidden": "true" });
  canvas.getContext("2d").drawImage(from, 0, Math.round((h - rows.at(-1) - 1 - rows[0]) / 2));
  return canvas;
}

/** The toy on the shelf that is being looked at. */
let looked = 0;
/** Built once, when the shop opens for the first time. */
let shelf = null;
/** After buying or packing up, a second click must not take the toy out. */
let resting = 0;

function buildShop() {
  shelf = {
    toys: catalog.toys.map(([name, price], kind) => el("button.toy", {
      type: "button", "aria-label": name, onclick: () => { looked = kind; paintShop(); },
    }, el("span.price", {}, number(price)), el("span.price.now", {}, "Out"), portrait(kind))),
    name: el("strong"),
    about: el("p.quiet"),
    act: el("button.big", { type: "button", onclick: () => { if (!resting) offerOf(looked).act(); } }),
    purse: el("span"),
    game: el("div.running", {}, el("span"), el("button.main", { type: "button", onclick: () => { once(); shop.close(); show(seated().owner); } }, "Back to the game")),
    note: el("p.quiet"),
  };
  fill(shop, "Toys",
    shelf.game,
    el("div.shelf", {}, shelf.toys),
    el("div.toycard", {}, el("div", {}, shelf.name, shelf.about), shelf.act),
    el("div.row.shopnote", {}, el("div.purse", {}, icon("coin"), shelf.purse),
      shelf.note));
}

/** What the large button does with a toy. */
function offerOf(kind) {
  const price = catalog.toys[kind][1];
  if (!owned.has(kind)) return { label: ["Buy ", icon("coin"), number(price)], look: "sun big", off: price > coins, act: () => buy(kind) };
  if (out.get(me)?.kind === kind) return { label: ["Pack up"], look: "big", act: () => sure(out.get(me), () => { rest(); packUp(); }) };
  return { label: ["Take out"], look: "main big", act: () => takeOut(kind) };
}

function buy(kind) {
  rest();
  run("buy", SLOT, kind);
}

function rest() {
  clearTimeout(resting);
  resting = setTimeout(() => { resting = 0; }, 600);
}

async function takeOut(kind) {
  const toy = seated();
  // Only one toy is out at a time, and a new board comes with a seat.
  const ends = toy && isRunning(toy) && (toy.owner === me || GAMES[kind]);
  if (ends && !await mayLeave()) return;
  if (!ends && !await sure(out.get(me))) return;
  once();
  shop.close();
  run("put_toy", kind);
}

const packUp = () => run("pack_toy");

/** Asks before others lose a game on the own board, then goes on. */
async function sure(toy, then) {
  const yes = !toy || !isRunning(toy) || await sureOf("A game is being played on your board. Pack it up?", "Pack up", "Leave it");
  if (yes) then?.();
  return yes;
}

function paintShop() {
  if (!shelf || !shop.open) return;
  shelf.toys.forEach((button, kind) => {
    button.setAttribute("aria-pressed", kind === looked);
    button.classList.toggle("notmine", !owned.has(kind));
    button.classList.toggle("isout", out.get(me)?.kind === kind);
  });
  const [name, price, about] = catalog.toys[looked];
  const short = !owned.has(looked) && price > coins ? ` You need ${number(price - coins)} more coins.` : "";
  write(shelf.name, name);
  write(shelf.about, about + short);
  write(shelf.purse, number(coins));
  write(shelf.note, `${owned.size < catalog.toys.length ? "Yours for good once bought. " : ""}Pups near you can play along.`);
  const { label, look, off } = offerOf(looked);
  // The button stays the same one, or a click on it could get lost.
  if (shelf.act.dataset.look !== look + looked) {
    shelf.act.dataset.look = look + looked;
    shelf.act.className = look;
    shelf.act.replaceChildren(...label);
  }
  shelf.act.disabled = !!off;
  const game = seated();
  shelf.game.hidden = !game;
  if (game) write(shelf.game.firstChild, story(game));
}

export function setCoins(n) {
  coins = n;
  paintShop();
}

export function addOwned(row) {
  owned.add(row);
  toast(`${catalog.toys[row][0]}: yours to keep!`);
  rest();
  paintShop();
}

/** With a game going on, the first look at the toys leads back to it. */
export function open() {
  const toy = seated();
  if (toy && toy.started && !panel.open) return show(toy.owner);
  if (!shelf) buildShop();
  looked = out.get(me)?.kind ?? looked;
  shop.showModal();
  // Or the first toy would be pressed by the next Space.
  shop.focus();
  paintShop();
}

// --- playing ----------------------------------------------------------------------------

const write = (node, text) => { if (node.textContent !== text) node.textContent = text; };

function forget() {
  clearTimeout(sent?.timer);
  sent = null;
}

/** When the last move was made, for hasty double clicks. */
let moved = 0;

/** Shows a move at once and keeps the board shut until the server has answered. */
function play(...move) {
  const toy = out.get(shown);
  if (sent || !mayPlay(toy) || performance.now() - moved < HASTY) return;
  if (!online()) return toast("The lake cannot be reached right now.");
  const timer = setTimeout(() => {
    forget();
    toast("That move did not arrive. Try it again.");
    paintPanel();
  }, 6000);
  moved = performance.now();
  sent = { owner: shown, toy: boards[toy.kind].after(toy, ...move), timer };
  run("toy_play", shown, move[0], move[1] ?? 0, move[2] ?? 0);
  paintPanel();
}

const boards = {
  [CHESS]: chessBoard({ moves: (from) => take(pup.toy_moves(shown, from)), play }),
  [FOUR]: fourBoard({ play }),
};

const winner = (toy) => {
  const id = toy.seats[toy.outcome];
  return id === me ? "You\u00a0win!" : `${id ? nameOf(id) : (toy.kind === CHESS ? ["White", "Black"] : ["Red", "Yellow"])[toy.outcome]}\u00a0wins!`;
};

function status(toy) {
  if (toy.outcome === 2) return "A draw!";
  // Long names have no room beside the buttons, and the winner's one is lit anyway.
  const lost = seatOf(toy) >= 0 && !freeSeat(toy) && toy.seats[toy.outcome] !== me;
  if (toy.outcome !== null) return (toy.check ? "Checkmate! " : "") + (lost ? "You\u00a0lost." : winner(toy));
  const check = toy.check ? "Check! " : "";
  if (seatOf(toy) < 0) return check + (freeSeat(toy) ? "One seat is free." : "You are watching.");
  if (freeSeat(toy)) return `${check}You play both sides.`;
  return check + (mayPlay(toy) ? "Your move." : `${rivalOf(toy)} is thinking.`);
}

/** The same in one line, for the sign. */
function story(toy) {
  const game = GAMES[toy.kind];
  if (freeSeat(toy)) return `${game}: the other seat is free`;
  if (toy.outcome !== null) return `${game}: ${toy.outcome === 2 ? "a draw!" : winner(toy).replace("You", "you")}`;
  return mayPlay(toy) ? `${game} with ${rivalOf(toy)}: your\u00a0move` : `${game}: ${rivalOf(toy)} is thinking`;
}

// --- the panel ----------------------------------------------------------------------------

const FOLD = draw("............/............/............/.....kk...../....kkkk..../...kkkkkk.../..kkk..kkk../.kkk....kkk./.kk......kk./............/............/............");
const players = [0, 1].map(() => el("div.player", {}, el("img", { alt: "" }), el("span")));
const statusLine = el("p.status", { role: "status" });
const tapes = catalog.tapes.map((name, n) => el("button.tape", {
  type: "button", onclick: () => { once(); run("toy_tape", shown, out.get(shown).tape === n ? -1 : n); },
  style: `--tape: var(--tape${n % 4}); --turned: var(--tape${n % 4}-turned)`,
}, name));
const note = el("p.quiet");
const goOn = el("button.main", { type: "button", onclick: () => onwards(out.get(shown))[1]() });
const leave = el("button.leave", { type: "button", onclick: () => { once(); if (exits(out.get(shown)).length > 1) showExits(ways.hidden); else exits(out.get(shown))[0].go(); } });
/** The ways to leave a board lie over it, away from everything that is harmless. */
const ways = el("div.card.ways", { hidden: true });
const closing = el("button.close", { type: "button", onclick: () => { once(); close(); } });
const kindShown = () => out.get(shown)?.kind;

/** The next thing to do: its name and what it does, or nothing. */
function onwards(toy) {
  const seat = seatOf(toy);
  if (seat < 0) return freeSeat(toy) ? ["Sit down", () => (guard() ? toast("Stand up from the other board first.") : run("use_toy", shown))] : [];
  if (toy.outcome !== null) return ["Play again", () => run("toy_act", shown, 2)];
  return [];
}

function exits(toy) {
  const seat = seatOf(toy);
  const running = isRunning(toy);
  const way = (label, question, action) => ({
    label,
    async go() {
      showExits(false);
      if (!running || await sureOf(question, label, seat < 0 ? "Leave it" : "Keep playing")) action();
    },
  });
  const ends = seat < 0 ? "A game is being played on it." : running && `Your game with ${rivalOf(toy)} ends.`;
  return [
    running && seat >= 0 && way("Give up", `Give up? ${rivalOf(toy)} wins this game.`, () => run("toy_act", shown, 3)),
    seat >= 0 && toy.started && freeSeat(toy) && toy.outcome === null && way("Start over", "", () => run("toy_act", shown, 2)),
    seat >= 0 && way("Stand up", `Stand up? ${ends}`, () => run("toy_act", shown, 1)),
    shown === me && way("Pack up", `Pack the board up? ${ends}`, packUp),
  ].filter(Boolean);
}

function showExits(on) {
  ways.hidden = !on;
  leave.setAttribute("aria-expanded", on);
  if (!on) return;
  const all = exits(out.get(shown));
  const labels = all.map((it) => it.label);
  if (String(labels) === ways.dataset.labels) return;
  ways.dataset.labels = labels;
  ways.replaceChildren(...labels.map((name) => el(`button${name === "Give up" ? ".coral" : ""}`, {
    type: "button", onclick: () => exits(out.get(shown)).find((it) => it.label === name)?.go(),
  }, name)));
}

/** The panel is put together anew only for another toy. */
function build(kind) {
  const board = boards[kind];
  const foot = el("div.foot", {}, board ? statusLine : note, goOn, leave);
  board?.node.append(ways);
  panel.dataset.toy = kind;
  panel.replaceChildren(
    el("h2.sign", {}, catalog.toys[kind][0]),
    el("div.inside", {}, board ? [board.node, el("div.aside", {}, el("div.players", {}, players, closing), foot)] : [el("div.tapes", {}, tapes), foot]));
  if (!board) foot.append(closing);
}

function paintBoombox(toy) {
  tapes.forEach((tape, n) => tape.setAttribute("aria-pressed", toy.tape === n));
  write(note, shown !== me ? `It belongs to ${nameOf(shown)}.` : toy.tape < 0 ? "Press a tape." : "Press again to stop.");
}

function paintGame(real) {
  const toy = sent?.owner === shown ? sent.toy : real;
  const seat = seatOf(toy);
  (seat === 1 ? [1, 0] : [0, 1]).forEach((n, place) => {
    const [img, name] = players[place].children;
    const id = toy.seats[n];
    img.src = toy.kind === CHESS ? pieceUrl(6 | (n << 3)) : discUrl(n);
    players[place].className = `player${toy.outcome === 2 || (toy.outcome ?? toy.turn) === n ? " on" : ""}`;
    write(name, id === me ? "You" : id ? nameOf(id) : "Nobody");
  });
  write(statusLine, status(toy));
  boards[toy.kind].show(toy, { seat, may: !sent && mayPlay(toy) });
}

function label(button, text) {
  button.hidden = !text;
  if (text) write(button, text);
}

function paintPanel() {
  const toy = out.get(shown);
  if (!toy || !panel.open) return;
  if (toy.kind === BOOMBOX) paintBoombox(toy);
  else paintGame(toy);
  const going = exits(toy);
  label(goOn, onwards(toy)[0]);
  label(leave, going.length > 1 ? "Leave" : going[0]?.label);
  if (!ways.hidden) showExits(going.length > 1);
  const stays = seatOf(toy) >= 0;
  if (closing.dataset.stays !== String(stays)) {
    closing.dataset.stays = stays;
    closing.classList.toggle("coral", !stays);
    closing.replaceChildren(stays ? el("i.icon", { style: `background-image: url(${FOLD})` }) : icon("close"));
    closing.setAttribute("aria-label", stays ? "Fold the board away" : "Close");
    if (stays) closing.dataset.tip = "Fold the board away (Esc)";
    else delete closing.dataset.tip;
  }
  settle();
}

/** Small and upright screens have no room for a board next to the game. */
const placeFor = (w, h) => (w > 760 && h > 520 && w > h * 0.9 ? "beside" : w > h ? "side" : "sheet");
const typing = () => document.activeElement === say;

/** Gives the page back what a board took. */
function leaveRoom() {
  delete document.body.dataset.toy;
  document.body.classList.remove("nomenu");
}

/** Fits the toy between the menu and the round buttons, wherever those are. */
function settle() {
  const scale = zoom();
  const [w, h] = [innerWidth / scale, innerHeight / scale];
  const box = (node) => {
    const { left, bottom, width, height } = node.getBoundingClientRect();
    return { left: left / scale, bottom: bottom / scale, width: width / scale, height: height / scale };
  };
  const page = document.body;
  const pass = (name, value) => page.style.setProperty(name, `${value}px`);
  const menu = box($(".hang.right"));
  pass("--menu-left", menu.left);
  pass("--menu-bottom", menu.bottom);
  pass("--plates-bottom", box($(".hang.left")).bottom);
  // Last, as the menu decides how wide the sign may be.
  pass("--sign-h", box(sign).height);

  const place = placeFor(w, h);
  panel.dataset.place = place;
  panel.classList.toggle("thin", place !== "beside" || h < 660);
  const board = panel.open && boards[kindShown()];
  if (!board) return leaveRoom();
  page.dataset.toy = place;

  const foot = statusLine.parentNode;
  const [all, grid, below, aside, round] = [panel, board.grid, foot, foot.parentNode, $("#actions .row")].map(box);
  // Where a board with a decent size does not fit below the menu, the menu has to
  // wait until the board is folded away.
  const under = h - menu.bottom - below.height - 4;
  const tight = place === "sheet" && under < 40 * board.rows;
  page.classList.toggle("nomenu", tight);
  // On tablets the menu is a row far above the board.
  panel.classList.toggle("wide", place === "sheet" && w > 760);
  const [wide, high] = {
    // Half of the screen, but for the pup in its middle.
    beside: [w / 2 - 68 - all.width + grid.width, h - menu.bottom - 28 - all.height + grid.height],
    sheet: [w - 8, tight ? 44 * board.rows : under],
    side: [Math.min(menu.left - 12, round.left - aside.width - 20) - all.left, h - 16],
  }[place];
  // Whole pixels of the screen for every pixel of the pictures.
  const dots = scale * devicePixelRatio;
  const whole = (size, step) => Math.max(step, Math.floor((size * dots) / step) * step) / dots;
  const cell = whole(Math.min(place === "beside" ? 54 : 64, wide / board.columns, high / board.rows), kindShown() === FOUR ? 16 : 1);
  panel.style.setProperty("--cell", `${cell}px`);
  panel.style.setProperty("--columns", board.columns);
  panel.style.setProperty("--piece", `${whole(cell, 16)}px`);
  const now = box(panel);
  pass("--toy-w", now.width);
  pass("--toy-h", now.height);
}

/** How far the pup may walk before a toy it does not play with is closed. */
let leash = 0;
setInterval(() => {
  const toy = out.get(shown);
  if (panel.open && toy && seatOf(toy) < 0 && pup.far_from(toy.x, toy.y) > leash) close();
}, 300);

export function show(owner) {
  const toy = out.get(owner);
  if (!toy) return;
  // The board would lie over the message that is being written.
  if (typing() && toy.seats && placeFor(innerWidth / zoom(), innerHeight / zoom()) !== "beside") return paintSign(true);
  if (!panel.open || shown !== owner) boards[toy.kind]?.reset();
  if (panel.dataset.toy !== String(toy.kind)) build(toy.kind);
  shown = owner;
  leash = Math.max(toy.kind === BOOMBOX ? 56 : 140, pup.far_from(toy.x, toy.y) + 10);
  showExits(false);
  // Neither show() nor showModal(): both would take the keyboard away.
  panel.open = true;
  paintPanel();
  paintSign();
}

export function close() {
  if (panel.open) panel.close();
  tidy();
}

function tidy() {
  boards[panel.dataset.toy]?.cancel();
  showExits(false);
  leaveRoom();
  paintSign();
}

panel.addEventListener("close", () => panel.open || tidy());
// A click next to the buttons must not take the keyboard away either.
panel.addEventListener("mousedown", (e) => e.preventDefault());
panel.addEventListener("pointerdown", (e) => { if (!ways.contains(e.target) && !leave.contains(e.target)) showExits(false); });
say.addEventListener("focus", () => { if (document.body.dataset.toy && document.body.dataset.toy !== "beside") close(); });
addEventListener("resize", () => { if (me) settle(); });

/** Escape first takes back what was just begun. Returns whether there was
 *  anything. */
function takeBack() {
  if (typing()) say.blur();
  else if (!ways.hidden) showExits(false);
  else return !!boards[panel.dataset.toy]?.cancel();
  return true;
}
addEventListener("keydown", (e) => {
  if (e.code === "Escape" && panel.open && !document.querySelector("dialog:modal") && takeBack()) e.stopPropagation();
}, { capture: true });

/** Whoever presses on the board although it is not their turn sees why nothing
 *  happens. */
panel.addEventListener("pointerdown", (e) => {
  if (!sent && !still.matches && e.target.closest(".idle")) statusLine.animate([{ transform: "translateX(6px)" }, { transform: "translateX(-4px)" }, { transform: "none" }], { duration: 180, iterations: 2, easing: "steps(2)" });
});

/** The board that made room for a fish. */
let folded = 0;

/** The board would lie over the bar while a fish is reeled in. */
export function reeling(on) {
  if (on && document.body.dataset.toy) {
    folded = shown;
    close();
  } else if (!on && folded) {
    const owner = folded;
    folded = 0;
    // A last hasty tap must not land on the board.
    setTimeout(() => {
      const toy = out.get(owner);
      if (toy && !panel.open && pup.far_from(toy.x, toy.y) < 140) show(owner);
    }, 800);
  }
}

// --- the sign -------------------------------------------------------------------------------

/** What is left of a board that is folded away. */
const sign = el("button.plate", { id: "gamesign", type: "button", hidden: true, onclick: () => { once(); show(seated().owner); } }, el("img", { alt: "" }), el("span"));
sign.addEventListener("animationend", () => sign.classList.remove("bounce"));
// First, so that its ropes run behind the menu.
$("#hud").prepend(sign);

function paintSign(bounce = false) {
  const toy = seated();
  sign.hidden = !toy || (panel.open && shown === toy.owner);
  if (sign.hidden) return;
  const [img, text] = sign.children;
  img.src = toy.kind === CHESS ? pieceUrl(6 | (seatOf(toy) << 3)) : discUrl(seatOf(toy));
  write(text, story(toy));
  sign.classList.toggle("turn", mayPlay(toy) && !freeSeat(toy));
  if (bounce) sign.classList.add("bounce");
  settle();
}
