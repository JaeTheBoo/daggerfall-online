// @ts-check
// A spawned dungeon past the Bay stands each day as that day's roll lays it: the roll picks its template, the ground at
// its door and its foes' table, says whether it is Elite, and lays a plan of its own as a lair's is laid, out of every
// block Daggerfall has for that dungeon type. Where it stands is never rolled. With no roll in force it is the world's
// own clone of its pixel. The page's spawn host and the game server both lay a spawn here, so they agree.
import { hash32, isEliteSpawn, pickTemplate, synthesizeDungeonLocation } from '../spawnedDungeons.js';
import { lairPools, planOfDayRoll } from '../tamrielDungeons.js';
import { isSpawnDayRoll } from './dungeonDayRoll.js';

/** The salt a day's layout seed is mixed with to pick a spawn's template, so the pick is none of the plan's draws. */
const SPAWN_DAY_TEMPLATE_SALT = 0x5a7d;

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
 * The spawned dungeon on pixel (px, py), dressed as where it stands, or null with no template. A spawn's roll in
 * `dayRoll` (net/dungeonDayBook.js inForce, past the Bay only) picks its template and Elite flag and lays its plan; with
 * no roll the world's hash picks them. A clone laid while a roll was asked for keeps `dayRoll`, for a save and a quest.
 * @param {readonly any[]} templates the spawns' templates (spawnedDungeons.js spawnTemplates)
 * @param {{ salt: number, px: number, py: number, where?: object, dayRoll?: ?{ day: number, roll: any } }} place
 * @returns {?any}
 */
export function spawnCloneOn(templates, { salt, px, py, where = {}, dayRoll = null }) {
  const roll = isSpawnDayRoll(dayRoll?.roll) ? dayRoll.roll : null;
  const template = roll ? spawnTemplateOfRoll(templates, roll) : pickTemplate(templates, salt, px, py);
  if (!template) return null;
  const clone = synthesizeDungeonLocation(template, {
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
  return { ...clone, dungeon: { ...clone.dungeon, ...(header ? { header } : {}), blocks }, dayRoll };
}
