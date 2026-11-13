// The tier a served foe teaches a seat at past 100: the tier of that seat's own page copy of the foe. Each page builds
// its copy at its own player's level and scales it by its own standing (dungeonContext.js applyProgressionScalingTo),
// so the server works the copy's challenge level out for each seat, as the page does, and never reads its own build.
import { progressionScaling, combatStanding, dungeonShare, foeShare, placeVeteran } from '../../src/systems/skillSoftcap.js';
import { dungeonRarityTier } from '../../src/systems/loot/lootRarity.js';
import { dungeonTier } from '../../src/systems/dungeon/dungeonTier.js';
import { effectiveLevel } from '../../src/systems/mentorMode.js';
import { superFoeLevel } from '../../src/world/superDungeon/sdDungeon.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';

/** No place and no share: a room with no dungeon to read. */
const NO_TERMS = Object.freeze({ share: 0, place: 0, superTier: false });

/**
 * A served dungeon's terms for its foes' copies, as the page reads them at its build: the dungeon's share of a
 * player's standing, the place's veteran (the loot ladder is on online), and whether class foes stand at the Abyss's
 * level.
 */
export function roomChallenge(/** @type {any} */ location) {
  const type = location?.mapTableData?.dungeonType;
  if (!Number.isInteger(type)) return NO_TERMS;
  return { share: dungeonShare(type), place: placeVeteran(dungeonRarityTier(type)), superTier: dungeonTier(location) === 'super' };
}

/**
 * The standing a seat's page scales its copies by (skillSoftcap.js combatStanding), worked out again only when the
 * sheet or the mentor overlay is another, so a blow reads it for nothing.
 */
export function standingOf(/** @type {any} */ e) {
  const t = e.tally;
  const s = e.standing;
  if (s && s.sheet === t.seat?.sheet && s.mentor === t._mentor) return s.value;
  e.standing = { sheet: t.seat?.sheet, mentor: t._mentor, value: combatStanding(t) };
  return e.standing.value;
}

/**
 * The challenge level the seat's page copy of server foe `f` teaches at (enemyEntity.js applyProgressionScaling): a
 * class foe at the seat's effective level (the Abyss's floor under it), any other foe at its own; a layout foe scaled
 * by the seat's standing, the dungeon's share and the place, and a rest encounter, which every page stands as a
 * puppet, by the place alone. A layout record that names its level is never scaled.
 * @param {any} e the seat's events @param {any} f @param {any} terms roomChallenge's
 */
export function copyChallengeLevel(e, f, terms) {
  const entity = f.entity;
  const fixed = f.src?.level != null;
  const own = effectiveLevel(e.tally);
  const level = entity.isClass && !fixed ? (terms.superTier ? superFoeLevel(own) : own) : (entity.level ?? 1);
  if (fixed) return level;
  const puppet = f.enc === true;
  const scaling = progressionScaling(puppet ? null : standingOf(e), puppet ? 0 : terms.share, foeShare(ENEMY_BASICS[f.t]?.level ?? entity.level, entity.isClass), terms.place);
  return level + (scaling?.challengeLevels ?? 0);
}

/** The room's terms, read once a room. */
export const termsOf = (/** @type {any} */ room) => (room ? (room.challenge ??= roomChallenge(room.level?.location)) : NO_TERMS);
