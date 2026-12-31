// How the interface feels: names of things under the mouse, small sounds for
// hovering and pressing, and windows that are heard coming and going.

import { $, cursor, draw, el } from "./dom.js";
import * as sound from "./sound.js";

const tip = el("div", { id: "tip", popover: "manual", role: "tooltip" });
document.body.append(tip);
let under = null;
/** Where the mouse was last. A button that comes to it does not mean that
 *  somebody asked about the button. */
let last = "";

function showTip(node) {
  // "Fish book (B)" ends in the key that does the same.
  const [, name, key] = /^(.*?)(?: \(([^)]{1,6})\))?$/s.exec(node.dataset.tip);
  tip.replaceChildren(name, ...(key ? [el("kbd", {}, key)] : []));
  // Shown again it lies above a window that opened in the meantime.
  if (tip.matches(":popover-open")) tip.hidePopover();
  tip.showPopover();
  const at = node.getBoundingClientRect();
  const { width, height } = tip.getBoundingClientRect();
  const zoom = Number(getComputedStyle(document.documentElement).getPropertyValue("--zoom")) || 1;
  const left = Math.max(8, Math.min(innerWidth - width - 8, at.left + (at.width - width) / 2));
  const below = at.bottom + 8 + height < innerHeight;
  tip.style.left = `${Math.round(left / zoom)}px`;
  tip.style.top = `${Math.round((below ? at.bottom + 8 : at.top - height - 8) / zoom)}px`;
}

function hideTip() {
  under = null;
  if (tip.matches(":popover-open")) tip.hidePopover();
}

addEventListener("pointerover", (e) => {
  if (e.pointerType !== "mouse") return;
  const still = last === `${e.clientX} ${e.clientY}`;
  const button = e.target.closest?.("button");
  if (button && !button.contains(e.relatedTarget) && !button.disabled) sound.play("tick");
  const node = e.target.closest?.("[title], [data-tip]");
  if (node?.title) {
    // The browser's own yellow box would look out of place.
    node.dataset.tip = node.title;
    if (!node.hasAttribute("aria-label")) node.setAttribute("aria-label", node.title.replace(/ \([^)]{1,6}\)$/, ""));
    node.removeAttribute("title");
  }
  if (node === under) return;
  hideTip();
  if (!node?.dataset.tip || still) return;
  under = node;
  setTimeout(() => under === node && node.isConnected && showTip(node), 160);
});
addEventListener("pointermove", (e) => { last = `${e.clientX} ${e.clientY}`; }, { passive: true });
addEventListener("pointerdown", (e) => {
  hideTip();
  if (e.target.closest?.("button:not(:disabled)")) sound.play("press");
}, { capture: true });
document.addEventListener("pointerleave", hideTip);

/** The filled part of the line behind a float. */
const fill = (range) => range.style.setProperty("--at", `${((range.value - range.min) / (range.max - range.min)) * 100}%`);
addEventListener("input", (e) => e.target.type === "range" && fill(e.target));
// A finger that lands on a line to scroll the page past it changes nothing.
let touched = null;
addEventListener("pointerdown", (e) => {
  touched = e.pointerType === "touch" && e.target.type === "range" ? { range: e.target, value: e.target.value } : null;
}, { capture: true });
addEventListener("pointercancel", () => {
  if (!touched || touched.range.value === touched.value) return;
  touched.range.value = touched.value;
  touched.range.dispatchEvent(new Event("input", { bubbles: true }));
}, { capture: true });

new MutationObserver((list) => {
  for (const { target, type } of list) {
    if (type === "attributes" && target.matches("dialog")) {
      hideTip();
      sound.play(target.classList.contains("book") ? "page" : target.open ? "lower" : "raise");
    }
  }
  for (const range of document.querySelectorAll('input[type="range"]')) fill(range);
  if (under && !under.isConnected) hideTip();
}).observe(document.body, { subtree: true, childList: true, attributes: true, attributeFilter: ["open"] });

// --- the mouse pointer ---------------------------------------------------------

const ARROW = "kk........./kwk......../kwwk......./kwwwk....../kwwwwk...../kwwwwwk..../kwwwwwwk.../kwwwwwwwk../kwwwwkkkkk./kwwkwwk..../kwkkwwk..../kk..kwwk.../....kwwk.../.....kk....";
const root = document.documentElement.style;
root.setProperty("--arrow", `url(${draw(ARROW, 2)}) 1 1, default`);
root.setProperty("--hand", cursor("paw"));
