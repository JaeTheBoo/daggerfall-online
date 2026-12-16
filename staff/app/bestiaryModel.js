// @ts-check
// The Bestiary tab's numbers: what an enemy's body leaves in a place, at a Luck, level and Renown, and how strong the
// enemy stands there with its modifiers. Pure - no page, no request - so the tests hold it, and the build's merge
// (tools/bestiary/mergeBestiary.mjs) reads its groups. Every number and rule comes from the build's data
// (tools/bestiary/buildBestiary.mjs), which reads them from the game's own code.

/** The groups the bestiary shows, in order: the game's loot families (lootRarity.js FOE_FAMILIES), then the golems and
 *  Dwarven machines Enemy Expansion adds, which have none. */
export const BESTIARY_GROUPS = Object.freeze([
  { key: 'beast', name: 'Beasts', about: 'Animals, werecreatures, nymphs and water monsters' },
  { key: 'undead', name: 'Undead', about: 'Skeletons, ghouls, ghosts, vampires and liches' },
  { key: 'daedra', name: 'Daedra', about: 'Daedra, atronachs, imps and gargoyles' },
  { key: 'dragon', name: 'Dragons', about: 'Dragonlings' },
  { key: 'brute', name: 'Brutes', about: 'Orcs, goblins, giants, ogres and trolls' },
  { key: 'construct', name: 'Constructs', about: 'Golems and Dwarven machines' },
  { key: 'caster', name: 'Casters', about: 'Spellcasting classes' },
  { key: 'rogue', name: 'Rogues', about: 'Stealthy classes' },
  { key: 'warrior', name: 'Warriors', about: 'Fighting classes and the watch' },
]);
/** @type {Readonly<Record<string, string>>} */
export const GROUP_NAMES = Object.freeze(Object.fromEntries(BESTIARY_GROUPS.map((group) => [group.key, group.name])));
/** Enemy Expansion's foes, which name no loot family, by the group they stand with (dexIds.js names them). */
const EXPANSION_GROUPS = Object.freeze({
  256: 'brute', 257: 'daedra', 258: 'beast', 259: 'beast', 260: 'beast', 261: 'beast', 262: 'beast', 263: 'beast', 264: 'daedra',
  265: 'daedra', 266: 'undead', 267: 'beast', 268: 'beast', 269: 'brute', 270: 'construct', 271: 'beast', 272: 'brute', 273: 'undead',
  274: 'undead', 275: 'undead', 276: 'daedra', 277: 'undead', 278: 'beast', 279: 'beast', 280: 'beast', 281: 'beast', 282: 'brute',
  283: 'beast', 284: 'construct', 285: 'daedra', 286: 'construct', 287: 'undead', 288: 'daedra', 289: 'construct', 290: 'construct',
  384: 'caster', 385: 'warrior', 386: 'warrior', 387: 'rogue', 388: 'caster', 389: 'rogue', 390: 'warrior', 391: 'warrior', 392: 'rogue',
  393: 'warrior', 394: 'rogue', 395: 'rogue', 396: 'caster', 397: 'caster', 398: 'warrior',
});
/** The group an enemy stands in: its loot family, or its Enemy Expansion group. @param {number} id @param {string | null} family */
export const groupOfEnemy = (id, family) => family ?? EXPANSION_GROUPS[/** @type {keyof typeof EXPANSION_GROUPS} */ (id)] ?? 'beast';

