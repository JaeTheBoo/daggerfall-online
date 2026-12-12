// @ts-check
// The nodes' law: which nodes a map pixel holds on a UTC day, what each one is, what the season does to a herb, what a
// harvest yields, what the witnesses say a pixel is, and what a region's Court writs may ask. A pixel's nodes are a hash
// of the pixel and the day, so every client stands the same ones and the service knows a node id is real; the service
// alone rolls a harvest's yield (server-account/src/professions.js). On ground the game server has read, a node rolls
// its region's rare materials first (regionalNodes.js), then its climate's base table; on ground it could not read, the
// least its kind allows. Pure: no clock of its own, no DOM, no network. Both ends read it.

import { gateHash } from './gate/gateLaw.js';   // the one mix every clock-law in the world rolls with
import { skyClassicMinutes } from './skyLaw.js';   // TIME1: a UTC day's season and month are the SKY's (bible/06-Systems/Online-Time-Arc.md section 4)
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT, MAX_MAP_PIXEL_X, MAX_MAP_PIXEL_Y, isProvinceRegion, theatreOfRegion } from '../formats/mapsTables.js';
import { SEASONS, seasonValue, dateFromClassicMinutes } from '../systems/gameDate.js';
import { basketBlock, BASKET_BLOCKS } from '../systems/foraging/foragingCore.js';   // the Basket's blocks and foods - the IL's, one home
import {
  herbKey, materialOf, foodKey, WRIT_UNITS, WRIT_TIER_WEIGHTS, writPay, writRenown, minedMaterial, CUT_RATIO,
  DEEP_DELVER_MULT, GEM_CHANCE, PROSPECTOR_GEM, HEARTWOOD_CHANCE, FORESTER_MULT, RESIN_CHANCE, RESIN, HEARTWOOD,
  HIDE_YIELD, ACT_YIELD_MAX, PART_CHANCE, BUTCHERY,
  PEARL, SLAUGHTERFISH_SCALES, SCHOOL_FISH, FISH_CHANCE,   // PROF8
} from './professionLaw.js';
import { MARCH_REGIONS, isMarch } from './kingdomLaw.js';
import { banthaAreaHas } from '../world/jungle/banthaArea.js';   // JUNGLE-WOODS: the owner's jungle, one home (pure: its rows alone)
import { richness } from './provinceNodes.js';
import { regionalDraws, homeHerbs, HOME_HERB_CHANCE } from './regionalNodes.js';
import { worldPixelOk } from './wire.js';   // WW-C1: the world's grid, the wire's own bound (wire.js imports nothing of this file)

/** The one salt every client stands a day's nodes with. Changing it moves every node in the world. */
export const NODE_SALT = 0x5e3d;
/** The salt a region's Court writs are drawn with. */
export const WRIT_SALT = 0x3c17;
/** A node's kind, as its id and its hash write it. A dungeon's vein is its own kind: its id names a dungeon, not a
 *  pixel (PROF2). */
export const NODE_KINDS = Object.freeze({ tree: 1, herb: 2, vein: 3, boulder: 4, dvein: 5 });

// ─── HOW MANY (PROF0 6) ──────────────────────────────────────────────

const counts = (tree, herb, vein, boulder) => Object.freeze({ tree, herb, vein, boulder });
/** A wilderness pixel's nodes a day, by climate. The sea has none (Fishing's alone). BOULDERS (FIELD BUGS 2026-10-01, the
 *  service's acct47): the boulders 3 / 4 / 5 where they were 1 / 2 / 3 - a field's pieces hold one on each side now.
 *  MORE-NODES (2026-10-02, Mac: "increase all profession nodes", "Double"; acct48): the trees, the herb patches and the
 *  veins twice what they were - the walk between nodes halves (CAP-OFF: and with no day's cap, the nodes and the walk
 *  between them are the day's whole bound). */
export const NODE_COUNTS = Object.freeze({
  [CLIMATES.Woodlands]: counts(12, 8, 4, 3),
  [CLIMATES.MountainWoods]: counts(10, 6, 6, 4),
  [CLIMATES.Mountain]: counts(4, 4, 12, 5),
  [CLIMATES.HauntedWoodlands]: counts(8, 8, 4, 3),
  [CLIMATES.Swamp]: counts(6, 10, 2, 0),
  [CLIMATES.Rainforest]: counts(12, 10, 2, 0),
  [CLIMATES.Subtropical]: counts(8, 8, 4, 3),
  [CLIMATES.Desert]: counts(0, 6, 10, 5),
  [CLIMATES.Desert2]: counts(0, 6, 10, 5),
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
 * THE TABLE A PIXEL DRAWS A KIND OVER - `tables` the kind's by climate (VEIN_TABLES, WOOD_TABLES, a flat list of keys;
 * HERB_TABLES, a list of tiers): its climate's, or null where its climate has none.
 * @param {Record<number, readonly any[]>} tables @param {number} climate
 */
const climateTable = (tables, climate) => tables[climate] ?? null;
/** A node's tier weights, tier 1 first (40 / 25 / 15 / 10 / 6 / 4 %). */
export const NODE_TIER_WEIGHTS = Object.freeze([40, 25, 15, 10, 6, 4]);

// ─── THE HERBS (PROF0 4.3) ───────────────────────────────────────────

const row = (...t) => Object.freeze(t);
/** Each climate's herbs - DFU's plant templates - as [common, uncommon, rare]: tiers 1, 2 and 3. A rare herb grows
 *  only in its homes (regionalNodes.js HERB_HOMES). */
export const HERB_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: Object.freeze([row(9, 18, 10, 11), row(16, 17, 19, 20, 23), row(25, 26)]),
  [CLIMATES.MountainWoods]: Object.freeze([row(14, 18, 15), row(12), row(22)]),
  [CLIMATES.Mountain]: Object.freeze([row(14, 8), row(13), row(26)]),
  [CLIMATES.HauntedWoodlands]: Object.freeze([row(8, 12), row(21, 24), row(27)]),
  [CLIMATES.Swamp]: Object.freeze([row(12, 13, 9), row(28), row(24)]),
  [CLIMATES.Rainforest]: Object.freeze([row(28, 15), row(27, 31, 10), row(22)]),
  [CLIMATES.Subtropical]: Object.freeze([row(29, 30, 11), row(31, 28), row(25)]),
  [CLIMATES.Desert]: Object.freeze([row(32, 8), row(30, 29), row(25)]),
  [CLIMATES.Desert2]: Object.freeze([row(32, 8), row(30, 29), row(25)]),
});
/** The herbs' three tiers. */
export const HERB_TIERS = 3;
/** The tiers every patch of a climate draws from, wherever it stands: the rarest grows only in its homes. */
export const BASE_HERB_TIERS = 2;
/** The first of a node's rolls the regional layer draws with: past every roll a node's own law uses. */
const REGIONAL_ROLL_K = 8;
/**
 * An herb's own tier - its commonest place's (PROF0 22): the Stores' tier and Marks value of the plant, which a writ
 * and a market read. A patch's tier is its climate's (a rare find there), and that is what its rank and XP read.
 */
