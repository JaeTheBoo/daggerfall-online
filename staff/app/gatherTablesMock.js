// Made-up answers for the Gathering tab, in the shapes the staff routes answer: a few regions, one past the Bay, a few
// materials and herbs, the code's own common tables, and three versions - one that came before, one in force, one that
// waits.

const HALF_HOUR_MS = 30 * 60_000;
const DAY_S = 24 * 3600;
const DESERT = 224;
const DESERT_2 = 225;
const MOUNTAIN = 226;
const RAINFOREST = 227;
const SWAMP = 228;
const SUBTROPICAL = 229;
const MOUNTAIN_WOODS = 230;
const WOODLANDS = 231;
const HAUNTED_WOODLANDS = 232;
const WAYREST = 23;
const ORSINIUM = 26;
const MORROWIND = 65;
const NIGHTSHADE = 783;

/** The common materials the made-up tables name, each with its tier and name. */
const COMMON_MATERIALS = Object.freeze([
  { material: 'metal:iron', kind: 'vein', tier: 1, name: 'Iron' },
  { material: 'metal:tin', kind: 'vein', tier: 1, name: 'Tin' },
  { material: 'metal:zinc', kind: 'vein', tier: 1, name: 'Zinc' },
  { material: 'metal:copper', kind: 'vein', tier: 1, name: 'Copper' },
  { material: 'metal:lead', kind: 'vein', tier: 1, name: 'Lead' },
  { material: 'metal:sulphur', kind: 'vein', tier: 1, name: 'Sulphur' },
  { material: 'metal:lodestone', kind: 'vein', tier: 2, name: 'Lodestone' },
  { material: 'metal:mercury', kind: 'vein', tier: 2, name: 'Mercury' },
  { material: 'metal:silver', kind: 'vein', tier: 3, name: 'Silver' },
  { material: 'metal:gold', kind: 'vein', tier: 4, name: 'Gold' },
  { material: 'log:pine', kind: 'tree', tier: 1, name: 'Pine Log' },
  { material: 'log:oak', kind: 'tree', tier: 2, name: 'Oak Log' },
  { material: 'log:cherry', kind: 'tree', tier: 3, name: 'Cherry Log' },
  { material: 'log:teak', kind: 'tree', tier: 4, name: 'Teak Log' },
]);
/** A common table's materials, each at its tier, at weight 1 but Gold at a half. @param {...string} keys */
const materials = (...keys) =>
  keys.map((material) => ({ material, tier: COMMON_MATERIALS.find((choice) => choice.material === material)?.tier ?? 0, weight: material === 'metal:gold' ? 0.5 : 1 }));
/** A common table's herbs, each at its rarity and weight 1: Kresh Fiber, Luminous Russula, Violet Coprinus,
 *  Nightshade and the Apple, Mushroom and Egg grow everywhere, beside Daggerfall's own plants. @param {...number} plants */
