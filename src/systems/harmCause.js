// @ts-check
// What harms the player when no enemy's blow says it: a fall, a trap, a poison, thirst. The code that lands such a harm
// names its cause, on the hurt itself (characters/playerEntity.js hurtPlayer's `cause`) or by running the harm inside
// withHarmCause. The page sends the cause with the harm (net/gsPageHarms.js) and the game server's balance log writes
// it by name (game-server/src/harmCauseNames.js). No harm is larger or smaller for its cause. A leaf: it imports nothing.

/** Each cause and its code on the wire: append only, a code is never reused. */
export const HARM_CAUSES = Object.freeze({
  fall: 1,
  trap: 2,
  drowning: 3,
  exhaustion: 4,
  sunlight: 5,
  holyGround: 6,
  poison: 7,
  disease: 8,
  survival: 9,
  drainedAttribute: 10,
  wornItem: 11,
  spell: 12,
  player: 13,
  bleeding: 14,
  dragon: 15,
  seaSerpent: 16,
  invasion: 17,
  longFuse: 18,
  bloodCasting: 19,
});

/** @typedef {keyof typeof HARM_CAUSES} HarmCause a cause's key in HARM_CAUSES */
/** @typedef {{ cause: HarmCause, foe: any }} HarmCauseLanding a cause's harm landing now, and the enemy behind it, if known */

/** The highest code a cause may ever have. */
export const HARM_CAUSE_CODE_MAX = 255;

/** The cause whose harm is landing at this moment, or null. @type {HarmCauseLanding | null} */
let landingNow = null;

/**
 * Runs `land` as harm of `cause`: each hurt the player takes while it runs has that cause, unless it names its own.
 * @template T
 * @param {HarmCause} cause @param {() => T} land
 * @param {any} [foe] the enemy behind the harm, when it is known: the one whose blow left a bleed
 * @returns {T} what `land` answers
 */
export function withHarmCause(cause, land, foe = null) {
  const outer = landingNow;
  landingNow = { cause, foe };
  try {
    return land();
  } finally {
    landingNow = outer;
  }
}

/**
 * Calls `land` with `given` as harm of `cause` (withHarmCause), for a call a host already makes.
 * @template {any[]} Given
 * @template T
 * @param {HarmCause} cause @param {(...given: Given) => T} land @param {Given} given
 * @returns {T} what `land` answers
 */
export const landHarmAs = (cause, land, ...given) => withHarmCause(cause, () => land(...given));

/** The cause whose harm is landing now (withHarmCause), or null. @returns {HarmCauseLanding | null} */
export const harmCauseLanding = () => landingNow;

/**
 * The cause of a spell that harms the player with no enemy casting it. Only a trap's spell has neither a caster nor
 * terms of its own; a potion's and a gift's say how they land.
 * @param {any} caster the spell's caster, `{ entity }`, or null
 * @param {any} player
 * @param {any} terms how the spell lands, or null for the common way
 * @returns {HarmCause}
 */
export function spellHarmCause(caster, player, terms) {
  if (caster?.entity) return caster.entity === player ? 'spell' : 'player';
  return terms ? 'spell' : 'trap';
}