export function herbTier(templateIndex) {
  let best = null;
  for (const table of Object.values(HERB_TABLES)) {
    for (let t = 0; t < table.length; t++) if (table[t].includes(templateIndex) && (best === null || t + 1 < best)) best = t + 1;
  }
  return best;
}
/** A material's standing (professionLaw materialOf, with the herbs' own tiers). */
export const material = (key) => materialOf(key, herbTier);

// ─── THE SEASONS (PROF0 4.3, 22) ─────────────────────────────────────

/** The flowers, roses, poppies and berries - what winter bares. Green Leaves and Clover the line names on neither side:
 *  they grow all year. */
export const HERB_FLOWERS = Object.freeze([10, 11]);
export const HERB_ROSES = Object.freeze([19, 20, 21, 22]);
export const HERB_POPPIES = Object.freeze([23, 24, 25, 26]);
export const HERB_BERRIES = Object.freeze([15, 16, 17]);
export const WINTER_BARE = Object.freeze([...HERB_FLOWERS, ...HERB_ROSES, ...HERB_POPPIES, ...HERB_BERRIES]);
/** Spring's +50%: every flowering herb (the winter line less its berries). Autumn's: the berries. */
export const SPRING_BLOOM = Object.freeze([...HERB_FLOWERS, ...HERB_ROSES, ...HERB_POPPIES]);
export const AUTUMN_FRUIT = HERB_BERRIES;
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

/** Whether (x, y) is a pixel of the world's ground: the Bay's map, ETHER-NODES (2026-10-12, the owner: "We also need
 *  to implement gathering nodes within the area") the Eltheric Ocean's box (world/ethericSea.js inEther) - its isles
 *  stood the day's nodes and its open water the schools, and the law knew the Bay's 1000 x 500 alone: every id there
 *  was refused (`bad-node`), and every ask after its pixels' witnesses (`bad-pixels`) - and WW-C1 (bible/03-World/
 *  World-Wide.md WW-C) the provinces past the Bay: the world's whole grid (net/wire.js worldPixelOk, the Bay's map and the
 *  sea's box inside it), so a province's ground stands its nodes and is witnessed as the Bay's is. */
export const pixelOk = (x, y) => Number.isSafeInteger(x) && Number.isSafeInteger(y) && worldPixelOk(x) && worldPixelOk(y);
/** WW-C1: whether a pixel may be claimed for `region` - never a province's on the Bay's own map (the cheapest lie a
 *  province's richness would pay: the Bay's ground claimed Cyrodiil's). Past the map any region the client derived
 *  (the provinces', the sea's and the Ether's own reads) - the witnesses settle which. */
export const regionOnPixel = (region, x, y) => !(isProvinceRegion(region) && x >= 0 && y >= 0 && x < MAX_MAP_PIXEL_X && y < MAX_MAP_PIXEL_Y);
/** Whether `r` is a region index - WW-R (bible/03-World/World-Wide.md WW-R): the Bay's and the provinces' past it
 *  (formats/mapsTables.js REGION_NAMES), the ground a node reads. */
export const regionOk = (r) => Number.isSafeInteger(r) && r >= 0 && r < REGION_NAMES.length;
/** WW-R: whether `r` is one of the Bay's own regions - the books a TOWN keeps were the Bay's 62, their tables' CHECKs';
 *  WW7-5 (bible/03-World/World-Wide.md WW7-5) opened them to every region (regionOk; migration 0181 the CHECKs - 0170 before main's own took it), so no
 *  town book reads this - kept for what is the Bay's own. */
export const bayRegionOk = (r) => Number.isSafeInteger(r) && r >= 0 && r < BAY_REGION_COUNT;
/** A node's id: `herb:412:188:20724:2` - its kind, its pixel, its UTC day and its slot. A dungeon's vein names its
 *  dungeon instead: `dvein:<id>:<day>:<slot>`. */
