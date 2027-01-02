// @ts-check
// Which of the day's dungeons past the Bay are a pack's, and what they are laid of. The account service's roll for the
// day is all there is to go on: every page and the game server read the same roll and the same packs, so each works out
// the same dungeon, and the service needs to know nothing of packs. The draw reads the roll's layout seed under salts
// of its own, so a dungeon no pack takes stands exactly as it did. Pure.
import { hash32 } from '../blockHash.js';
import { ELITE_NAME_PREFIX, spawnClearance, SPAWN_CLEARANCE_M } from '../spawnedDungeons.js';
import { dayRollOf, HUGE_DAY_SIZE } from '../dungeon/dungeonDayRoll.js';
import { provinceKeyBeyondBay } from '../tamriel/tamrielLand.js';
import { tamrielBiomeAt } from '../tamriel/tamrielBiomes.js';
import { LOCATION_TYPES } from '../../formats/mapsFile.js';
import { packRoomNumber } from './packNumbers.js';
import { drawsOn, lendPackCell, mixPackCells } from './packMix.js';

/** @typedef {import('./openPacks.js').OpenPack} OpenPack */
/** @typedef {import('./packMix.js').LaidBlock} LaidBlock */
/** Where a dungeon stands, as a pack asks: its province and its land's zone, both null on the Bay.
 *  @typedef {{ province: ?string, zone: ?string }} PackPlaceOnLand */
/** The salts the draws read a day's layout seed under: whether a pack takes the dungeon, whether it lends a regular one
 *  a cell, what it makes of a dungeon it takes, and its name. */
const PACK_TAKES_SALT = 0x9d41;
const PACK_LENDS_SALT = 0x9d43;
const PACK_CHOICE_SALT = 0x9d42;
const PACK_NAME_SALT = 0x27c3;
/**
 * How many monsters stand at each marker of an Elite dungeon of a pack, by size, where it is not the three of any Elite
 * one. A pack's cells hold more than Daggerfall's, so a huge one of two a marker is as full as Daggerfall's of three.
 * @type {Readonly<Record<string, number>>}
 */
const ELITE_COPIES_OF_SIZE = Object.freeze({ [HUGE_DAY_SIZE]: 2 });

/** What the day makes of a dungeon: a pack's own, or a regular one that holds one cell of the pack.
 *  @typedef {{ open: OpenPack, isOneCell: boolean }} PackDay */
/** What a location keeps of its pack: its number, its entrance's shaped land, a whole dungeon's music and sky, its own
 *  enemies, and how many stand at each marker where it is Elite. Null where it is as in any other dungeon.
 *  @typedef {Readonly<{ number: number, land: readonly (readonly number[])[], song: ?string, music: ?string, sky: ?string, foes: ?readonly number[], eliteCopies: ?number }>} LocationPack */

/** A random dungeon's name, put together from its pack's parts (packList.js), or null for a pack with none.
 *  @param {import('./packList.js').PackEntry} entry @param {number} seed */
export function packDungeonName({ names }, seed) {
  if (!names) return null;
  const draw = drawsOn(PACK_NAME_SALT, seed);
  const word = [names.starts, names.middles, names.ends].map((part) => part[draw(part.length)]).join('');
  return names.frames[draw(names.frames.length)].replace('%s', word);
}

/** Where the dungeon on a map pixel stands. @param {number} px @param {number} py @returns {PackPlaceOnLand} */
export const packPlaceAt = (px, py) => ({ province: provinceKeyBeyondBay(px, py), zone: tamrielBiomeAt(px, py)?.key ?? null });

/** The share of a place's dungeons a pack takes: its zone's own rate where the list names zones, else the pack's share
 *  in its provinces. @param {OpenPack} open @param {PackPlaceOnLand} place */
function packRateAt({ entry, pack }, { province, zone }) {
  if (entry.zones) return entry.zones[zone ?? ''] ?? 0;
  return province && (entry.provinces ?? pack.provinces).includes(province) ? (entry.share ?? pack.share) : 0;
}

