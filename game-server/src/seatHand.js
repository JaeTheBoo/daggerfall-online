// The piece a seat's melee blow is rolled with. The record holds the hand the character had when it was read, and a
// read again comes only when a skill, a mastery or the pack's pieces move: a blade drawn from the pack since is in no
// hand of the record. So a melee `hit` names the piece its swing struck with (gsWire.js hitHand), and the blow rolls
// with that piece where the record's pack holds it: by its id, else by its kind and metal. A piece the pack does not
// hold rolls nothing new: the blow takes the record's own hand, as a seat with no record and a swing that names
// nothing do. The bare hand is a fist, or the wraps the record's hand holds. Once the server holds what the seat
// wears (seatWear.js), the named piece is looked for in the sheet's hands alone.
import { isHandWraps } from '../../src/characters/handWrapsIds.js';
import { wornHands } from './seatWear.js';
import { siegeIsBow } from '../../src/net/siege/siegeRef.js';
import { wellFormed } from './shots.js';

/** A pack's piece a melee blow can be rolled with: a weapon the rolls can read, no bow and no wraps. */
const meleePiece = (/** @type {any} */ it) => it?.group === 'Weapons' && wellFormed(it) && !siegeIsBow(it.templateIndex) && !isHandWraps(it);

/**
 * The weapon a seat's melee blow rolls with, for the swing's named `hand` (gsWire.js readHitHand) and the record's own
 * hand `held` (foes.js weaponOf): the named piece of the record's pack, else `held`. Null for the bare hand.
 * @param {any} seat @param {import('../../src/net/gsWire.js').GsHand|undefined} hand @param {any} held
 */
export function handWeapon(seat, hand, held) {
  if (!hand || seat?.sheetFrom !== 'record') return held;
  if ('bare' in hand) return isHandWraps(held) ? held : null;
  const items = wornHands(seat) ?? (Array.isArray(seat.sheet?.items) ? seat.sheet.items : []);
  const byId = hand.u ? items.find((it) => it?.uid === hand.u) : null;
  if (byId) return meleePiece(byId) ? byId : held;
  const [template, material] = hand.w;
  const named = (/** @type {any} */ it) => meleePiece(it) && it.templateIndex === template && (it.material ?? 0) === material;
  if (named(held)) return held;
  return items.find(named) ?? held;
}
