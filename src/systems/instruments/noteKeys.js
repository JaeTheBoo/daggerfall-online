// @ts-check
// The keys an instrument's eight notes are played on, and how the lane shows them. Three ways in, all live at once:
// the four arrows for the low four notes and Shift with an arrow for the high four, as a rhythm game lays them out;
// the keypad's 1 to 8; and the hotbar's first eight keys as the player has bound them (instrumentPlay.js NOTE_ACTIONS),
// which also carries a pad's d-pad. The lane draws the way the player last played: four columns, a square for a plain
// arrow and a round for Shift, or eight columns, one a key. Pure but for the remembered way (the prefs' shelf).
import { getPref, setPref } from '../uiPrefs.js';

/** The two ways the lane is drawn: by the arrows (four columns) or by the numbers (eight). */
export const NOTE_LAYOUTS = Object.freeze(['arrows', 'numbers']);
/** The prefs' key the last way played is kept under. */
export const NOTE_LAYOUT_PREF = 'instrumentKeys';
/** The four arrows in the lane's order, left to right: the low four notes, and with Shift the high four. */
export const ARROW_CODES = Object.freeze(['ArrowLeft', 'ArrowDown', 'ArrowUp', 'ArrowRight']);
/** The arrows as the lane and the hints draw them. */
export const ARROW_GLYPHS = Object.freeze(['←', '↓', '↑', '→']);
/** Shift as a hint draws it. */
export const SHIFT_GLYPH = '⇧';
/** The keypad's keys: 1 to 8 the notes, 9 the songbook and 0 the stop, as the number row's are. */
export const NUMPAD_NOTE_CODES = Object.freeze(['Numpad1', 'Numpad2', 'Numpad3', 'Numpad4', 'Numpad5', 'Numpad6', 'Numpad7', 'Numpad8']);
export const NUMPAD_BOOK_CODE = 'Numpad9';
export const NUMPAD_STOP_CODE = 'Numpad0';
/** The notes a plain arrow plays; Shift adds this many. */
export const ARROW_NOTES = ARROW_CODES.length;
/** The actions that move the player: an arrow the player has bound to one is theirs to walk with, never a note. */
export const MOVE_ACTIONS = Object.freeze(['MoveForwards', 'MoveBackwards', 'MoveLeft', 'MoveRight']);

/** The note (1 to 8) an arrow plays, Shift held or not, or 0 for a key that is no arrow. */
export function arrowNote(/** @type {string} */ code, shift = false) {
  const i = ARROW_CODES.indexOf(code);
  return i < 0 ? 0 : i + 1 + (shift ? ARROW_NOTES : 0);
}

/** The instrument's key (1 to 10: the notes, the songbook, the stop) a keypad key is, or 0. */
export function numpadKey(/** @type {string} */ code) {
  const i = NUMPAD_NOTE_CODES.indexOf(code);
  if (i >= 0) return i + 1;
  if (code === NUMPAD_BOOK_CODE) return ARROW_NOTES * 2 + 1;
  return code === NUMPAD_STOP_CODE ? ARROW_NOTES * 2 + 2 : 0;
}

/** The way the lane is drawn now: the way last played, the arrows before any. */
export const noteLayout = () => (getPref(NOTE_LAYOUT_PREF) === 'numbers' ? 'numbers' : 'arrows');
/** A note played on `layout`'s keys: kept as the way the lane is drawn, written only when it changes. */
export function playedOn(/** @type {string} */ layout) {
  if (!NOTE_LAYOUTS.includes(layout) || noteLayout() === layout) return false;
  setPref(NOTE_LAYOUT_PREF, layout);
  return true;
}

/** The lane's columns in a layout. */
export const laneColumns = (/** @type {string} */ layout) => (layout === 'numbers' ? ARROW_NOTES * 2 : ARROW_NOTES);

/**
 * Where note `note` (1 to 8) falls in a layout's lane: its column, and its mark's shape - a square for a plain key, a
 * round for one played with Shift. The numbers' lane has a column a note and every mark square.
 */
export function laneOf(/** @type {number} */ note, /** @type {string} */ layout) {
  if (layout === 'numbers') return { column: note - 1, shape: 'square' };
  return { column: (note - 1) % ARROW_NOTES, shape: note > ARROW_NOTES ? 'round' : 'square' };
}

/** A note's key in an arrows lane's words: the arrow, with Shift's mark before a high note. */
export const arrowWord = (/** @type {number} */ note) =>
  `${note > ARROW_NOTES ? SHIFT_GLYPH : ''}${ARROW_GLYPHS[(note - 1) % ARROW_NOTES] ?? ''}`;
