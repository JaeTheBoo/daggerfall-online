// @ts-check
// The staff page's hints: one floating line that says what a button does, shown while the pointer rests on it or the
// keyboard is on it. A button names its hint with h()'s `hint` (dom.js), which a screen reader also reads, so the
// floating line itself is hidden from one. A native title would wait a second and show nothing to the keyboard.
import { h } from './dom.js';

/** How far a hint stands from its button, and from the window's edge, in pixels. */
const GAP_PX = 6;
const EDGE_PX = 4;

/**
 * Where a hint of `size` stands for a button at `box` in a window of `view`: under the button, or over it where it
 * would leave the window, centred on the button and kept inside the window.
 * @param {{ left: number, top: number, bottom: number, width: number }} box @param {{ width: number, height: number }} size
 * @param {{ width: number, height: number }} view
 */
export function hintPlace(box, size, view) {
  const below = box.bottom + GAP_PX;
  const top = below + size.height > view.height - EDGE_PX ? Math.max(EDGE_PX, box.top - GAP_PX - size.height) : below;
  const left = Math.min(Math.max(EDGE_PX, box.left + box.width / 2 - size.width / 2), Math.max(EDGE_PX, view.width - EDGE_PX - size.width));
  return { left: Math.round(left), top: Math.round(top) };
}

/**
 * Shows the hint of the `[data-hint]` element in `root` the pointer or the keyboard is on, until it moves off, a press
 * or Escape. Answers the function that stops it.
 * @param {HTMLElement} root @param {{ body?: HTMLElement, view?: () => { width: number, height: number } }} [deps]
 */
export function wireHints(root, { body = document.body, view = () => ({ width: globalThis.innerWidth, height: globalThis.innerHeight }) } = {}) {
  const tip = h('div', { class: 'hint', role: 'tooltip', 'aria-hidden': 'true', hidden: true });
  body.append(tip);
  /** @type {HTMLElement | null} */
  let shown = null;
  const hide = () => {
    shown = null;
    tip.hidden = true;
  };
  /** @param {HTMLElement | null} target */
  const show = (target) => {
    if (target === shown) return;
    const words = target?.dataset.hint;
    if (!target || !words || !target.isConnected) {
      hide();
      return;
    }
    shown = target;
    tip.textContent = words;
    tip.hidden = false;
    const place = hintPlace(target.getBoundingClientRect(), tip.getBoundingClientRect(), view());
    tip.style.left = `${place.left}px`;
    tip.style.top = `${place.top}px`;
  };
  const hinted = (/** @type {Event} */ event) => (event.target instanceof globalThis.Element ? /** @type {HTMLElement | null} */ (event.target.closest('[data-hint]')) : null);
  const over = (/** @type {Event} */ event) => show(hinted(event));
  const out = (/** @type {PointerEvent} */ event) => {
    if (shown && !(event.relatedTarget instanceof globalThis.Node && shown.contains(event.relatedTarget))) hide();
  };
  const key = (/** @type {KeyboardEvent} */ event) => {
    if (event.key === 'Escape') hide();
  };
  root.addEventListener('pointerover', over);
  root.addEventListener('pointerout', out);
  root.addEventListener('focusin', over);
  root.addEventListener('focusout', hide);
  root.addEventListener('pointerdown', hide);
  root.addEventListener('keydown', key);
  globalThis.addEventListener('scroll', hide, true);
  return () => {
    root.removeEventListener('pointerover', over);
    root.removeEventListener('pointerout', out);
    root.removeEventListener('focusin', over);
    root.removeEventListener('focusout', hide);
    root.removeEventListener('pointerdown', hide);
    root.removeEventListener('keydown', key);
    globalThis.removeEventListener('scroll', hide, true);
    tip.remove();
  };
}
