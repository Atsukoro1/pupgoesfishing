// The two boards and what lies on them. The chess pieces and the discs of four
// in a row are drawn like everything else from letters: k outline, a surface,
// b shade, c light. The knight is a pup.

import { draw, el, icon } from "./dom.js";

const ROWS = {
  pawn: [
    "................", "................", "................", "......kkkk......", ".....kccabk.....", ".....kcaabk.....", ".....kaaabk.....", "......kaak......",
    "....kkcaabkk....", "....kkkkkkkk....", "......kabk......", ".....kcaabk.....", "....kcaaaabk....", "...kcaaaaabbk...", "...kkkkkkkkkk...", "................",
  ],
  rook: [
    "................", "................", "...kkk.kk.kkk...", "...kckkcakkbk...", "...kccaaaaabk...", "...kkcaaaabkk...", "....kkkkkkkk....", ".....kcaabk.....",
    ".....kcaabk.....", ".....kcaabk.....", "....kkcaabkk....", "....kcaaaabk....", "...kcaaaaaabk...", "...kaaaaaabbk...", "...kkkkkkkkkk...", "................",
  ],
  knight: [
    "................", "...kk.....kk....", "..kcak...kabk...", "..kcaakkkaabk...", "..kaaccaaaabk...", "..kkcaaaaabkk...", "...kckaaakabk...", "...kcaaaaaabkk..",
    "...kkaacccaabk..", "....kakkkcaabk..", ".....kaacaabkk..", "......kkkaabk...", "....kkcaaaabk...", "...kcaaaaaabbk..", "...kkkkkkkkkkk..", "................",
  ],
  bishop: [
    "................", ".......kk.......", "......kcbk......", ".......kk.......", "......kcbk......", ".....kcakbk.....", "....kcakaabk....", "....kaakaabk....",
    ".....kaaabk.....", "....kkkkkkkk....", "......kabk......", ".....kcaabk.....", "....kcaaaabk....", "...kcaaaaabbk...", "...kkkkkkkkkk...", "................",
  ],
  queen: [
    ".......kk.......", "..kk..kcbk..kk..", ".kcbk..kk..kcbk.", "..kk..kaak..kk..", "..kak.kaak.kak..", "..kcakkaakkabk..", "...kcaaaaaabk...", "...kcaaaaaabk...",
    "....kcaaaabk....", "....kkkkkkkk....", ".....kcaabk.....", ".....kcaabk.....", "....kcaaaabk....", "...kcaaaaabbk...", "...kkkkkkkkkk...", "................",
  ],
  king: [
    ".......kk.......", "......kcak......", ".....kkaakk.....", ".....kcaabk.....", ".....kkaakk.....", "...kkkkabkkkk...", "..kccakaakaabk..", "..kcaaakaaaabk..",
    "...kcaaaaaabk...", "....kcaaaabk....", "....kkkkkkkk....", ".....kcaabk.....", "....kcaaaabk....", "...kcaaaaabbk...", "...kkkkkkkkkk...", "................",
  ],
};
/** In the order of the numbers in crates/shared/src/chess.rs. */
export const PIECES = ["", "pawn", "knight", "bishop", "rook", "queen", "king"];
const WHITE = { k: "#4A3546", a: "#FBF0DC", b: "#D3B79B", c: "#FFFFFF" };
const BLACK = { k: "#1D1730", a: "#5C4A86", b: "#40325F", c: "#8D7CBD" };

const urls = new Map();

function url(key, rows, colors) {
  if (!urls.has(key)) urls.set(key, draw(rows.join("/"), 1, colors));
  return urls.get(key);
}

/** `piece` is a number of the board, 8 is added for Black. */
export const pieceUrl = (piece) => url(piece, ROWS[PIECES[piece & 7]], piece & 8 ? BLACK : WHITE);

const DISC = [
  "gggggggggggggggg", "gghhhhhhhhhhhhgg", "gghhhhkkkkhhhhgg", "ghhhkkaaaakkhhhg", "ghhkaacaaaaakhhg", "ghhkacaaaaabkhhg", "ghkaacabbaaabkhg", "ghkaaabaacaabkhg",
  "ghkaaabaacaabkhg", "ghkaaaaccaabbkhg", "ghhkaaaaaaabkhhg", "ghhkaaaaabbbkhhg", "ghhhkkbbbbkkhhhg", "gghhhhkkkkhhhhgg", "gghhhhhhhhhhhhgg", "gggggggggggggggg",
];
const PLASTIC = { g: "#3F5FB0", h: "#5A7DD6", k: "#2C4384" };

