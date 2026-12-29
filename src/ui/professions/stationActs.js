// @ts-check
// What the small games of the stations share (ui/professions/profPages.js, ui/professions/gemCraft/grindPanel.js): the
// frame that moves an act on and draws it, the button it is pressed with, and its keys.
import { isTextEntryTarget, isDomControlTarget } from '../input.js';

/** The most a frame counts for: a page that stalled does not run an act on at once. */
const LONGEST_FRAME_S = 0.1;
/** A frame's wait where the page has no frames of its own. */
const FRAME_MS = 16;
/** The keys an act is pressed with. */
const PRESS_KEYS = Object.freeze(['Space', 'Enter', 'NumpadEnter']);

const nowMs = () => globalThis.performance?.now?.() ?? Date.now();

/** Whether the player asked for less motion. */
export const wantsCalm = () => globalThis.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches === true;

/** Keeps a key from the page and from the game under it. @param {any} event */
export function takeKey(event) {
  event.preventDefault?.();
  event.stopImmediatePropagation?.();
  event.stopPropagation?.();
}

/**
 * Whether a key is the act's to take: Space or Enter anywhere but a field or another control. The act's own button counts
 * as the act's. @param {any} event @param {any} ownButton
 */
export function isActKey(event, ownButton) {
  if (!PRESS_KEYS.includes(event.code) || isTextEntryTarget(event.target)) return false;
  return !isDomControlTarget(event.target) || event.target === ownButton;
}

/** An act's keys: one press a key, and a held key's repeats press nothing. @param {any} event @param {any} ownButton
 *  @param {(event: any) => void} press */
export function actKey(event, ownButton, press) {
  if (!isActKey(event, ownButton)) return;
  takeKey(event);
  if (!event.repeat) press(event);
}

/**
 * An act's button. It is pressed as the pointer goes down, because a click comes on the release and would judge a press on
 * the beat late. A click that no pointer made, as a screen reader's, presses it once.
 * @param {Function} el @param {string} word @param {(event?: any) => void} press
 */
export function actButton(el, word, press) {
  const button = el('button', 'act primary', word);
  button.type = 'button';
  let isPointed = false;
  button.onpointerdown = (/** @type {any} */ event) => {
    event?.preventDefault?.();
    isPointed = true;
    press(event);
  };
  button.onclick = (/** @type {any} */ event) => {
    if (!isPointed) press(event);
    isPointed = false;
  };
  return button;
}

/**
 * Runs an act frame by frame until it is stopped. An act whose page is gone is cancelled, and spends nothing.
 * @param {object} loop
 * @param {() => { tick: (seconds: number) => void, cancel: () => void } | null} loop.act the act under way, or null once it ended
 * @param {() => any} loop.surface what the act is drawn on
 * @param {() => void} loop.onGone told when the page went away under the act, once it is cancelled
 * @param {(seconds: number) => boolean | void} loop.draw draws a frame, `seconds` after the last; `false` ends the loop
 * @param {Record<string, (event: any) => void>} loop.keys the document's key events the act hears first, by their names
 * @param {() => void} [loop.onAway] told when the player's hand leaves the page: another window, or another tab
 * @returns {{ stop: () => void, lead: (event: any) => number }} `lead` is how long after the last frame a press came, in seconds
 */
export function startActLoop({ act, surface, onGone, draw, keys, onAway }) {
  const page = globalThis.document;
  const nextFrame =
    globalThis.requestAnimationFrame?.bind(globalThis) ?? ((/** @type {any} */ run) => setTimeout(run, FRAME_MS));
  const dropFrame = globalThis.cancelAnimationFrame?.bind(globalThis) ?? clearTimeout;
  let isLive = true;
  let isInFrame = false;
  /** @type {any} */
  let frameId = 0;
  /** @type {number | null} */
  let frameAt = null;

  /** Asks for the next frame. A frame source that answers at once is a timer's, or the loop would run inside itself. */
  const ask = () => {
    frameId = nextFrame(() => (isInFrame ? setTimeout(frame, FRAME_MS) : frame()));
  };
  function frame() {
    const running = act();
    if (!isLive || !running) return;
    isInFrame = true;
    try {
      const drawnOn = surface();
      if (!drawnOn || drawnOn.isConnected === false) {
        running.cancel();
        onGone();
        return;
      }
      const now = nowMs();
      const seconds = frameAt === null ? 0 : Math.min(LONGEST_FRAME_S, (now - frameAt) / 1000);
      frameAt = now;
      running.tick(seconds);
      if (draw(seconds) !== false) ask();
    } finally {
      isInFrame = false;
    }
  }

  for (const [name, hear] of Object.entries(keys)) page?.addEventListener?.(name, hear, true);
  if (onAway) {
    globalThis.addEventListener?.('blur', onAway);
    page?.addEventListener?.('visibilitychange', onAway);
  }
  // The first frame waits until the page that drew the act is in the document, or the act would read its page as gone.
  Promise.resolve().then(() => {
    if (isLive) ask();
  });
  return {
    stop() {
      isLive = false;
      dropFrame(frameId);
      for (const [name, hear] of Object.entries(keys)) page?.removeEventListener?.(name, hear, true);
      if (!onAway) return;
      globalThis.removeEventListener?.('blur', onAway);
      page?.removeEventListener?.('visibilitychange', onAway);
    },
    lead: (event) => (frameAt !== null && Number.isFinite(event?.timeStamp) ? (event.timeStamp - frameAt) / 1000 : 0),
  };
}
