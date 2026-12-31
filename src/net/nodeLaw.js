// @ts-check
// The nodes' law: which nodes a map pixel holds on a UTC day, what each one is, what the season does to a herb, what a
// harvest yields, what the witnesses say a hall or a town is, and what a region's Court writs may ask. A pixel's nodes are a hash
// of the pixel and a seed: the day, or the roll a character's home made (realm/spawnLaw.js), which the service works
// out too, so it knows a node id is real. The service alone rolls a harvest's yield (server-account/src/professions.js).
// On ground the game server has read, a node rolls its region's rare materials first (regionalNodes.js), then its
// climate's base table; on ground it could not read, the least its kind allows. Pure: no clock of its own, no DOM, no
// network. Both ends read it.

import { gateHash } from './gate/gateLaw.js';   // the one mix every clock-law in the world rolls with
import { skyClassicMinutes } from './skyLaw.js';   // TIME1: a UTC day's season and month are the SKY's (bible/06-Systems/Online-Time-Arc.md section 4)
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT, MAX_MAP_PIXEL_X, MAX_MAP_PIXEL_Y, isProvinceRegion, theatreOfRegion } from '../formats/mapsTables.js';
import { SEASONS, seasonValue, dateFromClassicMinutes } from '../systems/gameDate.js';
import {
  herbKey, materialOf, WRIT_UNITS, WRIT_TIER_WEIGHTS, writPay, writRenown, minedMaterial, CUT_RATIO,
  GEM_CHANCE, PROSPECTOR_GEM, HEARTWOOD_CHANCE, FORESTER_MULT, RESIN_CHANCE, RESIN, HEARTWOOD,
  HIDE_YIELD, ACT_YIELD_MAX, PART_CHANCE, BUTCHERY,
  PEARL, SLAUGHTERFISH_SCALES, SCHOOL_FISH, FISH_CHANCE,   // PROF8
} from './professionLaw.js';
import { MARCH_REGIONS, isMarch } from './kingdomLaw.js';
import { banthaAreaHas } from '../world/jungle/banthaArea.js';   // JUNGLE-WOODS: the owner's jungle, one home (pure: its rows alone)
import { richness } from './provinceNodes.js';
import { PROSPECTOR_VEINS } from './miningPerks.js';
import { regionalDraws, regionHerbs, REGIONAL_DEFAULTS } from './regionalNodes.js';
import { HERB_TABLES, VEIN_TABLES, WOOD_TABLES, SURFACE_WEIGHT_SCALE, COMMON_DEFAULTS } from './commonNodes.js';
import { NODE_TIER_WEIGHTS, UNREAD_HERB_TIER, PINE_WOOD, PINE_SHARE, drawEntry, drawHerb, herbDrawsOn, needsPine } from './commonDraws.js';
import { HERB_LANDS, ALL_YEAR, BLOOM, FRUIT } from './herbLands.js';
import { worldPixelOk } from './wire.js';   // WW-C1: the world's grid, the wire's own bound (wire.js imports nothing of this file)
/** @typedef {import('./regionalNodes.js').RegionalTables} RegionalTables */
// the code's own common tables and the tier weights live where the regional tables can read them without this file
export { HERB_TABLES, VEIN_TABLES, WOOD_TABLES, SURFACE_WEIGHT_SCALE, NODE_TIER_WEIGHTS, PINE_WOOD, PINE_SHARE };

/** The one salt every client stands a day's nodes with. Changing it moves every node in the world. */
export const NODE_SALT = 0x5e3d;
/** The salt a region's Court writs are drawn with. */
export const WRIT_SALT = 0x3c17;
/** A node's kind, as its id and its hash write it. A dungeon's vein is its own kind: its id names a dungeon, not a
 *  pixel. 6 is a school of fish's (SCHOOL_KIND). The last three are the gems' (gemNodes.js). */
export const NODE_KINDS = Object.freeze({ tree: 1, herb: 2, vein: 3, boulder: 4, dvein: 5, gemvein: 7, ambertree: 8, dgemvein: 9 });

// ─── HOW MANY (PROF0 6) ──────────────────────────────────────────────

const counts = (tree, herb, vein, boulder) => Object.freeze({ tree, herb, vein, boulder });
/** A wilderness pixel's nodes a day, by climate. The sea has none (Fishing's alone). No day's cap stands on a gatherer, so
 *  these and the walk between them are what bounds a day's harvest. The gem veins' own counts (gemTables.js) follow them. */
export const NODE_COUNTS = Object.freeze({
  [CLIMATES.Woodlands]: counts(6, 4, 2, 2),
  [CLIMATES.MountainWoods]: counts(5, 3, 3, 2),
  [CLIMATES.Mountain]: counts(2, 2, 6, 3),
  [CLIMATES.HauntedWoodlands]: counts(4, 4, 2, 2),
  [CLIMATES.Swamp]: counts(3, 5, 1, 0),
  [CLIMATES.Rainforest]: counts(6, 5, 1, 0),
  [CLIMATES.Subtropical]: counts(4, 4, 2, 2),
  [CLIMATES.Desert]: counts(0, 3, 5, 3),
  [CLIMATES.Desert2]: counts(0, 3, 5, 3),
});
/** How many nodes of `kind` a pixel of `climate` holds a day. */
export const nodeCount = (climate, kind) => NODE_COUNTS[climate]?.[kind] ?? 0;

// ─── THE PROVINCES' GROUND (net/provinceNodes.js) ────────────────────

/** How many of `kind` a pixel's own tables stand: its climate's count, times its province's richness on ground the
 *  game server read (provinceNodes.js richness - 1 on the Bay, and on ground it could not read). */
const richCount = (kind, climate, region, confirmed) => nodeCount(climate, kind) * (confirmed && region !== null ? richness(region, kind) : 1);
/** The jungle's ground: the owner's area (banthaArea.js - the Bay's, a law both ends compute), or a pixel past the Bay
 *  the game server read as a jungle zone's (world/tamriel/tamrielBiomes.js `jungle` - Cyrodiil's, Blackwood's and
 *  Valenwood's forest). The client says the jungle with the pixel's climate and region, and the word stands on read
 *  ground alone: an unread jungle pixel stands its climate's count, the least its kind allows. */
export const jungleWoods = ({ x, y, climate, region, confirmed, jungle }) => banthaAreaHas(x, y) || (confirmed === true && jungle === true && jungleGroundOk(x, y, climate, region));
/** AUDIT TESA II J5: WHERE A JUNGLE ZONE MAY STAND past the Bay - a pixel off the Bay's map, of a province whose zones
 *  stand one (Valenwood's, Black Marsh's and Cyrodiil's theatres) and of a jungle's climates (the Rainforest, the Swamp):
 *  world/tamriel/tamrielBiomes.js BIOMES' `jungle` zones, held to them by test/net/audittesa2g_jungle.test.js (the account
 *  service holds no world module to read them by). A jungle word anywhere else is no ground's. */
