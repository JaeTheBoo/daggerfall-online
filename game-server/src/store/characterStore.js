// The game server's character tables, and a character written to them and read back (characterRows.js). The tables
// live in the one database beside the accounts' own. A character is a row; a single item is a row under its server
// id, which no other row may carry; a stack is a row with its count; and what is the player's own (quests, maps, each
// mod's record) is kept in packed parts, each written only when it changed. `db` is a node:sqlite DatabaseSync.
import { createHash } from 'node:crypto';
import { gzipSync, gunzipSync } from 'node:zlib';
import { rowsOf, saveOf, partsOf, restOf } from './characterRows.js';

/** The layout's version: raised when a table changes. 2: the packed field became parts. */
export const CHARACTER_SCHEMA_V = 2;
/** How hard a part is packed: light, since a part is written whenever it changed. */
const PART_LEVEL = 4;

/**
 * The tables. `sheet` is the server's fields as JSON. A part's `data` is its JSON packed, `sum` a hash of that JSON
 * (so an unchanged part is never written again) and `bytes` its size opened.
 */
export const CHARACTER_SCHEMA = `
CREATE TABLE IF NOT EXISTS characters (
  char_id TEXT PRIMARY KEY,
  player TEXT NOT NULL,
  name TEXT,
  level INTEGER,
  gold INTEGER,
  seq INTEGER NOT NULL DEFAULT 0,
  saved_at INTEGER NOT NULL,
  dead_at INTEGER,
  sheet TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS characters_player ON characters (player);
CREATE TABLE IF NOT EXISTS character_items (
  uid TEXT PRIMARY KEY,
  char_id TEXT NOT NULL REFERENCES characters (char_id) ON DELETE CASCADE,
  place TEXT NOT NULL,
  pos INTEGER NOT NULL,
  item TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS character_items_char ON character_items (char_id);
CREATE TABLE IF NOT EXISTS character_stacks (
  char_id TEXT NOT NULL REFERENCES characters (char_id) ON DELETE CASCADE,
  place TEXT NOT NULL,
  pos INTEGER NOT NULL,
  kind TEXT NOT NULL,
  n INTEGER NOT NULL,
  item TEXT NOT NULL,
  PRIMARY KEY (char_id, place, pos)
) STRICT;
CREATE TABLE IF NOT EXISTS character_parts (
  char_id TEXT NOT NULL REFERENCES characters (char_id) ON DELETE CASCADE,
  part TEXT NOT NULL,
  sum TEXT NOT NULL,
  bytes INTEGER NOT NULL,
  data BLOB NOT NULL,
  PRIMARY KEY (char_id, part)
) STRICT;
`;

/** The tables made in `db`, if they are not there. @param {any} db */
export function characterTables(db) {
  db.exec(CHARACTER_SCHEMA);
}

const sumOf = (/** @type {string} */ text) => createHash('sha1').update(text).digest('base64url');

/**
 * A character's save written as rows, in one transaction. Its item and stack rows are replaced; a part is written
 * only when it is not the one already kept, and a part the save no longer has is removed. An item id another
 * character holds is never taken: the piece is given a new one. Answers the rows written and the ids given.
 * @param {any} db @param {{ charId: string, player: string, save: any, seq?: number, savedAt?: number, deadAt?: number | null }} c
 * @param {{ mint: () => string }} o
 */