export const nodeKey = ({ kind, x, y, day, slot }) => `${kind}:${x}:${y}:${day}:${slot}`;
export const dveinKey = ({ dungeon, day, slot }) => `dvein:${dungeon}:${day}:${slot}`;
/** PROF7: a body's id - `body:<day>:<id>`, the UTC day of the kill and twelve hex digits the killer's client drew at it
 *  (scenes/huntHost.js). Hunting is bounded, not witnessed (PROF0 6): the id is the client's word and the hour's writes
 *  and the day's rare hides its bound (CAP-OFF) - so it names no pixel, no dungeon and no foe, and the service reads
 *  none of it but the day. */
export const bodyKey = ({ day, id }) => `body:${day}:${id}`;
export const BODY_ID_RE = /^[0-9a-f]{12}$/;
const NODE_KEY_RE = /^(tree|herb|vein|boulder):(-?\d{1,4}):(-?\d{1,4}):(\d{1,6}):(\d{1,2})$/;   // ETHER-NODES: the Eltheric's x to 8127 and its y north of the map's 0
const DVEIN_KEY_RE = /^dvein:(\d{1,10}):(\d{1,6}):(\d{1,2})$/;   // AUDIT TAMRIEL-WIDE C3: a dungeon past the Bay by its whole id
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
  const d = DVEIN_KEY_RE.exec(s);
  if (d) {
    const [dungeon, day, slot] = [Number(d[1]), Number(d[2]), Number(d[3])];
    return dungeonOk(dungeon) && dveinKey({ dungeon, day, slot }) === s ? { kind: 'dvein', dungeon, day, slot } : null;
  }
  const m = NODE_KEY_RE.exec(s);
  if (!m) return null;
  const [x, y, day, slot] = [Number(m[2]), Number(m[3]), Number(m[4]), Number(m[5])];
  return pixelOk(x, y) && nodeKey({ kind: m[1], x, y, day, slot }) === s ? { kind: m[1], x, y, day, slot } : null;
}
/** Roll `k` of a node: a whole number in [0, 2^32). */
export const nodeRoll = (kind, x, y, day, slot, k) => gateHash(NODE_SALT, x, y, day, NODE_KINDS[kind] ?? 0, slot, k);
const unit = (kind, x, y, day, slot, k) => nodeRoll(kind, x, y, day, slot, k) / 4294967296;

/** A tier drawn by `u` in [0, 1) over the first `tiers` of NODE_TIER_WEIGHTS, renormalised (herbs: 40 : 25 : 15). */
export function drawTier(u, tiers) {
  const w = NODE_TIER_WEIGHTS.slice(0, tiers);
  const total = w.reduce((a, b) => a + b, 0);
  let at = u * total;
  for (let t = 0; t < w.length; t++) { if (at < w[t]) return t + 1; at -= w[t]; }
  return w.length;
}

/**
 * ONE HERB PATCH of a pixel's day: where it stands in the pixel (`u`, `v` in [0.04, 0.96]), its tier, its herb, and
 * whether the herb is out of season (a Seasonal Eye's alone). On read ground in a rare herb's home, one patch in six
 * (HOME_HERB_CHANCE) is that herb, at tier 3; every other patch draws its tier over tiers 1-2 by the weights and its
 * herb evenly from the tier's list. A bare first draw draws again among what grows at that tier, stepping down a tier
 * until something does - but a Seasonal Eye keeps the first draw, off-season. Null where the climate grows no herbs.
 * @param {{ x: number, y: number, day: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, seasonalEye?: boolean }} p
 */
export function herbPatch({ x, y, day, slot, climate, region = null, confirmed = false, seasonalEye = false }) {
  const table = climateTable(HERB_TABLES, climate);
  if (!table) return null;
  const season = daySeason(day);
  const u = 0.04 + 0.92 * unit('herb', x, y, day, slot, 1);
  const v = 0.04 + 0.92 * unit('herb', x, y, day, slot, 2);
  const homes = confirmed ? homeHerbs(climate, region) : [];
  const atHome = homes.length > 0 && unit('herb', x, y, day, slot, REGIONAL_ROLL_K) < HOME_HERB_CHANCE;
  const tier = atHome ? HERB_TIERS : drawTier(unit('herb', x, y, day, slot, 3), BASE_HERB_TIERS);
  const grows = (/** @type {number} */ t) => (t === HERB_TIERS ? homes : table[t - 1]);
  const list = grows(tier);
  const first = list[Math.floor(unit('herb', x, y, day, slot, 4) * list.length)];
  if (herbInSeason(first, season)) return { slot, u, v, tier, herb: first, offSeason: false };
  if (seasonalEye) return { slot, u, v, tier, herb: first, offSeason: true };
  for (let t = tier; t >= 1; t--) {
    const grow = grows(t).filter((h) => herbInSeason(h, season));
    if (grow.length) return { slot, u, v, tier: t, herb: grow[Math.floor(unit('herb', x, y, day, slot, 5) * grow.length)], offSeason: false };
  }
  return null;
}
/** Every herb patch of a pixel's day, slot 0 first - WW-C1: as many as nodeSlots says. */
export function herbPatches({ x, y, day, climate, region = null, confirmed = false, seasonalEye = false }) {
  const n = nodeSlots('herb', { x, y, climate, region, confirmed });
  const out = [];
  for (let slot = 0; slot < n; slot++) {
    const p = herbPatch({ x, y, day, slot, climate, region, confirmed, seasonalEye });
    if (p) out.push(p);
  }
  return out;
}

// ─── THE VEINS (PROF0 4.1, 4.6, 4.7, 6, 23) ──────────────────────────

