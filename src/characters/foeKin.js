// @ts-check
// A foe's kin: the creatures that may stand beside it in one group, so a group is mixed rather than one creature over
// and over. A kin is of the foe's family (its own team, DFU's MobileTeams, and the teams or creatures KIN_FAMILIES
// adds), an encounter table can roll it (a mod's and the biomes' tables count, so no unique and no quest-only foe), and
// its level is at most the foe's own or the player's plus KIN_LEVEL_SLACK. Not a DFU member: DFU's CreateFoeSpawner
// stands its whole count as one kind.
import { ENEMY_BASICS } from './enemy/enemyBasics.js';
import { encounterTableChoices, encounterTableIndices } from './encounterTableDoor.js';
import { WATER_SPECIES } from './dungeonEnemies.js';
import { MOBILE_TYPES } from './mobile/mobileTypes.js';

/**
 * What the ground lets stand beside a foe: `allows` answers which creatures the place takes (null for any),
 * `underground` keeps to what a dungeon rolls, and `inWater` says a swimmer's own kin may swim beside it. On dry floor
 * no kin is a swimmer.
 * @typedef {{ allows?: ((id: number) => boolean) | null, underground?: boolean, inWater?: boolean }} KinPlace
 */

/** The swimmers, read as any mobile id. */
const SWIMMERS = /** @type {ReadonlySet<number>} */ (WATER_SPECIES);

/** A kin may stand this many levels above the player, or as high as the foe it stands beside. */
export const KIN_LEVEL_SLACK = 3;

const CRAWLERS = Object.freeze({ teams: ['Vermin', 'Spiders', 'Scorpions'] });
const BEASTS = Object.freeze({ teams: ['Bears', 'Tigers', 'Werecreatures', 'Dragonlings'] });
const WILD_FOLK = Object.freeze({ teams: ['Harpies', 'Centaurs', 'Giants', 'Nymphs', 'Spriggans', 'Aquatic'] });

/**
 * What a team's family holds past the team itself, by the leading foe's team; a team with no row is its whole family.
 * DFU gives most beasts a team of their own, so a group of one team would be all Harpies or all Spiders. An Imp serves
 * the Daedra but is of DFU's Magic team.
 * @type {Readonly<Record<string, { teams?: readonly string[], creatures?: readonly number[] }>>}
 */
export const KIN_FAMILIES = Object.freeze({
  Daedra: Object.freeze({ creatures: [MOBILE_TYPES.Imp] }),
  ...Object.fromEntries([CRAWLERS, BEASTS, WILD_FOLK].flatMap((family) => family.teams.map((team) => [team, family]))),
});

/** The last encounter table a dungeon rolls: one for each dungeon type, then the water's. The rest are the open world's. */
const LAST_DUNGEON_TABLE = 19;

/**
 * Every mobile id some encounter table can roll, as the door reads the tables now. `underground` reads the dungeons'
 * tables alone, so no rider and no snow wolf stands in a dungeon.
 * @param {{ underground?: boolean }} [options]
 * @returns {Set<number>}
 */
export function rollableFoes({ underground = false } = {}) {
  const out = new Set();
  for (const index of encounterTableIndices().filter((table) => !underground || table <= LAST_DUNGEON_TABLE))
    for (const table of encounterTableChoices(index)) for (const id of table) out.add(id);
  return out;
}

/** A creature's own level. A class has none of its own (it stands at the player's), so it counts as 0. */
const levelOf = (/** @type {number} */ id) => ENEMY_BASICS[id]?.level ?? 0;

/**
 * The kinds that may stand beside `type` for a player of `level`: `type` first, then its kin in id order. A creature the
 * game has no row for, or no team, has only itself.
 * @param {number} type @param {number} [level] @param {KinPlace} [place]
 * @returns {number[]}
 */
export function foeKin(type, level = 1, { allows = null, underground = false, inWater = false } = {}) {
  const team = ENEMY_BASICS[type]?.team;
  if (!team) return [type];
  const family = KIN_FAMILIES[team];
  const swims = SWIMMERS.has(type);
  if (swims && !inWater) return [type];
  const top = Math.max(levelOf(type), (level | 0) + KIN_LEVEL_SLACK);
  const isFamily = (/** @type {number} */ id) =>
    ENEMY_BASICS[id]?.team === team || !!family?.teams?.includes(ENEMY_BASICS[id]?.team) || !!family?.creatures?.includes(id);
  const isKin = (/** @type {number} */ id) =>
    id !== type &&
    isFamily(id) &&
    !!ENEMY_BASICS[id].maleTexture &&
    SWIMMERS.has(id) === swims &&
    levelOf(id) <= top &&
    (!allows || allows(id));
  return [type, ...[...rollableFoes({ underground })].filter(isKin).sort((a, b) => a - b)];
}

/**
 * `kinds` in an order `rolls` picks, each order as likely as another.
 * @param {number[]} kinds @param {() => number} rolls
 */
function shuffled(kinds, rolls) {
  const out = [...kinds];
  for (let i = out.length - 1; i > 0; i--) {
    const j = Math.min(i, Math.floor(rolls() * (i + 1)));
    [out[i], out[j]] = [out[j], out[i]];
  }
  return out;
}

/**
 * The picker of a group led by a foe of kind `type`: each call answers the kind of the next foe beside it. No kind comes
 * again until every kin has stood once, the lead's own among them, so a group is as mixed as its family allows.
 * @param {number} type @param {number} [level] the player's
 * @param {KinPlace & { rolls?: () => number }} [options] the ground, and the dice
 * @returns {() => number}
 */
export function kinPickerOf(type, level = 1, { rolls = Math.random, ...place } = {}) {
  const kin = foeKin(type, level, place);
  // the lead stands already, so the first round is its kin alone
  let round = shuffled(kin.slice(1), rolls);
  return () => {
    if (!round.length) round = shuffled(kin, rolls);
    return round.pop() ?? type;
  };
}
