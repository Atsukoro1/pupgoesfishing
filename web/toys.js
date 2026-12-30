// Toys: the shop, and the panel for whatever is being used. The games run on
// the server; this file shows them and passes clicks on.

import { catalog, picture, pup, take } from "./wasm.js";
import { $, el, fill, icon, number, toast } from "./dom.js";
import { PIECES, discUrl, pieceUrl } from "./pieces.js";
import { pump } from "./net.js";

export const SLOT = 5;
const [, , FOUR, BOOMBOX, CHESS] = [0, 1, 2, 3, 4];
const shop = $("#toys");
const panel = $("#toy");

/** The last news of every toy that is out, by its owner. */
const out = new Map();
const owned = new Set();
let coins = 0;
let me = 0;
let nameOf = () => "";
/** The owner of the toy in the panel. */
let shown = 0;
/** The chosen piece, and a pawn that waits for what it becomes. */
let from = -1;
let promoting = null;

const run = (name, ...values) => { pup[name](...values); pump(); };

export function connect(names) { nameOf = names; }

export function start(id, list) {
  me = id;
  out.clear();
  owned.clear();
  for (const [slot, row] of list) if (slot === SLOT) owned.add(row);
  if (panel.open) panel.close();
}

export function setCoins(n) {
  coins = n;
  if (shop.open) renderShop();
}

export function addOwned(row) {
  owned.add(row);
  toast(`${catalog.toys[row][0]}: yours to keep!`);
  if (shop.open) renderShop();
}

const seatOf = (toy) => (toy.seats ? toy.seats.indexOf(me) : -1);
const freeSeat = (toy) => toy.seats?.includes(0);
/** Whoever sits alone plays both sides. */
const mayPlay = (toy) => seatOf(toy) >= 0 && toy.outcome === null && (seatOf(toy) === toy.turn || freeSeat(toy));

/** Returns what happened if it is worth telling. */
export function onToy(e) {
  const before = out.get(e.owner);
  out.set(e.owner, e);
  if (shop.open) renderShop();
  if (panel.open && shown === e.owner) {
    const stoodUp = before?.seats && seatOf(before) >= 0 && seatOf(e) < 0;
    if (before?.kind !== e.kind || stoodUp) panel.close();
    else {
      if (from >= 0 && String(before.cells) !== String(e.cells)) [from, promoting] = [-1, null];
      renderPanel();
    }
  }
  // A new boombox asks for a tape.
  if (e.owner === me && e.kind === BOOMBOX && before?.kind !== BOOMBOX) show(me);
  if (e.rolls !== undefined && before?.kind === e.kind && before.rolls !== e.rolls) return "rolled";
  if (e.seats && mayPlay(e) && !freeSeat(e) && before?.turn !== e.turn) return "turn";
}

