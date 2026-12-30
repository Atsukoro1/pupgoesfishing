// The chess pieces and the discs of four in a row, drawn like everything else
// from letters: k outline, a surface, b shade, c light. The knight is a pup.

import { draw } from "./dom.js";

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

/** 0 and 1 are the discs of the players, 2 is a hole of the board. */
export const discUrl = (disc) => url(`d${disc}`, DISC, [
  { k: "#7E2B36", a: "#E8675A", b: "#B8443F", c: "#FF9C8A" },
  { k: "#8A5A1E", a: "#F7CB55", b: "#C98F2C", c: "#FFE9A0" },
  { ...PLASTIC, a: "#27335F", b: "#27335F", c: "#27335F" },
][disc]);