const herbs = (...plants) => plants.map((herb) => ({ herb, tier: herb === NIGHTSHADE ? 3 : 1, weight: 1 }));
/** The made-up common tables, by kind and then by climate: the code's own. */
const MOCK_COMMON = Object.freeze({
  vein: {
    [DESERT]: materials('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
    [DESERT_2]: materials('metal:iron', 'metal:lead', 'metal:sulphur', 'metal:gold'),
    [MOUNTAIN]: materials('metal:iron', 'metal:silver', 'metal:gold'),
    [RAINFOREST]: materials('metal:iron', 'metal:copper', 'metal:gold', 'metal:zinc'),
    [SWAMP]: materials('metal:iron', 'metal:mercury', 'metal:sulphur'),
    [SUBTROPICAL]: materials('metal:iron', 'metal:copper', 'metal:tin', 'metal:sulphur'),
    [MOUNTAIN_WOODS]: materials('metal:iron', 'metal:copper', 'metal:silver', 'metal:lead', 'metal:zinc'),
    [WOODLANDS]: materials('metal:iron', 'metal:copper', 'metal:tin', 'metal:lodestone'),
    [HAUNTED_WOODLANDS]: materials('metal:iron', 'metal:lead', 'metal:mercury', 'metal:zinc'),
  },
  tree: {
    [MOUNTAIN]: materials('log:pine'),
    [RAINFOREST]: materials('log:teak'),
    [SWAMP]: materials('log:oak'),
    [SUBTROPICAL]: materials('log:cherry', 'log:teak'),
    [MOUNTAIN_WOODS]: materials('log:pine', 'log:oak'),
    [WOODLANDS]: materials('log:oak', 'log:cherry'),
    [HAUNTED_WOODLANDS]: materials('log:oak', 'log:cherry'),
  },
  herb: {
    [DESERT]: herbs(8, 752),
    [DESERT_2]: herbs(8, 752),
    [MOUNTAIN]: herbs(8, 13, 752, 1611),
    [RAINFOREST]: herbs(10, 15, 753, 1610),
    [SWAMP]: herbs(9, 12, 13, 753, 765, NIGHTSHADE, 1610),
    [SUBTROPICAL]: herbs(11),
    [MOUNTAIN_WOODS]: herbs(12, 15, NIGHTSHADE, 1608, 1610, 1611),
    [WOODLANDS]: herbs(9, 10, 11, 16, 17, 752, 765, NIGHTSHADE, 1608, 1610, 1611),
    [HAUNTED_WOODLANDS]: herbs(8, 12, 753, 765, NIGHTSHADE, 1610),
  },
});

/** The made-up gem table: Ruby and Emerald round Orsinium, Diamond in Morrowind and Amber round Wayrest. */
const MOCK_GEMS = Object.freeze({
  counts: Object.fromEntries(Object.keys(MOCK_COMMON.vein).map((climate) => [climate, Number(climate) === MOUNTAIN ? 1.5 : 0.5])),
  dungeon: 0.0625,
  regions: [
    { region: WAYREST, gems: [], amber: { share: 0.0625, climates: [WOODLANDS, MOUNTAIN_WOODS] } },
    { region: ORSINIUM, gems: [{ gem: 'ruby', weight: 12, climates: [MOUNTAIN] }, { gem: 'emerald', weight: 6, climates: [MOUNTAIN, WOODLANDS] }], amber: null },
    { region: MORROWIND, gems: [{ gem: 'diamond', weight: 6, climates: [MOUNTAIN, DESERT] }], amber: null },
  ],
});

/** The made-up code's own tables. */
const MOCK_DEFAULTS = Object.freeze({
  surveyor: 2,
  regions: [
    { region: WAYREST, resources: [{ kind: 'vein', material: 'ore:orichalcum', tier: 6, chance: 0.025, climates: [MOUNTAIN] }] },
    { region: ORSINIUM, resources: [{ kind: 'vein', material: 'ore:ebony', tier: 6, chance: 0.0125, climates: [MOUNTAIN] }] },
    {
      region: MORROWIND,
      resources: [
        { kind: 'vein', material: 'ore:ebony', tier: 6, chance: 0.025, climates: [MOUNTAIN] },
        { kind: 'tree', material: 'log:ironwood', tier: 6, chance: 0.025, climates: [RAINFOREST] },
        { kind: 'herb', herb: 749, tier: 3, weight: 3, climates: [SWAMP] },
        { kind: 'herb', herb: 742, tier: 1, weight: 3, climates: [SWAMP, WOODLANDS] },
      ],
    },
  ],
  common: MOCK_COMMON,
  gems: MOCK_GEMS,
});
/** The made-up chance at a main source, by tier. */
const MOCK_MAIN_CHANCES = Object.freeze({ 4: 0.1, 5: 0.05, 6: 0.025 });

/** What the made-up tables may name. */
const MOCK_CHOICES = Object.freeze({
  materials: [
    { material: 'ore:moonstone', kind: 'vein', tier: 4, name: 'Moonstone Ore' },
    { material: 'ore:mithril', kind: 'vein', tier: 5, name: 'Mithril Ore' },
    { material: 'ore:ebony', kind: 'vein', tier: 6, name: 'Ebony Ore' },
    { material: 'ore:orichalcum', kind: 'vein', tier: 6, name: 'Orichalcum Ore' },
    { material: 'log:teak', kind: 'tree', tier: 4, name: 'Teak Log' },
    { material: 'log:ironwood', kind: 'tree', tier: 6, name: 'Ironwood Log' },
  ],
  commonMaterials: COMMON_MATERIALS,
  herbs: [
    { herb: 8, name: 'Twigs', rarity: 1 },
    { herb: 9, name: 'Green Leaves', rarity: 1 },
    { herb: 10, name: 'Red Flowers', rarity: 1 },
    { herb: 11, name: 'Yellow Flowers', rarity: 1 },
    { herb: 12, name: 'Root Tendrils', rarity: 1 },
    { herb: 13, name: 'Root Bulb', rarity: 1 },
    { herb: 14, name: 'Pine Branch', rarity: 1 },
    { herb: 15, name: 'Green Berries', rarity: 1 },
    { herb: 16, name: 'Red Berries', rarity: 1 },
    { herb: 17, name: 'Yellow Berries', rarity: 1 },
    { herb: 18, name: 'Clover', rarity: 1 },
    { herb: 19, name: 'Red Rose', rarity: 2 },
    { herb: 20, name: 'Yellow Rose', rarity: 2 },
    { herb: 21, name: 'Black Rose', rarity: 3 },
    { herb: 22, name: 'White Rose', rarity: 2 },
    { herb: 23, name: 'Red Poppy', rarity: 2 },
    { herb: 24, name: 'Black Poppy', rarity: 3 },
    { herb: 25, name: 'Golden Poppy', rarity: 3 },
    { herb: 27, name: 'Ginkgo Leaves', rarity: 2 },
    { herb: 28, name: 'Bamboo', rarity: 2 },
    { herb: 29, name: 'Palm', rarity: 2 },
    { herb: 30, name: 'Aloe', rarity: 2 },
    { herb: 31, name: 'Fig', rarity: 2 },
    { herb: 32, name: 'Cactus', rarity: 2 },
    { herb: 742, name: 'Chokeweed', rarity: 1 },
    { herb: 749, name: 'Hackle-Lo Leaf', rarity: 3 },
    { herb: 752, name: 'Kresh Fiber', rarity: 1 },
    { herb: 753, name: 'Luminous Russula', rarity: 1 },
    { herb: 765, name: 'Violet Coprinus', rarity: 1 },
    { herb: NIGHTSHADE, name: 'Nightshade', rarity: 3 },
    { herb: 786, name: 'Hist Sap', rarity: 5 },
  ],
});

/** The made-up climates of the one region past the Bay. */
const MOCK_PROVINCE_CLIMATES = Object.freeze({ [MORROWIND]: [MOUNTAIN, SWAMP, MOUNTAIN_WOODS, WOODLANDS] });

/** The made-up tables of version 2: Morrowind's Ebony grows in its woods too, at twice the chance, and a Mountain vein
 *  is Gold at its tier's whole weight. */
const VERSION_TWO = Object.freeze({
  ...MOCK_DEFAULTS,
  gems: { ...MOCK_GEMS, dungeon: 0.125 },
  common: { ...MOCK_COMMON, vein: { ...MOCK_COMMON.vein, [MOUNTAIN]: MOCK_COMMON.vein[MOUNTAIN].map((entry) => (entry.material === 'metal:gold' ? { ...entry, weight: 1 } : entry)) } },
  regions: MOCK_DEFAULTS.regions.map((home) =>
    home.region === MORROWIND ? { ...home, resources: home.resources.map((resource) => (resource.material === 'ore:ebony' ? { ...resource, chance: 0.05, climates: [MOUNTAIN, WOODLANDS] } : resource)) } : home,
  ),
});

/**
 * The data a Gathering route would answer, or null when this file has none for it.
 * @param {string} path @param {any} body @param {number} nowSeconds
 */
export function gatherTablesMockData(path, body, nowSeconds) {
  const nowMs = nowSeconds * 1000;
  const halfHourStart = Math.floor(nowMs / HALF_HOUR_MS) * HALF_HOUR_MS;
  if (path === '/v1/staff/gather-tables') {
    return {
      nowMs,
      saveFrom: halfHourStart + 2 * HALF_HOUR_MS,
      surveyorMost: 4,
      noteMost: 200,
      inForce: 2,
      latest: { v: 3, tables: MOCK_DEFAULTS },
      defaults: MOCK_DEFAULTS,
      mainChances: MOCK_MAIN_CHANCES,
      choices: MOCK_CHOICES,
      provinceClimates: MOCK_PROVINCE_CLIMATES,
      log: [
        { v: 3, from: halfHourStart + HALF_HOUR_MS, savedAt: nowSeconds - 120, savedBy: 'Mock Admin', note: 'Back to the code\'s own.' },
        { v: 2, from: halfHourStart - HALF_HOUR_MS, savedAt: nowSeconds - 3600, savedBy: 'Mock Admin', note: 'Ebony in the woods for the weekend event.' },
        { v: 1, from: halfHourStart - DAY_S * 1000, savedAt: nowSeconds - DAY_S - 600, savedBy: 'Sela', note: 'A first try.' },
      ],
    };
  }
  if (path === '/v1/staff/gather-tables/version') {
    const v = Number(body?.v);
    return { v, from: halfHourStart, tables: v === 2 ? VERSION_TWO : MOCK_DEFAULTS, accepted: true };
  }
  if (path === '/v1/staff/gather-tables/save') return { ok: true, v: 4, from: halfHourStart + 2 * HALF_HOUR_MS };
  return null;
}
