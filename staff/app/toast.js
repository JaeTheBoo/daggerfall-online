// The staff page's toasts: a short line in the page's corner that leaves on its own. Each tab gets the one toaster the
// page makes, so a toast stays up when the member changes tabs.
import { h } from './dom.js';

/** How long a toast stays up, ms. */
export const TOAST_MS = 8000;
/** The most toasts up at once; an older one leaves for a new one. */
export const TOASTS_MAX = 4;

/**
 * The page's toaster: `el` goes once into the page, and `show(words)` puts a toast in it.
 * @param {{ wait?: (done: () => void, ms: number) => unknown }} [deps] `wait` is the page's timer
 */
export function createToaster({ wait = (done, ms) => setTimeout(done, ms) } = {}) {
  const el = h('div', { class: 'toasts', role: 'status', 'aria-live': 'polite' });
  /**
   * Shows one toast. A warning is drawn in the late colour.
   * @param {string} words @param {{ warn?: boolean }} [options]
   */
  function show(words, { warn = false } = {}) {
    const toast = h('div', { class: `toast${warn ? ' warn' : ''}`, text: words });
    toast.addEventListener('click', () => toast.remove());
    el.append(toast);
    while (el.childElementCount > TOASTS_MAX) el.firstElementChild?.remove();
    wait(() => toast.remove(), TOAST_MS);
    return toast;
  }
  return { el, show };
}
