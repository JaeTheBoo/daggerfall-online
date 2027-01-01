// @ts-check
// The service's records of the gems that are one of a kind (gem_records): an Unknown Gem's row is written as it is found
// (gemHarvest.js, gsGrants.js) and a special gem's as it is refined (gemRefine.js). The gem names its row by its id, in
// the pack and in a piece's socket. A save's gems are held to those rows, as its crafted pieces are held to the craft's
// (judge.js judgeProducts).
import { UNKNOWN_GEM_TEMPLATE_BASE, unknownGemTypeOf } from '../../src/net/unknownGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { specialGemById, specialGemOf } from '../../src/net/specialGemLaw.js';
import { PROVENANCE_RE } from '../../src/net/recipeLaw.js';
import { DUPE_GRACE_S } from './ledger.js';

/** How many ids one statement asks about: D1 binds at most 100 a statement. */
const RECORD_CHUNK = 90;
const chunksOf = (/** @type {readonly string[]} */ ids) =>
  Array.from({ length: Math.ceil(ids.length / RECORD_CHUNK) }, (_, i) =>
    ids.slice(i * RECORD_CHUNK, (i + 1) * RECORD_CHUNK),
  );
const marksFor = (/** @type {readonly string[]} */ chunk) => chunk.map(() => '?').join(', ');

/** A gem's record. @typedef {{ kind: string, type: string, gem: string|null, spent: boolean }} GemRecord */

/** The records of these ids, by id; an id with none is not in the answer. @param {any} db @param {readonly string[]} ids
 *  @returns {Promise<Map<string, GemRecord>>} */
export async function gemRecordsOf(db, ids) {
  const records = new Map();
  for (const chunk of chunksOf([...new Set(ids)])) {
    const { results = [] } = await db
      .prepare(`SELECT id, kind, type, gem, spent_at FROM gem_records WHERE id IN (${marksFor(chunk)})`)
      .bind(...chunk)
      .all();
    for (const row of results)
      records.set(row.id, { kind: row.kind, type: row.type, gem: row.gem ?? null, spent: row.spent_at != null });
  }
  return records;
}

/** The item template a record's gem has. @param {GemRecord} record */
const templateOf = (record) =>
  record.kind === 'special'
    ? specialGemById(record.gem)?.templateIndex
    : UNKNOWN_GEM_TEMPLATE_BASE + UNKNOWN_GEM_TYPES.indexOf(record.type);

/** Which of these ids without a record were first shown too long ago. The game server's word of an Unknown Gem may come
 *  after the save that first shows it, and never this late. The first showing is written once, whoever holds the gem, so
 *  a gem that changes hands does not wait again. @param {any} db @param {readonly string[]} ids @param {number} nowS */
async function overdue(db, ids, nowS) {
  const listed = JSON.stringify(ids);
  await db
    .prepare('INSERT OR IGNORE INTO gem_waits (id, shown_at) SELECT value, ?1 FROM json_each(?2)')
    .bind(nowS, listed)
    .run();
  const { results = [] } = await db
    .prepare('SELECT id FROM gem_waits WHERE shown_at <= ?1 AND id IN (SELECT value FROM json_each(?2))')
    .bind(nowS - DUPE_GRACE_S, listed)
    .all();
  return new Set(results.map((/** @type {{ id: string }} */ row) => row.id));
}

/** The item template a piece's print begins with (judge.js ledgerPrintOf). @param {{ fp: string }} piece */
const templateOfPrint = (piece) => ({ templateIndex: Number(String(piece.fp).split(':')[0]) });

/**
 * The gems among `keys` that may not go to another player yet: an Unknown Gem or a special gem, loose or set, that the
 * service has no record of.
 * @param {any} db @param {readonly { key: string, fp: string }[]} pieces what the character held (judge.js ledgerPieces)
 * @param {readonly string[]} keys the ones that leave it @returns {Promise<string[]>}
 */
export async function gemsUnrecorded(db, pieces, keys) {
  const leaving = new Set(keys);
  const gems = pieces
    .filter((piece) => leaving.has(piece.key))
    .filter((piece) => {
      const item = templateOfPrint(piece);
      return unknownGemTypeOf(item) !== null || specialGemOf(item);
    })
    .map((piece) => piece.key);
  if (!gems.length) return [];
  const records = await gemRecordsOf(db, gems);
  return gems.filter((id) => !records.has(id));
}

/** Why one of `keys` may not go to another player, or null (gemsUnrecorded). @param {any} db
 *  @param {readonly { key: string, fp: string }[]} pieces @param {readonly string[]} keys @returns {Promise<string|null>} */
export const gemRefusal = async (db, pieces, keys) =>
  (await gemsUnrecorded(db, pieces, keys)).length ? 'prof-gem-new' : null;

/**
 * The gems of a save that no record stands behind: an id the service never wrote, one of another gem, one already
 * spent, or one shown twice. The finding is a crafted piece's ('provenance'), so staff read it as they read that. An
 * Unknown Gem with no record yet passes for as long as the game server's word of it may take.
 * @param {any} db @param {{ id: string, t: number }[]} gems (judge.js judgeSave `gems`) @param {number} nowS
 * @returns {Promise<{ code: string, at: string, t: number }[]>}
 */
export async function judgeGemRecords(db, gems, nowS) {
  const records = await gemRecordsOf(
    db,
    gems.map((gem) => gem.id),
  );
  const isUnrecorded = (/** @type {{ id: string, t: number }} */ { id, t }) =>
    !records.has(id) && PROVENANCE_RE.test(id) && unknownGemTypeOf({ templateIndex: t }) !== null;
  const waiting = gems.filter(isUnrecorded);
  const late = waiting.length
    ? await overdue(
        db,
        waiting.map((gem) => gem.id),
        nowS,
      )
    : new Set();
  const seen = new Set();
  return gems
    .filter((gem) => {
      const record = records.get(gem.id);
      const isKnown = record ? !record.spent && templateOf(record) === gem.t : isUnrecorded(gem) && !late.has(gem.id);
      const isLawful = isKnown && !seen.has(gem.id);
      seen.add(gem.id);
      return !isLawful;
    })
    .map((gem) => ({ code: 'provenance', at: gem.id, t: gem.t }));
}