export function writeCharacter(db, { charId, player, save, seq = 0, savedAt = Math.floor(Date.now() / 1000), deadAt = null }, { mint }) {
  const held = db.prepare('SELECT char_id FROM character_items WHERE uid = ?');
  const rows = rowsOf(save, { mint, taken: (uid) => (held.get(uid)?.char_id ?? charId) !== charId });
  const parts = Object.entries(partsOf(rows.rest)).map(([part, value]) => {
    const text = JSON.stringify(value);
    return { part, text, sum: sumOf(text) };
  });
  let partsWritten = 0;
  db.exec('BEGIN IMMEDIATE');
  try {
    db.prepare(
      'INSERT INTO characters (char_id, player, name, level, gold, seq, saved_at, dead_at, sheet) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ' +
        'ON CONFLICT (char_id) DO UPDATE SET player = excluded.player, name = excluded.name, level = excluded.level, gold = excluded.gold, ' +
        'seq = excluded.seq, saved_at = excluded.saved_at, dead_at = excluded.dead_at, sheet = excluded.sheet',
    ).run(charId, player, rows.name, rows.level, rows.gold, seq, savedAt, deadAt, JSON.stringify(rows.sheet));
    db.prepare('DELETE FROM character_items WHERE char_id = ?').run(charId);
    db.prepare('DELETE FROM character_stacks WHERE char_id = ?').run(charId);
    const item = db.prepare('INSERT INTO character_items (uid, char_id, place, pos, item) VALUES (?, ?, ?, ?, ?)');
    for (const r of rows.items) item.run(r.uid, charId, r.place, r.pos, JSON.stringify(r.item));
    const stack = db.prepare('INSERT INTO character_stacks (char_id, place, pos, kind, n, item) VALUES (?, ?, ?, ?, ?, ?)');
    for (const r of rows.stacks) stack.run(charId, r.place, r.pos, r.kind, r.n, JSON.stringify(r.item));
    const kept = new Map(db.prepare('SELECT part, sum FROM character_parts WHERE char_id = ?').all(charId).map((/** @type {any} */ r) => [r.part, r.sum]));
    const put = db.prepare(
      'INSERT INTO character_parts (char_id, part, sum, bytes, data) VALUES (?, ?, ?, ?, ?) ' +
        'ON CONFLICT (char_id, part) DO UPDATE SET sum = excluded.sum, bytes = excluded.bytes, data = excluded.data',
    );
    for (const p of parts) {
      if (kept.get(p.part) === p.sum) continue;
      put.run(charId, p.part, p.sum, p.text.length, gzipSync(Buffer.from(p.text), { level: PART_LEVEL }));
      partsWritten++;
    }
    const drop = db.prepare('DELETE FROM character_parts WHERE char_id = ? AND part = ?');
    for (const part of kept.keys()) if (!parts.some((p) => p.part === part)) drop.run(charId, part);
    db.exec('COMMIT');
  } catch (e) {
    db.exec('ROLLBACK');
    throw e;
  }
  return { items: rows.items.length, stacks: rows.stacks.length, minted: rows.minted, parts: parts.length, partsWritten };
}

/**
 * A character read back as the save the game loads, or null when there is none. `strays` counts rows whose place
 * was gone, which land in the pack. @param {any} db @param {string} charId
 */
export function readCharacter(db, charId) {
  const c = db.prepare('SELECT * FROM characters WHERE char_id = ?').get(charId);
  if (!c) return null;
  const items = db.prepare('SELECT uid, place, pos, item FROM character_items WHERE char_id = ?').all(charId);
  const stacks = db.prepare('SELECT place, pos, kind, n, item FROM character_stacks WHERE char_id = ?').all(charId);
  /** @type {Record<string, unknown>} */
  const parts = {};
  for (const p of db.prepare('SELECT part, data FROM character_parts WHERE char_id = ?').all(charId)) parts[String(p.part)] = JSON.parse(gunzipSync(p.data).toString('utf8'));
  const made = saveOf({
    name: c.name,
    level: c.level,
    gold: c.gold,
    sheet: JSON.parse(c.sheet),
    rest: restOf(parts),
    items: items.map((/** @type {any} */ r) => ({ ...r, item: JSON.parse(r.item) })),
    stacks: stacks.map((/** @type {any} */ r) => ({ ...r, item: JSON.parse(r.item) })),
  });
  return { player: c.player, seq: c.seq, savedAt: c.saved_at, deadAt: c.dead_at, ...made };
}

/**
 * A character's rows as they are kept, for the game server to hold in memory (live/liveCharacter.js): nothing is put
 * back together, and the player's own parts stay packed. Null when there is none. @param {any} db @param {string} charId
 * @returns {import('../live/liveCharacter.js').LoadedCharacter | null}
 */
export function loadCharacter(db, charId) {
  const c = db.prepare('SELECT player, seq, name, level, gold, sheet FROM characters WHERE char_id = ?').get(charId);
  if (!c) return null;
  const items = db.prepare('SELECT uid, place, pos, item FROM character_items WHERE char_id = ?').all(charId);
  const stacks = db.prepare('SELECT place, pos, kind, n, item FROM character_stacks WHERE char_id = ?').all(charId);
  const parts = db.prepare('SELECT part, sum, bytes, data FROM character_parts WHERE char_id = ?').all(charId);
  return {
    player: c.player,
    seq: c.seq,
    name: c.name,
    level: c.level,
    gold: c.gold,
    sheet: JSON.parse(c.sheet),
    items: items.map((/** @type {any} */ r) => ({ uid: r.uid, place: r.place, pos: r.pos, item: JSON.parse(r.item) })),
    stacks: stacks.map((/** @type {any} */ r) => ({ place: r.place, pos: r.pos, kind: r.kind, n: r.n, item: JSON.parse(r.item) })),
    parts: parts.map((/** @type {any} */ r) => ({ part: r.part, sum: r.sum, bytes: r.bytes, data: r.data })),
  };
}

