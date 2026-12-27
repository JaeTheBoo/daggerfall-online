// @ts-check
// The foes of a dungeon far from a city. A dungeon's own tables roll its foes, then this chance table may turn one into
// a stronger creature: the higher the dungeon's far grade (systems/dungeon/farDungeon.js), the likelier, and the
// likelier a high-end one. It is for strong characters: under FAR_FOES_FROM_LEVEL nothing changes, and the chances grow
// to their whole by FAR_FOES_FULL_LEVEL. The page and the game server turn the same foes, by dice named for the
// dungeon and the foe's place in its list. Not a DFU member.
import { ENEMY_BASICS, isClassEnemyId } from './enemy/enemyBasics.js';
import { MOBILE_TYPES } from './mobile/mobileTypes.js';
import { WATER_SPECIES } from './dungeonEnemies.js';
import { foeKin, rollableFoes } from './foeKin.js';
import { mayChange, mixFoeGroups, standsBy } from './foeGroups.js';
import { DUNGEON_TYPES } from '../formats/mapsFile.js';
import { seededRolls } from '../systems/seededRolls.js';
import { CHAMPION_PER_MILLE } from '../systems/champions.js';

/** @typedef {import('./foeGroups.js').FoeRecord} FoeRecord */
/** @typedef {{ strong: number, high: number, championPerMille: number, elites: number }} FarTerms */
/**
 * How delveHold.js asks for a group: `pick` rolls its first kind (-1 for none), and `kin` gives the picker of the kinds
 * that follow it.
 * @typedef {{ pick: () => number, kin: (type: number) => () => number }} WavePickers
 */

/** The first level far foes stand for. */
export const FAR_FOES_FROM_LEVEL = 20;
/** The level their chances are whole at. */
export const FAR_FOES_FULL_LEVEL = 30;

/** A creature of this level or more is strong. */
export const STRONG_FOE_LEVEL = 13;
/** A creature of this level or more is high-end: a lich, a vampire, a Daedra Lord. */
export const HIGH_FOE_LEVEL = 19;

/**
 * THE CHANCE TABLE, by far grade. `strong` and `high` are the chances that a foe is turned into one of that rank, of 1.
 * `championPerMille` is how many foes of a thousand stand as champions, and `elites` how many elites stand past the
 * dungeon's own.
 * @type {readonly Readonly<FarTerms>[]}
 */
export const FAR_CHANCES = Object.freeze([
  Object.freeze({ strong: 0, high: 0, championPerMille: CHAMPION_PER_MILLE, elites: 0 }),
  Object.freeze({ strong: 0.2, high: 0.06, championPerMille: 100, elites: 0 }),
  Object.freeze({ strong: 0.25, high: 0.14, championPerMille: 140, elites: 1 }),
  Object.freeze({ strong: 0.3, high: 0.25, championPerMille: 200, elites: 2 }),
]);

/** Enemy Expansion's strong foes by the ids it gives them, which DFU's own table does not name: its creatures, then its classes. */
export const EXPANSION_FOES = Object.freeze({
  ...{ Medusa: 261, HellHound: 264, Minotaur: 269, GloomWraith: 273, FireDaemon: 276, Ogre: 282, DireGhoul: 287 },
  ...{ Druid: 384, Guard: 385, NecromancerAcolyte: 388, RogueDruid: 389, RoyalKnight: 391, NecromancerGlaivier: 393 },
  ...{ NecromancerAssassin: 394, DarkSlayer: 395, WitchDefender: 396 },
});
const { OrcShaman, OrcWarlord, FrostDaedra, FireDaedra, Daedroth, DaedraSeducer, DaedraLord } = MOBILE_TYPES;
const { Mummy, Wraith, Vampire, VampireAncient, Lich, AncientLich, Gargoyle, Dragonling } = MOBILE_TYPES;
const { FireAtronach, IronAtronach, FleshAtronach, IceAtronach } = MOBILE_TYPES;
const { Medusa, HellHound, Minotaur, GloomWraith, FireDaemon, Ogre, DireGhoul } = EXPANSION_FOES;

/**
 * The strong and high-end creatures that fit each dungeon type, beside the family of the foe they take the place of.
 * @type {Readonly<Record<number, readonly number[]>>}
 */
