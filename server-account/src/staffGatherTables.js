// @ts-check
// The staff page's Gathering tab: the regional tables' versions (gatherTables.js) read and saved. A read answers the
// change log, the version in force now, the newest saved tables to start an edit from, the code's own, the materials
// and herbs a region may hold, each tier's chance at a main source, each climate's common draws and each province's
// climates, for the world map's tables. A save is a new version, with its note, in force
// from the first half hour five minutes after it. Behind the `gather-tables` grant (staffAccess.js), an Admin's alone
// until a position names it.
import { regionalTablesSave, regionalVersionsAnswer, GATHER_NOTE_MOST } from './gatherTables.js';
import { displayName } from './accounts.js';
import { REGIONAL_DEFAULTS, REGIONAL_TIER_CHANCE, SURVEYOR_MULT_MOST, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { regionalFromOf, versionInForce } from '../../src/net/regionalVersions.js';
import { MINED_KEYS, minedMaterial, PLANT_GROUP_TEMPLATES } from '../../src/net/professionLaw.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { veinShares, woodShares, herbShares, COMMON_CLIMATES } from '../../src/net/commonDraws.js';
import { BIOMES } from '../../src/world/tamriel/tamrielBiomes.js';
import { PROVINCE_OF_ID } from '../../src/world/tamriel/tamrielLand.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';

export const GATHER_TABLES_ROUTES = Object.freeze(['/v1/staff/gather-tables', '/v1/staff/gather-tables/version', '/v1/staff/gather-tables/save']);
/** The largest save the door reads, in bytes: room for every resource in every region, on every climate. */
export const GATHER_SAVE_BODY_MAX = 512 * 1024;
/** The versions the change log lists, newest first. */
export const GATHER_LOG_MOST = 100;
/** A read is written in the audit log once in this, a member and a view (staff.js STAFF_READ_ROW_S's rule). */
const READ_ROW_S = 10 * 60;
/** The newest versions read to find the newest one the code accepts, to start an edit from. */
const NEWEST_READ = 4;

const LOG_SQL = `SELECT g.version, g.from_s, g.saved_at, g.saved_by, g.note, p.handle, p.guest_name
  FROM gather_tables g LEFT JOIN players p ON p.id = g.saved_by ORDER BY g.version DESC LIMIT ?1`;
const NEWEST_SQL = 'SELECT version, tables, from_s FROM gather_tables ORDER BY version DESC LIMIT ?1';

/** A row's tables as saved, parsed, or null where its text is no JSON. @param {unknown} text */
function parsedTables(text) {
  try {
    return JSON.parse(String(text));
  } catch {
    return null;
  }
}

/** The first row of `rows` whose tables the code accepts: `{ v, tables }`, or null. @param {any[]} rows */
function firstAccepted(rows) {
  for (const row of rows) {
    const tables = regionalTablesOf(parsedTables(row.tables));
    if (tables) return { v: Number(row.version), tables };
  }
  return null;
}

/** The code's own tables as JSON carries them, as staff save them. */
const savedDefaults = () => JSON.parse(JSON.stringify(REGIONAL_DEFAULTS));

/** A mined material's name: its own, else its key's word. @param {string} material */
function materialName(material) {
  const mined = /** @type {any} */ (minedMaterial(material));
  return mined?.name ?? material.slice(material.indexOf(':') + 1).replace(/^./, (first) => first.toUpperCase());
}

/** A plant's name, its item template's. @param {number} herb */
const herbName = (herb) => templateByIndex(herb)?.name ?? `Plant ${herb}`;

/** @type {{ materials: any[], herbs: any[] } | null} */
let choicesKept = null;
/**
 * The materials and herbs a region may hold, each with its name: every one regionalTablesOf takes, found by asking it,
 * so the list and the bounds cannot part. Worked out once a process.
 */
export function gatherChoices() {
  if (choicesKept) return choicesKept;
  const bare = savedDefaults();
  const takes = (/** @type {object} */ resource) => regionalTablesOf({ ...bare, regions: [{ region: 0, resources: [{ chance: 0, climates: [], ...resource }] }] }) !== null;
  const materials = [];
  for (const material of MINED_KEYS) {
    for (const kind of ['vein', 'tree']) {
      if (!takes({ kind, material })) continue;
      materials.push({ material, kind, tier: /** @type {any} */ (minedMaterial(material)).tier, name: materialName(material) });
    }
  }
  const plants = [...new Set([...PLANT_GROUP_TEMPLATES.p1, ...PLANT_GROUP_TEMPLATES.p2])].sort((a, b) => a - b);
  const herbs = plants
    .filter((herb) => takes({ kind: 'herb', herb }))
    .map((herb) => ({ herb, name: herbName(herb) }));
  choicesKept = Object.freeze({ materials, herbs });
  return choicesKept;
}

/** @type {{ vein: Record<number, any[]>, tree: Record<number, any[]>, herb: Record<number, any[]> } | null} */
let commonKept = null;
/**
 * Each climate's common draws, each with its name: what a vein, a tree or a herb patch there stands when it draws none
 * of its region's own resources (commonDraws.js), by kind and then by climate. Worked out once a process.
 */
export function gatherCommon() {
  if (commonKept) return commonKept;
  /** @param {(climate: number) => any[]} sharesOf @param {(share: any) => string} nameOf */
  const byClimate = (sharesOf, nameOf) => Object.fromEntries(COMMON_CLIMATES.map((climate) => [climate, sharesOf(climate).map((share) => ({ ...share, name: nameOf(share) }))]));
  commonKept = Object.freeze({
    vein: byClimate(veinShares, (share) => materialName(share.material)),
    tree: byClimate(woodShares, (share) => materialName(share.material)),
    herb: byClimate(herbShares, (share) => herbName(share.herb)),
  });
  return commonKept;
}

/** @type {Record<number, number[]> | null} */
let provinceClimatesKept = null;
/**
 * The climates each province's region stands on: its own zones' (tamrielBiomes.js BIOMES), by region, each list in
 * climate order. Near a border a neighbour's zone reaches a little way in, on that zone's climate, which is not listed.
 * The Bay's regions are the page's to read, from the game's files. Worked out once a process.
 */
export function provinceClimates() {
  if (provinceClimatesKept) return provinceClimatesKept;
  const climatesOf = (/** @type {string} */ province) => [...new Set(BIOMES.filter((zone) => zone.province === province).map((zone) => zone.climate))];
  provinceClimatesKept = Object.freeze(
    Object.fromEntries(Object.entries(PROVINCE_OF_ID).map(([id, province]) => [regionOfTheatre(Number(id)), climatesOf(province).sort((first, second) => first - second)])),
  );
  return provinceClimatesKept;
}

/**
 * THE GATHERING TAB'S DOORS. Answers the route's body, or `{ error }` (staff.js STAFF_STATUS its status).
 * @param {{ db: any, primary?: any, nowS: number }} ctx @param {any} _env @param {string} path @param {any} body
 * @param {{ player: any }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffGatherTables(ctx, _env, path, body, who, audit) {
  const { db, nowS } = ctx;
  const nowMs = nowS * 1000;

  if (path === '/v1/staff/gather-tables') {
    const [[log, newest], { versions }] = await Promise.all([
      db.batch([db.prepare(LOG_SQL).bind(GATHER_LOG_MOST), db.prepare(NEWEST_SQL).bind(NEWEST_READ), audit('gather-tables-read', null, null, { onceIn: READ_ROW_S })]),
      // the versions every roll draws by, so the one named in force is the one the game uses
      regionalVersionsAnswer(ctx),
    ]);
    return {
      nowMs,
      // when a save made now comes in force
      saveFrom: regionalFromOf(nowMs),
      surveyorMost: SURVEYOR_MULT_MOST,
      noteMost: GATHER_NOTE_MOST,
      inForce: versionInForce(versions, nowMs)?.v ?? null,
      latest: firstAccepted(newest?.results ?? []),
      defaults: REGIONAL_DEFAULTS,
      // at this chance or more a region is an ore's main source, where a Motherlode of it rises
      mainChances: REGIONAL_TIER_CHANCE,
      choices: gatherChoices(),
      // what a node draws where it draws none of its region's own, and the climates of the regions past the Bay
      common: gatherCommon(),
      provinceClimates: provinceClimates(),
      log: (log?.results ?? []).map((/** @type {any} */ row) => ({
        v: Number(row.version),
        from: Number(row.from_s) * 1000,
        savedAt: Number(row.saved_at),
        savedBy: displayName(row) || String(row.saved_by),
        note: String(row.note ?? ''),
      })),
    };
  }

  if (path === '/v1/staff/gather-tables/version') {
    const v = Number(body.v);
    if (!Number.isSafeInteger(v) || v < 1) return { error: 'body' };
    const row = await db.prepare('SELECT version, tables, from_s FROM gather_tables WHERE version = ?1').bind(v).first();
    if (!row) return { error: 'no-gather-version' };
    const tables = parsedTables(row.tables);
    return { v, from: Number(row.from_s) * 1000, tables, accepted: regionalTablesOf(tables) !== null };
  }

  if (path !== '/v1/staff/gather-tables/save') return { error: 'not-found' };
  const note = typeof body.note === 'string' ? body.note.trim() : '';
  if (!note || note.length > GATHER_NOTE_MOST) return { error: 'staff-note' };
  const tables = regionalTablesOf(body.tables);
  if (!tables) return { error: 'gather-tables-bad' };
  // a save that changes nothing makes no version: the newest saved, or the code's own where none is, read off the
  // primary so a save a moment before is seen
  const newestRows = await (ctx.primary ?? db).prepare(NEWEST_SQL).bind(NEWEST_READ).all();
  const newest = firstAccepted(newestRows?.results ?? []);
  if (JSON.stringify(tables) === JSON.stringify(newest?.tables ?? REGIONAL_DEFAULTS)) return { error: 'gather-tables-same' };
  const saved = await regionalTablesSave(ctx, body.tables, who.player.id, note);
  if (!saved) return { error: 'gather-tables-bad' };
  await audit('gather-tables-save', null, { v: saved.v, from: saved.from, note }).run();
  return { ok: true, ...saved };
}