/**
 * What the packs make of a dungeon on its day's roll, or null for a dungeon that stays as it is. The first pack by
 * number that takes it, so a later one takes only dungeons no earlier one took; else the first that lends it a cell.
 * @param {?{ day: number, roll: any }} dayRoll the roll it is laid from (world/dungeon/dungeonDayRoll.js)
 * @param {number} locationType the kind of place it is @param {PackPlaceOnLand} place
 * @param {readonly OpenPack[]} packs by number @returns {?PackDay}
 */
export function packDayOf(dayRoll, locationType, place, packs) {
  const roll = dayRoll?.roll;
  if (!packs.length || !roll || locationType === LOCATION_TYPES.Graveyard) return null;
  const standing = packs.filter((open) => dayRoll.day >= open.entry.fromDay && packRateAt(open, place) > 0);
  const isDrawn = (/** @type {number} */ salt, /** @type {OpenPack} */ { entry }, /** @type {number} */ chance) =>
    hash32(salt, roll.layoutSeed, entry.number) / 2 ** 32 < chance;
  const taker = standing.find((open) => isDrawn(PACK_TAKES_SALT, open, packRateAt(open, place)));
  if (taker) return { open: taker, isOneCell: false };
  const lender = standing.find((open) => open.entry.lends && isDrawn(PACK_LENDS_SALT, open, open.entry.lends.chance));
  return lender ? { open: lender, isOneCell: true } : null;
}

/**
 * What a roll makes of a pack: one of its dungeons whole, or a random one, its entrance and its name. Each of the
 * pack's dungeons is as likely as each cell a random one can begin with.
 * @param {OpenPack} open @param {{ layoutSeed: number }} roll
 * @returns {{ whole: ?import('./packFormat.js').PackDungeon, entrance: ?import('./packFormat.js').PackEntrance, name: ?string }}
 */
export function packChoice({ entry, pack }, { layoutSeed }) {
  const draw = drawsOn(PACK_CHOICE_SALT, layoutSeed);
  const ways = pack.dungeons.length + pack.cells.filter((cell) => cell.random && cell.start).length;
  const whole = (ways && pack.dungeons[draw(ways)]) || null;
  const doors = pack.entrances.filter((e) => e.random);
  return { whole, entrance: doors.length ? doors[draw(doors.length)] : null, name: whole?.name ?? packDungeonName(entry, layoutSeed) };
}

/** A location's dungeon laid of `blocks`. @param {any} location @param {readonly LaidBlock[]} blocks */
const dungeonOf = ({ dungeon }, blocks) => ({ ...dungeon, blocks, header: dungeon.header && { ...dungeon.header, blockCount: blocks.length } });

/**
 * A location with its dungeon laid of a pack's cells among its own, or one of the pack's dungeons whole, and the pack's
 * entrance over it. The location as it was where the pack has nothing to lay.
 * @param {any} location @param {OpenPack} open @param {{ size: string, layoutSeed: number }} roll
 * @param {ReturnType<typeof packChoice>} [choice]
 */
export function layPackDungeon(location, open, roll, { whole, entrance, name } = packChoice(open, roll)) {
  const { entry, pack } = open;
  const blocks = whole
    ? whole.blocks.map((b) => ({ x: b.x, z: b.z, blockName: b.block, isStartingBlock: b.start }))
    : mixPackCells(location.dungeon.blocks, pack.cells, roll, entry.neverKept);
  if (!blocks) return location;
  const asked = whole?.exterior ?? (entrance && { width: 1, height: 1, blocks: [entrance.block] });
  const exterior = asked && fitsPlace(location, asked) ? asked : null;
  const shaped = exterior?.blocks.length === 1 ? pack.entrances.find((e) => e.block === exterior.blocks[0]) : null;
  return {
    ...location,
    dungeon: dungeonOf(location, blocks),
    ...(name ? { name: namedAt(location, name) } : {}),
    ...(whole ? { mapTableData: { ...location.mapTableData, dungeonType: whole.dungeonType } } : {}),
    ...(exterior ? { exterior: exteriorOf(location, exterior) } : {}),
    curated: packRoomNumber(entry.room), // its rooms are the pack's own (smallerDungeons.js dungeonRoomSize)
    pack: Object.freeze({ number: entry.number, land: shaped?.land ?? [], song: whole?.song ?? null, music: whole?.music ?? null, sky: whole?.sky ?? null, foes: entry.foes ?? null, eliteCopies: ELITE_COPIES_OF_SIZE[roll.size] ?? null }),
  };
}