export const FAR_FOES = Object.freeze({
  [DUNGEON_TYPES.Crypt]: [Mummy, Wraith, DireGhoul, Lich, AncientLich, Vampire, VampireAncient, GloomWraith],
  [DUNGEON_TYPES.OrcStronghold]: [OrcShaman, Ogre, Minotaur, OrcWarlord, DaedraLord],
  [DUNGEON_TYPES.HumanStronghold]: [Gargoyle, IronAtronach, FleshAtronach, DaedraSeducer, Vampire, Lich],
  [DUNGEON_TYPES.Prison]: [Wraith, DireGhoul, Ogre, Vampire, VampireAncient, GloomWraith],
  [DUNGEON_TYPES.DesecratedTemple]: [HellHound, FrostDaedra, FireDaedra, Daedroth, DaedraLord, DaedraSeducer, FireDaemon, AncientLich],
  [DUNGEON_TYPES.Mine]: [Gargoyle, Ogre, Dragonling, IronAtronach, IceAtronach, GloomWraith, OrcWarlord],
  [DUNGEON_TYPES.NaturalCave]: [Ogre, Minotaur, Dragonling, Vampire, VampireAncient, OrcWarlord],
  [DUNGEON_TYPES.Coven]: [HellHound, FrostDaedra, FireDaedra, Daedroth, DaedraLord, DaedraSeducer, FireDaemon],
  [DUNGEON_TYPES.VampireHaunt]: [DireGhoul, Mummy, Wraith, Vampire, VampireAncient, GloomWraith],
  [DUNGEON_TYPES.Laboratory]: [FireAtronach, IronAtronach, FleshAtronach, Gargoyle, IceAtronach, Lich, AncientLich],
  [DUNGEON_TYPES.HarpyNest]: [Medusa, Minotaur, Gargoyle, DaedraSeducer, AncientLich],
  [DUNGEON_TYPES.RuinedCastle]: [Wraith, Gargoyle, DireGhoul, Lich, Vampire, OrcWarlord, GloomWraith],
  [DUNGEON_TYPES.SpiderNest]: [Medusa, Ogre, Minotaur, DaedraSeducer, GloomWraith],
  [DUNGEON_TYPES.GiantStronghold]: [Ogre, Minotaur, OrcWarlord, IceAtronach],
  [DUNGEON_TYPES.DragonsDen]: [Dragonling, Gargoyle, FireDaedra, DaedraLord, FireDaemon, OrcWarlord],
  [DUNGEON_TYPES.BarbarianStronghold]: [Ogre, Minotaur, OrcWarlord, VampireAncient],
  [DUNGEON_TYPES.VolcanicCaves]: [FireAtronach, FireDaedra, HellHound, DaedraLord, FireDaemon],
  [DUNGEON_TYPES.ScorpionNest]: [Medusa, Minotaur, FleshAtronach, DaedraSeducer, AncientLich],
  [DUNGEON_TYPES.Cemetery]: [Wraith, Mummy, DireGhoul, Lich, Vampire, GloomWraith],
});

/** A creature's rank in the chance table, weakest first. */
const RANK = Object.freeze({ common: 0, strong: 1, high: 2 });

/** A foe's rank by its own level. A class foe stands at the player's level, so it is strong. @param {number} type */
export function foeRankOf(type) {
  if (isClassEnemyId(type)) return RANK.strong;
  const level = ENEMY_BASICS[type]?.level ?? 0;
  if (level >= HIGH_FOE_LEVEL) return RANK.high;
  return level >= STRONG_FOE_LEVEL ? RANK.strong : RANK.common;
}

/**
 * How much of the chance table holds for a player of `level`: none under FAR_FOES_FROM_LEVEL, all of it from
 * FAR_FOES_FULL_LEVEL, and one even step more at each level between.
 * @param {number} level
 */
export const farShareAt = (level) =>
  Math.max(0, Math.min(1, (level - FAR_FOES_FROM_LEVEL + 1) / (FAR_FOES_FULL_LEVEL - FAR_FOES_FROM_LEVEL + 1)));

/**
 * The chances that hold in a dungeon of far grade `grade` whose foes stand at `level`.
 * @param {number} grade @param {number} level
 * @returns {FarTerms}
 */
export function farTermsOf(grade, level) {
  const near = FAR_CHANCES[0];
  const whole = FAR_CHANCES[grade] ?? near;
  const share = farShareAt(level);
  return {
    strong: whole.strong * share,
    high: whole.high * share,
    championPerMille: Math.round(near.championPerMille + (whole.championPerMille - near.championPerMille) * share),
    elites: Math.floor(whole.elites * share),
  };
}

/** Every level: a family read at it leaves no kin out for its level. */
const ANY_LEVEL = 100;

/**
 * The creatures of `rank` a foe of kind `type` may be turned into in a dungeon of `dungeonType`: its own family's, and
 * the dungeon type's. A swimmer stays a swimmer, and a creature no table can roll on this machine is left out.
 * @param {number} type @param {number} rank @param {number} dungeonType
 * @returns {number[]}
 */