/** A piece count under this measures a monster's metals too thinly: its place's pooled roll stands in. */
export const MEASURED_PIECES_LEAST = 150;
/** The metals counted as Mithril or better. */
export const HIGH_METALS = Object.freeze(['Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);
export const WEAPON_METALS = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);
export const ARMOUR_MATERIALS = Object.freeze(['Leather', 'Chain', ...WEAPON_METALS]);
const ABOVE_LEGENDARY = Object.freeze(['aetheric', 'artifact', 'gilded']);

/** A share as the page writes it: whole above 10, a tenth below, and a mark for none and for under a tenth. */
export function formatPercent(value) {
  if (value == null || !Number.isFinite(value)) return '–';
  if (value === 0) return '0%';
  if (value < 0.1) return '<0.1%';
  if (value < 10) return `${value.toFixed(1).replace(/\.0$/, '')}%`;
  return `${Math.round(value)}%`;
}
/** A count as the page writes it. */
export function formatNumber(value) {
  if (value == null || !Number.isFinite(value)) return '–';
  if (value >= 100) return Math.round(value).toLocaleString('en');
  if (value >= 10) return String(Math.round(value));
  return String(Math.round(value * 10) / 10);
}
export const formatTimes = (value) => `x${Math.round(value * 100) / 100}`;

/** How hard an enemy of a level is, in five steps; a foe whose level follows the player's has none of its own. */
export function difficultyOf(level) {
  if (level == null || level === 0) return { pips: 0, words: 'Scales with you' };
  const pips = level >= 20 ? 5 : level >= 15 ? 4 : level >= 10 ? 3 : level >= 5 ? 2 : 1;
  return { pips, words: ['Low', 'Moderate', 'High', 'Severe', 'Deadly'][pips - 1] };
}

/** The closest series that never falls (pool adjacent violators): Luck, level and Renown never lower a chance, so a
 *  dip between measured steps is the dice's. @param {number[]} values */
export function risingFit(values) {
  /** @type {{ sum: number, count: number }[]} */
  const blocks = [];
  for (const value of values) {
    blocks.push({ sum: value, count: 1 });
    while (blocks.length > 1) {
      const last = blocks[blocks.length - 1], before = blocks[blocks.length - 2];
      if (before.sum / before.count <= last.sum / last.count) break;
      blocks.pop();
      before.sum += last.sum;
      before.count += last.count;
    }
  }
  return blocks.flatMap((block) => Array(block.count).fill(block.sum / block.count));
}
const averageOf = (values) => values.reduce((sum, value) => sum + value, 0) / values.length;
const clampShare = (value) => Math.max(0, Math.min(1, value));

/** The shares of pieces at least Magic, at least Rare, and Legendary or above, from the tiers' shares. */
export function piecesAtLeast(tiers) {
  const legendary = (tiers?.legendary ?? 0) + ABOVE_LEGENDARY.reduce((sum, tier) => sum + (tiers?.[tier] ?? 0), 0);
  const rare = legendary + (tiers?.rare ?? 0);
  return { magic: rare + (tiers?.magic ?? 0), rare, legendary };
}
/** The tiers' shares back from the shares at least each. */
const tiersFrom = (magic, rare, legendary) => ({
  Common: Math.max(0, 100 - magic), Magic: Math.max(0, magic - rare), Rare: Math.max(0, rare - legendary), Legendary: Math.max(0, legendary),
});
export const mithrilOrBetter = (weaponMetals) => HIGH_METALS.reduce((sum, metal) => sum + (weaponMetals?.[metal] ?? 0), 0);

/**
 * An enemy's rates in a place, as the page shows them: an online dungeon's quality is the outdoors' (the build leaves
 * it out), an Elite Dungeon's metals are an online dungeon's at level 15, and a place where the enemy left too few
 * pieces shows the place's pooled metals.
 */
export function placeRates(data, monster, placeId) {
  const place = data.places.find((entry) => entry.id === placeId) ?? data.places[0];
  const rates = monster.places[place.id];
  const quality = place.kind === 'server' ? monster.places.outdoors : rates;
  const materialPlace = place.kind === 'elite' ? 'server15' : place.id;
  const materials = monster.places[materialPlace];
  const pooled = data.pooled[materialPlace];
  const ownWeapons = materials.weaponPieces >= MEASURED_PIECES_LEAST;
  const ownArmour = materials.armourPieces >= MEASURED_PIECES_LEAST;
  return {
    ...rates, magicOrBetter: quality.magicOrBetter, rareOrBetter: quality.rareOrBetter, legendary: quality.legendary, tiers: quality.tiers,
    weaponMetals: ownWeapons ? materials.weaponMetals : pooled.weaponMetals, armourMaterials: ownArmour ? materials.armourMaterials : pooled.armourMaterials,
    ownWeapons, ownArmour,
  };
}

// ── the lookup: one enemy at a Luck, level and Renown ──
/** A Renown's stage index in the rules' stages, Faint 0 to Ascendant 4. */
export function renownStageOf(rules, renown) {
  let index = 0;
  rules.renownStages.forEach((stage, at) => {
    if (renown >= stage.from) index = at;
  });
  return index;
}
/** A Daedra's or orc's own metal drop chance at a Luck: the drop's roll reads Luck in tens. */
export const metalDropChance = (rules, id, luck) => rules.metalDrops[id]?.chanceByLuck[Math.min(10, Math.max(0, Math.floor(luck / 10)))] ?? 0;
/** A metal drop's metals at a player level: the top metal level/full of the time (always from full), else the level's
 *  middle metal (unleveledLoot.js rampedMetal). */
export function metalDropMetals(rules, metal, level) {
  const { full, middleByLevel } = rules.metalRamp;
  if (level >= full) return { [metal]: 100 };
  const middle = middleByLevel[Math.max(1, level)];
  const top = (100 * level) / full;
  return middle === metal ? { [metal]: 100 } : { [metal]: top, [middle]: 100 - top };
}

/** The level-grid columns around a level, and how far between; never blended across the level a class foe turns boss. */
function levelBlend(data, monster, level) {
  const levels = data.levelGrid.levels;
  let upper = levels.findIndex((measured) => measured >= level);
  if (upper === -1) upper = levels.length - 1;
  const lower = levels[upper] === level || upper === 0 ? upper : upper - 1;
  let share = lower === upper ? 0 : (level - levels[lower]) / (levels[upper] - levels[lower]);
  const bossFrom = data.rules.bossLevel - (monster.levelAbovePlayer?.[0] ?? 0);
  if (levels[lower] < bossFrom && levels[upper] >= bossFrom && level < bossFrom) share = 0;
  return { lower, upper, share };
}

const prepared = new WeakMap();
/** The series a lookup blends, made once an enemy: each fitted so it never falls as Luck (and level) rise. */
function preparedOf(data, monster) {
  if (prepared.has(monster)) return prepared.get(monster);
  const points = data.rules.luckSteps.map((step) => monster.luck[step]);
  const series = (read) => points.map(read);
  const ownDrop = !!data.rules.metalDrops[monster.id];
  const pieceShares = points.map((rates) => piecesAtLeast(rates.tiers));
  // only an enemy with its own metal drop leaves more gear at a higher Luck; the rest are averaged over every step
  const presence = ownDrop
    ? { anyGear: risingFit(series((rates) => rates.anyGear)), weapon: risingFit(series((rates) => rates.weapon)), armour: risingFit(series((rates) => rates.armour)),
        piecesPerBody: risingFit(series((rates) => rates.piecesPerBody)), jewellery: averageOf(series((rates) => rates.jewellery)), clothing: averageOf(series((rates) => rates.clothing)) }
    : null;
  const flatPresence = ownDrop ? null : {
    anyGear: averageOf(series((rates) => rates.anyGear)), weapon: averageOf(series((rates) => rates.weapon)), armour: averageOf(series((rates) => rates.armour)),
    jewellery: averageOf(series((rates) => rates.jewellery)), clothing: averageOf(series((rates) => rates.clothing)), piecesPerBody: averageOf(series((rates) => rates.piecesPerBody)),
  };
  // a metal drop adds mostly Common pieces as Luck rises, so its enemy's per-piece split may fall: kept as measured
  const perPiece = ownDrop ? (values) => values : risingFit;
  const result = {
    presence, flatPresence,
    magicOrBetter: risingFit(series((rates) => rates.magicOrBetter)), rareOrBetter: risingFit(series((rates) => rates.rareOrBetter)),
    legendary: risingFit(series((rates) => rates.legendary)),
    magicPieces: perPiece(pieceShares.map((shares) => shares.magic)), rarePieces: perPiece(pieceShares.map((shares) => shares.rare)),
    legendaryPieces: perPiece(pieceShares.map((shares) => shares.legendary)),
    classRows: classRowsOf(data, monster),
  };
  prepared.set(monster, result);
  return result;
}
/** A class foe's level grid as rows: presence averaged over Luck, quality fitted rising in Luck, then in level. */
function classRowsOf(data, monster) {
  const grid = data.levelGrid.enemies[monster.id];
  if (!grid) return null;
  const at = (field) => data.levelGrid.fields.indexOf(field);
  const rows = grid.map((cells) => {
    const column = (field) => cells.map((cell) => cell[at(field)]);
    return {
      anyGear: averageOf(column('anyGear')), weapon: averageOf(column('weapon')), armour: averageOf(column('armour')),
      jewellery: averageOf(column('jewellery')), clothing: averageOf(column('clothing')), piecesPerBody: averageOf(column('piecesPerBody')),
      magicOrBetter: risingFit(column('magicOrBetter')), rareOrBetter: risingFit(column('rareOrBetter')), legendary: risingFit(column('legendary')),
      magicPieces: risingFit(column('magicPieces')), rarePieces: risingFit(column('rarePieces')), legendaryPieces: risingFit(column('legendaryPieces')),
    };
  });
  for (const field of ['magicOrBetter', 'rareOrBetter', 'legendary']) {
    for (let step = 0; step < data.levelGrid.lucks.length; step++) {
      const fitted = risingFit(rows.map((row) => row[field][step]));
      rows.forEach((row, index) => {
        row[field][step] = fitted[index];
      });
    }
  }
  return rows;
}

/** An enemy's Renown cells at a level: its own, or a class foe's blended between its grid levels. */
function renownCellsAt(data, monster, level) {
  const byLevel = data.renown.classByLevel[monster.id];
  if (!byLevel) return data.renown.everyEnemy[monster.id] ?? null;
  const { lower, upper, share } = levelBlend(data, monster, level);
  return byLevel.map((levels) => levels[lower].map((value, index) => value + (levels[upper][index] - value) * share));
}
/** Each share at a Renown stage over its share offline, measured at Luck 50 and fitted rising across the stages; a share
 *  too small to measure borrows the ratio of the nearest broader one. */
function renownRatios(data, monster, stageIndex, level) {
  const cells = renownCellsAt(data, monster, level);
  if (!cells) return () => 1;
  const offline = data.rules.offlineStageIndex;
  const fallback = { anyGear: null, weapon: 'anyGear', armour: 'anyGear', jewellery: 'anyGear', clothing: 'anyGear', piecesPerBody: 'anyGear',
    magicOrBetter: 'anyGear', rareOrBetter: 'magicOrBetter', legendary: 'rareOrBetter', magicPieces: null, rarePieces: 'magicPieces', legendaryPieces: 'rarePieces' };
  const least = { rareOrBetter: 0.3, legendary: 0.3, rarePieces: 0.3, legendaryPieces: 0.3 };
  /** @type {Record<string, number>} */
  const ratios = {};
  const ratioOf = (field) => {
    if (field == null) return 1;
    if (ratios[field] != null) return ratios[field];
    const fitted = risingFit(cells.map((cell) => cell[data.renown.fields.indexOf(field)]));
    ratios[field] = fitted[offline] >= (least[field] ?? 0.5) ? fitted[stageIndex] / fitted[offline] : ratioOf(fallback[field]);
    return ratios[field];
  };
  return ratioOf;
}

/**
 * One enemy's loot at a Luck and player level, online at a Renown or offline, outdoors and in towns: the shares of
 * bodies with each kind of gear and each best tier, the pieces' tiers, and the metals.
 * @param {any} data @param {any} monster @param {{ luck: number, level: number, online: boolean, renown: number }} where
 */
export function lootAt(data, monster, { luck, level, online, renown }) {
  const series = preparedOf(data, monster);
  const steps = data.rules.luckSteps;
  const position = Math.max(0, Math.min(100, luck)) / 10;
  const lower = Math.floor(position), upper = Math.min(steps.length - 1, lower + 1), between = position - lower;
  const blend = (values) => values[lower] + (values[upper] - values[lower]) * between;
  const presence = series.flatPresence ?? {
    anyGear: series.presence.anyGear[lower], weapon: series.presence.weapon[lower], armour: series.presence.armour[lower],
    piecesPerBody: series.presence.piecesPerBody[lower], jewellery: series.presence.jewellery, clothing: series.presence.clothing,
  };
  let result = {
    ...presence, magicOrBetter: blend(series.magicOrBetter), rareOrBetter: blend(series.rareOrBetter), legendary: blend(series.legendary),
    tiers: tiersFrom(blend(series.magicPieces), blend(series.rarePieces), blend(series.legendaryPieces)),
  };
  const clampedLevel = Math.max(1, Math.min(45, level));
  if (series.classRows) {
    const { lower: below, upper: above, share } = levelBlend(data, monster, clampedLevel);
    const lowRow = series.classRows[below], highRow = series.classRows[above];
    const across = (low, high) => low + (high - low) * share;
    const atLuck = (row, field) => row[field][lower] + (row[field][upper] - row[field][lower]) * between;
    for (const field of ['anyGear', 'weapon', 'armour', 'jewellery', 'clothing', 'piecesPerBody']) result[field] = across(lowRow[field], highRow[field]);
    for (const field of ['magicOrBetter', 'rareOrBetter', 'legendary']) result[field] = across(atLuck(lowRow, field), atLuck(highRow, field));
    result.tiers = tiersFrom(across(atLuck(lowRow, 'magicPieces'), atLuck(highRow, 'magicPieces')),
      across(atLuck(lowRow, 'rarePieces'), atLuck(highRow, 'rarePieces')), across(atLuck(lowRow, 'legendaryPieces'), atLuck(highRow, 'legendaryPieces')));
  }
  const measured = monster.luck[steps[lower]];
  const pooled = data.pooledByLuck[steps[lower]];
  const ownWeapons = measured.weaponPieces >= MEASURED_PIECES_LEAST, ownArmour = measured.armourPieces >= MEASURED_PIECES_LEAST;
  let weaponMetals = ownWeapons ? measured.weaponMetals : pooled.weaponMetals;
  let armourMaterials = ownArmour ? measured.armourMaterials : pooled.armourMaterials;
  const drop = data.rules.metalDrops[monster.id];
  if (drop) {
    // the lanes ran at level 15: that level's drop metal is swapped for the chosen level's
    weaponMetals = swapDropMetals(data, weaponMetals, pooled.weaponMetals, drop.metal, clampedLevel);
    armourMaterials = swapDropMetals(data, armourMaterials, pooled.armourMaterials, drop.metal, clampedLevel);
  }
  result = { ...result, weaponMetals, armourMaterials, ownWeapons, ownArmour };
  const stage = online ? renownStageOf(data.rules, renown) : data.rules.offlineStageIndex;
  return stage === data.rules.offlineStageIndex ? result : renownAdjusted(data, monster, result, stage, clampedLevel);
}
function swapDropMetals(data, materials, pooled, metal, level) {
  const measuredAt = metalDropMetals(data.rules, metal, 15);
  const names = Object.keys(measuredAt);
  const share = names.reduce((sum, name) => sum + (materials[name] ?? 0), 0);
  const ordinary = names.reduce((sum, name) => sum + (pooled[name] ?? 0), 0);
  const dropShare = clampShare((share - ordinary) / (100 - ordinary));
  const now = metalDropMetals(data.rules, metal, level);
  const swapped = { ...materials };
  for (const name of new Set([...names, ...Object.keys(now)])) {
    swapped[name] = Math.max(0, (swapped[name] ?? 0) + dropShare * ((now[name] ?? 0) - (measuredAt[name] ?? 0)));
  }
  return swapped;
}
function renownAdjusted(data, monster, rates, stage, level) {
  const ratioOf = renownRatios(data, monster, stage, level);
  const adjusted = { ...rates };
  for (const field of ['anyGear', 'weapon', 'armour', 'jewellery', 'clothing']) adjusted[field] = Math.min(100, rates[field] * ratioOf(field));
  adjusted.piecesPerBody = rates.piecesPerBody * ratioOf('piecesPerBody');
  adjusted.magicOrBetter = Math.min(100, rates.magicOrBetter * ratioOf('magicOrBetter'));
  adjusted.rareOrBetter = Math.min(adjusted.magicOrBetter, rates.rareOrBetter * ratioOf('rareOrBetter'));
  adjusted.legendary = Math.min(adjusted.rareOrBetter, rates.legendary * ratioOf('legendary'));
  const tiers = rates.tiers;
  const legendary = tiers.Legendary, rare = tiers.Rare + legendary, magic = tiers.Magic + rare;
  const magicNow = Math.min(100, magic * ratioOf('magicPieces')), rareNow = Math.min(magicNow, rare * ratioOf('rarePieces'));
  adjusted.tiers = tiersFrom(magicNow, rareNow, Math.min(rareNow, legendary * ratioOf('legendaryPieces')));
  return adjusted;
}

/** The levels the quality table spans, as the Stats view's level table does, and the chosen level. */
export const qualityLevels = (level) => [...new Set([1, 5, 10, 15, 20, 25, 30, 35, 40, 45, level])].sort((a, b) => a - b);
/** The Lucks the quality table spans, and the chosen Luck. */
export const qualityLucks = (luck) => [...new Set([0, 20, 40, 50, 60, 80, 100, luck])].sort((a, b) => a - b);

/**
 * An enemy's quality as the level and the Luck move, each with the other held where it is chosen: for each, the
 * shares of bodies whose best piece is at least Magic, at least Rare, and Legendary, as lootAt reads them.
 * @param {any} data @param {any} monster @param {{ luck: number, level: number, online: boolean, renown: number }} choice
 */
export function qualityAcross(data, monster, choice) {
  const quality = (rates) => ({ magicOrBetter: rates.magicOrBetter, rareOrBetter: rates.rareOrBetter, legendary: rates.legendary });
  return {
    byLevel: qualityLevels(choice.level).map((level) => ({ level, ...quality(lootAt(data, monster, { ...choice, level })) })),
    byLuck: qualityLucks(choice.luck).map((luck) => ({ luck, ...quality(lootAt(data, monster, { ...choice, luck })) })),
  };
}

/** An enemy's metals in an online dungeon at a room level: the game server's roll, blended between measured levels. */
export function serverMetalsAt(data, monster, level) {
  const servers = data.places.filter((place) => place.kind === 'server').map((place) => ({ id: place.id, level: Number(place.id.replace('server', '')) }));
  let upper = servers.findIndex((server) => server.level >= level);
  if (upper === -1) upper = servers.length - 1;
  const lower = servers[upper].level === level || upper === 0 ? upper : upper - 1;
  const share = lower === upper ? 0 : (level - servers[lower].level) / (servers[upper].level - servers[lower].level);
  const low = placeRates(data, monster, servers[lower].id), high = placeRates(data, monster, servers[upper].id);
  const mix = (first, second) => {
    /** @type {Record<string, number>} */
    const mixed = {};
    for (const name of new Set([...Object.keys(first), ...Object.keys(second)])) mixed[name] = (first[name] ?? 0) + ((second[name] ?? 0) - (first[name] ?? 0)) * share;
    return mixed;
  };
  return { weaponMetals: mix(low.weaponMetals, high.weaponMetals), armourMaterials: mix(low.armourMaterials, high.armourMaterials), ownWeapons: low.ownWeapons && high.ownWeapons };
}

// ── the Stats tab: one enemy's strength ──
/** Where a foe can stand: a town (no threat grows), the wilderness by day or night, the wild zone, and every dungeon
 *  kind by its threat tier. */
export function statPlaces(data) {
  const threat = data.rules.placeThreat;
  return [
    { id: 'town', name: 'Town or building', tier: null, dungeon: false },
    { id: 'day', name: 'Wilderness by day', tier: threat.wildernessDay, dungeon: false },
    { id: 'night', name: 'Wilderness at night', tier: threat.wildernessNight, dungeon: false },
    { id: 'wild', name: 'Wild zone', tier: threat.wildernessDay, dungeon: false },
    ...[...data.rules.dungeons].sort((a, b) => a.pileTier - b.pileTier || a.name.localeCompare(b.name))
      .map((dungeon) => ({ id: `dungeon${dungeon.type}`, name: dungeon.name, tier: dungeon.pileTier, dungeon: true })),
  ];
}

/**
 * How strong a foe stands at a player level, in a place, with its modifiers: its multipliers on health and damage,
 * its health, attacks, armour, skill and speed, and its spells.
 * @param {any} data @param {any} row a stats row
 * @param {{ level: number, online: boolean, renown: number, place: string, ring: number, eliteDungeon: boolean, elite: boolean, champion: string }} choice
 */
export function statsAt(data, row, choice) {
  const rules = data.rules;
  const place = statPlaces(data).find((entry) => entry.id === choice.place) ?? statPlaces(data)[1];
  const [above, aboveMost] = row.levelAbovePlayer ?? [0, 0];
  const lowLevel = row.isClass ? choice.level + above : row.level;
  const highLevel = row.isClass ? choice.level + aboveMost : row.level;
  const eliteDungeon = choice.eliteDungeon && place.dungeon;
  const elite = choice.elite && row.canBeElite && lowLevel >= rules.elite.minimumLevel;
  const trait = rules.champion.traits.find((entry) => entry.id === choice.champion) ?? null;
  const champion = !elite && trait && row.canBeChampion && lowLevel >= rules.champion.minimumLevel ? trait : null;
  /** @type {{ label: string, health: number, damage: number }[]} */
  const multipliers = [];
  if (elite) {
    multipliers.push(eliteDungeon
      ? { label: 'Elite foe in an Elite Dungeon', health: rules.elite.eliteDungeonHealth, damage: rules.elite.eliteDungeonDamage }
      : { label: 'Elite foe', health: rules.elite.health, damage: rules.elite.damage });
  } else if (eliteDungeon) {
    multipliers.push({ label: 'Elite Dungeon', health: rules.eliteDungeon.health, damage: rules.eliteDungeon.damage });
  }
  if (champion) {
    multipliers.push({ label: 'Champion', health: rules.champion.health, damage: rules.champion.damage });
    if (champion.health !== 1 || champion.damage !== 1) multipliers.push({ label: champion.name, health: champion.health, damage: champion.damage });
  }
  if (place.id === 'wild') {
    const ring = rules.wild.rings[choice.ring - 1] ?? rules.wild.rings[rules.wild.rings.length - 1];
    multipliers.push({ label: `Wild zone, ${['outer ring', 'second ring', 'third ring', 'heart'][choice.ring - 1] ?? 'heart'}`, health: rules.wild.health * ring, damage: rules.wild.damage * ring });
  }
  let skillGain = 0;
  if (place.id !== 'town') {
    // the place's threat, by the foe's share of it (skillSoftcap.js progressionScaling), and the hero's (heroThreat.js)
    const threat = rules.placeThreat;
    const foeShare = row.isClass ? 1 : clampShare(((row.level ?? 0) - threat.foeShareFloor) / threat.foeShareSpan);
    const veteran = foeShare * clampShare((place.tier - threat.from) / (threat.full - threat.from));
    if (veteran > 0) {
      multipliers.push({ label: `Place threat: ${place.name}`, health: 1 + threat.health * veteran, damage: 1 + threat.damage * veteran });
      skillGain = threat.skill * veteran;
    }
    const hero = rules.heroThreat;
    const levelSteps = Math.max(0, Math.min(hero.level.to, Math.trunc(choice.level)) - hero.level.from);
    const renownSteps = choice.online ? Math.max(0, Math.min(hero.renown.to, Math.trunc(choice.renown)) - hero.renown.from) : 0;
    if (levelSteps || renownSteps) {
      multipliers.push({
        label: `Hero threat: level ${choice.level}${choice.online ? `, Renown ${choice.renown}` : ''}`,
        health: hero.level.health ** levelSteps * hero.renown.health ** renownSteps,
        damage: hero.level.damage ** levelSteps * hero.renown.damage ** renownSteps,
      });
    }
  }
  const healthTimes = multipliers.reduce((product, entry) => product * entry.health, 1);
  const damageTimes = multipliers.reduce((product, entry) => product * entry.damage, 1);
  let health;
  if (row.isClass) {
    const lowSpan = row.healthByLevel[Math.min(row.healthByLevel.length - 1, lowLevel)];
    const highSpan = row.healthByLevel[Math.min(row.healthByLevel.length - 1, highLevel)];
    health = { least: lowSpan[0] * healthTimes, most: highSpan[1] * healthTimes, average: ((lowSpan[0] + lowSpan[1] + highSpan[0] + highSpan[1]) / 4) * healthTimes };
  } else {
    health = { least: row.health[0] * healthTimes, most: row.health[1] * healthTimes, average: ((row.health[0] + row.health[1]) / 2) * healthTimes };
  }
  let attacks = [], weapon = null, armour;
  if (row.isClass) {
    const kit = row.kit ? [...row.kit].reverse().find((entry) => entry.level <= choice.level) ?? row.kit[0] : null;
    if (kit?.damage) {
      weapon = { least: Math.max(1, kit.damage[0] + row.strengthBonus) * damageTimes, most: Math.max(1, kit.damage[1] + row.strengthBonus) * damageTimes, weapons: kit.weapons };
    }
    armour = kit ? kit.armour : 100;
  } else {
    attacks = (row.attacks ?? []).map(([least, most, chance]) => ({ least: least * damageTimes, most: most * damageTimes, chance }));
    armour = (row.armourValue ?? 0) * 5;
  }
  const averageHit = weapon ? (weapon.least + weapon.most) / 2 : attacks[0] ? (attacks[0].least + attacks[0].most) / 2 : null;
  const baseSpeed = row.attributes?.speed ?? 50;
  // a Swift champion's Speed is capped at 100 (champions.js applyChampion)
  const speed = champion?.speed ? Math.min(100, baseSpeed + champion.speed) : baseSpeed;
  const spells = row.isClass ? ([...(row.spellsByLevel ?? [])].reverse().find(([level]) => level <= Math.max(1, lowLevel))?.[1] ?? []) : row.spells ?? [];
  const skill = rules.skillByLevel[Math.min(rules.skillByLevel.length - 1, lowLevel)] + skillGain;
  return {
    place, lowLevel, highLevel, elite, champion, eliteDungeon, multipliers, healthTimes, damageTimes, health, attacks, weapon, armour, averageHit,
    skill: Math.round(skill), skillGain, speed, spells, magicka: spells.length ? rules.magickaByLevel[Math.min(rules.magickaByLevel.length - 1, lowLevel)] : null,
  };
}
