// @ts-check
// What a page's swing at a foe the game server rolls says of itself (net/gsWire.js readGsSwingTerms): the way it
// struck, the off hand of a pair, and the technique it was, with one number for every blow of the technique's press.
// The page rolls nothing on such a foe; the server holds each term to the record and rolls the blow as this page's
// own swing would have (game-server/src/seatSwing.js).
import { GS_SWING_WAYS, GS_PRESS_MAX } from './gsWire.js';

/** Each press's number, by the token its blows carry (combat/techniques.js `use`). @type {WeakMap<object, number>} */
const presses = new WeakMap();
let pressed = 0;

/**
 * The terms of the swing `weapon` (a PlayerWeapon) is striking with now, its way `way` (the machine's state at the
 * hit). A technique's blow is its lead hand's, so it names no off hand.
 * @param {any} weapon @param {string|null|undefined} [way]
 * @returns {{ sw?: number, oh?: 1, tc?: string, tu?: number }}
 */
export function gsSwingTerms(weapon, way = weapon?.machine?.state) {
  /** @type {{ sw?: number, oh?: 1, tc?: string, tu?: number }} */
  const out = {};
  const sw = GS_SWING_WAYS.indexOf(/** @type {string} */ (way));
  if (sw >= 0) out.sw = sw;
  const blow = weapon?.techniqueBlow ?? null;
  if (blow && typeof blow.id === 'string') {
    out.tc = blow.id;
    const use = blow.use && typeof blow.use === 'object' ? blow.use : blow;
    let n = presses.get(use);
    if (n == null) presses.set(use, (n = pressed = (pressed % GS_PRESS_MAX) + 1));
    out.tu = n;
  } else if (weapon?.offStrike) out.oh = 1;
  return out;
}
