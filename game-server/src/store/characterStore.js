// The game server's character tables, and a character written to them and read back (characterRows.js). The tables
// live in the one database beside the accounts' own: a character is a row, a single item is a row under its server
// id, which no other row may carry, and a stack is a row with its count. `db` is a node:sqlite DatabaseSync.
import { gzipSync, gunzipSync } from 'node:zlib';
import { rowsOf, saveOf } from './characterRows.js';

/** The layout's version: raised when a table changes, with the change written below it. */
export const CHARACTER_SCHEMA_V = 1;

/** How hard `rest` is packed: light, since it is written at every batch save a page's own things changed in. */
const REST_LEVEL = 4;
/** `rest` as the table keeps it, packed, and opened again. It is most of a character's bytes, and nothing reads inside it. */
export const packedRest = (/** @type {unknown} */ rest) => gzipSync(Buffer.from(JSON.stringify(rest)), { level: REST_LEVEL });
export const openedRest = (/** @type {Uint8Array} */ bytes) => JSON.parse(gunzipSync(bytes).toString('utf8'));

/** The tables. `sheet` is the server's fields as JSON; `rest` the page's and the player's own, packed (packedRest). */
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
  sheet TEXT NOT NULL,
  rest BLOB NOT NULL
);
CREATE INDEX IF NOT EXISTS characters_player ON characters (player);
CREATE TABLE IF NOT EXISTS character_items (
  uid TEXT PRIMARY KEY,
  char_id TEXT NOT NULL REFERENCES characters (char_id),
  place TEXT NOT NULL,
  pos INTEGER NOT NULL,
  item TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS character_items_char ON character_items (char_id);
CREATE TABLE IF NOT EXISTS character_stacks (
  char_id TEXT NOT NULL REFERENCES characters (char_id),
  place TEXT NOT NULL,
  pos INTEGER NOT NULL,
  kind TEXT NOT NULL,
  n INTEGER NOT NULL,
  item TEXT NOT NULL,
  PRIMARY KEY (char_id, place, pos)
);
`;

/** The tables made in `db`, if they are not there. @param {any} db */
export function characterTables(db) {
  db.exec(CHARACTER_SCHEMA);
}

/**
 * A character's save written as rows, in one transaction: its old rows go, its new ones stand. An item id another
 * character holds is never taken: the piece is given a new one, and `minted` counts those with the ids it had none.
 * @param {any} db @param {{ charId: string, player: string, save: any, seq?: number, savedAt?: number, deadAt?: number | null }} c
 * @param {{ mint: () => string }} o
 */
export function writeCharacter(db, { charId, player, save, seq = 0, savedAt = Math.floor(Date.now() / 1000), deadAt = null }, { mint }) {
  const held = db.prepare('SELECT char_id FROM character_items WHERE uid = ?');
  const rows = rowsOf(save, { mint, taken: (uid) => (held.get(uid)?.char_id ?? charId) !== charId });
  db.exec('BEGIN');
  try {
    db.prepare('DELETE FROM character_items WHERE char_id = ?').run(charId);
    db.prepare('DELETE FROM character_stacks WHERE char_id = ?').run(charId);
    db.prepare(
      'INSERT INTO characters (char_id, player, name, level, gold, seq, saved_at, dead_at, sheet, rest) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?) ' +
        'ON CONFLICT (char_id) DO UPDATE SET player = excluded.player, name = excluded.name, level = excluded.level, gold = excluded.gold, ' +
        'seq = excluded.seq, saved_at = excluded.saved_at, dead_at = excluded.dead_at, sheet = excluded.sheet, rest = excluded.rest',
    ).run(charId, player, rows.name, rows.level, rows.gold, seq, savedAt, deadAt, JSON.stringify(rows.sheet), packedRest(rows.rest));
    const item = db.prepare('INSERT INTO character_items (uid, char_id, place, pos, item) VALUES (?, ?, ?, ?, ?)');
    for (const r of rows.items) item.run(r.uid, charId, r.place, r.pos, JSON.stringify(r.item));
    const stack = db.prepare('INSERT INTO character_stacks (char_id, place, pos, kind, n, item) VALUES (?, ?, ?, ?, ?, ?)');
    for (const r of rows.stacks) stack.run(charId, r.place, r.pos, r.kind, r.n, JSON.stringify(r.item));
    db.exec('COMMIT');
  } catch (e) {
    db.exec('ROLLBACK');
    throw e;
  }
  return { items: rows.items.length, stacks: rows.stacks.length, minted: rows.minted };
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
  const made = saveOf({
    name: c.name,
    level: c.level,
    gold: c.gold,
    sheet: JSON.parse(c.sheet),
    rest: openedRest(c.rest),
    items: items.map((/** @type {any} */ r) => ({ ...r, item: JSON.parse(r.item) })),
    stacks: stacks.map((/** @type {any} */ r) => ({ ...r, item: JSON.parse(r.item) })),
  });
  return { player: c.player, seq: c.seq, savedAt: c.saved_at, deadAt: c.dead_at, ...made };
}
