// @ts-check
// The bench a dungeon pack is looked at on before it ships, on an offline page: `?pack=<slug>` opens the build's
// `vendor/<slug>/DungeonPack/` whether or not packList.js names it, and its draw takes every dungeon past the Bay.
// - `?dungeon=<name>&pack=<slug>` stands in one of the pack's dungeons, or one of its cells closed by its borders. An
//   empty name is a random dungeon, by `&seed=` and `&size=`. With `&elite` it is an Elite one.
// - `?world&pack=<slug>` walks the land, on days this page draws for itself.
// An online page never listens to it: there every page lays what the game server lays.
import { DUNGEON_TYPES, LOCATION_TYPES } from '../formats/mapsFile.js';
import { pageHas, pageParam } from '../systems/pageQuery.js';
import { hash32 } from '../world/blockHash.js';
import { DEFAULT_DAY_ODDS, dungeonDayOf, rollDayFor } from '../world/dungeon/dungeonDayRoll.js';
import { isBorderBlock } from '../world/dungeon/dungeonFires.js';
import { openedPacks } from '../world/dungeonPacks/openPacks.js';
import { layPackDungeon, packChoice } from '../world/dungeonPacks/packDraw.js';
import { DUNGEON_PACKS } from '../world/dungeonPacks/packList.js';
import { PACK_NUMBER_MAX } from '../world/dungeonPacks/packNumbers.js';
import { PROVINCE_OF_ID } from '../world/tamriel/tamrielLand.js';
import { lairPools, planOfDayRoll } from '../world/tamrielDungeons.js';
import { labTemplate } from './delve/delveBench.js';

/** @typedef {import('../world/dungeonPacks/packFormat.js').PackDungeon} PackDungeon */
/** @typedef {import('../world/dungeonPacks/packFormat.js').DungeonPack} DungeonPack */

/** The sides of a cell, in blocks. */
const SIDES = Object.freeze([[0, -1], [-1, 0], [1, 0], [0, 1]]);
/** The days this page draws hold no graveyard: a pack takes none, and here it is found everywhere. */
const BENCH_DAY_ODDS = Object.freeze({ ...DEFAULT_DAY_ODDS, kinds: { ...DEFAULT_DAY_ODDS.kinds, [LOCATION_TYPES.Graveyard]: 0 } });

/** @param {{ has: (name: string) => boolean, get: (name: string) => ?string }} params */
const benchSlug = (params) => (params.has('online') ? null : params.get('pack')) || null;

/** The packs the page opens: the shipped ones, or the bench's alone. @param {string} [search] the page's own query */
export function pagePackEntries(search = globalThis.location?.search ?? '') {
  const slug = benchSlug({ has: (name) => pageHas(name, search), get: (name) => pageParam(name, search) });
  if (!slug) return DUNGEON_PACKS;
  const listed = DUNGEON_PACKS.find((entry) => entry.slug === slug) ?? { slug, number: PACK_NUMBER_MAX, room: PACK_NUMBER_MAX };
  return [{ ...listed, fromDay: 0, zones: undefined, share: 1, provinces: Object.values(PROVINCE_OF_ID) }];
}

/** The template with the plan a day's roll lays of it, as a dungeon past the Bay has one before a pack takes it.
 *  @param {any} template @param {{ size: string, layoutSeed: number }} roll */
function plannedTemplate(template, roll) {
  const blocks = planOfDayRoll(template, roll, lairPools(new Map([[0, [template]]])));
  return blocks ? { ...template, dungeon: { ...template.dungeon, blocks } } : template;
}

const isBorder = (/** @type {{ block: string }} */ cell) => isBorderBlock(cell.block);

/**
 * One cell as a dungeon: itself with a border on each side, or, for a border cell, itself round a cell of the pack.
 * @param {DungeonPack} pack @param {import('../world/dungeonPacks/packFormat.js').PackCell} cell @param {any} template a dungeon to borrow borders from where the pack has none
 * @returns {PackDungeon}
 */
function dungeonOfCell(pack, cell, template) {
  const inner = isBorder(cell) ? pack.cells.find((c) => !isBorder(c) && c.start) : cell;
  const edge = isBorder(cell) ? cell.block : (pack.cells.find((c) => isBorder(c) && c.random)?.block ?? template.dungeon.blocks.find((/** @type {any} */ b) => /^b/i.test(b.blockName)).blockName);
  const sides = SIDES.map(([x, z]) => ({ x, z, block: edge, start: false }));
  return { id: 0, name: cell.name, dungeonType: DUNGEON_TYPES.Crypt, blocks: [{ x: 0, z: 0, block: inner?.block ?? edge, start: true }, ...sides], exterior: null, song: null, music: null, sky: null };
}

/**
 * The dungeon page's place in the pack, or null for a page that asks for none (delveBench.js benchLocation answers
 * the page's other asks). A name the pack does not hold throws.
 * @param {URLSearchParams} params @param {any} maps the page's MapsFile
 * @returns {?{ location: any }}
 */
export function packBenchLocation(params, maps) {
  const slug = benchSlug(params);
  if (!slug) return null;
  const open = openedPacks().find(({ entry }) => entry.slug === slug);
  if (!open) throw new Error(`no pack is open at vendor/${slug}/DungeonPack`);
  const { pack } = open;
  const template = { ...labTemplate(maps, DUNGEON_TYPES.Crypt), elite: params.has('elite') };
  const roll = { size: params.get('size') ?? 'full', layoutSeed: Number(params.get('seed')) >>> 0 };
  const name = params.get('dungeon') ?? '';
  if (!name) return { location: layPackDungeon(plannedTemplate(template, roll), open, roll) };
  const isNamed = (/** @type {{ name: string }} */ one) => one.name.toLowerCase() === name.toLowerCase();
  const cell = pack.cells.find(isNamed);
  const whole = pack.dungeons.find(isNamed) ?? (cell && dungeonOfCell(pack, cell, template));
  if (!whole) throw new Error(`the pack ${slug} has no dungeon and no cell named ${name}`);
  return { location: layPackDungeon(template, open, roll, { ...packChoice(open, roll), whole, name: whole.name }) };
}

/**
 * The world page's day rolls for the bench, in the shape of the account service's (net/accountClient.js
 * accountDungeonDays), or null without one: the same dungeons the whole day through.
 * @param {URLSearchParams} params
 */
export function benchDungeonDays(params) {
  if (!benchSlug(params)) return null;
  const rollOf = (/** @type {number} */ id, /** @type {number} */ day) => {
    let k = 0;
    return rollDayFor(id, BENCH_DAY_ODDS, () => hash32(id % 2 ** 31, Math.floor(id / 2 ** 31), day, k++) / 2 ** 32);
  };
  return {
    days: async (/** @type {number[]} */ ids) => {
      const day = dungeonDayOf(Date.now());
      return { ok: true, data: { day, rolls: Object.fromEntries(ids.map((id) => [id, rollOf(id, day)])) } };
    },
  };
}