/** 0 and 1 are the discs of the players, 2 is the wall with a hole in it. */
export const discUrl = (disc) => url(`d${disc}`, DISC, [
  { k: "#7E2B36", a: "#E8675A", b: "#B8443F", c: "#FF9C8A" },
  { k: "#8A5A1E", a: "#F7CB55", b: "#C98F2C", c: "#FFE9A0" },
  PLASTIC,
][disc]);

/** How much larger than its CSS says the interface is drawn. */
export const zoom = () => Number(getComputedStyle(document.documentElement).getPropertyValue("--zoom")) || 1;

export const still = matchMedia("(prefers-reduced-motion: reduce)");
/** From here on a press is meant to move a piece and not only to choose it. */
const DRAG = 7;
/** Two presses within so many milliseconds are a double click. */
export const HASTY = 400;

/**
 * The places of a board. They stay in the page and only what is different is
 * changed, so a move does not disturb the mouse, the keyboard or a name that is
 * being shown. The arrow keys go from place to place.
 *
 * A finger or the mouse may go down on one place and up on another, so presses
 * are told apart here: `down`, `over` and `up` get the number of a place or -1.
 */
function grid(kind, columns, count, { down, over, up, press }) {
  const places = Array.from({ length: count }, (_, n) => el("button", { type: "button", tabIndex: n ? -1 : 0 }, el("img", { alt: "", hidden: true, draggable: false })));
  const node = el(`div.${kind}`, { role: "group" }, places);
  const at = ({ clientX, clientY }) => {
    const { left, top, width, height } = node.getBoundingClientRect();
    const [x, y] = [Math.floor((clientX - left) / width * columns), Math.floor((clientY - top) / height * count / columns)];
    return x < 0 || y < 0 || x >= columns || y >= count / columns ? -1 : y * columns + x;
  };
  let pointer = null;
  const end = (e, n) => {
    if (e.pointerId !== pointer) return;
    pointer = null;
    up(n, e);
  };
  node.addEventListener("pointerdown", (e) => {
    if (e.button || !e.isPrimary) return;
    pointer = e.pointerId;
    node.setPointerCapture(pointer);
    down(at(e), e);
  });
  node.addEventListener("pointermove", (e) => over(at(e), e, e.pointerId === pointer));
  node.addEventListener("pointerup", (e) => end(e, at(e)));
  for (const type of ["pointercancel", "lostpointercapture"]) node.addEventListener(type, (e) => end(e, -1));
  node.addEventListener("pointerleave", (e) => pointer === null && over(-1, e, false));
  // Presses of the keyboard have no pointer and count no clicks.
  node.addEventListener("click", (e) => { if (!e.detail) press(places.indexOf(e.target.closest("button"))); });
  node.addEventListener("focusin", (e) => places.forEach((place) => { place.tabIndex = place === e.target ? 0 : -1; }));
  node.addEventListener("keydown", (e) => {
    const n = places.indexOf(e.target);
    const [x, y] = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key] ?? [0, 0];
    if (n < 0 || !(x || y)) return;
    // The pup would walk.
    e.stopPropagation();
    e.preventDefault();
    if ((n % columns) + x >= 0 && (n % columns) + x < columns) places[n + x + y * columns]?.focus();
  });
  return {
    node, places,
    /** Takes no notice of a finger or button any more that is still down. */
    letGo() {
      const had = pointer;
      pointer = null;
      if (had !== null && node.hasPointerCapture(had)) node.releasePointerCapture(had);
    },
    paint(n, { marks, label, src }) {
      const place = places[n];
      const name = marks.filter(Boolean).join(" ");
      if (place.className !== name) place.className = name;
      if (place.getAttribute("aria-label") !== label) place.setAttribute("aria-label", label);
      const img = place.firstChild;
      if (src && img.src !== src) img.src = src;
      img.hidden = !src;
    },
  };
}

/** Moves a picture to its place from some places away, in steps. */
function slide(img, x, y, ms) {
  if (still.matches) return;
  const start = `translate(calc(var(--cell) * ${x}), calc(var(--cell) * ${y}))`;
  img.animate([{ transform: start }, { transform: "none" }], { duration: ms, easing: "steps(7)" });
}

const side = (piece) => piece >> 3;
const lastRow = (at) => at < 8 || at >= 56;

