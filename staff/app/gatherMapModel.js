// @ts-check
// The Gathering tab's world map as data: where the version in force's tables are, and a region's rare ores, woods and
// herbs from those tables or from the edit, as the map's tables list them beside it.
import { RESOURCE_KINDS, resourceKey, draftChance, chanceWords, climatesWords, isMainSource } from './gatherTablesModel.js';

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
  /** @param {{ tier: number | null, name: string }} first @param {{ tier: number | null, name: string }} second */
  const drawOrder = (first, second) => (second.tier ?? 0) - (first.tier ?? 0) || first.name.localeCompare(second.name);
  return RESOURCE_KINDS.map(({ kind, name }) => ({ kind, name, rows: rows.filter((row) => row.kind === kind).sort(drawOrder) }));
}
