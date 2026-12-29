// @ts-check
// Which enemies a blow of the player's reaches past the one it struck, and how much of an element each takes: the one
// law for every power, wound and explosion that spreads (lootPowers.js, foeWounds.js, arcanePowers.js, the game server's
// spells).
import { friendlyProtected } from '../../combat/playerWeapon.js';
import { REACH_RISE_M } from '../sigil/sigilSetPowers.js';
import { careerTolerance, EFFECT_FLAGS } from '../spellcast.js';

const ELEMENT_FLAG = Object.freeze({
  fire: EFFECT_FLAGS.Fire,
  frost: EFFECT_FLAGS.Frost,
  shock: EFFECT_FLAGS.Shock,
  poison: EFFECT_FLAGS.Poison,
  magic: EFFECT_FLAGS.Magic,
});
/** How much of an element a foe takes: none where it is immune, half where it resists, else the whole.
 *  @param {any} target @param {string} element */
export function elementShare(target, element) {
  const tolerance = careerTolerance(
    target?.career ?? {},
    ELEMENT_FLAG[/** @type {keyof typeof ELEMENT_FLAG} */ (element)] ?? 0,
  );
  if (tolerance === 'Immune') return 0;
  return tolerance === 'Resistant' ? 0.5 : 1;
}

/** The metres between two places on the ground. @param {number[]} a @param {number[]} b */
export const apartOnGround = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
/** @param {number[]} a @param {number[]} b */
const rise = (a, b) => Math.abs((a[1] ?? 0) - (b[1] ?? 0));

/**
 * The live foes that a harm of the player's may reach within `metres` of `feet`: never `except`, an ally, a foe at peace,
 * one a storey away or one behind a wall.
 * @param {any} door the scene the player stands in (playerDoor.js) @param {number[]} feet @param {number} metres
 * @param {any} [except] a foe's entity @returns {any[]}
 */
export function near(door, feet, metres, except) {
  return door
    .foes()
    .filter(
      (/** @type {any} */ foe) =>
        foe.entity !== except &&
        !foe.dead &&
        foe.ai?.feet &&
        !friendlyProtected(foe, { protection: true }) &&
        rise(foe.ai.feet, feet) <= REACH_RISE_M &&
        apartOnGround(foe.ai.feet, feet) <= metres &&
        (!door.clear || door.clear(feet, foe.ai.feet)),
    );
}
