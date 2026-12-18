// @ts-check
// Stone's Throw's effect and how many stones it throws. A leaf: the price (spellcost.js), the cast (spellcast.js), the
// Spell Maker and the game server all read it, and it imports nothing, so none of them reaches into another.

/** Stone's Throw's effect type, the port's own: no classic effect uses 47. Its sub type is 255, none. */
export const STONE_THROW_TYPE = 47;
/** Stone's Throw's key as the Spell Maker lists its effects (`type,subType`). */
export const STONE_THROW_KEY = `${STONE_THROW_TYPE},255`;

/**
 * Whether `effect` is Stone's Throw, a Destruction effect whose cast throws a stone in place of its element's bolt.
 * @param {{ type?: number } | null | undefined} effect
 * @returns {boolean}
 */
export const isStoneThrowEffect = (effect) => effect?.type === STONE_THROW_TYPE;

/** The field of a Stone's Throw effect that says how many stones it throws. No other effect carries it. */
export const STONE_COUNT_FIELD = 'stoneCount';
/** The fewest and the most stones one Stone's Throw throws: the Spell Maker's Stones spinner. */
export const STONE_COUNT_MIN = 1;
export const STONE_COUNT_MAX = 10;

/**
 * The stones a Stone's Throw effect throws, STONE_COUNT_MIN to STONE_COUNT_MAX: its `stoneCount`, or one where it
 * names none.
 * @param {{ stoneCount?: number } | null | undefined} effect
 * @returns {number}
 */
export function stoneCountOf(effect) {
  const count = Math.trunc(Number(effect?.[STONE_COUNT_FIELD]));
  return Number.isFinite(count) ? Math.min(STONE_COUNT_MAX, Math.max(STONE_COUNT_MIN, count)) : STONE_COUNT_MIN;
}

/**
 * The Stone's Throw effect of `spell`, or null for a spell that throws no stone.
 * @param {{ effects?: ReadonlyArray<any> } | null | undefined} spell
 * @returns {any}
 */
export const stoneThrowEffectOf = (spell) => (Array.isArray(spell?.effects) ? (spell.effects.find(isStoneThrowEffect) ?? null) : null);

/**
 * The stones a cast of `spell` throws, each one carrying the whole spell: 0 for a spell that throws none.
 * @param {{ effects?: ReadonlyArray<any> } | null | undefined} spell
 * @returns {number}
 */
export function stonesThrownBy(spell) {
  const effect = stoneThrowEffectOf(spell);
  return effect ? stoneCountOf(effect) : 0;
}

/**
 * Whether a cast of `spell` throws a stone: one of its effects is Stone's Throw.
 * @param {{ effects?: ReadonlyArray<any> } | null | undefined} spell
 * @returns {boolean}
 */
export const throwsStone = (spell) => stoneThrowEffectOf(spell) !== null;
