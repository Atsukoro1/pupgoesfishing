// The connection to the server. Frames are made and read by the WebAssembly
// module; this file only keeps the connection open.

import { pup, put, take } from "./wasm.js";
import { saved } from "./dom.js";

let socket = null;
let tries = 0;
let timer = 0;
let stopped = true;
let newName = "";
let newCode = "";
/** The typed code that the open connection was made with. */
let usedCode = "";
/** The pup of this page, even if another tab has changed what is saved. */
let ownCode = "";
export const playAs = (code) => { ownCode = code; };
let onEvent = () => {};
let onState = () => {};

/** Sends waiting messages and passes events on to the interface. */
export function pump() {
  for (let n = pup.next_out(); n > 0; n = pup.next_out()) {
    const message = take(n);
    if (message[0] === 1) {
      onEvent(JSON.parse(new TextDecoder().decode(message.subarray(1))));
    } else if (socket?.readyState === WebSocket.OPEN) {
      socket.send(message.subarray(1));
    }
  }
}

/** The typed code that is being tried, if any. */
export const tried = () => newCode;

/** Whether messages reach the server at the moment. */
export const online = () => socket?.readyState === WebSocket.OPEN;

function open() {
  const url = new URL("ws", location.href);
  url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
  const mine = new WebSocket(url);
  mine.binaryType = "arraybuffer";
  socket = mine;
  mine.onopen = () => {
    usedCode = newCode;
    ownCode = newCode || ownCode || saved.get("code", "");
    pup.hello(put(`${ownCode}\n${newName}`));
    pump();
  };
  mine.onmessage = ({ data }) => {
    if (socket !== mine) return;
    pup.on_server(put(new Uint8Array(data)), performance.now());
    pump();
  };
  mine.onclose = () => {
    if (socket !== mine) return;
    socket = null;
    pup.disconnected();
    if (stopped) return;
    onState("lost");
    // It may have been told to give up.
    if (stopped) return;
    tries += 1;
    // Spread out, so that a restarted server is not hit by everyone at once.
    timer = setTimeout(open, Math.min(15, 2 ** tries) * 500 * (1 + Math.random()));
  };
}

export function listen(events, state) {
  onEvent = events;
  onState = state;
}

/** Joins the lake; `name` is used only for a new pup. A `code` is tried
 *  instead of the one that is saved. */
export function connect(name, code = "") {
  newName = name;
  newCode = code;
  ownCode = "";
  stopped = false;
  clearTimeout(timer);
  tries = 0;
  open();
}

/** The lake let the pup in. Returns the typed code that did it, if any. */
export function joined() {
  tries = 0;
  newCode = "";
  return usedCode;
}

/** Leaves and does not come back by itself. */
export function stop() {
  stopped = true;
  clearTimeout(timer);
  const old = socket;
  socket = null;
  old?.close();
  pup.disconnected();
}

/** The browser freezes a page to show it again later. Without this the pup
 *  would stand at the lake all the time. */
addEventListener("pagehide", (e) => {
  if (!e.persisted || stopped) return;
  clearTimeout(timer);
  const old = socket;
  socket = null;
  old?.close();
  pup.disconnected();
  onState("lost");
});
addEventListener("pageshow", (e) => {
  if (e.persisted && !stopped && !socket) open();
});
