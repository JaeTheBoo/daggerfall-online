// @ts-check
// Which of the day's dungeons past the Bay are a pack's, and what they are laid of. The account service's roll for the
// day is all there is to go on: every page and the game server read the same roll and the same packs, so each works out
// the same dungeon, and the service needs to know nothing of packs. The draw reads the roll's layout seed under salts
// of its own, so a dungeon no pack takes stands exactly as it did. Pure.
import { hash32 } from '../blockHash.js';
import { spawnClearance, SPAWN_CLEARANCE_M } from '../spawnedDungeons.js';
import { dayRollOf, HUGE_DAY_SIZE } from '../dungeon/dungeonDayRoll.js';
import { LOCATION_TYPES } from '../../formats/mapsFile.js';
import { packRoomNumber } from './packNumbers.js';

/** @typedef {import('./openPacks.js').OpenPack} OpenPack */
/** @typedef {import('./packFormat.js').PackCell} PackCell */
/** @typedef {import('./packFormat.js').PackDungeon} PackDungeon */
/** @typedef {{ x: number, z: number, blockName: string, isStartingBlock: boolean }} LaidBlock */

/** The salts the draws read a day's layout seed under: whether a pack takes the dungeon, what it makes of it, the cells
 *  it is laid of and its name. */
const PACK_TAKES_SALT = 0x9d41;
const PACK_CHOICE_SALT = 0x9d42;
const PACK_PLAN_SALT = 0x4b17;
const PACK_NAME_SALT = 0x27c3;

/** The most a random dungeon of a pack holds: about thirty times a Daggerfall dungeon's triangles, which a phone still
 *  draws, and as many monsters as the largest of the Bay's. A list entry may say otherwise (packList.js). */
export const PACK_TRIANGLES_MAX = 170_000;
export const PACK_MONSTERS_MAX = 75;

/** What a location keeps of its pack: the pack's number, its entrance's shaped land, and a whole dungeon's music and sky.
 *  @typedef {Readonly<{ number: number, land: readonly (readonly number[])[], song: ?string, music: ?string, sky: ?string }>} LocationPack */
/** The four sides, in the order lairLayout closes them: north, west, east, south. */
const SIDES = Object.freeze([[0, -1], [-1, 0], [1, 0], [0, 1]]);
/** The inner cells each size of the day's roll asks for; the budget has the last word. */
const INNER_OF_SIZE = Object.freeze(/** @type {Record<string, number>} */ ({ small: 1, medium: 1, full: 2, [HUGE_DAY_SIZE]: 3 }));

const isBorder = (/** @type {string} */ block) => /^b/i.test(block);
/** The draws of one dungeon: each call the next number below `n`. @param {number} salt @param {number} seed */
function drawsOn(salt, seed) {
  let k = 0;
  return (/** @type {number} */ n) => hash32(salt, seed, k++) % n;
}

/**
 * A random dungeon's cells out of a pack's: one the player can arrive in, more inner cells where the roll is large and
 * the budget holds them, and a border cell on every side left open. A heavy inner cell takes light borders. Null for a
 * pack with nothing to arrive in, or with no border while `borders` offers none.
 * @param {readonly PackCell[]} cells @param {{ size: string, layoutSeed: number }} roll
 * @param {{ triangles: number, monsters: number, borders?: readonly string[] }} most `borders` Daggerfall's own, for a pack with none
 * @returns {?LaidBlock[]}
 */
