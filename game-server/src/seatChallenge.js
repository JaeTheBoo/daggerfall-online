// The tier a served foe teaches a seat at past 100: the tier of that seat's own page copy of the foe. Each page builds
// its copy at its own player's level and scales it by its own standing (dungeonContext.js applyProgressionScalingTo),
// so the server works the copy's challenge level out for each seat, as the page does, and never reads its own build.
import { progressionScaling, combatStanding, dungeonShare, foeShare, placeVeteran } from '../../src/systems/skillSoftcap.js';
import { dungeonRarityTier } from '../../src/systems/loot/lootRarity.js';
import { dungeonTier } from '../../src/systems/dungeon/dungeonTier.js';
import { effectiveLevel } from '../../src/systems/mentorMode.js';
import { heroThreat } from '../../src/systems/heroThreat.js';
import { superFoeLevel } from '../../src/world/superDungeon/sdDungeon.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { foeMarkStrength } from '../../src/systems/foeStrength.js';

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
 * puppet, by the place alone. A layout record that names its level is never scaled. The level is then times the
 * foe's strength (foeStrength.js), which every copy reads the same, so this build's own marks stand for the copy's.
 * @param {any} e the seat's events @param {any} f @param {any} terms roomChallenge's
 */
export function copyChallengeLevel(e, f, terms) {
  const entity = f.entity;
  const fixed = f.src?.level != null;
  const own = effectiveLevel(e.tally);
  const level = entity.isClass && !fixed ? (terms.superTier ? superFoeLevel(own) : own) : (entity.level ?? 1);
  if (fixed) return level * foeMarkStrength(entity);
  const puppet = f.enc === true;
  const scaling = progressionScaling(puppet ? null : standingOf(e), puppet ? 0 : terms.share, foeShare(ENEMY_BASICS[f.t]?.level ?? entity.level, entity.isClass), terms.place);
  return (level + (scaling?.challengeLevels ?? 0)) * foeMarkStrength(entity);
}

/** The level a seat fights at, the mentored one while it mentors. A seat whose record is still being read stands at its
 *  seat's word. @param {any} seat @returns {number} */
export const seatLevelOf = (seat) => (seat?.events?.tally ? effectiveLevel(seat.events.tally) : (seat?.level ?? 1));

/**
 * The hero's threat of a seat's level and its Renown, as its page reads its own (systems/heroThreat.js heroThreatOf):
 * the level it fights at, and no Renown while mentoring.
 * @param {any} seat @returns {import('../../src/systems/heroThreat.js').HeroThreat}
 */
export const seatThreatOf = (seat) => heroThreat(seatLevelOf(seat), seat?.events?.tally?._mentor ? null : (seat?.renown ?? null));

/**
 * What a seat's own build scales a foe by: its standing, and the hero's threat of its level and its Renown, null
 * where neither pays (seatThreatOf).
 * @param {any} seat @returns {{ standing: any, hero: any }}
 */
export function seatScaleOf(seat) {
  const tally = seat?.events?.tally ?? null;
  const threat = seatThreatOf(seat);
  // a seat whose record is still being read has no tally yet: its sheet, where it has one, stands in
  const standing = tally ? standingOf(seat.events) : seat?.sheet ? combatStanding(seat.sheet) : null;
  return { standing, hero: threat.damage > 1 || threat.health > 1 ? threat : null };
}

/**
 * Whether each seat's page copy of a served foe reads that page's own hero threat, as the server's build reads its
 * seat's (buildScaling, wilds.js wildsScalingOf): a room's layout foe and a rest's encounter, unless its record names
 * its level, and a led foe its asker's dungeon or wilds terms scale. Never an ally. A room is built for one seat, so a
 * blow at another seat is rolled at that seat's own miss cut where this holds (seatRolls.js rollAtSeat).
 * @param {any} record the foe's record (foes.js _build) @param {boolean} led whether its page leads it
 */
export function answersSeatHero(record, led) {
  if (!record || record.ally || record.allied) return false;
  return led ? !!(record.street?.dungeon || record.street?.wilds) : record.level == null;
}

/**
 * The scaling a dungeon's foe is built with, as its page's build works it out (dungeonContext.js
 * applyProgressionScalingTo). `who` is seatScaleOf's for the seat the room's foes stand for: its standing by the
 * dungeon's share, and its hero's threat. With no `who` the place alone scales the foe, as it does a rest's
 * encounter, which every page stands as a puppet. Null where nothing scales it.
 * @param {any} entity @param {any} basics the kind's row @param {any} terms roomChallenge's @param {any} who
 */
export function buildScaling(entity, basics, terms, who) {
  return progressionScaling(who?.standing ?? null, who ? terms.share : 0, foeShare(basics?.level ?? entity.level, entity.isClass === true), terms.place, who?.hero ?? null);
}

/** The room's terms, read once a room. */
export const termsOf = (/** @type {any} */ room) => (room ? (room.challenge ??= roomChallenge(room.level?.location)) : NO_TERMS);