export function onGone(owner) {
  out.delete(owner);
  if (panel.open && shown === owner) panel.close();
  if (shop.open) renderShop();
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

// --- the shop ------------------------------------------------------------------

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

function renderShop() {
  const shelf = catalog.toys.map(([name, price], kind) => {
    const art = portrait(kind);
    if (!owned.has(kind)) art.className = "notmine";
    return el("button.toy", {
      type: "button", "aria-pressed": kind === looked, "aria-label": name,
      onclick: () => { looked = kind; renderShop(); },
    }, !owned.has(kind) && el("span.price", {}, number(price)), art);
  });
  const [name, price, about] = catalog.toys[looked];
  const act = !owned.has(looked)
    ? el("button.sun.big", { type: "button", disabled: price > coins, onclick: () => run("buy", SLOT, looked) }, "Buy ", icon("coin"), number(price))
    : out.get(me)?.kind === looked
      ? el("button.big", { type: "button", onclick: () => run("pack_toy") }, "Pack up")
      : el("button.main.big", { type: "button", onclick: () => { shop.close(); run("put_toy", looked); } }, "Take out");
  const short = !owned.has(looked) && price > coins ? ` You need ${number(price - coins)} more coins.` : "";
  fill(shop, "Toys",
    el("div.shelf", {}, shelf),
    el("div.toycard", {}, el("div", {}, el("strong", {}, name), el("p.quiet", {}, about + short)), act),
    el("div.row", {}, el("div.purse", {}, icon("coin"), number(coins)),
      el("p.quiet", {}, "Yours for good once bought. Pups near you join in with a click.")));
}

export function open() {
  renderShop();
  shop.showModal();
}

// --- the panel -------------------------------------------------------------------

export function show(owner) {
  if (!out.has(owner)) return;
  shown = owner;
  [from, promoting] = [-1, null];
  renderPanel();
  if (!panel.open) panel.show();
}

export const close = () => panel.open && panel.close();

function chessBoard(toy) {
  const flip = seatOf(toy) === 1;
  const can = mayPlay(toy);
  const targets = from >= 0 ? [...take(pup.toy_moves(toy.owner, from))] : [];
  const side = (piece) => piece >> 3;
  const king = toy.check ? toy.cells.indexOf(6 | (toy.turn << 3)) : -1;

  const pick = (at) => {
    if (!can) return;
    if (targets.includes(at)) {
      const pawn = (toy.cells[from] & 7) === 1;
      if (pawn && (at < 8 || at >= 56)) promoting = [from, at];
      else run("toy_play", toy.owner, from, at, 0);
      from = -1;
    } else {
      const piece = toy.cells[at];
      from = piece && side(piece) === toy.turn && at !== from ? at : -1;
    }
    renderPanel();
  };
  const squares = Array.from({ length: 64 }, (_, n) => {
    const at = flip ? 63 - n : n;
    const piece = toy.cells[at];
    const place = `${"abcdefgh"[at % 8]}${8 - Math.floor(at / 8)}`;
    const marks = [
      (Math.floor(at / 8) + at) % 2 ? "dark" : "",
      toy.last.includes(at) ? "last" : "",
      at === from ? "chosen" : "",
      targets.includes(at) ? (piece ? "take" : "go") : "",
      at === king ? "check" : "",
    ].filter(Boolean);
    return el(["button", "square8", ...marks].join("."), {
      type: "button", onclick: () => pick(at),
      "aria-label": piece ? `${place}, ${side(piece) ? "black" : "white"} ${PIECES[piece & 7]}` : place,
    }, piece > 0 && el("img", { src: pieceUrl(piece), alt: "" }));
  });
  return el("div.chess", {}, squares);
}

function fourBoard(toy, before) {
  const can = mayPlay(toy);
  const places = toy.cells.map((disc, at) => el(["button", "place", toy.line.includes(at) ? "won" : "", at === toy.last[0] && before !== at ? "fresh" : ""].filter(Boolean).join("."), {
    type: "button", disabled: !can, "aria-label": `Column ${(at % 7) + 1}, ${["red", "yellow", "empty"][disc]}`,
    onclick: () => run("toy_play", toy.owner, at % 7, 0, 0),
  }, disc < 2 && el("img", { src: discUrl(disc), alt: "" })));
  const board = el("div.four", {}, places);
  board.style.setProperty("--hole", `url(${discUrl(2)})`);
  return board;
}

function player(toy, seat) {
  const id = toy.seats[seat];
  const art = toy.kind === CHESS ? pieceUrl(6 | (seat << 3)) : discUrl(seat);
  const on = toy.outcome === null ? toy.turn === seat : toy.outcome === seat;
  return el(`div.player${on ? ".on" : ""}`, {}, el("img", { src: art, alt: "" }),
    id ? el("span", {}, nameOf(id), id === me && el("small", {}, " (you)")) : el("span.quiet", {}, "Free seat"));
}

function status(toy) {
  const seat = seatOf(toy);
  if (toy.outcome === 2) return "A draw!";
  if (toy.outcome !== null) {
    const winner = toy.seats[toy.outcome];
    const how = toy.check ? "Checkmate! " : "";
    return how + (winner === me ? "You win!" : winner ? `${nameOf(winner)} wins!` : `${["White", "Black"][toy.outcome]} wins!`);
  }
  const check = toy.check ? "Check! " : "";
  if (seat < 0) return check + (freeSeat(toy) ? "One seat is free." : "You are watching.");
  if (freeSeat(toy)) return `${check}You play both sides until somebody sits down.`;
  return check + (seat === toy.turn ? "Your move." : `${nameOf(toy.seats[1 - seat])} is thinking.`);
}

let lastDrop = -1;

function renderPanel() {
  const toy = out.get(shown);
  if (!toy) return;
  const title = catalog.toys[toy.kind][0];
  if (toy.kind === BOOMBOX) {
    const tapes = catalog.tapes.map((name, n) => el("button.tape", {
      type: "button", "aria-pressed": toy.tape === n, onclick: () => run("toy_tape", shown, toy.tape === n ? -1 : n),
      style: `--tape: var(--tape${n % 4}); --turned: var(--tape${n % 4}-turned)`,
    }, name));
    fill(panel, title,
      el("div.tapes", {}, tapes),
      el("p.quiet", {}, shown === me ? "Everybody near hears it. Press the tape that plays to stop it." : `It belongs to ${nameOf(shown)}.`),
      shown === me && el("button", { type: "button", onclick: () => run("pack_toy") }, "Pack up"));
    return;
  }
  const seat = seatOf(toy);
  const board = toy.kind === FOUR ? fourBoard(toy, lastDrop) : chessBoard(toy);
  if (toy.kind === FOUR) lastDrop = toy.last[0] ?? -1;
  const button = (label, onclick, kind = "button") => el(kind, { type: "button", onclick }, label);
  const buttons = promoting
    ? [el("span", {}, "Becomes a"), ...[5, 4, 3, 2].map((kind) => el("button.piece", {
      type: "button", "aria-label": PIECES[kind], title: PIECES[kind],
      onclick: () => { run("toy_play", shown, ...promoting, kind); promoting = null; renderPanel(); },
    }, el("img", { src: pieceUrl(kind | (toy.turn << 3)), alt: "" })))]
    : [
      seat < 0 && freeSeat(toy) && button("Sit down", () => run("use_toy", shown), "button.main"),
      seat >= 0 && (toy.outcome !== null || (freeSeat(toy) && toy.started)) && button("Play again", () => run("toy_act", shown, 2), toy.outcome !== null ? "button.main" : "button"),
      seat >= 0 && toy.outcome === null && toy.started && !freeSeat(toy) && button("Give up", () => run("toy_act", shown, 3)),
      seat >= 0 && button("Stand up", () => run("toy_act", shown, 1)),
      shown === me && button("Pack up", () => run("pack_toy")),
    ];
  // The own side is always below.
  const [top, bottom] = seat === 1 ? [0, 1] : [1, 0];
  fill(panel, title, player(toy, top), board, player(toy, bottom),
    el("p.status", { role: "status" }, status(toy)), el("div.row", {}, buttons));
}