export function randomPackBlocks(cells, { size, layoutSeed }, { triangles, monsters, borders = [] }) {
  const usable = cells.filter((cell) => cell.random);
  const own = usable.filter((cell) => isBorder(cell.block));
  /** @type {readonly { block: string, triangles: number, monsters: number }[]} */
  const edges = own.length ? own : [...new Set(borders)].map((block) => ({ block, triangles: 0, monsters: 0 }));
  const inner = usable.filter((cell) => !isBorder(cell.block));
  const starts = inner.filter((cell) => cell.start);
  if (!starts.length || !edges.length) return null;
  const draw = drawsOn(PACK_PLAN_SALT, layoutSeed);
  const least = { triangles: Math.min(...edges.map((e) => e.triangles)), monsters: Math.min(...edges.map((e) => e.monsters)) };
  const spent = { triangles: 0, monsters: 0 };
  /** Whether a cell fits, with `sides` sides still to close by the lightest border. */
  const fits = (/** @type {{ triangles: number, monsters: number }} */ cell, /** @type {number} */ sides) =>
    spent.triangles + cell.triangles + sides * least.triangles <= triangles && spent.monsters + cell.monsters + sides * least.monsters <= monsters;
  /** @type {Map<string, LaidBlock>} */
  const laid = new Map();
  const lay = (/** @type {{ block: string, triangles: number, monsters: number }} */ cell, /** @type {number} */ x, /** @type {number} */ z) => {
    laid.set(`${x},${z}`, { x, z, blockName: cell.block, isStartingBlock: laid.size === 0 });
    spent.triangles += cell.triangles;
    spent.monsters += cell.monsters;
  };
  const openSides = () => {
    const open = new Map();
    for (const { x, z, blockName } of laid.values())
      if (!isBorder(blockName)) for (const [dx, dz] of SIDES) if (!laid.has(`${x + dx},${z + dz}`)) open.set(`${x + dx},${z + dz}`, [x + dx, z + dz]);
    return [...open.values()];
  };
  const pickOf = (/** @type {readonly any[]} */ list) => list[draw(list.length)];
  const light = starts.filter((cell) => fits(cell, SIDES.length));
  lay(light.length ? pickOf(light) : starts.reduce((a, b) => (b.triangles < a.triangles ? b : a)), 0, 0);
  for (let more = (INNER_OF_SIZE[size] ?? 1) - 1; more > 0; more--) {
    const used = new Set([...laid.values()].map((b) => b.blockName));
    // an inner cell closes one open side and opens at most three more
    const next = inner.filter((cell) => !used.has(cell.block) && fits(cell, openSides().length + 2));
    if (!next.length) break;
    const [x, z] = pickOf(openSides());
    lay(pickOf(next), x, z);
  }
  for (let open = openSides(); open.length; open = openSides()) {
    const next = edges.filter((edge) => fits(edge, open.length - 1));
    lay(next.length ? pickOf(next) : edges.reduce((a, b) => (b.triangles < a.triangles ? b : a)), open[0][0], open[0][1]);
  }
  return [...laid.values()];
}

/** A random dungeon's name, put together from its pack's parts (packList.js), or null for a pack with none.
 *  @param {import('./packList.js').PackEntry} entry @param {number} seed */
export function packDungeonName({ names }, seed) {
  if (!names) return null;
  const draw = drawsOn(PACK_NAME_SALT, seed);
  const word = [names.starts, names.middles, names.ends].map((part) => part[draw(part.length)]).join('');
  return names.frames[draw(names.frames.length)].replace('%s', word);
}

/**
 * The pack that takes a dungeon on its day's roll, or null: the first by number, so a later pack takes only dungeons no
 * earlier one took. Never an Elite one: it stands three monsters for each, and a pack's cells hold many.
 * @param {?{ day: number, roll: any }} dayRoll the roll it is laid from (world/dungeon/dungeonDayRoll.js)
 * @param {number} locationType the kind of place it is @param {?string} province the province it stands in
 * @param {readonly OpenPack[]} packs by number
 * @returns {?OpenPack}
 */
export function packOfDay(dayRoll, locationType, province, packs) {
  const roll = dayRoll?.roll;
  if (!packs.length || !roll || !province || roll.elite || locationType === LOCATION_TYPES.Graveyard) return null;
  const takes = (/** @type {OpenPack} */ { entry, pack }) =>
    dayRoll.day >= entry.fromDay && (entry.provinces ?? pack.provinces).includes(province) &&
    hash32(PACK_TAKES_SALT, roll.layoutSeed, entry.number) / 2 ** 32 < (entry.share ?? pack.share);
  return packs.find(takes) ?? null;
}

/**
 * What a roll makes of a pack: one of its dungeons whole, or a random one, its entrance and its name. Each of the
 * pack's dungeons is as likely as each cell a random one can begin with.
 * @param {OpenPack} open @param {{ layoutSeed: number }} roll
 * @returns {{ whole: ?PackDungeon, entrance: ?import('./packFormat.js').PackEntrance, name: ?string }}
 */
export function packChoice({ entry, pack }, { layoutSeed }) {
  const draw = drawsOn(PACK_CHOICE_SALT, layoutSeed);
  const ways = pack.dungeons.length + pack.cells.filter((cell) => cell.random && cell.start).length;
  const whole = (ways && pack.dungeons[draw(ways)]) || null;
  const doors = pack.entrances.filter((e) => e.random);
  return { whole, entrance: doors.length ? doors[draw(doors.length)] : null, name: whole?.name ?? packDungeonName(entry, layoutSeed) };
}

