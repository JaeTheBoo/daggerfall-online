// @ts-check
// What harms the player when no enemy's blow says it: a fall, a trap, a poison, thirst. The code that lands such a harm
// names its cause, on the hurt itself (characters/playerEntity.js hurtPlayer's `cause`) or by running the harm inside
// withHarmCause. The page sends the cause with the harm (net/gsPageHarms.js) and the game server's balance log writes
// it (game-server/src/balanceLog.js). No harm is larger or smaller for its cause. A leaf: it imports nothing.

/** Each cause: its `code` on the wire, append only and never reused, and the `name` a log line gives it in every
 *  language. */
export const HARM_CAUSES = Object.freeze({
  fall: { code: 1, name: 'Fall' },
  trap: { code: 2, name: 'Trap' },
  drowning: { code: 3, name: 'Drowning' },
  exhaustion: { code: 4, name: 'Exhaustion' },
  sunlight: { code: 5, name: 'Sunlight' },
  holyGround: { code: 6, name: 'Holy ground' },
  poison: { code: 7, name: 'Poison' },
  disease: { code: 8, name: 'Disease' },
  survival: { code: 9, name: 'Cold, heat or thirst' },
  drainedAttribute: { code: 10, name: 'Drained attribute' },
  wornItem: { code: 11, name: 'Worn item' },
  spell: { code: 12, name: 'Own or lingering spell' },
  player: { code: 13, name: 'Another player' },
  bleeding: { code: 14, name: 'Bleeding' },
  dragon: { code: 15, name: 'Dragon' },
  seaSerpent: { code: 16, name: 'Sea serpent' },
  invasion: { code: 17, name: 'Invasion' },
});

/** @typedef {keyof typeof HARM_CAUSES} HarmCause a cause's key in HARM_CAUSES */
/** @typedef {{ cause: HarmCause, foe: any }} HarmCauseLanding a cause's harm landing now, and the enemy behind it, if known */

/** The highest code a cause may ever have. */
export const HARM_CAUSE_CODE_MAX = 255;

/** Each cause's name by its code. */
const NAME_BY_CODE = new Map(Object.values(HARM_CAUSES).map(({ code, name }) => [code, name]));

/**
 * The name a log line gives the cause of `code`: a code this build does not know keeps its number, and no code at all
 * is null.
 * @param {number | null | undefined} code
 * @returns {string | null}
 */
export const harmCauseName = (code) => (code == null ? null : (NAME_BY_CODE.get(code) ?? `Cause ${code}`));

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