export function farPoolOf(type, rank, dungeonType) {
  const rollable = rollableFoes({ underground: true });
  const ofTheType = WATER_SPECIES.has(/** @type {any} */ (type)) ? [] : (FAR_FOES[dungeonType] ?? []);
  const kinds = new Set([...foeKin(type, ANY_LEVEL, { underground: true, inWater: true }), ...ofTheType.filter((id) => rollable.has(id))]);
  return [...kinds].filter((id) => !isClassEnemyId(id) && foeRankOf(id) === rank).sort((a, b) => a - b);
}

/**
 * The turner of a dungeon's foes, or null where no foe is turned: each call answers the kind a foe of kind `type`
 * stands as, by one draw for its rank and one for its kind. `standing` is the kinds beside it, none of which it
 * becomes, so a room never fills with one lich after another.
 * @param {{ terms: FarTerms, dungeonType: number }} dungeon
 * @returns {((type: number, rolls: () => number, standing?: ReadonlySet<number>) => number) | null}
 */
export function farFoeTurner({ terms, dungeonType }) {
  if (!(terms.strong > 0 || terms.high > 0)) return null;
  /** @type {Map<string, number[]>} */
  const pools = new Map();
  const poolOf = (/** @type {number} */ type, /** @type {number} */ rank) => {
    const key = `${type}:${rank}`;
    const pool = pools.get(key) ?? farPoolOf(type, rank, dungeonType);
    pools.set(key, pool);
    return pool;
  };
  return (type, rolls, standing = new Set()) => {
    const chance = rolls();
    const pick = rolls();
    const drawn = chance < terms.high ? RANK.high : chance < terms.high + terms.strong ? RANK.strong : RANK.common;
    for (let rank = drawn; rank > foeRankOf(type); rank--) {
      const pool = poolOf(type, rank).filter((id) => !standing.has(id));
      if (pool.length) return pool[Math.floor(pick * pool.length)];
    }
    return type;
  };
}

/**
 * The pickers of a dungeon's waves with the far foes among them. A turned foe leads kin of its own family, and within
 * one group no foe is turned into a kind the group already holds.
 * @param {WavePickers} pickers
 * @param {() => { terms: FarTerms, dungeonType: number }} dungeonNow the dungeon as the player's level has it now
 * @param {() => number} [rolls]
 * @returns {WavePickers}
 */
export function farWavePickers({ pick, kin }, dungeonNow, rolls = Math.random) {
  return {
    pick: () => {
      const type = pick();
      const turn = type >= 0 ? farFoeTurner(dungeonNow()) : null;
      return turn ? turn(type, rolls) : type;
    },
    kin: (lead) => {
      const next = kin(lead);
      const turn = farFoeTurner(dungeonNow());
      if (!turn) return next;
      const standing = new Set([lead]);
      return () => {
        const type = turn(next(), rolls, standing);
        standing.add(type);
        return type;
      };
    },
  };
}

/**
 * A dungeon layout's records with the far foes among them, in a new list of the same order. A foe its block's maker
 * placed and a passive one keep their kind (foeGroups.js mayChange). `seed` is the dungeon's LocationId.
 * @template {FoeRecord} T @param {T[]} records
 * @param {{ terms: FarTerms, dungeonType: number, seed: number | string }} dungeon
 * @returns {T[]}
 */
export function standFarFoes(records, { terms, dungeonType, seed }) {
  const turn = farFoeTurner({ terms, dungeonType });
  if (!turn) return records;
  const out = [...records];
  records.forEach((record, index) => {
    if (!mayChange(record) || record.reaction === 'passive') return;
    const beside = new Set(out.filter((other, place) => place !== index && standsBy(other, record)).map((other) => other.mobileType));
    const mobileType = turn(record.mobileType, seededRolls(`far:${seed}:${index}`), beside);
    // a new kind's gender is its own, never the marker's
    if (mobileType !== record.mobileType) out[index] = { ...record, mobileType, gender: 'unspecified' };
  });
  return out;
}

/**
 * A dungeon layout's records as they stand for a player of `level`: each group of one kind mixed over its kin, then the
 * far foes among them. The page's build and the game server's stand the same list from it.
 * @template {FoeRecord} T @param {T[]} records
 * @param {{ level: number, allows?: ((type: number) => boolean) | null, terms: FarTerms, dungeonType: number, seed: number | string }} dungeon
 * `allows` says which kinds the place holds, null for any
 * @returns {T[]}
 */
export const standLayoutFoes = (records, { level, allows = null, terms, dungeonType, seed }) =>
  standFarFoes(mixFoeGroups(records, { seed, level, allows }), { terms, dungeonType, seed });