/** Each climate's base vein metals (PROF0 4.1), tiers 1-4, as material keys - a table's tier is each metal's own
 *  (professionLaw METALS). The rarer ores are the regions' (regionalNodes.js); "deep veins" are the dungeon's. */
export const VEIN_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: row('metal:iron', 'metal:copper', 'metal:tin', 'metal:lodestone'),
  [CLIMATES.MountainWoods]: row('metal:iron', 'metal:copper', 'metal:silver', 'metal:lead'),
  [CLIMATES.Mountain]: row('metal:iron', 'metal:silver', 'metal:gold'),
  [CLIMATES.HauntedWoodlands]: row('metal:iron', 'metal:lead', 'metal:mercury'),
  [CLIMATES.Swamp]: row('metal:iron', 'metal:mercury', 'metal:sulphur'),
  [CLIMATES.Rainforest]: row('metal:iron', 'metal:copper', 'metal:gold'),
  [CLIMATES.Subtropical]: row('metal:iron', 'metal:copper', 'metal:tin', 'metal:sulphur'),
  [CLIMATES.Desert]: row('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
  [CLIMATES.Desert2]: row('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
});
/** How much of its tier's weight a base table draws a material at: Gold trades under half its value, so half. */
export const SURFACE_WEIGHT_SCALE = Object.freeze({ 'metal:gold': 0.5 });
/** The deep veins' table - a dungeon's, tiers 3-6 (PROF0 6, 23): Silver, Gold, Dwarven Scrap, Platinum, Adamantium;
 *  and Moonstone in a Woodlands or HauntedWoodlands dungeon (4.1's deep veins). */
export const DUNGEON_VEINS = row('metal:silver', 'metal:gold', 'ore:dwarven', 'metal:platinum', 'ore:adamantium');
export const DEEP_MOONSTONE_CLIMATES = Object.freeze([CLIMATES.Woodlands, CLIMATES.HauntedWoodlands]);
export const dungeonVeinTable = (climate) => (DEEP_MOONSTONE_CLIMATES.includes(climate) ? [...DUNGEON_VEINS, 'ore:moonstone'] : [...DUNGEON_VEINS]);
/** DEEP-OPEN (Professions-Arc.md section 53): THE DEEP ORES A DUNGEON'S CLIMATE ADDS to the table every dungeon holds -
 *  the Moonstone of a Woodlands or HauntedWoodlands dungeon - the one claim a dungeon's veins still wait on the witnesses
 *  for (dungeonVein): the climate is the client's word until three agree. None for any other climate. */
export const deepClimateOres = (climate) => dungeonVeinTable(climate).filter((k) => !DUNGEON_VEINS.includes(k));
/** The tier a surface vein is held to on ground the game server could not read: Silver at most, so a claimed climate
 *  wins nothing rare. A herb's and a tree's are held to 2. */
export const UNCONFIRMED_VEIN_TIER = 3;
/** A dungeon's veins a day: 1 to 4. */
export const DUNGEON_VEINS_MAX = 4;
const tierOfKey = (key) => minedMaterial(key)?.tier ?? 0;
/** Every material at its whole share of its tier's weight - the deep veins' and the woods' draw. */
const UNSCALED = Object.freeze({});
/**
 * A tier drawn by `u` over the tiers `table` holds, by NODE_TIER_WEIGHTS renormalised - at most `cap` - then a material
 * of it by `v`. A tier's weight is shared by its materials, each at its `scale` (1 where it names none), so a Woodlands
 * vein is Iron, Copper or Tin 40 : 25 against Lodestone, and a Mountain's Gold stands at half Gold's tier weight.
 * @param {readonly string[]} table @param {number} u @param {number} v @param {number} [cap]
 * @param {Readonly<Record<string, number>>} [scale]
 */
export function drawFromTable(table, u, v, cap = 7, scale = UNSCALED) {
  const tiers = [...new Set(table.map(tierOfKey))].filter((t) => t >= 1 && t <= cap).sort((a, b) => a - b);
  if (!tiers.length) return null;
  const scaleOf = (/** @type {string} */ key) => scale[key] ?? 1;
  const materialsOfTier = (/** @type {number} */ tier) => table.filter((k) => tierOfKey(k) === tier);
  const weightOf = (/** @type {readonly string[]} */ materials) => materials.reduce((sum, k) => sum + scaleOf(k), 0);
  const weights = tiers.map((t) => {
    const materials = materialsOfTier(t);
    const tierWeight = NODE_TIER_WEIGHTS[t - 1] ?? NODE_TIER_WEIGHTS[NODE_TIER_WEIGHTS.length - 1];
    return (tierWeight * weightOf(materials)) / materials.length;
  });
  let at = u * weights.reduce((a, b) => a + b, 0);
  let tier = tiers[tiers.length - 1];
  for (let i = 0; i < tiers.length; i++) { if (at < weights[i]) { tier = tiers[i]; break; } at -= weights[i]; }
  const drawnTier = materialsOfTier(tier);
  let pick = v * weightOf(drawnTier);
  for (const key of drawnTier) { if (pick < scaleOf(key)) return { tier, material: key }; pick -= scaleOf(key); }
  return { tier, material: drawnTier[drawnTier.length - 1] };
}
/** How many veins a pixel's day holds: its climate's, times its province's richness on read ground (nodeSlots'). */
export const veinSlots = ({ climate, region = null, confirmed = false }) => nodeSlots('vein', { x: 0, y: 0, climate, region, confirmed });
/**
 * The regional material a node stands, if any: each of its ground's regional draws (regionalNodes.js regionalDraws),
 * highest tier first, on the node's own roll for that material. Null where every draw misses.
 * @param {'vein' | 'tree'} kind @param {{ x: number, y: number, day: number, slot: number, climate: number, region: number | null, surveyed?: boolean }} p
 */