export const JUNGLE_GROUND = Object.freeze({ theatres: Object.freeze([6, 8, 9]), climates: Object.freeze([CLIMATES.Rainforest, CLIMATES.Swamp]) });
export const jungleGroundOk = (x, y, climate, region) => isProvinceRegion(region) && !(x >= 0 && y >= 0 && x < MAX_MAP_PIXEL_X && y < MAX_MAP_PIXEL_Y)
  && JUNGLE_GROUND.theatres.includes(theatreOfRegion(region)) && JUNGLE_GROUND.climates.includes(climate);
/**
 * HOW MANY NODES OF `kind` A PIXEL'S DAY HOLDS - one law, the client's stand and the service's bound alike. A tree's
 * none where its climate grows no wood, and the jungle's on the jungle's ground (jungleWoods); a vein's none where no vein
 * runs; each kind's own its climate's count times its province's richness on read ground (richCount).
 * @param {'tree'|'herb'|'vein'|'boulder'} kind
 * @param {{ x?: number, y?: number, climate: number, region?: number|null, confirmed?: boolean, jungle?: boolean }} p
 */
export function nodeSlots(kind, { x = 0, y = 0, climate, region = null, confirmed = false, jungle = false }) {
  if (kind === 'tree') return !WOOD_TABLES[climate] ? 0 : jungleWoods({ x, y, climate, region, confirmed, jungle }) ? JUNGLE_TREE_SLOTS : richCount('tree', climate, region, confirmed);
  if (kind === 'vein') return !VEIN_TABLES[climate] ? 0 : richCount('vein', climate, region, confirmed);
  return richCount(kind, climate, region, confirmed);
}
/**
 * THE TABLE A PIXEL DRAWS A KIND OVER - its climate's common table of `kind` in `tables` (commonNodes.js), or null
 * where its climate has none. Tables with no common part draw by the code's own.
 * @param {'vein' | 'tree' | 'herb'} kind @param {number} climate @param {RegionalTables} tables
 */
const climateTable = (kind, climate, tables) => (tables.common ?? COMMON_DEFAULTS)[kind][climate] ?? null;

// ─── THE HERBS (PROF0 4.3) ───────────────────────────────────────────

const row = (...t) => Object.freeze(t);
/** The first of a node's rolls the regional layer draws with: past every roll a node's own law uses. */
const REGIONAL_ROLL_K = 8;
/** Each herb's lowest tier in the code's own tables: its climates' and its regions'. */
const OWN_HERB_TIERS = (() => {
  /** @type {Map<number, number>} */
  const tiers = new Map();
  const note = (/** @type {{ herb: number, tier: number }} */ entry) => tiers.set(entry.herb, Math.min(entry.tier, tiers.get(entry.herb) ?? Infinity));
  for (const list of Object.values(COMMON_DEFAULTS.herb)) list.forEach(note);
  for (const home of REGIONAL_DEFAULTS.regions) for (const resource of home.resources) if (resource.kind === 'herb') note(resource);
  return tiers;
})();
/**
 * An herb's own tier - its commonest place's (PROF0 22): the Stores' tier and Marks value of the plant, which a writ
 * and a market read. A patch's tier is its rarity where it grows, and that is what its rank reads. Null for no herb.
 * @param {number} templateIndex
 */
export const herbTier = (templateIndex) => OWN_HERB_TIERS.get(templateIndex) ?? null;
/** A material's standing (professionLaw materialOf, with the herbs' own tiers). */
export const material = (key) => materialOf(key, herbTier);

// ─── THE SEASONS (PROF0 4.3, 22) ─────────────────────────────────────

/** The herbs of a year (herbLands.js). @param {string} season */
const herbsOfYear = (season) => Object.freeze(HERB_LANDS.filter((land) => land.season === season).map((land) => land.herb));
/** What winter bares: the flowers, petals and berries. Roots, leaves, lichens, fungi, mosses and saps stand all year. */
export const WINTER_BARE = Object.freeze(HERB_LANDS.filter((land) => land.season !== ALL_YEAR).map((land) => land.herb));
/** Spring's +50%: every flowering herb (the winter line less its berries). Autumn's: the berries. */
export const SPRING_BLOOM = herbsOfYear(BLOOM);
export const AUTUMN_FRUIT = herbsOfYear(FRUIT);
export const SEASON_MULT = 1.5;
/** A Seasonal Eye's off-season herb (PROF0 3.3): half the yield. */
export const OFF_SEASON_MULT = 0.5;
export const herbInSeason = (templateIndex, season) => season !== SEASONS.Winter || !WINTER_BARE.includes(templateIndex);
export const herbSeasonMult = (templateIndex, season) =>
  ((season === SEASONS.Spring && SPRING_BLOOM.includes(templateIndex)) || (season === SEASONS.Fall && AUTUMN_FRUIT.includes(templateIndex)) ? SEASON_MULT : 1);

/** The UTC day an instant (ms) falls in. */
export const utcDayOfMs = (ms) => Math.floor(ms / 86_400_000);
/** A UTC day's first instant on the shared clock, as DFU's date - a day's patches, the Basket's block and a writ's
 *  table read the season and month of it, so nothing under a player changes before the day does. TIME1: the SKY's date
 *  at that instant, so a herb blooms in the spring the player sees - it holds the whole UTC day, and can trail the
 *  sky's season by up to a day (the event clock's, before the sky's first switch: one law, both ends). */
export const dayDate = (day) => dateFromClassicMinutes(Math.floor(skyClassicMinutes(day * 86_400_000)));
export const daySeason = (day) => seasonValue(dayDate(day));
export const dayMonth = (day) => dayDate(day).month;

// ─── A NODE'S ID ─────────────────────────────────────────────────────

/** Whether (x, y) is a pixel of the world's ground: the world's whole grid (net/wire.js worldPixelOk) - the Bay's map,
 *  the Eltheric Ocean's box (world/ethericSea.js inEther) and the provinces past them - so each stands its nodes and its
 *  schools, and the game server reads its ground, as the Bay's. */
export const pixelOk = (x, y) => Number.isSafeInteger(x) && Number.isSafeInteger(y) && worldPixelOk(x) && worldPixelOk(y);
/** WW-C1: whether a pixel may be claimed for `region` - never a province's on the Bay's own map (the cheapest lie a
 *  province's richness would pay: the Bay's ground claimed Cyrodiil's). Past the map any region the client derived
 *  (the provinces', the sea's and the Ether's own reads) - the game server's reading settles which. */
export const regionOnPixel = (region, x, y) => !(isProvinceRegion(region) && x >= 0 && y >= 0 && x < MAX_MAP_PIXEL_X && y < MAX_MAP_PIXEL_Y);
/** Whether `r` is a region index - WW-R (bible/03-World/World-Wide.md WW-R): the Bay's and the provinces' past it
 *  (formats/mapsTables.js REGION_NAMES), the ground a node reads. */
export const regionOk = (r) => Number.isSafeInteger(r) && r >= 0 && r < REGION_NAMES.length;
/** WW-R: whether `r` is one of the Bay's own regions - the books a TOWN keeps were the Bay's 62, their tables' CHECKs';
 *  WW7-5 (bible/03-World/World-Wide.md WW7-5) opened them to every region (regionOk; migration 0181 the CHECKs - 0170 before main's own took it), so no
 *  town book reads this - kept for what is the Bay's own. */