/** The same game after a move, as the rules in crates/shared would have it. */
function movePiece(toy, from, to, becomes) {
  const cells = [...toy.cells];
  const piece = cells[from];
  const kind = piece & 7;
  // A pawn that goes sideways to an empty square takes the one it passed.
  if (kind === 1 && from % 8 !== to % 8 && !cells[to]) cells[from - (from % 8) + (to % 8)] = 0;
  cells[from] = 0;
  cells[to] = kind === 1 && lastRow(to) ? becomes | (piece & 8) : piece;
  if (kind === 6 && Math.abs(from - to) === 2) {
    const [rook, beside] = to > from ? [from + 3, from + 1] : [from - 4, from - 1];
    [cells[beside], cells[rook]] = [cells[rook], 0];
  }
  return { ...toy, cells, last: [from, to], turn: 1 - toy.turn, check: false };
}

/** `moves(from)` lists where a piece may go, `play(from, to, becomes)` moves it. */
export function chessBoard({ moves, play }) {
  let toy = null;
  let can = false;
  let flip = false;
  /** The chosen piece and since when, where it may go, and where a pawn waits
   *  for what it becomes. */
  let from = -1;
  let since = 0;
  let targets = [];
  let waiting = -1;
  /** The piece in the hand: { x, y, again, moved, finger, zoom }, and the square
   *  below it. */
  let held = null;
  let aim = -1;
  /** A piece that was put down by hand does not slide there again. */
  let dropped = false;

  const turned = (n) => (n < 0 ? n : flip ? 63 - n : n);
  const mine = (at) => can && toy.cells[at] > 0 && side(toy.cells[at]) === toy.turn;

  const choose = (at) => {
    if (at !== from) since = performance.now();
    from = at;
    waiting = -1;
    targets = at < 0 ? [] : [...moves(at)];
  };
  const go = (to) => {
    if ((toy.cells[from] & 7) === 1 && lastRow(to)) waiting = to;
    else {
      const start = from;
      choose(-1);
      play(start, to, 0);
    }
  };
  /** `again` says that the piece had been chosen before it was pressed. */
  const press = (at, again = at === from) => {
    if (!can || at < 0) return;
    if (targets.includes(at)) go(at);
    else choose(mine(at) && !again ? at : -1);
    paint();
  };

  const board = grid("chess", 8, 64, {
    down(n, e) {
      const at = turned(n);
      if (!mine(at)) return;
      held = { x: e.clientX, y: e.clientY, again: from === at && performance.now() - since > HASTY, moved: false, finger: e.pointerType === "touch", zoom: zoom() };
      choose(at);
      paint();
    },
    over(n, e, pressed) {
      if (!pressed || !held) return;
      const [x, y] = [e.clientX - held.x, e.clientY - held.y];
      if (!held.moved && Math.hypot(x, y) < DRAG) return;
      const next = targets.includes(turned(n)) ? turned(n) : -1;
      board.places[turned(from)].style.setProperty("--held", `${x / held.zoom}px, ${y / held.zoom}px`);
      if (held.moved && next === aim) return;
      [held.moved, aim] = [true, next];
      paint();
    },
    up(n) {
      const was = held;
      release();
      if (!was?.moved) return press(turned(n), was?.again);
      dropped = targets.includes(turned(n));
      if (dropped) go(turned(n));
      paint();
      dropped = false;
    },
    press: (n) => press(turned(n)),
  });
  board.node.setAttribute("aria-label", "Chess board");
  const release = () => { [held, aim] = [null, -1]; };

  const choice = el("div.card.becomes", { role: "group", "aria-label": "What the pawn becomes" });
  function paintChoice() {
    choice.hidden = waiting < 0;
    const key = waiting < 0 ? "" : `${waiting} ${toy.turn}`;
    if (choice.dataset.for === key) return;
    choice.dataset.for = key;
    choice.classList.toggle("low", turned(waiting) >= 32);
    choice.replaceChildren(...waiting < 0 ? [] : [5, 4, 3, 2].map((kind) => el("button.piece", {
      type: "button", title: `Become a ${PIECES[kind]}`, "aria-label": `Become a ${PIECES[kind]}`,
      onclick: () => {
        const [start, to] = [from, waiting];
        choose(-1);
        dropped = true;
        play(start, to, kind);
        dropped = false;
      },
    }, el("img", { src: pieceUrl(kind | (toy.turn << 3)), alt: "" }))),
    el("button.tool", { type: "button", title: "Take the move back", "aria-label": "Take the move back", onclick: () => { waiting = -1; paint(); } }, icon("close")));
  }

  function paint() {
    const king = toy.check ? toy.cells.indexOf(6 | (toy.turn << 3)) : -1;
    board.node.classList.toggle("idle", !can);
    for (let n = 0; n < 64; n++) {
      const at = turned(n);
      // The pawn already stands where it waits.
      const piece = waiting < 0 ? toy.cells[at] : at === from ? 0 : toy.cells[at === waiting ? from : at];
      const name = `${"abcdefgh"[at % 8]}${8 - Math.floor(at / 8)}`;
      board.paint(n, {
        marks: [
          "square8", (Math.floor(at / 8) + at) % 2 && "dark", toy.last.includes(at) && "last", at === king && "check",
          at === from && "chosen", at === from && held?.moved && (held.finger ? "held finger" : "held"),
          targets.includes(at) && (piece ? "take" : "go"), at === aim && "aim", at === waiting && "aim", mine(at) && "mine",
        ],
        label: `${piece ? `${name}, ${side(piece) ? "black" : "white"} ${PIECES[piece & 7]}` : name}${targets.includes(at) ? ", can go here" : ""}`,
        src: piece > 0 && pieceUrl(piece),
      });
    }
    paintChoice();
  }

  return {
    node: el("div.table", {}, board.node, choice), grid: board.node, columns: 8, rows: 8,
    after: movePiece,
    /** Puts a piece back that is in the hand, or a pawn that waits. */
    cancel() {
      const had = held?.moved || waiting >= 0;
      board.letGo();
      release();
      if (had) choose(-1);
      if (had) paint();
      return had;
    },
    /** Forgets what was chosen, for a board that is opened. */
    reset() {
      toy = null;
      release();
      choose(-1);
    },
    show(next, { seat, may }) {
      const before = toy;
      [toy, can, flip] = [next, may, seat === 1];
      const moved = before && String(before.cells) !== String(next.cells);
      if (moved || !may) {
        release();
        choose(-1);
      }
      paint();
      const [start, to] = next.last;
      if (!moved || dropped || to === undefined || !next.cells[to] || String(before.last) === String(next.last)) return;
      const [a, b] = [turned(start), turned(to)];
      slide(board.places[b].firstChild, (a % 8) - (b % 8), Math.floor(a / 8) - Math.floor(b / 8), 160);
    },
  };
}

