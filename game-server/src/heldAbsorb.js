// A held foe's spell its leading seat's Spell Absorption drank (`fcast` `ab`, scenes/gsFoeCasts.js). The page lands a
// held foe's spell on its own player and rolls the absorption, as it always has. What it gave back is a rise of the
// page's magicka, which the count pays only from credit (seatVitals.js): so the server credits the most the seat's
// own record could have drunk of that spell, by every source the chain rolls, and a page that drank past it is cut.
import { tryAbsorption, absorbRefund } from '../../src/systems/absorption.js';
import { computeEnchantmentMods } from '../../src/systems/enchantments.js';

/** Where the seat may have stood as it drank, since the page's clock and its walls are its own: indoors, outdoors
 *  by day, outdoors by night (absorption.js careerAbsorbs). */
const PLACES = Object.freeze([{ inside: true, day: false }, { inside: false, day: true }, { inside: false, day: false }]);
/** A roll that every chance above none passes: the most, never a draw of the room's dice. */
const PASSES = () => 0;

/**
 * The most magicka `spell` gives back to a body whose magic is `target`: each Destruction effect it could drink in the
 * best of the places, with room in its pool for all of it, then the chain's half (absorption.js absorbRefund).
 */
export function mostAbsorbed(spell, target) {
  if (!target) return 0;
  const probe = Object.create(target);
  computeEnchantmentMods(probe, null, { clampMagicka: false });
  // the page's own pool decided what fitted: the count's would only refuse a drink its page made
  Object.defineProperty(probe, 'magicka', { value: 0, writable: true });
  Object.defineProperty(probe, 'maxMagicka', { value: Number.MAX_SAFE_INTEGER, writable: true });
  const absorbing = probe._enchantMods?.absorbsSpells === true;
  let most = 0;
  for (const place of PLACES) {
    let points = 0;
    for (const e of spell?.effects ?? []) points += tryAbsorption(e, spell.rangeType ?? 0, probe, { ...place, absorbing, rolls: PASSES });
    most = Math.max(most, points);
  }
  return absorbRefund(most);
}

/**
 * The most a held foe's `spell` gives back to the seat that drank it. The seat's magic is the room's own
 * (seatMagic.js), with the wards it cast and wears; where the room keeps none, its record alone.
 */
export function heldDrink(room, seat, spell, nowMs) {
  const magic = room.spells?.magic ?? null;
  const M = magic ? magic.of(seat, nowMs) : null;
  if (M) magic._worn(M);
  return mostAbsorbed(spell, M?.target ?? seat.sheet ?? null);
}