export const bayRegionOk = (r) => Number.isSafeInteger(r) && r >= 0 && r < BAY_REGION_COUNT;
/** A node's id: `herb:412:188:20724:2` - its kind, its pixel, its UTC day and its slot, and a node of a home's roll
 *  the half hour of that roll after them (`w`). A dungeon's vein names its dungeon instead: `dvein:<id>:<day>:<slot>`.
 *  @param {{ kind: string, x: number, y: number, day: number, slot: number, w?: number }} node */
export const nodeKey = ({ kind, x, y, day, slot, w }) => `${kind}:${x}:${y}:${day}:${slot}${w === undefined ? '' : `:${w}`}`;
export const dveinKey = ({ dungeon, day, slot }) => dungeonNodeKey('dvein', { dungeon, day, slot });
/** A dungeon node's id: its kind (`dvein`, or a gem vein's `dgemvein`), its dungeon, its UTC day and its slot.
 *  @param {string} kind @param {{ dungeon: number, day: number, slot: number }} node */
export const dungeonNodeKey = (kind, { dungeon, day, slot }) => `${kind}:${dungeon}:${day}:${slot}`;
/** PROF7: a body's id - `body:<day>:<id>`, the UTC day of the kill and twelve hex digits the killer's client drew at it
 *  (scenes/huntHost.js). Hunting is bounded, not witnessed (PROF0 6): the id is the client's word and the hour's writes
 *  and the day's rare hides its bound (CAP-OFF) - so it names no pixel, no dungeon and no foe, and the service reads
 *  none of it but the day. */
export const bodyKey = ({ day, id }) => `body:${day}:${id}`;
export const BODY_ID_RE = /^[0-9a-f]{12}$/;
const NODE_KEY_RE = /^(tree|herb|vein|boulder|gemvein|ambertree):(-?\d{1,4}):(-?\d{1,4}):(\d{1,6}):(\d{1,2})(?::(\d{1,2}))?$/;   // ETHER-NODES: the Eltheric's x to 8127 and its y north of the map's 0
const DUNGEON_KEY_RE = /^(dvein|dgemvein):(\d{1,10}):(\d{1,6}):(\d{1,2})$/;   // AUDIT TAMRIEL-WIDE C3: a dungeon past the Bay by its whole id
const BODY_KEY_RE = /^body:(\d{1,6}):([0-9a-f]{12})$/;
/** PROF8: a haul's id - `haul:<x>:<y>:<day>:<id>`, the map pixel the net was cast from, its UTC day and twelve hex
 *  digits the angler's client drew at the cast (scenes/fishHost.js). Fishing is bounded, not witnessed (PROF0 6): the
 *  pixel is the client's word, read for its ground (the sea's finds are a confirmed pixel's) and its day - the hour's
 *  writes the bound (CAP-OFF: the day's forty hauls are gone). */
export const haulKey = ({ x, y, day, id }) => `haul:${x}:${y}:${day}:${id}`;
const HAUL_KEY_RE = /^haul:(-?\d{1,4}):(-?\d{1,4}):(\d{1,6}):([0-9a-f]{12})$/;   // ETHER-NODES: as a node's
/** A dungeon's identity (scenes/dungeonIdentity.js): DFU's `MapTableData.MapId & 0xfffff` on the Bay, the whole map id
 *  past it - AUDIT TAMRIEL-WIDE C3: past the Bay the low 20 bits named a ruin and a lair alike. An unsigned 32-bit id. */
export const DUNGEON_ID_MAX = 0xffffffff;
export const dungeonOk = (id) => Number.isSafeInteger(id) && id >= 0 && id <= DUNGEON_ID_MAX;
/** A node id read back, or null for one out of shape. AUDIT 29 A1: only in its one spelling - `vein:010:20:...` is the
 *  same node as `vein:10:20:...` by its numbers, and the service keys the day's harvests by the string, so a node read
 *  in a second spelling was a node taken twice. */
export function parseNodeKey(s) {
  if (typeof s !== 'string') return null;
  const b = BODY_KEY_RE.exec(s);
  if (b) return bodyKey({ day: Number(b[1]), id: b[2] }) === s ? { kind: 'body', day: Number(b[1]), id: b[2] } : null;
  const h = HAUL_KEY_RE.exec(s);
  if (h) {
    const [x, y, day] = [Number(h[1]), Number(h[2]), Number(h[3])];
    return pixelOk(x, y) && haulKey({ x, y, day, id: h[4] }) === s ? { kind: 'haul', x, y, day, id: h[4] } : null;
  }
  const inDungeon = DUNGEON_KEY_RE.exec(s);
  if (inDungeon) {
    const [kind, dungeon, day, slot] = [inDungeon[1], Number(inDungeon[2]), Number(inDungeon[3]), Number(inDungeon[4])];
    return dungeonOk(dungeon) && dungeonNodeKey(kind, { dungeon, day, slot }) === s ? { kind, dungeon, day, slot } : null;
  }
  const m = NODE_KEY_RE.exec(s);
  if (!m) return null;
  const [x, y, day, slot] = [Number(m[2]), Number(m[3]), Number(m[4]), Number(m[5])];
  const w = m[6] === undefined ? undefined : Number(m[6]);
  if (!pixelOk(x, y) || nodeKey({ kind: m[1], x, y, day, slot, w }) !== s) return null;
  return w === undefined ? { kind: m[1], x, y, day, slot } : { kind: m[1], x, y, day, slot, w };
}
/** Roll `k` of a node: a whole number in [0, 2^32). */
export const nodeRoll = (kind, x, y, day, slot, k) => gateHash(NODE_SALT, x, y, day, NODE_KINDS[kind] ?? 0, slot, k);
const unit = (kind, x, y, day, slot, k) => nodeRoll(kind, x, y, day, slot, k) / 4294967296;

/**
 * EVERY HERB A PATCH MAY GROW on ground of `climate` and `region`, each at its rarity (its tier) and weight: its
 * climate's everywhere herbs and its region's own, a region's row standing in for its climate's of the same herb. On
 * ground the game server did not read, the everywhere herbs alone, Uncommon at the rarest. Null where the climate grows
 * no herbs.
 * @param {number} climate @param {number | null} region @param {boolean} confirmed @param {RegionalTables} [tables]
 * @returns {Array<{ herb: number, tier: number, weight: number }> | null}
 */
export function herbTableAt(climate, region, confirmed, tables = REGIONAL_DEFAULTS) {
  const everywhere = /** @type {readonly import('./commonNodes.js').CommonHerb[] | null} */ (climateTable('herb', climate, tables));
  if (!everywhere) return null;
  if (!confirmed) return everywhere.filter((entry) => entry.tier <= UNREAD_HERB_TIER);
  return herbDrawsOn(everywhere, regionHerbs(climate, region, tables));
}