/** The place where a disc comes to rest, or -1 in a full column. */
const rest = (cells, column) => [35, 28, 21, 14, 7, 0].map((row) => row + column).find((at) => cells[at] === 2) ?? -1;

function dropDisc(toy, column) {
  const at = rest(toy.cells, column);
  const cells = toy.cells.map((disc, n) => (n === at ? toy.turn : disc));
  return { ...toy, cells, last: [at], turn: 1 - toy.turn };
}

/** `play(column)` drops a disc. */
export function fourBoard({ play }) {
  let toy = null;
  let can = false;
  /** The column that is pointed at. */
  let column = -1;

  const point = (n) => {
    const next = n < 0 ? -1 : n % 7;
    if (next === column) return;
    column = next;
    paint();
  };
  const drop = (n) => { if (can && n >= 0 && rest(toy.cells, n % 7) >= 0) play(n % 7); };

  const board = grid("four", 7, 42, {
    down: point,
    over: (n, e, pressed) => (pressed || e.pointerType === "mouse") && point(n),
    up(n, e) {
      if (e.pointerType !== "mouse") column = -1;
      paint();
      drop(n);
    },
    press: drop,
  });
  board.node.setAttribute("aria-label", "Four in a row");
  board.node.style.setProperty("--wall", `url(${discUrl(2)})`);
  board.node.addEventListener("focusin", (e) => point(board.places.indexOf(e.target)));
  board.node.addEventListener("focusout", () => point(-1));

  function paint() {
    const ghost = can && column >= 0 ? rest(toy.cells, column) : -1;
    board.node.classList.toggle("idle", !can);
    toy.cells.forEach((disc, at) => board.paint(at, {
      marks: ["place", toy.line.includes(at) && "won", at === ghost && "ghost"],
      label: `Column ${(at % 7) + 1}, ${["red", "yellow", "empty"][disc]}`,
      src: at === ghost ? discUrl(toy.turn) : disc < 2 && discUrl(disc),
    }));
  }

  return {
    node: el("div.table", {}, board.node), grid: board.node, columns: 7, rows: 6,
    after: dropDisc,
    cancel() {
      board.letGo();
      column = -1;
      return false;
    },
    reset() { [toy, column] = [null, -1]; },
    show(next, { may }) {
      const fell = toy && next.last[0] !== undefined && toy.cells[next.last[0]] === 2 ? next.last[0] : -1;
      [toy, can] = [next, may];
      paint();
      if (fell >= 0) slide(board.places[fell].firstChild, 0, -1 - Math.floor(fell / 7), 90 + 35 * Math.floor(fell / 7));
    },
  };
}
