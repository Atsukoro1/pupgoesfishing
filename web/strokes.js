// The mouse and the fingers over the isle while somebody builds. The left
// button or one finger acts, any other button or two fingers move the view.

import { pup } from "./wasm.js";
import { pump } from "./net.js";

/** A finger acts after this long, because a second one may still join it to
 *  move the view. */
const SETTLE_MS = 110;
/** So far a hand may tremble, in pixels of the page. */
const STILL = 7;
/** A thing hangs this far above a finger, which would hide it. */
const LIFT = 54;
/** Whoever holds the finger down for less time puts it right where they tapped. */
const SEEN_MS = 220;
/** One notch of a wheel, and the least time between two looks. */
const NOTCH = 50;
const NOTCH_MS = 70;

/** Set by build.js: { world, spot({ clientX, clientY }), scale(), isOn(), lifts(), wake(),
 *  acted(), panned(), emptied(), nextLook(by) }. `lifts` tells whether something hangs
 *  at the finger, `wake` whether a press only closes what lies in front. */
let game;

/** What the left button or the finger does: { id, x, y, begun, timer }. */
let stroke = null;
/** The view is being moved: { id, x, y, far, button }. Fingers have no `button`. */
let haul = null;
/** Where the fingers are on the page. */
const fingers = new Map();

function run(name, ...values) {
  pup[name](...values);
  pump();
}

const art = (x, y) => game.spot({ clientX: x, clientY: y });
const above = (x, y) => art(x, game.lifts() ? y - LIFT : y);

function begin() {
  stroke.begun = true;
  run("build_press", ...art(stroke.x, stroke.y));
}

/** Forgets whatever has begun, so that no stroke stays open. */
export function cancel() {
  if (stroke?.begun) run("build_cancel");
  clearTimeout(stroke?.timer);
  stroke = haul = null;
  fingers.clear();
  if (game?.isOn()) run("build_leave");
}

function release() {
  clearTimeout(stroke.timer);
  stroke = null;
  run("build_release");
  game.acted();
}

function pull(x, y) {
  const by = game.scale();
  haul.far += Math.hypot(x - haul.x, y - haul.y);
  // The isle sticks to the hand, so the view goes the other way.
  if (haul.far >= STILL) run("build_pan", (haul.x - x) / by, (haul.y - y) / by);
  [haul.x, haul.y] = [x, y];
}

function endHaul() {
  if (haul?.far > 5 * STILL) game.panned();
  haul = null;
}

/** The point between the first two fingers. */
function middle() {
  const [a, b] = fingers.values();
  return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
}

function fingerDown(e) {
  if (!fingers.size) haul = null;
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (fingers.size === 2) {
    if (stroke?.begun) run("build_cancel");
    clearTimeout(stroke?.timer);
    stroke = null;
    const [x, y] = middle();
    // Two fingers mean it, however little they move.
    haul = { x, y, far: STILL };
    run("build_leave");
  }
  if (fingers.size > 1 || haul) return;
  stroke = { id: e.pointerId, x: e.clientX, y: e.clientY, begun: false, at: performance.now() };
  run("build_point", ...above(e.clientX, e.clientY));
  if (!game.lifts()) stroke.timer = setTimeout(begin, SETTLE_MS);
}

function fingerMove(e) {
  if (!fingers.has(e.pointerId)) return;
  fingers.set(e.pointerId, [e.clientX, e.clientY]);
  if (haul && fingers.size > 1) return pull(...middle());
  if (stroke?.id !== e.pointerId) return;
  if (stroke.begun) return run("build_drag", ...art(e.clientX, e.clientY));
  const still = Math.hypot(e.clientX - stroke.x, e.clientY - stroke.y) < STILL;
  if (!still) stroke.at = 0;
  if (game.lifts()) return run("build_point", ...above(e.clientX, e.clientY));
  if (still) return;
  clearTimeout(stroke.timer);
  begin();
  run("build_drag", ...art(e.clientX, e.clientY));
}

function fingerUp(e) {
  if (!fingers.delete(e.pointerId)) return;
  // Else a mouse beside the touch screen could do nothing any more.
  if (!fingers.size) endHaul();
  // One finger that is left over from two does nothing any more.
  if (stroke?.id !== e.pointerId) return;
  // After a short tap nobody has seen the thing above the finger yet.
  const seen = performance.now() - stroke.at > SEEN_MS;
  if (!stroke.begun) run("build_press", ...(seen ? above : art)(e.clientX, e.clientY));
  release();
  run("build_leave");
}

function down(e) {
  if (!game.isOn() || game.wake(e)) return;
  if (e.pointerType === "touch") return fingerDown(e);
  if (stroke || haul) return;
  game.world.setPointerCapture(e.pointerId);
  const { pointerId: id, clientX: x, clientY: y, button } = e;
  if (button) haul = { id, x, y, far: 0, button };
  else {
    stroke = { id, x, y };
    begin();
  }
}

function move(e) {
  if (!game.isOn()) return;
  if (e.pointerType === "touch") return fingerMove(e);
  // While one button is held, others come and go only as moves.
  if (stroke && !(e.buttons & 1)) return up(e);
  if (haul && !(e.buttons & 6)) return up(e);
  if (haul) return pull(e.clientX, e.clientY);
  if (stroke) return run("build_drag", ...art(e.clientX, e.clientY));
  if (e.target === game.world) run("build_point", ...art(e.clientX, e.clientY));
  else run("build_leave");
}

function up(e) {
  if (e.pointerType === "touch") return fingerUp(e);
  if (stroke?.id === e.pointerId) return release();
  if (haul?.id !== e.pointerId) return;
  const { far, button } = haul;
  endHaul();
  if (button === 2 && far < STILL) game.emptied();
}

let notches = 0;
let turned = 0;

function wheel(e) {
  if (!game.isOn() || e.ctrlKey) return;
  e.preventDefault();
  if (Math.sign(e.deltaY) !== Math.sign(notches)) notches = 0;
  notches += e.deltaMode ? e.deltaY * 20 : e.deltaY;
  if (Math.abs(notches) < NOTCH || performance.now() - turned < NOTCH_MS) return;
  turned = performance.now();
  game.nextLook(Math.sign(notches));
  notches = 0;
}

export function connect(it) {
  game = it;
  const { world } = it;
  world.addEventListener("pointerdown", down);
  addEventListener("pointermove", move, { passive: true });
  addEventListener("pointerup", up);
  addEventListener("pointercancel", (e) => {
    if (stroke?.id === e.pointerId || haul?.id === e.pointerId || fingers.has(e.pointerId)) cancel();
  });
  addEventListener("blur", cancel);
  document.addEventListener("visibilitychange", cancel);
  document.addEventListener("pointerleave", () => { if (game.isOn() && !stroke && !haul) run("build_leave"); });
  world.addEventListener("wheel", wheel, { passive: false });
  // The other buttons belong to the view.
  world.addEventListener("contextmenu", (e) => { if (game.isOn()) e.preventDefault(); });
}