/**
 * ONE HERB PATCH of a pixel's day: where it stands in the pixel (`u`, `v` in [0.04, 0.96]), its tier, its herb, and
 * whether the herb is out of season (a Seasonal Eye's alone). A patch draws one herb of its ground's (herbTableAt) by
 * its rarity's weight times its own (commonDraws.js drawHerb). A bare first draw draws again among what is in season -
 * but a Seasonal Eye keeps the first draw, off-season. `rareShare` is what Rare spawns gave its roll. Null where the
 * climate grows no herbs.
 * @param {{ x: number, y: number, day: number, seed?: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, seasonalEye?: boolean, tables?: RegionalTables, rareShare?: number }} p
 */
export function herbPatch({ x, y, day, seed = day, slot, climate, region = null, confirmed = false, seasonalEye = false, tables = REGIONAL_DEFAULTS, rareShare = 0 }) {
  const table = herbTableAt(climate, region, confirmed, tables);
  if (!table) return null;
  const season = daySeason(day);
  const u = 0.04 + 0.92 * unit('herb', x, y, seed, slot, 1);
  const v = 0.04 + 0.92 * unit('herb', x, y, seed, slot, 2);
  const first = drawHerb(table, unit('herb', x, y, seed, slot, 3), rareShare);
  if (!first) return null;
  if (herbInSeason(first.herb, season)) return { slot, u, v, tier: first.tier, herb: first.herb, offSeason: false };
  if (seasonalEye) return { slot, u, v, tier: first.tier, herb: first.herb, offSeason: true };
  const grown = drawHerb(table.filter((entry) => herbInSeason(entry.herb, season)), unit('herb', x, y, seed, slot, 5), rareShare);
  return grown ? { slot, u, v, tier: grown.tier, herb: grown.herb, offSeason: false } : null;
}
/** Every herb patch of a pixel's day, slot 0 first - WW-C1: as many as nodeSlots says. */
export function herbPatches({ x, y, day, seed = day, climate, region = null, confirmed = false, seasonalEye = false, tables = REGIONAL_DEFAULTS, rareShare = 0 }) {
  const n = nodeSlots('herb', { x, y, climate, region, confirmed });
  const out = [];
  for (let slot = 0; slot < n; slot++) {
    const p = herbPatch({ x, y, day, seed, slot, climate, region, confirmed, seasonalEye, tables, rareShare });
    if (p) out.push(p);
  }
  return out;
}
/**
 * A rarer herb of the same ground than the one a patch stood, for Rare Finds: drawn by `u` as a patch draws, among those
 * in season above `tier` and no rarer than `topTier`, the gatherer's own best. Null where the ground grows none.
 * @param {{ day: number, climate: number, region: number | null, confirmed: boolean, tables?: RegionalTables, tier: number, topTier: number }} patch
 * @param {number} u
 */
export function rarerHerb({ day, climate, region, confirmed, tables = REGIONAL_DEFAULTS, tier, topTier }, u) {
  const season = daySeason(day);
  const rarer = (herbTableAt(climate, region, confirmed, tables) ?? []).filter((entry) => entry.tier > tier && entry.tier <= topTier && herbInSeason(entry.herb, season));
  return drawHerb(rarer, u);
}

// ─── THE VEINS (PROF0 4.1, 4.6, 4.7, 6, 23) ──────────────────────────

/** The deep veins' table - a dungeon's, tiers 3-6 (PROF0 6, 23): Silver, Gold, Dwarven Ore, Platinum, Adamantium;
 *  and Moonstone in a Woodlands or HauntedWoodlands dungeon (4.1's deep veins). */
export const DUNGEON_VEINS = row('metal:silver', 'metal:gold', 'ore:dwarven', 'metal:platinum', 'ore:adamantium');
export const DEEP_MOONSTONE_CLIMATES = Object.freeze([CLIMATES.Woodlands, CLIMATES.HauntedWoodlands]);
export const dungeonVeinTable = (climate) => (DEEP_MOONSTONE_CLIMATES.includes(climate) ? [...DUNGEON_VEINS, 'ore:moonstone'] : [...DUNGEON_VEINS]);
/** DEEP-OPEN (Professions-Arc.md section 53): THE DEEP ORES A DUNGEON'S CLIMATE ADDS to the table every dungeon holds -
 *  the Moonstone of a Woodlands or HauntedWoodlands dungeon, which its veins hold only when the game server's judge
 *  reads that climate there (dungeonVein). None for any other climate. */
export const deepClimateOres = (climate) => dungeonVeinTable(climate).filter((k) => !DUNGEON_VEINS.includes(k));
/** The tier a surface vein is held to on ground the game server could not read: Silver at most, so a claimed climate
 *  wins nothing rare. A herb's and a tree's are held to 2. */
export const UNCONFIRMED_VEIN_TIER = 3;
/** A dungeon's veins a day: 1 to 4. */
export const DUNGEON_VEINS_MAX = 4;
const tierOfKey = (key) => minedMaterial(key)?.tier ?? 0;
/** Every material at its whole share of its tier's weight: the deep veins' draw. */
const UNSCALED = Object.freeze({});
/**
 * A tier drawn by `u` over the tiers `table` holds, by NODE_TIER_WEIGHTS renormalised - at most `cap` - then a material
 * of it by `v` (commonDraws.js drawEntry). A tier's weight is shared by its materials, each at its `scale` (1 where it
 * names none). The deep veins' draw.
 * @param {readonly string[]} table @param {number} u @param {number} v @param {number} [cap]
 * @param {Readonly<Record<string, number>>} [scale]
 */
export function drawFromTable(table, u, v, cap = 7, scale = UNSCALED) {
  const drawn = drawEntry(table.map((key) => ({ material: key, tier: tierOfKey(key), weight: scale[key] ?? 1 })), u, v, cap);
  return drawn && { tier: drawn.tier, material: drawn.material };
}
/** How many times as many veins stand for the miner. @param {boolean} prospector whether they are an Ore Prospector */
const prospected = (prospector) => (prospector ? PROSPECTOR_VEINS : 1);
/** How many veins a pixel's day holds: its climate's, times its province's richness on read ground (nodeSlots'), and
 *  twice that for an Ore Prospector. */
export const veinSlots = ({ climate, region = null, confirmed = false, prospector = false }) =>
  nodeSlots('vein', { x: 0, y: 0, climate, region, confirmed }) * prospected(prospector);
/**
 * The regional material a node stands, if any: each of its ground's regional draws (regionalNodes.js regionalDraws),
 * highest tier first, on the node's own roll for that material. Null where every draw misses.
 * @param {'vein' | 'tree'} kind @param {{ x: number, y: number, seed: number, slot: number, climate: number, region: number | null, surveyed?: boolean, tables: RegionalTables, rareShare: number }} p
 */