/**
 * A location with its dungeon laid of a pack's cells, or one of the pack's dungeons whole, and its entrance over it. The
 * location as it was where the pack has nothing to lay.
 * @param {any} location @param {OpenPack} open @param {{ size: string, layoutSeed: number }} roll
 * @param {ReturnType<typeof packChoice>} [choice]
 */
export function layPackDungeon(location, open, roll, { whole, entrance, name } = packChoice(open, roll)) {
  const { entry, pack } = open;
  const own = location.dungeon;
  const blocks = whole
    ? whole.blocks.map((b) => ({ x: b.x, z: b.z, blockName: b.block, isStartingBlock: b.start }))
    : randomPackBlocks(pack.cells, roll, {
        triangles: entry.triangles ?? PACK_TRIANGLES_MAX,
        monsters: entry.monsters ?? PACK_MONSTERS_MAX,
        borders: own.blocks.map((/** @type {any} */ b) => b.blockName).filter(isBorder),
      });
  if (!blocks) return location;
  const asked = whole?.exterior ?? (entrance && { width: 1, height: 1, blocks: [entrance.block] });
  const exterior = asked && fitsPlace(location, asked) ? asked : null;
  const shaped = exterior?.blocks.length === 1 ? pack.entrances.find((e) => e.block === exterior.blocks[0]) : null;
  return {
    ...location,
    dungeon: { ...own, blocks, header: own.header && { ...own.header, blockCount: blocks.length } },
    ...(name ? { name: namedAt(location, name) } : {}),
    ...(whole ? { mapTableData: { ...location.mapTableData, dungeonType: whole.dungeonType } } : {}),
    ...(exterior ? { exterior: exteriorOf(location, exterior) } : {}),
    curated: packRoomNumber(entry.room), // its rooms are the pack's own (smallerDungeons.js dungeonRoomSize)
    pack: Object.freeze({ number: entry.number, land: shaped?.land ?? [], song: whole?.song ?? null, music: whole?.music ?? null, sky: whole?.sky ?? null }),
  };
}

/** The name on its place: a spawned dungeon's says its pixel, which tells two of one name apart.
 *  @param {any} location @param {string} name */
const namedAt = (location, name) => name + (location.spawned ? (/ \(-?\d+,-?\d+\)$/.exec(location.name)?.[0] ?? '') : '');

/** Whether an exterior stands where the place's own did: a spawned dungeon may stand in the player's own map square, so
 *  it keeps its distance. @param {any} location @param {{ width: number, height: number }} exterior */
const fitsPlace = (location, { width, height }) => !location.spawned || spawnClearance(width, height) >= SPAWN_CLEARANCE_M;

/** The place's exterior laid of a pack's blocks. @param {any} location @param {{ width: number, height: number, blocks: readonly string[] }} exterior */
function exteriorOf(location, { width, height, blocks }) {
  const own = location.exterior;
  const data = { ...own.exteriorData, width, height, blockNames: [...blocks], blockIndex: null, blockNumber: null, blockCharacter: null, portTownAndUnknown: 0, buildingCount: 0 };
  return { ...own, buildings: [], exteriorData: data };
}

/**
 * A dungeon past the Bay as the day stands it: itself, or a pack's where a pack takes it. The page and the game server
 * both lay every lair and spawned dungeon through here.
 * @param {any} location @param {?string} province @param {readonly OpenPack[]} packs
 */
export function withDayPack(location, province, packs) {
  const dayRoll = dayRollOf(location);
  const open = packOfDay(dayRoll, location?.mapTableData?.locationType, province, packs);
  return open ? layPackDungeon(location, open, /** @type {any} */ (dayRoll).roll) : location;
}

/** The name a lair past the Bay takes from the pack that takes it, or null: the map says it before the lair is laid.
 *  @param {?{ day: number, roll: any }} dayRoll @param {number} locationType @param {?string} province @param {readonly OpenPack[]} packs */
export function packNameOfDay(dayRoll, locationType, province, packs) {
  const open = packOfDay(dayRoll, locationType, province, packs);
  return open ? packChoice(open, /** @type {any} */ (dayRoll).roll).name : null;
}