/**
 * A regular dungeon with the one cell a pack lends it. Its name, its entrance and its enemies stay its own; its room is
 * the pack's, as a page without the pack would lay another dungeon there. The location as it was where no cell fits.
 * @param {any} location @param {OpenPack} open @param {{ layoutSeed: number }} roll
 */
export function layLentCell(location, { entry, pack }, roll) {
  const blocks = entry.lends && lendPackCell(location.dungeon.blocks, pack.cells, entry.lends.blocks, roll);
  if (!blocks) return location;
  const kept = Object.freeze({ number: entry.number, land: [], song: null, music: null, sky: null, foes: null, eliteCopies: null });
  return { ...location, dungeon: dungeonOf(location, blocks), curated: packRoomNumber(entry.room), pack: kept };
}

/** The name on its place: an Elite dungeon's says so, and a spawned one's says its pixel, which tells two of one name apart.
 *  @param {any} location @param {string} name */
const namedAt = (location, name) => {
  const pixel = location.spawned ? (/ \(-?\d+,-?\d+\)$/.exec(location.name)?.[0] ?? '') : '';
  return `${location.elite ? ELITE_NAME_PREFIX : ''}${name}${pixel}`;
};

/** Whether an exterior stands where the place's own did: a spawned dungeon may stand in the player's own map square, so
 *  it keeps its distance. @param {any} location @param {{ width: number, height: number }} exterior */
const fitsPlace = (location, { width, height }) => !location.spawned || spawnClearance(width, height) >= SPAWN_CLEARANCE_M;

/** The place's exterior laid of a pack's blocks. @param {any} location @param {{ width: number, height: number, blocks: readonly string[] }} exterior */
function exteriorOf(location, { width, height, blocks }) {
  const own = location.exterior;
  const data = { ...own.exteriorData, width, height, blockNames: [...blocks], blockIndex: null, blockNumber: null, blockCharacter: null, portTownAndUnknown: 0, buildingCount: 0 };
  return { ...own, buildings: [], exteriorData: data };
}

/** What each location a pack was asked for was laid as. @type {WeakMap<object, PackDay>} */
const laidAs = new WeakMap();

/**
 * A location laid as the day's draw says, itself where the draw is null.
 * @param {any} location @param {?PackDay | undefined} packDay packDayOf's answer for the roll it was laid from
 */
export function layPackDay(location, packDay) {
  if (!packDay) return location;
  const { roll } = /** @type {any} */ (dayRollOf(location));
  const laid = (packDay.isOneCell ? layLentCell : layPackDungeon)(location, packDay.open, roll);
  laidAs.set(laid, packDay);
  return laid;
}

/** Whether a location was laid as the draw says now: its land's zone can move while the continent lands.
 *  @param {any} location @param {?PackDay | undefined} packDay */
export function isPackedAs(location, packDay) {
  const was = laidAs.get(location);
  return was?.open === packDay?.open && was?.isOneCell === packDay?.isOneCell;
}

/**
 * A dungeon past the Bay as the day stands it: itself, or a pack's where a pack takes it.
 * @param {any} location @param {PackPlaceOnLand} place @param {readonly OpenPack[]} packs
 */
export const withDayPack = (location, place, packs) =>
  layPackDay(location, packDayOf(dayRollOf(location), location?.mapTableData?.locationType, place, packs));

/** The name a pack gives the dungeon it takes, or null for a dungeon that keeps its own: the map says it before the
 *  dungeon is laid. @param {?PackDay} packDay @param {{ layoutSeed: number }} roll */
export const packDayName = (packDay, roll) => (packDay && !packDay.isOneCell ? packChoice(packDay.open, roll).name : null);