function regionalFind(kind, { x, y, seed, slot, climate, region, surveyed = false, tables, rareShare }) {
  for (const draw of regionalDraws(kind, climate, region, surveyed, tables, rareShare)) {
    if (unit(kind, x, y, seed, slot, REGIONAL_ROLL_K + draw.index) < draw.chance) return draw;
  }
  return null;
}
/**
 * ONE VEIN of a pixel's day: its law point (`u`, `v`), its tier and metal. On read ground its region's rare ores are
 * rolled first (regionalFind: `regional` true), then its climate's common table in `tables` (commonNodes.js). On ground
 * the game server could not read, only the common table, held to UNCONFIRMED_VEIN_TIER. `surveyed` - an Ore Surveyor's
 * own vein (miningPerks.js) - finds them the tables' `surveyor` times as often, and `rareShare` is what Rare spawns adds
 * to that. Null where the climate holds no veins, or past the day's slots, of which a `prospector` has twice as many.
 * @param {{ x: number, y: number, day: number, seed?: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, prospector?: boolean, surveyed?: boolean, tables?: RegionalTables, rareShare?: number }} p
 */
export function vein({ x, y, day, seed = day, slot, climate, region = null, confirmed = false, prospector = false, surveyed = false, tables = REGIONAL_DEFAULTS, rareShare = 0 }) {
  const table = /** @type {readonly import('./commonNodes.js').CommonMaterial[] | null} */ (climateTable('vein', climate, tables));
  if (!table || !Number.isSafeInteger(slot) || slot < 0 || slot >= veinSlots({ climate, region, confirmed, prospector })) return null;
  const u = 0.04 + 0.92 * unit('vein', x, y, seed, slot, 1);
  const v = 0.04 + 0.92 * unit('vein', x, y, seed, slot, 2);
  const found = confirmed ? regionalFind('vein', { x, y, seed, slot, climate, region, surveyed, tables, rareShare }) : null;
  if (found) return { slot, u, v, tier: found.tier, material: found.material, regional: true };
  const d = drawEntry(table, unit('vein', x, y, seed, slot, 3), unit('vein', x, y, seed, slot, 4), confirmed ? 7 : UNCONFIRMED_VEIN_TIER);
  return d ? { slot, u, v, tier: d.tier, material: d.material, regional: false } : null;
}
/** Every vein of a pixel's day, slot 0 first. */
export function veins(p) {
  const out = [];
  for (let slot = 0; slot < veinSlots(p); slot++) { const n = vein({ ...p, slot }); if (n) out.push(n); }
  return out;
}
/** ONE BOULDER of a pixel's day (PROF0 4.5, 23): its law point, tier 1 (Rough Stone's). Null past the day's count
 *  (nodeSlots' - a stone-rich province's richness on read ground).
 *  @param {{ x: number, y: number, day: number, seed?: number, slot: number, climate: number, region?: number|null, confirmed?: boolean }} p */
export function boulder({ x, y, day, seed = day, slot, climate, region = null, confirmed = false }) {
  if (!Number.isSafeInteger(slot) || slot < 0 || slot >= nodeSlots('boulder', { x, y, climate, region, confirmed })) return null;
  return { slot, u: 0.04 + 0.92 * unit('boulder', x, y, seed, slot, 1), v: 0.04 + 0.92 * unit('boulder', x, y, seed, slot, 2), tier: 1, material: 'stone:rough' };
}
export function boulders(p) {
  const out = [];
  for (let slot = 0; slot < nodeSlots('boulder', p); slot++) { const n = boulder({ ...p, slot }); if (n) out.push(n); }
  return out;
}
/** How many veins a dungeon holds on a day: 1 + hash % 4, and twice that for an Ore Prospector. */
export const dungeonVeinCount = (dungeon, day, prospector = false) => (1 + (nodeRoll('dvein', dungeon, 0, day, 0, 0) % DUNGEON_VEINS_MAX)) * prospected(prospector);
/**
 * ONE DUNGEON VEIN of a day: its tier (3-6 by the weights), its metal, and where it stands - `marker` in [0, 1) picks
 * one of the dungeon's foe markers, `bearing` in [0, 2 pi) the ray's heading from it. A dungeon the server has not
 * confirmed draws over the deep veins' whole table, bounded by the account's four such veins a day (professionLaw.js
 * DEEP_UNCONFIRMED_PER_DAY). Only the climate's own ore (deepClimateOres) waits on the judge's reading of the dungeon's
 * place.
 * @param {{ dungeon: number, day: number, slot: number, climate: number, confirmed?: boolean, prospector?: boolean }} p
 */
export function dungeonVein({ dungeon, day, slot, climate, confirmed = false, prospector = false }) {
  if (!dungeonOk(dungeon) || slot >= dungeonVeinCount(dungeon, day, prospector)) return null;
  const table = confirmed ? dungeonVeinTable(climate) : DUNGEON_VEINS;
  const d = drawFromTable(table, unit('dvein', dungeon, 0, day, slot, 3), unit('dvein', dungeon, 0, day, slot, 4));
  if (!d) return null;
  return { slot, tier: d.tier, material: d.material, marker: unit('dvein', dungeon, 0, day, slot, 1), bearing: 2 * Math.PI * unit('dvein', dungeon, 0, day, slot, 2) };
}
export function dungeonVeins(p) {
  const out = [];
  for (let slot = 0; slot < dungeonVeinCount(p.dungeon, p.day, p.prospector); slot++) { const n = dungeonVein({ ...p, slot }); if (n) out.push(n); }
  return out;
}

// ─── THE TREES (PROF0 4.2, 6, 25) ────────────────────────────────────

/** The trees a map pixel of the Jungle of Bantha stands a day - the owner's area (world/jungle/banthaArea.js,
 *  bible/03-World/Bantha-Jungle.md): four times the richest woods' anywhere else, so the next tree stands about half as
 *  far. The area's, never the switch's: the service recomputes every tree from this law, and a room has one jungle. */
export const JUNGLE_TREE_SLOTS = 24;
/** How many trees a pixel's day holds: none where its climate grows no wood; the jungle's on its ground (each one
 *  standing - `tree`); else its climate's count (nodeSlots' - a forest province's richness on read ground). */
export const treeSlots = ({ x, y, climate, region = null, confirmed = false, jungle = false }) => nodeSlots('tree', { x, y, climate, region, confirmed, jungle });
/**
 * ONE TREE of a pixel's day: its law point (`u`, `v`), its tier and wood. On read ground its region's rare woods are
 * rolled first (regionalFind: `rare` true); then, in a forest whose common woods in `tables` hold no tier 1, PINE_SHARE
 * of its trees are Pine; else it draws over those woods (commonDraws.js drawEntry) - held to tier 2 on ground the game
 * server could not read, where a forest of rarer woods alone stands only its Pine. Null past the day's count
 * (treeSlots: the jungle's), or where no tree grows. `rareShare` is what Rare spawns adds to its rare woods' chance.
 * @param {{ x: number, y: number, day: number, seed?: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, jungle?: boolean, tables?: RegionalTables, rareShare?: number }} p
 */
