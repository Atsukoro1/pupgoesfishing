// The connection to the server. Frames are made and read by the WebAssembly
// module; this file only keeps the connection open.

import { pup, put, take } from "./wasm.js";
import { saved } from "./dom.js";

let socket = null;
let tries = 0;
let timer = 0;
let stopped = true;
let newName = "";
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

function open() {
  const url = new URL("ws", location.href);
  url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
  const mine = new WebSocket(url);
  mine.binaryType = "arraybuffer";
  socket = mine;
  mine.onopen = () => {
    pup.hello(put(`${saved.get("code", "")}\n${newName}`));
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
    tries += 1;
    // Spread out, so that a restarted server is not hit by everyone at once.
    timer = setTimeout(open, Math.min(15, 2 ** tries) * 500 * (1 + Math.random()));
  };
}

export function listen(events, state) {
  onEvent = events;
  onState = state;
}

/** Joins the lake; `name` is used only for a new pup. */
export function connect(name) {
  newName = name;
  stopped = false;
  clearTimeout(timer);
  tries = 0;
  open();
}

export function joined() {
  tries = 0;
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

