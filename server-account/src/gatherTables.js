// @ts-check
// The regional tables staff save (migration 0237, gather_tables): each version numbered, with when it comes in force
// (src/net/regionalVersions.js). A process keeps the versions it read for GATHER_TABLES_KEEP_S, well inside the time a
// read stays complete, so the service and every page draw a roll by the same version. The page asks for them at
// /v1/prof/tables (professions.js profTables), and the game server at GS_GATHER_TABLES_PATH (gsGatherTables).
import { regionalFromOf, regionalVersionsOf, tablesInForce, REGIONAL_KNOWN_MS } from '../../src/net/regionalVersions.js';
import { regionalTablesToSave } from '../../src/net/regionalNodes.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { openGsGatherTables } from '../../src/net/gsGatherTablesLaw.js';
import { gsGrantAudienceOf } from '../../src/net/gsGrantLaw.js';
import { grantKeyOf } from './gsGrants.js';
import { closedSpecialGems, gemSwitches } from './gemHarvest.js';

/** How long a process keeps the versions it read, in seconds: well inside REGIONAL_KNOWN_MS. */
export const GATHER_TABLES_KEEP_S = 60;
/** The longest note a saved version keeps. */
export const GATHER_NOTE_MOST = 200;
/** How many days back the versions read reach: a roll of yesterday's still stands on a page until its day turns. */
const DAYS_BACK = 1;
const DAY_S = 86_400;

/** The versions that may be in force since `?1` (epoch seconds): those in force from then on, and the last one before. */
const VERSIONS_SQL = `SELECT version, tables, from_s FROM gather_tables
  WHERE from_s >= ?1 OR version = (SELECT MAX(version) FROM gather_tables WHERE from_s < ?1)
  ORDER BY version`;

/**
 * One process's read of the versions: when it was read (epoch seconds) and what it found.
 * @typedef {{ at: number, versions: import('../../src/net/regionalVersions.js').RegionalVersion[] }} VersionsRead
 */
/** @type {WeakMap<object, VersionsRead>} each database's kept read, by its binding */
const kept = new WeakMap();
/** @type {WeakMap<object, Promise<VersionsRead>>} each database's read in flight */
const reading = new WeakMap();

/** A row's tables, parsed, or null where its text is no JSON. @param {unknown} text */
function parsedTables(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return null;
  }
}

/** The binding a context's versions are read from and kept by: the primary, so a save is read back at once. @param {any} ctx */
const storeOf = (ctx) => ctx.primary ?? ctx.db;

/**
 * The versions that may be in force for a roll since yesterday began: kept, else read once however many ask meanwhile.
 * A version the code no longer accepts is left out, and the one before it stands.
 * @param {{ db: any, primary?: any, nowS: number }} ctx @returns {Promise<VersionsRead>}
 */
async function versionsOf(ctx) {
  const store = storeOf(ctx);
  const held = kept.get(store);
  if (held && ctx.nowS >= held.at && ctx.nowS - held.at < GATHER_TABLES_KEEP_S) return held;
  const inFlight = reading.get(store);
  if (inFlight) return inFlight;
  const read = (async () => {
    const sinceS = (utcDay(ctx.nowS) - DAYS_BACK) * DAY_S;
    const { results = [] } = await store.prepare(VERSIONS_SQL).bind(sinceS).all();
    const versions = regionalVersionsOf(results.map((row) => ({ v: Number(row.version), from: Number(row.from_s) * 1000, tables: parsedTables(row.tables) })));
    if (versions.length < results.length) console.warn(`gather tables: ${results.length - versions.length} saved version(s) the code no longer accepts`);
    const fresh = { at: ctx.nowS, versions };
    kept.set(store, fresh);
    return fresh;
  })().finally(() => {
    if (reading.get(store) === read) reading.delete(store);
  });
  reading.set(store, read);
  return read;
}

/**
 * The tables a roll whose half hour began at `startMs` draws by (regionalVersions.js tablesInForce).
 * @param {{ db: any, primary?: any, nowS: number }} ctx @param {number} startMs
 */
export async function regionalTablesAt(ctx, startMs) {
  return tablesInForce((await versionsOf(ctx)).versions, startMs);
}

/**
 * The versions a page stands nodes by: those that may be in force since yesterday began, and `until`, the epoch
 * milliseconds before which no other version can come in force.
 * @param {{ db: any, primary?: any, nowS: number }} ctx
 */
export async function regionalVersionsAnswer(ctx) {
  const { at, versions } = await versionsOf(ctx);
  return { versions, until: at * 1000 + REGIONAL_KNOWN_MS };
}

/**
 * The game server's read (src/net/gsGatherTablesLaw.js), proven by its signature, never a session: the versions a page
 * reads, the enemies' share of gems and what each switch says (gemHarvest.js gemSwitches), or `{ error }` (gsGrants.js
 * GS_GRANT_STATUS). A part that only developers have is off here: a cast their pages price dearer is still within what
 * the server allows, and loot is everyone's.
 * @param {{ db: any, primary?: any, nowS: number, subtle: SubtleCrypto }} ctx @param {any} env @param {Uint8Array} bytes
 * @param {unknown} sig
 */
export async function gsGatherTables(ctx, env, bytes, sig) {
  const opened = await openGsGatherTables(bytes, sig, await grantKeyOf(env, ctx.subtle), {
    subtle: ctx.subtle,
    nowMs: ctx.nowS * 1000,
    audience: gsGrantAudienceOf(env),
  });
  if ('error' in opened) return opened;
  const [answer, switches] = await Promise.all([regionalVersionsAnswer(ctx), gemSwitches(ctx)]);
  return {
    ...answer,
    gems: {
      enemyShare: switches.enemyGems,
      spellCost: switches.spellCost === 'on',
      newAffixes: switches.newAffixes === 'on',
      toolAffixes: switches.toolAffixes === 'on',
      harderEnemies: switches.harderEnemies === 'on',
      imprintGems: switches.imprintGems === 'on',
      unknownGems: switches.unknownGems === 'on',
      closedGems: closedSpecialGems(switches, (state) => state === 'on'),
    },
  };
}

/**
 * Saves `raw` as the next version, in force from the first half hour that starts REGIONAL_LEAD_MS after now: a read
 * any process keeps holds it before then. Answers its number and start (epoch milliseconds), or null where
 * the tables are out of bounds: the staff page that saves says so in its own words.
 * @param {{ db: any, primary?: any, nowS: number }} ctx @param {unknown} raw
 * @param {string} by the staff account that saved it @param {string} [note] why
 * @returns {Promise<{ v: number, from: number } | null>}
 */
export async function regionalTablesSave(ctx, raw, by, note = '') {
  const tables = regionalTablesToSave(raw);
  if (!tables) return null;
  const from = regionalFromOf(ctx.nowS * 1000);
  const row = await storeOf(ctx)
    .prepare(
      `INSERT INTO gather_tables (version, tables, from_s, saved_at, saved_by, note)
      SELECT COALESCE(MAX(version), 0) + 1, ?1, ?2, ?3, ?4, ?5 FROM gather_tables RETURNING version`,
    )
    .bind(JSON.stringify(tables), from / 1000, ctx.nowS, by, String(note).slice(0, GATHER_NOTE_MOST))
    .first();
  return { v: Number(row.version), from };
}