export function tree({ x, y, day, seed = day, slot, climate, region = null, confirmed = false, jungle = false, tables = REGIONAL_DEFAULTS, rareShare = 0 }) {
  const table = /** @type {readonly import('./commonNodes.js').CommonMaterial[] | null} */ (climateTable('tree', climate, tables));
  if (!table || !Number.isSafeInteger(slot) || slot < 0 || slot >= treeSlots({ x, y, climate, region, confirmed, jungle })) return null;
  const u = 0.04 + 0.92 * unit('tree', x, y, seed, slot, 1);
  const v = 0.04 + 0.92 * unit('tree', x, y, seed, slot, 2);
  const found = confirmed ? regionalFind('tree', { x, y, seed, slot, climate, region, tables, rareShare }) : null;
  if (found) return { slot, u, v, tier: found.tier, material: found.material, rare: true };
  if (needsPine(table) && unit('tree', x, y, seed, slot, 6) < PINE_SHARE) return { slot, u, v, tier: 1, material: PINE_WOOD, rare: false };
  const d = drawEntry(table, unit('tree', x, y, seed, slot, 3), unit('tree', x, y, seed, slot, 4), confirmed ? 7 : 2);
  if (d) return { slot, u, v, tier: d.tier, material: d.material, rare: false };
  // every slot of the jungle stands a tree: a slot whose wood the unread ground holds back stands Pine there
  return jungleWoods({ x, y, climate, region, confirmed, jungle }) ? { slot, u, v, tier: 1, material: PINE_WOOD, rare: false } : null;
}
/** Every tree of a pixel's day, slot 0 first. */
export function trees(p) {
  const out = [];
  for (let slot = 0; slot < treeSlots(p); slot++) { const n = tree({ ...p, slot }); if (n) out.push(n); }
  return out;
}
/** A tree's base roll (the service's dice): 2 to 4 logs. */
export const TREE_YIELD = Object.freeze([2, 4]);
/** A TREE'S YIELD, in PROF0 6's order: the base roll and the tool's own share of it; a march's +25%; the fraction a
 *  chance. The act moves no logs. */
