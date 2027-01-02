// @ts-check
// A spawned dungeon past the Bay stands each day as that day's roll lays it: the roll picks its template, the ground at
// its door and its foes' table, says whether it is Elite, names it, and lays a plan of its own as a lair's is laid, out
// of every block Daggerfall has for that dungeon type. Where it stands is never rolled. Until a day's roll comes it
// stands on a roll of its own, worked out from its pixel. A spawn on the Bay, or one held for a record from before the
// rolls, is a clone of a Bay dungeon. The page's spawn host and the game server both lay a spawn here, so they agree.
import { hash32, isEliteSpawn, pickTemplate, synthesizeDungeonLocation, WORLD_SALT } from '../spawnedDungeons.js';
import { lairName, lairPools, planOfDayRoll } from '../tamrielDungeons.js';
import { onlineSizeOfId } from '../dungeonSizeDraw.js';
import { provinceNameBank } from '../tamrielPeople.js';
import { provinceKeyBeyondBay } from '../tamriel/tamrielLand.js';
import { worldLanePixel } from '../worldWide/worldLanes.js';
import { getNameBankOfRegion } from '../../characters/nameHelper.js';
import { isSpawnWorldId } from '../../net/madeDungeonIds.js';
import { isSpawnDayRoll } from './dungeonDayRoll.js';
import { packPlaceAt, withDayPack } from '../dungeonPacks/packDraw.js';
import { openedPacks } from '../dungeonPacks/openPacks.js';

/** The salt a day's layout seed is mixed with to pick a spawn's template, so the pick is none of the plan's draws. */
const SPAWN_DAY_TEMPLATE_SALT = 0x5a7d;
/** The salt a day's layout seed is mixed with to draw a spawn's name, so the name is none of the plan's draws either. */
const SPAWN_DAY_NAME_SALT = 0x3c19;
/** The salt a spawn's own layout seed is drawn on, off its pixel. */
const SPAWN_OWN_LAYOUT_SALT = 0x61e7;

/**
 * The day a spawn's own roll is kept under. It is a day of 1970, which the account service never draws, so the room
 * laid from a spawn's own roll is neither a day's room nor the room of the clone from before the rolls.
 */
export const OWN_ROLL_DAY = 1;

/**
 * The roll a spawned dungeon past the Bay stands on while no day's roll is known, under OWN_ROLL_DAY: Elite as its pixel
 * is, the size the online world draws for its id, and treasure as normal, so it is worth no more than it was before the
 * rolls. The page and the game server each work out the same one. Null for any other dungeon.
 * @param {number} id a map id
 * @returns {?Readonly<{ day: number, roll: import('./dungeonDayRoll.js').SpawnDayRoll }>}
 */
export function ownSpawnEntryOf(id) {
  if (!isSpawnWorldId(id)) return null;
  const [px, py] = worldLanePixel(id);
  const roll = Object.freeze({
    elite: isEliteSpawn(WORLD_SALT, px, py),
    size: String(onlineSizeOfId(id)),
    richness: 'normal',
    layoutSeed: hash32(SPAWN_OWN_LAYOUT_SALT, px, py),
  });
  return Object.freeze({ day: OWN_ROLL_DAY, roll });
}

/** @type {WeakMap<readonly any[], ReturnType<typeof lairPools>>} each template list's block pools, read once */
const poolsOfTemplates = new WeakMap();

/**
 * The block pools of each dungeon type among the spawns' templates, as a lair's are gathered.
 * @param {readonly any[]} templates
 */
function spawnPools(templates) {
  let pools = poolsOfTemplates.get(templates);
  if (!pools) {
    pools = lairPools(new Map([[0, [...templates]]]));
    poolsOfTemplates.set(templates, pools);
  }
  return pools;
}

/**
 * The template a spawn's day roll picks among the spawns' templates, or null for an empty list.
 * @param {readonly any[]} templates @param {{ layoutSeed: number }} roll
 */
export const spawnTemplateOfRoll = (templates, roll) =>
  templates?.length ? templates[hash32(SPAWN_DAY_TEMPLATE_SALT, roll.layoutSeed) % templates.length] : null;

/**
 * The name a roll gives the spawn on pixel (px, py), as a lair is named: its template's kind and dungeon type's frame,
 * round the names of the province's people or the frame's monsters. It does not keep the Bay dungeon's name.
 * @param {any} template @param {{ layoutSeed: number }} roll
 * @param {{ px: number, py: number, regionIndex: number }} place
 */
function spawnNameOfRoll(template, roll, { px, py, regionIndex }) {
  const { locationType, dungeonType } = template.mapTableData;
  const bank = provinceNameBank(provinceKeyBeyondBay(px, py)) ?? getNameBankOfRegion(regionIndex);
  return lairName(locationType, dungeonType, bank, hash32(SPAWN_DAY_NAME_SALT, roll.layoutSeed));
}

/**
 * The spawned dungeon on pixel (px, py), dressed as where it stands, or null with no template. The roll in `dayRoll`
 * (net/dungeonDayBook.js inForce, past the Bay only) picks its template, name, plan and Elite flag, and it keeps
 * `dayRoll` for a save and a quest. With no roll it is a clone of the template the world's hash picks, under its name.
 * @param {readonly any[]} templates the spawns' templates (spawnedDungeons.js spawnTemplates)
 * @param {{ salt: number, px: number, py: number, where?: { regionIndex?: number, regionName?: string, politic?: number, climate?: any }, dayRoll?: ?{ day: number, roll: any } }} place
 * @returns {?any}
 */
export function spawnCloneOn(templates, { salt, px, py, where = {}, dayRoll = null }) {
  const roll = isSpawnDayRoll(dayRoll?.roll) ? dayRoll.roll : null;
  const template = roll ? spawnTemplateOfRoll(templates, roll) : pickTemplate(templates, salt, px, py);
  if (!template) return null;
  const regionIndex = where.regionIndex ?? template.regionIndex;
  const named = roll ? { ...template, name: spawnNameOfRoll(template, roll, { px, py, regionIndex }) } : template;
  const clone = synthesizeDungeonLocation(named, {
    salt,
    px,
    py,
    where,
    elite: roll ? roll.elite : isEliteSpawn(salt, px, py),
  });
  if (!dayRoll) return clone;
  if (!roll) return { ...clone, dayRoll: { day: dayRoll.day, roll: null } };
  const blocks = planOfDayRoll(template, roll, spawnPools(templates)) ?? clone.dungeon.blocks;
  const header = clone.dungeon.header && { ...clone.dungeon.header, blockCount: blocks.length };
  const spawn = { ...clone, dungeon: { ...clone.dungeon, ...(header ? { header } : {}), blocks }, dayRoll };
  // a dungeon pack may take it for the day, or lend it a cell
  return withDayPack(spawn, packPlaceAt(px, py), openedPacks());
}