function regionalFind(kind, { x, y, day, slot, climate, region, surveyed = false }) {
  for (const draw of regionalDraws(kind, climate, region, surveyed)) {
    if (unit(kind, x, y, day, slot, REGIONAL_ROLL_K + draw.index) < draw.chance) return draw;
  }
  return null;
}
/**
 * ONE VEIN of a pixel's day: its law point (`u`, `v`), its tier and metal. On read ground its region's rare ores are
 * rolled first (regionalFind: `regional` true), then its climate's base table, with Gold at half its weight. On ground
 * the game server could not read, only the base table, held to UNCONFIRMED_VEIN_TIER. `surveyed` - a Surveyor's own vein
 * (Mining 100, professionLaw SURVEYOR) - finds the regional ores twice as often. Null where the climate holds no veins,
 * or past the day's slots.
 * @param {{ x: number, y: number, day: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, surveyed?: boolean }} p
 */
export function vein({ x, y, day, slot, climate, region = null, confirmed = false, surveyed = false }) {
  const table = climateTable(VEIN_TABLES, climate);
  if (!table || !Number.isSafeInteger(slot) || slot < 0 || slot >= veinSlots({ climate, region, confirmed })) return null;
  const u = 0.04 + 0.92 * unit('vein', x, y, day, slot, 1);
  const v = 0.04 + 0.92 * unit('vein', x, y, day, slot, 2);
  const found = confirmed ? regionalFind('vein', { x, y, day, slot, climate, region, surveyed }) : null;
  if (found) return { slot, u, v, tier: found.tier, material: found.material, regional: true };
  const d = drawFromTable(table, unit('vein', x, y, day, slot, 3), unit('vein', x, y, day, slot, 4), confirmed ? 7 : UNCONFIRMED_VEIN_TIER, SURFACE_WEIGHT_SCALE);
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
 *  @param {{ x: number, y: number, day: number, slot: number, climate: number, region?: number|null, confirmed?: boolean }} p */
export function boulder({ x, y, day, slot, climate, region = null, confirmed = false }) {
  if (!Number.isSafeInteger(slot) || slot < 0 || slot >= nodeSlots('boulder', { x, y, climate, region, confirmed })) return null;
  return { slot, u: 0.04 + 0.92 * unit('boulder', x, y, day, slot, 1), v: 0.04 + 0.92 * unit('boulder', x, y, day, slot, 2), tier: 1, material: 'stone:rough' };
}
export function boulders(p) {
  const out = [];
  for (let slot = 0; slot < nodeSlots('boulder', p); slot++) { const n = boulder({ ...p, slot }); if (n) out.push(n); }
  return out;
}
/** How many veins a dungeon holds on a day: 1 + hash % 4. */
export const dungeonVeinCount = (dungeon, day) => 1 + (nodeRoll('dvein', dungeon, 0, day, 0, 0) % DUNGEON_VEINS_MAX);
/**
 * ONE DUNGEON VEIN of a day: its tier (3-6 by the weights), its metal, and where it stands - `marker` in [0, 1) picks one
 * of the dungeon's foe markers, `bearing` in [0, 2 pi) the ray's heading from it.
 * DEEP-OPEN (Professions-Arc.md section 53; the owner: "FULL ORE TABLE"): a dungeon nobody has witnessed draws over the
 * deep veins' WHOLE table - Silver, Gold, Dwarven Scrap, Platinum, Adamantium - where it was held to UNCONFIRMED_VEIN_TIER
 * (3: Silver, and Dwarven Scrap in no dungeon over 32,249 dungeon-days of play); the account's four veins a day in such
 * dungeons are the bound (professionLaw.js DEEP_UNCONFIRMED_PER_DAY, the service's decision). Only the climate's own ore
 * (deepClimateOres - a Woodlands dungeon's Moonstone) waits on the witnesses: the climate is the client's claim.
 * @param {{ dungeon: number, day: number, slot: number, climate: number, confirmed?: boolean }} p
 */
export function dungeonVein({ dungeon, day, slot, climate, confirmed = false }) {
  if (!dungeonOk(dungeon) || slot >= dungeonVeinCount(dungeon, day)) return null;
  const table = confirmed ? dungeonVeinTable(climate) : DUNGEON_VEINS;
  const d = drawFromTable(table, unit('dvein', dungeon, 0, day, slot, 3), unit('dvein', dungeon, 0, day, slot, 4));
  if (!d) return null;
  return { slot, tier: d.tier, material: d.material, marker: unit('dvein', dungeon, 0, day, slot, 1), bearing: 2 * Math.PI * unit('dvein', dungeon, 0, day, slot, 2) };
}
export function dungeonVeins(p) {
  const out = [];
  for (let slot = 0; slot < dungeonVeinCount(p.dungeon, p.day); slot++) { const n = dungeonVein({ ...p, slot }); if (n) out.push(n); }
  return out;
}

// ─── THE TREES (PROF0 4.2, 6, 25) ────────────────────────────────────

/** Each climate's base woods, as log keys (PROF0 4.2): a tree's tier is each log's own (professionLaw LOGS). The rare
 *  woods are the regions' (regionalNodes.js). The Desert stands none (section 6's count). */
export const WOOD_TABLES = Object.freeze({
  [CLIMATES.Woodlands]: row('log:oak', 'log:cherry'),
  [CLIMATES.MountainWoods]: row('log:pine', 'log:oak'),
  [CLIMATES.Mountain]: row('log:pine'),
  [CLIMATES.HauntedWoodlands]: row('log:oak', 'log:cherry'),
  [CLIMATES.Swamp]: row('log:oak'),
  [CLIMATES.Rainforest]: row('log:teak'),
  [CLIMATES.Subtropical]: row('log:cherry', 'log:teak'),
});
/** The one tier-1 wood (4.2), and its share of a forest whose own woods hold no tier 1 - section 6's tier-1 weight, 2
 *  trees in 5 - so a Novice logger can chop in every forest. */
export const PINE_WOOD = 'log:pine';
export const PINE_SHARE = NODE_TIER_WEIGHTS[0] / 100;
/** Whether a climate's own woods hold no tier-1 wood (so PINE_SHARE of its trees stand as Pine). */
const needsPine = (table) => !!table && !table.some((k) => tierOfKey(k) === 1);
/** The trees a map pixel of the Jungle of Bantha stands a day - the owner's area (world/jungle/banthaArea.js,
 *  bible/03-World/Bantha-Jungle.md): four times the richest woods' anywhere else, so the next tree stands about half as
 *  far. The area's, never the switch's: the service recomputes every tree from this law, and a room has one jungle. */
export const JUNGLE_TREE_SLOTS = 48;
/** How many trees a pixel's day holds: none where its climate grows no wood; the jungle's on its ground (each one
 *  standing - `tree`); else its climate's count (nodeSlots' - a forest province's richness on read ground). */
export const treeSlots = ({ x, y, climate, region = null, confirmed = false, jungle = false }) => nodeSlots('tree', { x, y, climate, region, confirmed, jungle });
/**
 * ONE TREE of a pixel's day: its law point (`u`, `v`), its tier and wood. On read ground its region's rare woods are
 * rolled first (regionalFind: `rare` true); then, in a forest whose own woods hold no tier 1, PINE_SHARE of its trees
 * are Pine; else the tier is drawn over the tiers the climate's woods hold by the weights - held to tier 2 on ground the
 * game server could not read, where a Rainforest or Subtropical pixel stands only its Pine. Null past the day's count
 * (treeSlots: the jungle's), or where no tree grows.
 * @param {{ x: number, y: number, day: number, slot: number, climate: number, region?: number|null, confirmed?: boolean, jungle?: boolean }} p
 */
export function tree({ x, y, day, slot, climate, region = null, confirmed = false, jungle = false }) {
  const table = climateTable(WOOD_TABLES, climate);
  if (!table || !Number.isSafeInteger(slot) || slot < 0 || slot >= treeSlots({ x, y, climate, region, confirmed, jungle })) return null;
  const u = 0.04 + 0.92 * unit('tree', x, y, day, slot, 1);
  const v = 0.04 + 0.92 * unit('tree', x, y, day, slot, 2);
  const found = confirmed ? regionalFind('tree', { x, y, day, slot, climate, region }) : null;
  if (found) return { slot, u, v, tier: found.tier, material: found.material, rare: true };
  if (needsPine(table) && unit('tree', x, y, day, slot, 6) < PINE_SHARE) return { slot, u, v, tier: 1, material: PINE_WOOD, rare: false };
  const d = drawFromTable(table, unit('tree', x, y, day, slot, 3), unit('tree', x, y, day, slot, 4), confirmed ? 7 : 2);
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
/** A TREE'S YIELD, in PROF0 6's order: the base roll; a march's +25%; the fraction a chance. The act moves no logs. */
export function treeYield({ roll, march = false, tideMult = 1 }, chance) {
  let y = roll;
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/**
 * A TREE'S FINDS (PROF0 4.2, 25): Resin one tree in four, on any ground; Heartwood a chance each Clean Cut (a Forester's
 * twice it), one at most, on ground the game server read. `dice()` the service's, a unit a call - the Resin's first.
 * @returns {{ resin: string|null, heartwood: string|null }}
 */
export function treeFinds({ cuts, confirmed, forester = false }, dice) {
  const resin = dice() < RESIN_CHANCE ? RESIN.key : null;
  let heartwood = null;
  if (confirmed) {
    const chance = HEARTWOOD_CHANCE * (forester ? FORESTER_MULT : 1);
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
 * A STRIKE'S GEM (PROF0 4.6, 23): each strike on the glint a chance - GEM_CHANCE, x PROSPECTOR_GEM for a Prospector -
 * on ground the game server read; one gem at most, beside the ore. `dice()` the service's, a unit a call. A dungeon
 * vein's on anyone's word: its gem is the Diamond in every dungeon (DUNGEON_GEM), no climate's claim, and the four veins
 * a day in unwitnessed dungeons bound it with the ore.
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
/** The Basket's food by the patch's block (FORAGE0 14.6): one in a desert, 1-2 in B and D, 1-3 in C and E. */
export const FOOD_YIELD = Object.freeze({ A: Object.freeze([1, 1]), B: Object.freeze([1, 2]), C: Object.freeze([1, 3]), D: Object.freeze([1, 2]), E: Object.freeze([1, 3]) });
/** The Marches - Betony, Anticlere, Lainlyn (PROF0 4.7): every node +25%, on a confirmed pixel. The regions are
 *  kingdomLaw's (SEAT0 4.3), one home. */
export { MARCH_REGIONS, isMarch };
export const MARCH_MULT = 1.25;
/** A fraction of a unit left at the end is that chance of one more, on the service's dice (`chance` in [0, 1)). */
export function wholeYield(y, chance) {
  const whole = Math.floor(y + 1e-9);
  return whole + (chance < y - whole - 1e-9 ? 1 : 0);
}
/** PROF7 - A BODY'S HIDE (PROF0 6, 29): one, a clean pelt's x1.5 (the act's bound), the fraction a chance - no march
 *  and no Tide: a body names no ground. */
export const hideYield = ({ clean = false }, chance) => Math.max(1, wholeYield(HIDE_YIELD * (clean ? ACT_YIELD_MAX : 1), chance));
/**
 * PROF7 - A BODY'S FINDS beside its hide (PROF0 4.4, 29): its DFU part one body in four - lost with a torn pelt - and its
 * butchery, a Raw Meat (a Butcher's two) or a Slaughterfish's Raw Fish, where the foe gives any. `dice()` the service's.
 * @param {{ hide: { part: string|null, meat: string|null }, torn?: boolean, butcher?: boolean }} o
 * @returns {{ part: string|null, meat: string|null, meatQty: number }}
 */
export function bodyFinds({ hide, torn = false, butcher = false }, dice) {
  const part = hide.part && !torn && dice() < PART_CHANCE ? hide.part : null;
  return { part, meat: hide.meat, meatQty: hide.meat ? (butcher ? BUTCHERY.butcher : BUTCHERY.meat) : 0 };
}
/**
 * PROF8 - A HAUL'S FISH, in PROF0 6's order: the base roll (1-2), the act's step (a full net x1.5, the act's bound), a
 * march's +25% on confirmed ground, a school's fish (a Netter's two), a Slaughterfish's weight (a fish more); the fraction
 * a chance. At least one.
 */
export function haulYield({ roll, clean = false, march = false, school = false, netter = false, slaughterfish = false, tideMult = 1 }, chance) {
  let y = roll * (clean ? ACT_YIELD_MAX : 1);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  if (school) y += netter ? SCHOOL_FISH.netter : SCHOOL_FISH.plain;
  if (slaughterfish) y += 1;
  return Math.max(1, wholeYield(y, chance));
}
/** PROF8: the sea, as Foraging's net reads it (systems/foraging/foragingLaw.js netHasWater): the Ocean's climate, or the sea
 *  coast's region. */
export const SEA_REGION = 31;
export const haulAtSea = (climate, region) => climate === CLIMATES.Ocean || region === SEA_REGION;
/**
 * A HAUL'S FINDS (5.2): at sea on ground the game server read, a Pearl (a Pearl Diver's x3, a Deep-Sea's x2)
 * and a Slaughterfish - its scales; a trophy anywhere. `dice()` the service's.
 * @returns {{ pearl: string|null, scales: string|null, trophy: boolean }}
 */
export function haulFinds({ sea = false, confirmed = false, pearlDiver = false, deepSea = false }, dice) {
  const open = sea && confirmed;
  const pearl = open && dice() < FISH_CHANCE.pearl * (pearlDiver ? FISH_CHANCE.pearlDiver : 1) * (deepSea ? FISH_CHANCE.deepSea : 1);
  const slaughterfish = open && dice() < FISH_CHANCE.slaughterfish * (deepSea ? FISH_CHANCE.deepSea : 1);
  const trophy = dice() < FISH_CHANCE.trophy;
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
/**
 * AN HERB'S YIELD, in PROF0 6's order: the base roll (+1 a common herb for a Gardener); the season (spring's blooms,
 * autumn's berries x1.5; a Seasonal Eye's off-season herb x0.5); the act's step - a bruised herb one less, at least one;
 * a march's +25%; the fraction a chance.
 */
export function herbYield({ roll, common = false, gardener = false, seasonMult = 1, offSeason = false, bruised = false, march = false, tideMult = 1 }, chance) {
  let y = roll + (common && gardener ? 1 : 0);
  y *= seasonMult;
  if (offSeason) y *= OFF_SEASON_MULT;
  if (bruised) y = Math.max(1, y - 1);
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/** THE BASKET'S YIELD: the block's roll, the search's step (x1.5 all three, x1.25 two), a march's +25%, the fraction. */
export function foodYield({ roll, step = 1, march = false, tideMult = 1 }, chance) {
  let y = roll * step;
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/** A vein's base roll (the service's dice): 2 to 3 ore. A boulder's: 3 to 5 Rough Stone. */
export const VEIN_YIELD = Object.freeze([2, 3]);
export const BOULDER_YIELD = Object.freeze([3, 5]);
/**
 * A VEIN'S YIELD, in PROF0 6's order: the base roll; a Deep Delver's dungeon vein x2 (MINE-PERKS; x1.5 until then); a march's +25% (a surface vein
 * on a confirmed pixel - the caller's `march`); the fraction a chance. The act moves no ore (its step waits for
 * PROF3's quality - PROF0 23).
 */
export function veinYield({ roll, deep = false, deepDelver = false, march = false, tideMult = 1 }, chance) {
  let y = roll;
  if (deep && deepDelver) y *= DEEP_DELVER_MULT;
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  return Math.max(1, wholeYield(y, chance));
}
/**
 * A BOULDER'S YIELD: `{ material, qty }` - the base roll and a march's +25% of Rough Stone; a clean finish (or a
 * Surveyor - the Stonebreaker until MINE-PERKS - always) cuts it at the rock, two to one, into Cut Stone (at least one). One chance, the service's, for
 * whichever fraction is left last.
 */
export function boulderYield({ roll, march = false, cut = false, tideMult = 1 }, chance) {
  let y = roll;
  if (march) y *= MARCH_MULT;
  y *= tideMult;   // SEASON1 part two: the land's Tide on confirmed ground (tideLaw.js tideYield)
  if (cut) return { material: 'stone:cut', qty: Math.max(1, wholeYield(y / CUT_RATIO, chance)) };
  return { material: 'stone:rough', qty: Math.max(1, wholeYield(y, chance)) };
}

/** The Basket's find at a patch on day `day`: its block (the climate, the day's month) and the food drawn from the
 *  block's list by `u` in [0, 1) - a material key. */
export function basketFood(climate, day, u) {
  const block = basketBlock(climate, dayMonth(day));
  const b = BASKET_BLOCKS[block];
  const code = b.foods[Math.min(b.foods.length - 1, Math.floor(u * b.foods.length))];
  return { block, material: foodKey(code, b.fruit) };
}

// ─── THE WITNESSED PIXEL (SEAT0 3.2) ─────────────────────────────────

/** Who may witness, and how many make a fact: an account a week registered; three agree; two dispute. */
export const WITNESS = Object.freeze({ ageS: 7 * 86_400, confirm: 3, dispute: 2 });
/** A pixel's key and a report on it, as `world_witness` keeps them - AUDIT TESA II J5: `,1` after them where the reporter
 *  stands a jungle zone's pixel past the Bay (jungleWoods), the report of a pixel that is none what it always was: every
 *  report written before reads as no jungle. */
export const pixelKey = (x, y) => `${x},${y}`;
export const pixelReport = (climate, region, jungle = false) => `${climate},${region}${jungle === true ? ',1' : ''}`;
export function parseReport(s) {
  const m = typeof s === 'string' ? /^(\d{3}),(\d{1,2})(,1)?$/.exec(s) : null;
  return m ? { climate: Number(m[1]), region: Number(m[2]), ...(m[3] ? { jungle: true } : {}) } : null;
}
/**
 * WHAT THE WITNESSES SAY a pixel is: `rows` its reports (`{ account, report, at }`, one an account). The first answer
 * three accounts give is CONFIRMED, and stands; another answer two accounts give after it makes the pixel DISPUTED,
 * the confirmed answer still standing (SEAT0 3.2's one dispute rule). Unconfirmed, the answer most give (the earliest
 * on a tie) is what the pixel is taken to be, at the least its kind allows. `none` with no report. PROF5: `parse`
 * reads another kind's report - a hub's pixel (marketLaw.js parseHubReport) - by the same law.
 * @param {Array<{ account: string, report: string, at: number }>} rows
 * @param {(report: string) => object|null} [parse]
 * @returns {{ state: 'none'|'unconfirmed'|'confirmed'|'disputed', climate?: number|null, region?: number|null, x?: number, y?: number }}
 */
export function witnessedFact(rows, parse = parseReport) {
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
/** A confirmed answer stands for a disputed pixel too. */
export const factConfirmed = (fact) => fact?.state === 'confirmed' || fact?.state === 'disputed';

// ─── A REGION'S COURT WRITS (PROF0 11, 22) ───────────────────────────

/**
 * WHAT A REGION'S COURT MAY ASK on a day: what its witnessed ground stands - each pixel at the worth the node law gives
 * it (a confirmed pixel's whole law, an unconfirmed one's least). Every herb that grows there in the day's season, as
 * the region's own group's material, its rare herb where the region is its home; its veins' metals and its region's rare
 * ores; Rough Stone where boulders stand; its trees' logs and its region's rare woods. Each with the material's own tier
 * and value, ordered by key (a stable input for the draw).
 * @param {number} region
 * @param {Array<{ climate: number, confirmed: boolean }>} pixels the region's witnessed pixels
 * @param {number} season
 */
export function regionWritTable(region, pixels, season) {
  const keys = new Set();
  const addHerb = (/** @type {number} */ herb) => { if (!herbInSeason(herb, season)) return; const k = herbKey(herb, region); if (k) keys.add(k); };
  for (const p of pixels ?? []) {
    const table = HERB_TABLES[p?.climate];
    if (!table) continue;
    const read = p.confirmed === true;
    for (let t = 0; t < BASE_HERB_TIERS; t++) table[t].forEach(addHerb);
    if (read) homeHerbs(p.climate, region).forEach(addHerb);
    // the ground's metal and stone, never an ingot, Cut Stone or a gem: those are smelted, cut or found
    for (const k of VEIN_TABLES[p.climate] ?? []) if (tierOfKey(k) <= (read ? 7 : UNCONFIRMED_VEIN_TIER)) keys.add(k);
    if (read && VEIN_TABLES[p.climate]) for (const draw of regionalDraws('vein', p.climate, region)) keys.add(draw.material);
    if (nodeCount(p.climate, 'boulder') > 0) keys.add('stone:rough');
    // the ground's woods, never a plank, Charcoal, Resin or Heartwood: sawn, burnt or found
    if (nodeCount(p.climate, 'tree') > 0) {
      for (const k of WOOD_TABLES[p.climate] ?? []) if (tierOfKey(k) <= (read ? 7 : 2)) keys.add(k);
      if (read) for (const draw of regionalDraws('tree', p.climate, region)) keys.add(draw.material);
      if (needsPine(WOOD_TABLES[p.climate])) keys.add(PINE_WOOD);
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