/** The statements a save runs, compiled once for each database. @type {WeakMap<object, Record<string, any>>} */
const compiled = new WeakMap();
const SAVE_SQL = Object.freeze({
  rev: 'UPDATE characters SET seq = ?, saved_at = ? WHERE char_id = ? AND seq = ?',
  cols: 'UPDATE characters SET name = ?, level = ?, gold = ? WHERE char_id = ?',
  field: "UPDATE characters SET sheet = json_set(sheet, '$.' || json_quote(?), json(?)) WHERE char_id = ?",
  fieldGone: "UPDATE characters SET sheet = json_remove(sheet, '$.' || json_quote(?)) WHERE char_id = ?",
  item:
    'INSERT INTO character_items (uid, char_id, place, pos, item) VALUES (?, ?, ?, ?, ?) ' +
    'ON CONFLICT (uid) DO UPDATE SET char_id = excluded.char_id, place = excluded.place, pos = excluded.pos, item = excluded.item',
  itemGone: 'DELETE FROM character_items WHERE uid = ? AND char_id = ?',
  pile:
    'INSERT INTO character_stacks (char_id, place, pos, kind, n, item) VALUES (?, ?, ?, ?, ?, ?) ' +
    'ON CONFLICT (char_id, place, pos) DO UPDATE SET kind = excluded.kind, n = excluded.n, item = excluded.item',
  pileGone: 'DELETE FROM character_stacks WHERE char_id = ? AND place = ? AND pos = ?',
  part:
    'INSERT INTO character_parts (char_id, part, sum, bytes, data) VALUES (?, ?, ?, ?, ?) ' +
    'ON CONFLICT (char_id, part) DO UPDATE SET sum = excluded.sum, bytes = excluded.bytes, data = excluded.data',
  partGone: 'DELETE FROM character_parts WHERE char_id = ? AND part = ?',
});

/**
 * The changes the game server made to a character (live/liveCharacter.js Changes) written in one transaction: only
 * the rows they name. `base` is the change the store must hold now. Another holds it, and nothing is written and the
 * answer is false. A piece that left for another character is deleted only while it is still this one's row, and one
 * that arrived takes its row over, so an id is one row whichever of the two saves first.
 * @param {any} db @param {string} charId @param {number} base @param {import('../live/liveCharacter.js').Changes} changes
 * @param {{ savedAt?: number }} [o]
 */
export function applyChanges(db, charId, base, changes, { savedAt = Math.floor(Date.now() / 1000) } = {}) {
  let st = compiled.get(db);
  if (!st) compiled.set(db, (st = Object.fromEntries(Object.entries(SAVE_SQL).map(([k, sql]) => [k, db.prepare(sql)]))));
  db.exec('BEGIN IMMEDIATE');
  try {
    if (Number(st.rev.run(changes.n, savedAt, charId, base).changes) !== 1) {
      db.exec('ROLLBACK');
      return false;
    }
    if (changes.cols) st.cols.run(changes.cols[0], changes.cols[1], changes.cols[2], charId);
    for (const [field, json] of Object.entries(changes.sheet ?? {})) {
      if (json === null) st.fieldGone.run(field, charId);
      else st.field.run(field, json, charId);
    }
    for (const uid of changes.gone ?? []) st.itemGone.run(uid, charId);
    for (const [uid, place, pos, item] of changes.items ?? []) st.item.run(uid, charId, place, pos, item);
    for (const [place, pos] of changes.pilesGone ?? []) st.pileGone.run(charId, place, pos);
    for (const [place, pos, kind, n, item] of changes.piles ?? []) st.pile.run(charId, place, pos, kind, n, item);
    for (const name of changes.partsGone ?? []) st.partGone.run(charId, name);
    for (const [name, sum, bytes, data] of changes.parts ?? []) st.part.run(charId, name, sum, bytes, Buffer.from(data, 'base64'));
    db.exec('COMMIT');
    return true;
  } catch (e) {
    if (db.isTransaction) db.exec('ROLLBACK');
    throw e;
  }
}