export function treeYield({ roll, march = false, tideMult = 1, yieldShare = 0 }, chance) {
  let y = roll * (1 + yieldShare);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/**
 * A TREE'S FINDS (PROF0 4.2, 25): Resin one tree in four, on any ground; Heartwood a chance each Clean Cut (a Forester's
 * twice it), one at most, on ground the game server read. `findShare` is what Rare Finds adds to both chances. `dice()`
 * the service's, a unit a call - the Resin's first.
 * @returns {{ resin: string|null, heartwood: string|null }}
 */
export function treeFinds({ cuts, confirmed, forester = false, findShare = 0 }, dice) {
  const resin = dice() < RESIN_CHANCE * (1 + findShare) ? RESIN.key : null;
  let heartwood = null;
  if (confirmed) {
    const chance = HEARTWOOD_CHANCE * ((forester ? FORESTER_MULT : 1) + findShare);
    for (let i = 0; i < cuts; i++) if (dice() < chance) { heartwood = HEARTWOOD.key; break; }
  }
  return { resin, heartwood };
}

/** The gem a climate's veins give (PROF0 4.6): Amber (Woodlands), Jade (Rainforest), Turquoise (the deserts),
 *  Malachite (Swamp), Ruby, Sapphire or Emerald (Mountain); none elsewhere. A dungeon's vein gives a Diamond. */
export const VEIN_GEMS = Object.freeze({
  [CLIMATES.Woodlands]: row('gem:amber'), [CLIMATES.Rainforest]: row('gem:jade'),
  [CLIMATES.Desert]: row('gem:turquoise'), [CLIMATES.Desert2]: row('gem:turquoise'),
  [CLIMATES.Swamp]: row('gem:malachite'), [CLIMATES.Mountain]: row('gem:ruby', 'gem:sapphire', 'gem:emerald'),
});
export const DUNGEON_GEM = 'gem:diamond';
/** The gem a node gives, `u` choosing among its climate's, or null. */
export function gemOf({ kind, climate }, u) {
  if (kind === 'dvein') return DUNGEON_GEM;
  if (kind !== 'vein') return null;   // a boulder is stone
  const list = VEIN_GEMS[climate];
  return list ? list[Math.min(list.length - 1, Math.floor(u * list.length))] : null;
}
/**
 * A STRIKE'S GEM (PROF0 4.6, 23): each strike on the glint a chance - GEM_CHANCE, x PROSPECTOR_GEM for a Gem Prospector -
 * on ground the game server read; one gem at most, beside the ore. `dice()` the service's, a unit a call. A dungeon
 * vein's on anyone's word: its gem is the Diamond in every dungeon (DUNGEON_GEM), no climate's claim, and the four veins
 * a day in unconfirmed dungeons bound it with the ore.
 * @param {{ kind: string, climate: number, glints: number, confirmed: boolean, prospector?: boolean }} p
 * @param {() => number} dice
 */
export function veinGem({ kind, climate, glints, confirmed, prospector = false }, dice) {
  if (!confirmed && kind !== 'dvein') return null;
  const chance = GEM_CHANCE * (prospector ? PROSPECTOR_GEM : 1);
  for (let i = 0; i < glints; i++) if (dice() < chance) return gemOf({ kind, climate }, dice());
  return null;
}

// ─── THE YIELDS (PROF0 6) ────────────────────────────────────────────

/** An herb's base roll (the service's dice): 1 to 3. */
export const HERB_YIELD = Object.freeze([1, 3]);
/** The Marches - Betony, Anticlere, Lainlyn (PROF0 4.7): every node +25%, on a confirmed pixel. The regions are
 *  kingdomLaw's (SEAT0 4.3), one home. */
export { MARCH_REGIONS, isMarch };
export const MARCH_MULT = 1.25;
/** A fraction of a unit left at the end is that chance of one more, on the service's dice (`chance` in [0, 1)). */
export function wholeYield(y, chance) {
  const whole = Math.floor(y + 1e-9);
  return whole + (chance < y - whole - 1e-9 ? 1 : 0);
}
/** PROF7 - A BODY'S HIDE (PROF0 6, 29): one, a clean pelt's x1.5 (the act's bound), the tool's own share, the fraction
 *  a chance - no march and no Tide: a body names no ground. */
export const hideYield = ({ clean = false, yieldShare = 0 }, chance) => Math.max(1, wholeYield(HIDE_YIELD * (clean ? ACT_YIELD_MAX : 1) * (1 + yieldShare), chance));
/**
 * PROF7 - A BODY'S FINDS beside its hide (PROF0 4.4, 29): its DFU part one body in four - lost with a torn pelt - and its
 * butchery, a Raw Meat (a Butcher's two) or a Slaughterfish's Raw Fish, where the foe gives any. A knife's Rare Finds adds
 * `findShare` to the part's chance, and its Butcher's Cut is the chance `cutShare` of one more meat. `dice()` the service's.
 * @param {{ hide: { part: string|null, meat: string|null }, torn?: boolean, butcher?: boolean, findShare?: number, cutShare?: number }} o
 * @returns {{ part: string|null, meat: string|null, meatQty: number }}
 */
export function bodyFinds({ hide, torn = false, butcher = false, findShare = 0, cutShare = 0 }, dice) {
  const part = hide.part && !torn && dice() < PART_CHANCE * (1 + findShare) ? hide.part : null;
  if (!hide.meat) return { part, meat: null, meatQty: 0 };
  const extra = cutShare > 0 && dice() < cutShare ? 1 : 0;
  return { part, meat: hide.meat, meatQty: (butcher ? BUTCHERY.butcher : BUTCHERY.meat) + extra };
}
/**
 * PROF8 - A HAUL'S FISH, in PROF0 6's order: the base roll (1-2), the act's step (a full net x1.5, the act's bound), a
 * march's +25% on confirmed ground, a school's fish (a Netter's two, and one more where the net's Shoal gave it), a
 * Slaughterfish's weight (a fish more); the fraction a chance. `yieldShare` is the net's own share of the catch. At least one.
 */
export function haulYield({ roll, clean = false, march = false, school = false, netter = false, shoal = false, slaughterfish = false, tideMult = 1, yieldShare = 0 }, chance) {
  let y = roll * (clean ? ACT_YIELD_MAX : 1) * (1 + yieldShare);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  if (school) y += (netter ? SCHOOL_FISH.netter : SCHOOL_FISH.plain) + (shoal ? 1 : 0);
  if (slaughterfish) y += 1;
  return Math.max(1, wholeYield(y, chance));
}
/** PROF8: the sea, as Foraging's net reads it (systems/foraging/foragingLaw.js netHasWater): the Ocean's climate, or the sea
 *  coast's region. */
export const SEA_REGION = 31;
export const haulAtSea = (climate, region) => climate === CLIMATES.Ocean || region === SEA_REGION;
/**
 * A HAUL'S FINDS (5.2): at sea on ground the game server read, a Pearl (a Pearl Diver's x3, a Deep-Sea's x2)
 * and a Slaughterfish - its scales; a trophy anywhere. `findShare` is what the net's Rare Finds adds to each chance, beside
 * a specialisation's own raise. `dice()` the service's.
 * @returns {{ pearl: string|null, scales: string|null, trophy: boolean }}
 */
export function haulFinds({ sea = false, confirmed = false, pearlDiver = false, deepSea = false, findShare = 0 }, dice) {
  const open = sea && confirmed;
  const pearl = open && dice() < FISH_CHANCE.pearl * ((pearlDiver ? FISH_CHANCE.pearlDiver : 1) * (deepSea ? FISH_CHANCE.deepSea : 1) + findShare);
  const slaughterfish = open && dice() < FISH_CHANCE.slaughterfish * ((deepSea ? FISH_CHANCE.deepSea : 1) + findShare);
  const trophy = dice() < FISH_CHANCE.trophy * (1 + findShare);
  return { pearl: pearl ? PEARL.key : null, scales: slaughterfish ? SLAUGHTERFISH_SCALES : null, trophy };
}
/** PROF8 - THE DAY'S SCHOOLS (PROF0 6): two a pixel a day, each rising where the first water its spots find is - each
 *  school SCHOOL_SPOTS candidate places (u, v in [0, 1) of the pixel), the clock's, the same for every client; a pixel
 *  with no water under any stands none. A cast that lands within SCHOOL_R of one is a school's haul - the client's word,
 *  bounded by the day's forty. */
export const SCHOOLS_PER_PIXEL = 2;
export const SCHOOL_SPOTS = 24;
export const SCHOOL_R = 10;
const SCHOOL_KIND = 6;
export function schoolSpots(x, y, day, k) {
  const out = [];
  for (let j = 0; j < SCHOOL_SPOTS; j++) {
    out.push({ u: gateHash(NODE_SALT, x, y, day, SCHOOL_KIND, k, 2 * j) / 4294967296, v: gateHash(NODE_SALT, x, y, day, SCHOOL_KIND, k, 2 * j + 1) / 4294967296 });
  }
  return out;
}
/** How many schools rise on a pixel in a day: the two, and a third by the chance a net's Rare spawns gives (`rareShare`, a
 *  share of the two). @param {number} x @param {number} y @param {number} day @param {number} [rareShare] */
export function schoolCount(x, y, day, rareShare = 0) {
  const u = gateHash(NODE_SALT, x, y, day, SCHOOL_KIND, SCHOOLS_PER_PIXEL, 2 * SCHOOL_SPOTS) / 4294967296;
  return SCHOOLS_PER_PIXEL + (u < rareShare * SCHOOLS_PER_PIXEL ? 1 : 0);
}
/**
 * AN HERB'S YIELD, in PROF0 6's order: the base roll (+1 a common herb for a Gardener); the season (spring's blooms,
 * autumn's berries x1.5; a Seasonal Eye's off-season herb x0.5); the tool's own share; the act's step - a bruised herb
 * one less, at least one; a march's +25%; the fraction a chance.
 */
export function herbYield({ roll, common = false, gardener = false, seasonMult = 1, offSeason = false, bruised = false, march = false, tideMult = 1, yieldShare = 0 }, chance) {
  let y = (roll + (common && gardener ? 1 : 0)) * (1 + yieldShare);
  y *= seasonMult;
  if (offSeason) y *= OFF_SEASON_MULT;
  if (bruised) y = Math.max(1, y - 1);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/** A vein's base roll (the service's dice): 2 to 3 ore. A boulder's: 3 to 5 Rough Stone. */
export const VEIN_YIELD = Object.freeze([2, 3]);
export const BOULDER_YIELD = Object.freeze([3, 5]);
/**
 * A VEIN'S YIELD, in PROF0 6's order: the base roll, with the Pick-Axe's Ore Yield (`yieldShare`) and in a dungeon its Deep
 * Veins (`deepShare`); a march's +25% (a surface vein on a confirmed pixel - the caller's `march`); the fraction a
 * chance. The act moves no ore.
 */
export function veinYield({ roll, deep = false, march = false, tideMult = 1, yieldShare = 0, deepShare = 0 }, chance) {
  let y = roll * (1 + yieldShare + (deep ? deepShare : 0));
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/**
 * A BOULDER'S YIELD: `{ material, qty }` - the base roll, the tool's Ore Yield and a march's +25% of Rough Stone; a clean finish cuts it at
 * the rock, two to one, into Cut Stone (at least one). One chance, the service's, for whichever fraction is left last.
 */
export function boulderYield({ roll, march = false, cut = false, tideMult = 1, yieldShare = 0 }, chance) {
  let y = roll * (1 + yieldShare);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  if (cut) return { material: 'stone:cut', qty: Math.max(1, wholeYield(y / CUT_RATIO, chance)) };
  return { material: 'stone:rough', qty: Math.max(1, wholeYield(y, chance)) };
}


// ─── THE WITNESSED FACT (SEAT0 3.2) ──────────────────────────────────

/** Who may witness, and how many make a fact: an account a week registered; three agree; two dispute. */
export const WITNESS = Object.freeze({ ageS: 7 * 86_400, confirm: 3, dispute: 2 });
/** A map pixel's key: "x,y". */
export const pixelKey = (x, y) => `${x},${y}`;
/**
 * WHAT THE WITNESSES SAY a thing is: `rows` its reports (`{ account, report, at }`, one an account). The first answer
 * three accounts give is CONFIRMED, and stands; another answer two accounts give after it makes the thing DISPUTED,
 * the confirmed answer still standing (SEAT0 3.2's one dispute rule). Unconfirmed, the answer most give (the earliest
 * on a tie) is what the thing is taken to be, at the least its kind allows. `none` with no report. `parse` reads the
 * kind's report - a hub's pixel (marketLaw.js parseHubReport), a seat's, a hall's - by the same law.
 * @param {Array<{ account: string, report: string, at: number }>} rows
 * @param {(report: string) => object|null} parse
 * @returns {{ state: 'none'|'unconfirmed'|'confirmed'|'disputed', climate?: number|null, region?: number|null, x?: number, y?: number }}
 */
export function witnessedFact(rows, parse) {
  const sorted = [...(rows ?? [])].filter((r) => parse(r?.report)).sort((a, b) => (a.at - b.at) || (a.account < b.account ? -1 : a.account > b.account ? 1 : 0));
  if (!sorted.length) return { state: 'none', climate: null, region: null };
  const byReport = new Map();
  /** AUDIT 29 A9: the other answers given AFTER the confirmation - a dissent before it is no dispute of it */
  const after = new Map();
  let confirmed = null, disputed = false;
  for (const r of sorted) {
    if (!confirmed) {
      const seen = byReport.get(r.report) ?? new Set();
      seen.add(r.account);
      byReport.set(r.report, seen);
      if (seen.size >= WITNESS.confirm) confirmed = r.report;
    } else if (r.report !== confirmed) {
      const seen = after.get(r.report) ?? new Set();
      seen.add(r.account);
      after.set(r.report, seen);
      if (seen.size >= WITNESS.dispute) disputed = true;
    }
  }
  if (confirmed) return { state: disputed ? 'disputed' : 'confirmed', ...parse(confirmed) };
  let best = null, bestN = 0;
  for (const [report, seen] of byReport) if (seen.size > bestN) { best = report; bestN = seen.size; }
  return { state: 'unconfirmed', ...parse(best) };
}
/** A confirmed answer stands for a disputed thing too. */
export const factConfirmed = (fact) => fact?.state === 'confirmed' || fact?.state === 'disputed';

// ─── A REGION'S COURT WRITS (PROF0 11, 22) ───────────────────────────

/** The rarest herb a Court writ asks: Rare. A writ asks what a day's patches give. */
export const COURT_HERB_TIER = 3;
/**
 * WHAT A REGION'S COURT MAY ASK on a day: what its ground stands - each pixel at the worth the node law gives it (a
 * pixel the game server read at its whole law, one it did not at its least), by the common tables in `tables`. Every herb
 * that grows there in the day's season up to Rare (COURT_HERB_TIER), as the region's own group's material; its veins' metals and its region's rare ores; Rough Stone where boulders stand; its trees' logs and its
 * region's rare woods. Each with the material's own tier and value, ordered by key (a stable input for the draw).
 * @param {number} region
 * @param {Array<{ climate: number, confirmed: boolean }>} pixels the region's pixels, each read or not
 * @param {number} season @param {RegionalTables} [tables] the tables the day's nodes draw by
 */
export function regionWritTable(region, pixels, season, tables = REGIONAL_DEFAULTS) {
  const keys = new Set();
  const addHerb = (/** @type {number} */ herb) => {
    const k = herbInSeason(herb, season) ? herbKey(herb, region) : null;
    if (k && (material(k)?.tier ?? Infinity) <= COURT_HERB_TIER) keys.add(k);
  };
  for (const p of pixels ?? []) {
    const read = p?.confirmed === true;
    const herbs = herbTableAt(p?.climate, region, read, tables);
    if (!herbs) continue;
    for (const entry of herbs) addHerb(entry.herb);
    // the ground's metal and stone, never an ingot, Cut Stone or a gem: those are smelted, cut or found
    const veins = /** @type {readonly import('./commonNodes.js').CommonMaterial[] | null} */ (climateTable('vein', p.climate, tables));
    for (const entry of veins ?? []) if (entry.tier <= (read ? 7 : UNCONFIRMED_VEIN_TIER)) keys.add(entry.material);
    if (read && veins) for (const draw of regionalDraws('vein', p.climate, region, false, tables)) keys.add(draw.material);
    if (nodeCount(p.climate, 'boulder') > 0) keys.add('stone:rough');
    // the ground's woods, never a plank, Charcoal, Resin or Heartwood: sawn, burnt or found
    if (nodeCount(p.climate, 'tree') > 0) {
      const woods = /** @type {readonly import('./commonNodes.js').CommonMaterial[] | null} */ (climateTable('tree', p.climate, tables));
      for (const entry of woods ?? []) if (entry.tier <= (read ? 7 : 2)) keys.add(entry.material);
      if (read) for (const draw of regionalDraws('tree', p.climate, region, false, tables)) keys.add(draw.material);
      if (woods && needsPine(woods)) keys.add(PINE_WOOD);
    }
  }
  return [...keys].sort().map((key) => { const m = material(key); return { material: key, tier: m.tier, value: m.value }; });
}
const writUnit = (day, region, slot, k) => gateHash(WRIT_SALT, day, region, slot, k) / 4294967296;
/**
 * A REGION'S COURT WRITS for a day: `count` of them over `table` (regionWritTable). The day's first asks the highest tier
 * the table holds of 5-6, else its highest (PROF0 11: "one a day of tier 5-6"; herbs reach tier 3, metals 6); the rest draw a tier
 * of 1-4 the table holds by the nodes' weights, then a material of it evenly; units in tens from the tier's range. The
 * pay and the Renown follow. None over an empty table.
 * @param {number} day @param {number} region @param {number} count
 * @param {Array<{ material: string, tier: number, value: number }>} table
 */
/** CHAP2a: `draw(slot, k)` the writ's own dice - the Court's by default; a chapter's hall writs (npcChapterLaw.js
 *  hallWrits) draw the same law from their own salt and faction. */
export function courtWrits(day, region, count, table, draw = (/** @type {number} */ slot, /** @type {number} */ k) => writUnit(day, region, slot, k)) {
  if (!table?.length) return [];
  const tiers = [...new Set(table.map((m) => m.tier))].sort((a, b) => a - b);
  const high = tiers.filter((t) => t >= 5);
  const low = tiers.filter((t) => t <= 4);
  const out = [];
  for (let slot = 0; slot < count; slot++) {
    let tier;
    if (slot === 0 || !low.length) tier = high.length ? high[high.length - 1] : tiers[tiers.length - 1];   // AUDIT 29 A10: the highest, as said
    else {
      const w = low.map((t) => WRIT_TIER_WEIGHTS[t - 1]);
      let at = draw(slot, 1) * w.reduce((a, b) => a + b, 0);
      tier = low[low.length - 1];
      for (let i = 0; i < low.length; i++) { if (at < w[i]) { tier = low[i]; break; } at -= w[i]; }
    }
    const of = table.filter((m) => m.tier === tier);
    const m = of[Math.floor(draw(slot, 2) * of.length)];
    const [lo, hi] = WRIT_UNITS[tier];
    const steps = (hi - lo) / 10 + 1;
    const units = lo + 10 * Math.floor(draw(slot, 3) * steps);
    out.push({ slot, material: m.material, tier, units, pay: writPay(units, m.value), renown: writRenown(tier, units) });
  }
  return out;
}
