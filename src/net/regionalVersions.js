// @ts-check
// Which regional tables a roll draws by. Staff save tables as numbered versions (server-account/src/gatherTables.js).
// A version is in force from the first half hour that starts REGIONAL_LEAD_MS or more after its save, and a roll draws
// by the version in force when its half hour began, so a change reaches a pixel at its next roll. The lead lets every
// reader that keeps the versions a short while hold a new one before it is in force. With no version in force, the
// code's own tables stand (regionalNodes.js REGIONAL_DEFAULTS). Pure: both ends read it.
import { REGIONAL_DEFAULTS, regionalTablesOf } from './regionalNodes.js';
import { SPAWN_HALF_HOUR_MS } from './realm/spawnLaw.js';

/** How long a saved version waits at least before it is in force: room for every reader to hold it first. */
export const REGIONAL_LEAD_MS = 5 * 60_000;
/** How long a read of the versions stays complete: no version saved after the read can be in force sooner. Half the
 *  lead, so a save whose write lands while a read runs is still past it. */
export const REGIONAL_KNOWN_MS = REGIONAL_LEAD_MS / 2;
const DAY_MS = 86_400_000;

/**
 * One saved version: its number, when it comes in force (epoch milliseconds, the start of a half hour), its tables.
 * @typedef {{ v: number, from: number, tables: import('./regionalNodes.js').RegionalTables }} RegionalVersion
 */

/** When a version saved at `savedMs` comes in force: the first half hour that starts REGIONAL_LEAD_MS after it.
 *  @param {number} savedMs */
export const regionalFromOf = (savedMs) => Math.ceil((savedMs + REGIONAL_LEAD_MS) / SPAWN_HALF_HOUR_MS) * SPAWN_HALF_HOUR_MS;

/** When a roll's half hour began: UTC day `day`'s half hour `w`, or the day's start for a node of the day's.
 *  @param {number} day @param {number} [w] */
export const rollStartMs = (day, w = 0) => day * DAY_MS + w * SPAWN_HALF_HOUR_MS;

/**
 * The newest of `versions` in force by `atMs`, or null where none is and the code's own tables stand.
 * @param {readonly RegionalVersion[]} versions @param {number} atMs @returns {RegionalVersion | null}
 */
export function versionInForce(versions, atMs) {
  /** @type {RegionalVersion | null} */
  let newest = null;
  for (const version of versions) if (version.from <= atMs && (!newest || version.v > newest.v)) newest = version;
  return newest;
}

/**
 * The tables a roll whose half hour began at `startMs` draws by: the newest version in force by then, else the code's.
 * @param {readonly RegionalVersion[]} versions @param {number} startMs
 */
export const tablesInForce = (versions, startMs) => versionInForce(versions, startMs)?.tables ?? REGIONAL_DEFAULTS;

/**
 * `raw`'s versions, each checked: one whose number, start or tables are malformed is dropped.
 * @param {unknown} raw @returns {RegionalVersion[]}
 */
export function regionalVersionsOf(raw) {
  if (!Array.isArray(raw)) return [];
  /** @type {RegionalVersion[]} */
  const versions = [];
  for (const entry of raw) {
    const tables = regionalTablesOf(entry?.tables);
    if (tables && Number.isSafeInteger(entry.v) && entry.v >= 1 && Number.isSafeInteger(entry.from)) versions.push({ v: entry.v, from: entry.from, tables });
  }
  return versions;
}
