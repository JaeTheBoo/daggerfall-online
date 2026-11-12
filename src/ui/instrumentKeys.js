// @ts-check
// The instrument's keys while one is up (systems/instruments/instrumentPlay.js, noteKeys.js): the arrows for the low four
// notes and Shift with an arrow for the high four, the keypad's 1 to 8, and the hotbar keys the player has bound (the
// quickslots' four and the hotbar's 5 to 10: the notes, the songbook and the stop). This listener takes them first, on
// the window's capture, and stops them there: no slot is used, no turn is made and no host sees the press. While the
// songbook is open the arrows move its pick. A key the player bound to a hotbar slot plays that slot's key, and an arrow
// or keypad key bound to walking stays theirs. The attack button plays the last note again. Nothing is taken while a
// window is up, while text is typed or a page control has the focus, or with no instrument up.
import { eventActions, isTextEntryTarget, isDomControlTarget, hostPaused, isSwingButton } from './input.js';
import {
  instrumentHoldsKeys, instrumentKeyOfAction, instrumentKey, replayNote, instrumentMenuOpen, instrumentNav,
} from '../systems/instruments/instrumentPlay.js';
import { arrowNote, numpadKey, playedOn, ARROW_CODES, MOVE_ACTIONS } from '../systems/instruments/noteKeys.js';
import { NOTES } from '../systems/instruments/instrumentVoices.js';

/** The instrument's key a key event is by its binding, 1 to 10, or 0. */
export function noteOfEvent(e) {
  for (const action of eventActions(e)) {
    const n = instrumentKeyOfAction(action);
    if (n) return n;
  }
  return 0;
}

/** The songbook's way an arrow moves its pick. */
const ARROW_NAV = Object.freeze({ ArrowUp: 'up', ArrowDown: 'down', ArrowRight: 'choose', ArrowLeft: 'back' });

/** Whether a key is the player's to walk with: bound, plain, to one of the moves. */
const walksOn = (code) => eventActions({ code }).some((a) => MOVE_ACTIONS.includes(a));

/**
 * What a key event is to the instrument up: `{ key }` its key (1 to 10) and `layout` the way it played a note (the
 * lane drawn by it), `{ nav }` a move of the open songbook's pick, or null for a key that is none of them.
 * @param {any} e
 */
export function instrumentKeyOf(e) {
  const code = e?.code ?? '';
  // the player's own hotbar binding first: a key they bound to a slot is that slot's key, arrow or keypad alike
  const bound = noteOfEvent(e);
  if (bound) return { key: bound, layout: bound <= NOTES ? 'numbers' : null };
  if (walksOn(code)) return null;
  const pad = numpadKey(code);
  if (pad) return { key: pad, layout: pad <= NOTES ? 'numbers' : null };
  if (!ARROW_CODES.includes(code)) return null;
  if (instrumentMenuOpen()) return { nav: ARROW_NAV[/** @type {keyof typeof ARROW_NAV} */ (code)] };
  return { key: arrowNote(code, !!e.shiftKey), layout: 'arrows' };
}

const free = (e) =>
  instrumentHoldsKeys() && hostPaused() !== true && !isTextEntryTarget(e?.target) && !isDomControlTarget(e?.target);

let _installed = null;
/** Listen once on `win`. Answers whether the listeners stand. */
export function installInstrumentKeys(win = globalThis.window) {
  if (_installed || !win?.addEventListener) return !!_installed;
  const onKey = (e) => {
    if (!free(e) || e.metaKey || e.ctrlKey || e.altKey) return;
    const what = instrumentKeyOf(e);
    if (!what) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if (e.repeat) return;
    if (what.nav) {
      instrumentNav(what.nav);
      return;
    }
    if (what.layout && !instrumentMenuOpen()) playedOn(what.layout);
    instrumentKey(what.key);
  };
  const onMouse = (e) => {
    if (!free(e) || !globalThis.document?.pointerLockElement || !isSwingButton(e.button)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    replayNote();
  };
  win.addEventListener('keydown', onKey, true);
  win.addEventListener('mousedown', onMouse, true);
  _installed = { win, onKey, onMouse };
  return true;
}
