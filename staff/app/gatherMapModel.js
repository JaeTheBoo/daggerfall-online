// @ts-check
// The Gathering tab's world map as data: where the version in force's tables are, a region's rare ores, woods and
// herbs from those tables or from the edit, the climates its land stands on, and the common ones a node there draws
// where it draws none of the rare ones, as the map's tables list them beside it.
import { RESOURCE_KINDS, resourceKey, draftChance, chanceWords, climatesWords, climateWords, isMainSource, shareWords } from './gatherTablesModel.js';
import { BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { commonShares } from '../../src/net/commonDraws.js';

/** Highest tier first, as a node draws them, then by name. @param {{ tier: number | null, name: string }} first @param {{ tier: number | null, name: string }} second */
const drawOrder = (first, second) => (second.tier ?? 0) - (first.tier ?? 0) || first.name.localeCompare(second.name);

/**
 * Where the version in force's tables are: `{ tables }` where the read holds them (the code's own with no saved
 * version in force, else the newest when it is the one in force), or `{ version }`, the one to ask the version door for.
 * @param {{ inForce: number | null, latest: { v: number, tables: any } | null, defaults: any }} read
 */
export function inForceSource(read) {
  if (read.inForce === null) return { tables: read.defaults };
  if (read.latest?.v === read.inForce) return { tables: read.latest.tables };
  return { version: read.inForce };
}

/**
 * The words for the tables the map shows: the version in force by its number, or the code's own.
 * @param {number | null} inForce
 */
export const inForceWords = (inForce) => (inForce === null ? "In force: the code's own tables" : `In force: version ${inForce}`);

/** A region's resources in saved tables, none where it holds none. @param {any} tables @param {number} region */
export const savedResourcesIn = (tables, region) => tables.regions.find((/** @type {any} */ home) => home.region === region)?.resources ?? [];

/**
 * A region's resources as the edit holds them now, each with the chance its field holds (null where it is no percent)
 * and its own copy of its climates. @param {any} draft @param {number} region
 */
export const draftResourcesIn = (draft, region) =>
  (draft.regions.find((/** @type {any} */ home) => home.region === region)?.resources ?? []).map((/** @type {any} */ resource) => ({
    ...resource,
    chance: draftChance(resource),
    climates: [...resource.climates],
  }));

/**
 * A region's resources as the map's tables list them: one table a kind, in RESOURCE_KINDS' order, each row a resource's
 * name, its tier (a material's, else null), its spawn chance and climates in words, and whether it makes the region a
 * main source. Highest tier first, as a node draws them, then by name.
 * @param {Array<{ kind: string, material?: string, herb?: number, chance: number | null, climates: number[] }>} resources
 * @param {{ choices: Array<{ key: string, name: string, tier?: number }>, mainChances: Record<number, number> }} context
 *   every resource a region may hold (gatherTablesModel.js resourceChoices), and each tier's main-source chance
 */
export function regionTableRows(resources, { choices, mainChances }) {
  const rows = resources.map((resource) => {
    const choice = choices.find((option) => option.key === resourceKey(resource));
    const tier = choice?.tier ?? null;
    return {
      kind: resource.kind,
      name: choice?.name ?? resourceKey(resource),
      tier,
      chance: resource.chance === null ? 'Not a percent yet' : chanceWords(resource.chance),
      climates: climatesWords(resource.climates),
      mainSource: isMainSource({ kind: resource.kind, tier: tier ?? undefined }, resource.chance, mainChances),
    };
  });
  return RESOURCE_KINDS.map(({ kind, name }) => ({ kind, name, rows: rows.filter((row) => row.kind === kind).sort(drawOrder) }));
}

/**
 * The climates a region's land stands on: a Bay region's as the Bay's files read (bayLand.js bayRegionClimates), a
 * province's as the service's read lists them. Null where they are not known yet.
 * @param {number} region
 * @param {{ bayClimates: number[][] | null, provinceClimates: Record<string, number[]> | undefined }} known
 */
export function regionClimatesOf(region, { bayClimates, provinceClimates }) {
  if (region < 0) return null;
  if (region < BAY_REGION_COUNT) return bayClimates?.[region] ?? null;
  return provinceClimates?.[region] ?? null;
}

/**
 * A kind's common draws by climate, each with its share on read ground and its name, from common tables as a draw
 * reads them: saved ones, or the edit's (gatherTablesModel.js draftCommon).
 * @param {'vein' | 'tree' | 'herb'} kind
 * @param {Record<string, Record<string, Array<{ material?: string, herb?: number, tier: number, weight: number }>>> | undefined} common
 * @param {(draw: { material?: string, herb?: number }) => string} nameOf
 */
export function commonDrawsByClimate(kind, common, nameOf) {
  return Object.fromEntries(Object.entries(common?.[kind] ?? {}).map(([climate, entries]) => [climate, commonShares(kind, entries).map((draw) => ({ ...draw, name: nameOf(draw) }))]));
}

/**
 * A region's common draws of one kind, as the map's tables list them: each one its climates' common tables hold, with
 * its tier and its share on each of those climates in words, highest tier first, then by name. A herb's tier is its
 * climate's, so a herb at two tiers is two rows.
 * @param {Record<string, Array<{ material?: string, herb?: number, name: string, tier: number, share: number }>> | undefined} byClimate
 *   the kind's common draws by climate (commonDrawsByClimate)
 * @param {number[]} climates the region's
 * @returns {Array<{ name: string, tier: number, shares: string }>}
 */
export function commonTableRows(byClimate, climates) {
  /** @type {Map<string, { name: string, tier: number, shares: string[] }>} */
  const rows = new Map();
  for (const climate of climates) {
    for (const draw of byClimate?.[climate] ?? []) {
      const key = `${draw.material ?? `herb ${draw.herb}`} tier ${draw.tier}`;
      const row = rows.get(key) ?? { name: draw.name, tier: draw.tier, shares: [] };
      rows.set(key, { ...row, shares: [...row.shares, `${climateWords(climate)} ${shareWords(draw.share)}`] });
    }
  }
  return [...rows.values()].map((row) => ({ ...row, shares: row.shares.join(', ') })).sort(drawOrder);
}
