// Made-up answers for the Gathering tab, in the shapes the staff routes answer: a few regions, one past the Bay, a few
// materials and herbs, and three versions - one that came before, one in force, one that waits.

const HALF_HOUR_MS = 30 * 60_000;
const DAY_S = 24 * 3600;
const MOUNTAIN = 226;
const RAINFOREST = 227;
const SWAMP = 228;
const WOODLANDS = 231;
const MOUNTAIN_WOODS = 230;
const WAYREST = 23;
const ORSINIUM = 26;
const MORROWIND = 65;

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
        { kind: 'herb', herb: 24, chance: 1 / 6, climates: [SWAMP] },
      ],
    },
  ],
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
  herbs: [
    { herb: 22, name: 'White Rose' },
    { herb: 24, name: 'Black Poppy' },
    { herb: 25, name: 'Golden Poppy' },
  ],
});

/** The made-up common draws, by kind and then by climate: a few climates, each its shares. */
const MOCK_COMMON = Object.freeze({
  vein: {
    [MOUNTAIN]: [
      { material: 'metal:gold', tier: 4, share: 5 / 60, name: 'Gold' },
      { material: 'metal:silver', tier: 3, share: 15 / 60, name: 'Silver' },
      { material: 'metal:iron', tier: 1, share: 40 / 60, name: 'Iron' },
    ],
    [WOODLANDS]: [
      { material: 'metal:lodestone', tier: 2, share: 25 / 65, name: 'Lodestone' },
      { material: 'metal:iron', tier: 1, share: 40 / 195, name: 'Iron' },
      { material: 'metal:copper', tier: 1, share: 40 / 195, name: 'Copper' },
      { material: 'metal:tin', tier: 1, share: 40 / 195, name: 'Tin' },
    ],
    [SWAMP]: [
      { material: 'metal:mercury', tier: 2, share: 25 / 65, name: 'Mercury' },
      { material: 'metal:iron', tier: 1, share: 20 / 65, name: 'Iron' },
      { material: 'metal:sulphur', tier: 1, share: 20 / 65, name: 'Sulphur' },
    ],
  },
  tree: {
    [MOUNTAIN]: [{ material: 'log:pine', tier: 1, share: 1, name: 'Pine Log' }],
    [WOODLANDS]: [
      { material: 'log:cherry', tier: 3, share: 0.225, name: 'Cherry Log' },
      { material: 'log:oak', tier: 2, share: 0.375, name: 'Oak Log' },
      { material: 'log:pine', tier: 1, share: 0.4, name: 'Pine Log' },
    ],
    [SWAMP]: [{ material: 'log:oak', tier: 2, share: 1, name: 'Oak Log' }],
  },
  herb: {
    [MOUNTAIN]: [
      { herb: 13, tier: 2, share: 25 / 65, name: 'Root Bulb' },
      { herb: 14, tier: 1, share: 20 / 65, name: 'Pine Branch' },
      { herb: 8, tier: 1, share: 20 / 65, name: 'Twigs' },
    ],
    [SWAMP]: [
      { herb: 28, tier: 2, share: 25 / 65, name: 'Bamboo' },
      { herb: 12, tier: 1, share: 40 / 195, name: 'Root Tendrils' },
      { herb: 13, tier: 1, share: 40 / 195, name: 'Root Bulb' },
      { herb: 9, tier: 1, share: 40 / 195, name: 'Green Leaves' },
    ],
  },
});
/** The made-up climates of the one region past the Bay. */
const MOCK_PROVINCE_CLIMATES = Object.freeze({ [MORROWIND]: [MOUNTAIN, SWAMP, MOUNTAIN_WOODS, WOODLANDS] });

/** The made-up tables of version 2: Morrowind's Ebony grows in its woods too, at twice the chance. */
const VERSION_TWO = Object.freeze({
  ...MOCK_DEFAULTS,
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
      common: MOCK_COMMON,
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
