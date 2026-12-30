// The WebAssembly module and the buffer it shares with the page.

const { instance } = await WebAssembly.instantiateStreaming(fetch("pup.wasm")).catch((error) => {
  // Browsers from before 2023 do not know all of its instructions.
  const old = error instanceof WebAssembly.CompileError;
  const note = document.querySelector("#offline");
  note.textContent = old ? "This browser is too old for the game. Please update it." : "The game did not load. Please reload the page.";
  note.hidden = false;
  throw error;
});

/** The functions of crates/client/src/exports.rs. */
export const pup = instance.exports;

export function view(address, length) {
  return new Uint8ClampedArray(pup.memory.buffer, address, length);
}

/** Puts bytes or text into the shared buffer and returns the length. */
export function put(data) {
  const bytes = typeof data === "string" ? new TextEncoder().encode(data) : data;
  view(pup.buffer(bytes.length), bytes.length).set(bytes);
  return bytes.length;
}

/** Copies the first bytes of the shared buffer. */
export function take(length) {
  return new Uint8Array(pup.memory.buffer, pup.buffer(length), length).slice();
}

export const text = (length) => new TextDecoder().decode(take(length));

pup.start(480, 270, crypto.getRandomValues(new Uint32Array(1))[0], Date.now());

/** Names, prices and sizes of everything, see `catalog` in exports.rs. */
export const catalog = JSON.parse(text(pup.catalog()));

/** Turns the picture in the shared buffer into a canvas. */
export function picture(length, [w, h]) {
  const canvas = document.createElement("canvas");
  canvas.width = w;
  canvas.height = h;
  if (length === w * h * 4) {
    canvas.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(take(length)), w, h), 0, 0);
  }
  return canvas;
}

/** The head of a pup at the lake. */
export function face(id, talking = 0) {
  const canvas = document.createElement("canvas");
  canvas.width = 28;
  canvas.height = 28;
  canvas.getContext("2d").drawImage(picture(pup.draw_player(id, talking), catalog.pup), -4, -13);
  return canvas;
}

const fishPictures = new Map();

export function fishPicture(id) {
  if (!fishPictures.has(id)) fishPictures.set(id, picture(pup.draw_fish(id), catalog.fishSize));
  const from = fishPictures.get(id);
  const copy = document.createElement("canvas");
  copy.width = from.width;
  copy.height = from.height;
  copy.getContext("2d").drawImage(from, 0, 0);
  return copy;
}
