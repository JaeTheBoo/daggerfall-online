// @ts-check
// Touching my own horse on foot: Pet, Feed oats and Give an apple, as rows on the plaque over it
// (scenes/horseCartPool.js hoverName), pressed at the mod's reach. A pet and a feed run through horse care's law
// (systems/upkeep/upkeepRuntime.js act's 'pet', 'feed' and 'treat'), handed here when the care runtime registers its
// uses, so no host is asked. A press that lands starts the horse's moment (`touchMoment`): the 3D horse turns its head
// into the hand and chews, and on the classic lanes the forged close-up plays.

import { t } from '../textManager.js';

/** The plaque's rows, by the moment each starts, and their words in the player's language. */
export const TOUCH_ROW = Object.freeze({ pet: 'horse:pet', oats: 'horse:oats', apple: 'horse:apple' });
export const TOUCH_TEXT = Object.freeze({
  get pet() {
    return t('horse.touch.rowPet', 'Pet');
  },
  get oats() {
    return t('horse.touch.rowOats', 'Feed oats');
  },
  get apple() {
    return t('horse.touch.rowApple', 'Give an apple');
  },
});
/** Each moment's seconds: a pet's strokes, and the bite and the chewing of an apple or of oats (the close-up's
 *  sequences play over them, a shot in 0.15 and 0.2 seconds). */
export const TOUCH_SECONDS = Object.freeze({ pet: 2.7, apple: 3.6, oats: 3.6 });
/** The care runtime's act for each row. */
const VERB = Object.freeze({ pet: 'pet', oats: 'feed', apple: 'treat' });

/** The care runtime's doors (registerUpkeepUses): its `act`, the horse's `reach` and the tier's `care` (null: off). */
let _care = /** @type {{ act: Function, reach: () => any, care: () => any } | null} */ (null);
export function setHorseTouch(doors) {
  _care = doors ?? null;
}

/** The rows over my horse: a pet always, the food while horse care is on. */
export function horseTouchRows() {
  if (!_care) return [];
  const rows = /** @type {{ id: string, label: string }[]} */ ([{ id: TOUCH_ROW.pet, label: TOUCH_TEXT.pet }]);
  if (_care.care?.())
    rows.push({ id: TOUCH_ROW.oats, label: TOUCH_TEXT.oats }, { id: TOUCH_ROW.apple, label: TOUCH_TEXT.apple });
  return rows;
}
/** Whether a plaque row is one of these. */
export const isTouchRow = (id) => Object.values(TOUCH_ROW).includes(id);

let _clock = () => (globalThis.performance?.now?.() ?? Date.now()) / 1000;
/** Tests: the seconds' clock. */
export function setTouchClock(clock) {
  _clock = clock;
}
let _moment = /** @type {{ kind: string, start: number, id: number } | null} */ (null);
let _ids = 0;

/**
 * A row pressed: its act run on the horse (`who` its name; none, the act's own word for it), its line said, and on
 * success the moment begun. Answers whether the row was one of these.
 */
export function touchHorse(id, say = null, who = undefined) {
  const kind = Object.keys(TOUCH_ROW).find((k) => TOUCH_ROW[k] === id);
  if (!kind || !_care) return false;
  const answer = _care.act(VERB[kind], 0, { ...(_care.reach?.() ?? {}), who });
  if (answer?.text) say?.(answer.text);
  if (answer?.ok) _moment = { kind, start: _clock(), id: ++_ids };
  return true;
}

/** The moment playing: `{ kind, t, length, id }` (`t` its seconds so far), or null once it has run its length. */
export function touchMoment(now = _clock()) {
  if (!_moment) return null;
  const length = TOUCH_SECONDS[_moment.kind];
  const seconds = now - _moment.start;
  if (!(seconds >= 0 && seconds <= length)) {
    _moment = null;
    return null;
  }
  return { kind: _moment.kind, t: seconds, length, id: _moment.id };
}
/** The moment cut short: the player walked off or turned away. */
export function endTouch() {
  _moment = null;
}

let _shown = false;
/** The close-up's word each frame (touchView.js): whether it drew. */
export function noteTouchShown(shown) {
  _shown = !!shown;
}
/** Whether the close-up shows: the world's horse and the weapon's hands stand down while it does. */
export const touchShown = () => _shown && _moment !== null;
