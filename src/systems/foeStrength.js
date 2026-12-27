// @ts-check
// A foe's strength, as the uses past 100 weigh it (skillSoftcap.js challengeTier): how many times its kind its marks
// stand it, a tiered ground, an elite, a champion, a boss, a giant or a revenant. Every mark multiplies the same two
// numbers on the foe, its health's (`healthMult`) and its blows' (`damageScale`), so the strength is read off them. The
// layer that answers the player (the place, the climb and the hero's threat) is noted apart and left out: it grows with
// the player, not with the foe's marks. A puppet's marks on its health are its owner's word, noted apart too, so its
// poise is left as it was. The page's copy and the game server's build read the same number. A leaf.

/** A multiplier as it stands, or 1 where none stands. @param {unknown} value */
const multiplierOf = (value) => (typeof value === 'number' && Number.isFinite(value) && value > 0 ? value : 1);

/**
 * `share` multiplied into the record `key` on `entity`, a record of one health and one blows multiplier.
 * @param {any} entity @param {'ownerMarks' | 'playerScale'} key @param {{ health?: number, blows?: number }} share
 */
function multiplyInto(entity, key, { health = 1, blows = 1 }) {
  if (!entity) return;
  const was = entity[key];
  entity[key] = {
    health: multiplierOf(was?.health) * multiplierOf(health),
    blows: multiplierOf(was?.blows) * multiplierOf(blows),
  };
}

/**
 * A mark its owner stood on a puppet's copy that this copy does not stand itself, since its maximum and its blows are
 * its owner's word: `health` and `blows` are what the mark multiplies on the owner's copy. Only the strength reads it.
 * @param {any} entity the puppet's entity @param {{ health?: number, blows?: number }} mark
 */
export function noteOwnerMark(entity, mark) {
  multiplyInto(entity, 'ownerMarks', mark);
}

/**
 * A layer that answers the player, as it was stood on a foe (enemyEntity.js applyProgressionScaling, and farFoeStats.js
 * wearFarStats in a dungeon far from a city): `health` its share of the foe's `healthMult` and `blows` its share of
 * its `damageScale`. The strength leaves it out.
 * @param {any} entity the foe's entity @param {{ health?: number, blows?: number }} share
 */
export function notePlayerScale(entity, share) {
  multiplyInto(entity, 'playerScale', share);
}

/**
 * What a foe's marks multiply its kind's health and its blows by: each without the layer that answers the player, and
 * with a puppet's owner's marks.
 * @param {any} foe the foe's entity
 * @returns {{ health: number, blows: number }}
 */
export const foeMarks = (foe) => ({
  health: (multiplierOf(foe?.healthMult) * multiplierOf(foe?.ownerMarks?.health)) / multiplierOf(foe?.playerScale?.health),
  blows: (multiplierOf(foe?.damageScale) * multiplierOf(foe?.ownerMarks?.blows)) / multiplierOf(foe?.playerScale?.blows),
});

/**
 * How many times its kind a foe's marks stand it: the square root of its health's multiplier times its blows'. Never
 * under 1, so a mark only ever raises what a foe teaches.
 * @param {any} foe the foe's entity
 * @returns {number}
 */
export function foeMarkStrength(foe) {
  const { health, blows } = foeMarks(foe);
  return Math.max(1, Math.sqrt(health * blows));
}
