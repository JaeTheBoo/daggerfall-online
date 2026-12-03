#!/usr/bin/env node
// Takes every realm character over from the account service's storage into the game server's character tables
// (game-server/src/store/characterStore.js). The account database is copied whole, the tables are added to the copy,
// and each character's newest save is read from the object store and written as rows. Nothing in the source is
// changed. Each character is then read back and compared with the save it came from.
//
//   node tools/importCharacters.mjs --src <dir> --out <file>     from a snapshot into a new database
//   node tools/importCharacters.mjs --data <dir>                 in the Node host's data folder, in place
//
// A snapshot holds `accounts.sqlite` and the saved objects, as the old runtime keeps them (`objects.sqlite`, its
// index, and `blobs/`) or as files under their keys (`objects/<key>`). Prints one line of counts as JSON.
import { copyFileSync, existsSync, readFileSync, rmSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { gunzipSync } from 'node:zlib';
import { DatabaseSync } from 'node:sqlite';

import { mintItemId } from '../src/systems/item/itemIds.js';
import { characterTables, writeCharacter, readCharacter } from '../game-server/src/store/characterStore.js';
import { isMain } from './lib/isMain.mjs';

/** A stored save opened: gzip by its two magic bytes, else the text as it is. @param {Uint8Array} bytes */
export function openedSave(bytes) {
  const text = bytes[0] === 0x1f && bytes[1] === 0x8b ? gunzipSync(bytes).toString('utf8') : Buffer.from(bytes).toString('utf8');
  return JSON.parse(text);
}

/** `v` as text with every object's keys in order and no item ids: two saves that hold the same things read alike. @param {unknown} v */
export function sameShape(v) {
  const walk = (/** @type {any} */ x) => {
    if (Array.isArray(x)) return x.map(walk);
    if (!x || typeof x !== 'object') return x;
    /** @type {Record<string, unknown>} */
    const out = {};
    for (const k of Object.keys(x).sort()) if (k !== 'uid' && x[k] !== undefined) out[k] = walk(x[k]);
    return out;
  };
  return JSON.stringify(walk(v));
}

/** The file a key's object is kept in under `dir/objects`, or null. @param {string} dir */
const underKeys = (dir) => (/** @type {string} */ key) => {
  const file = key.includes('..') ? null : join(dir, 'objects', ...key.split('/'));
  return file && existsSync(file) ? file : null;
};

/**
 * The import from the snapshot in `src` into a new database at `out`. Answers importInto's counts.
 * @param {{ src: string, out: string, log?: (line: string) => void }} o
 */
export function importCharacters({ src, out, log = () => {} }) {
  for (const ext of ['', '-wal', '-shm']) rmSync(`${out}${ext}`, { force: true });
  copyFileSync(join(src, 'accounts.sqlite'), out);
  // the saved objects: by the store's index where there is one, else as files under their keys
  const objects = existsSync(join(src, 'objects.sqlite')) ? new DatabaseSync(join(src, 'objects.sqlite'), { readOnly: true }) : null;
  const blobOf = objects?.prepare('SELECT blob_id FROM _mf_objects WHERE key = ?') ?? null;
  const byIndex = (/** @type {string} */ key) => {
    const blob = blobOf?.get(key)?.blob_id;
    return blob ? join(src, 'blobs', String(blob)) : null;
  };
  try {
    return importInto({ file: out, fileOf: blobOf ? byIndex : underKeys(src), log });
  } finally {
    objects?.close();
  }
}

/**
 * Every realm character in the database at `file` written as rows from its newest save, which `fileOf(key)` finds.
 * Answers the counts: characters met, taken over, with no save or one that could not be read, the rows written, the
 * ids given, and the characters whose rows read back as another save than the one they came from (`differ`, which
 * must be 0). @param {{ file: string, fileOf: (key: string) => string | null, log?: (line: string) => void }} o
 */
export function importInto({ file: out, fileOf, log = () => {} }) {
  const t0 = performance.now();
  const db = new DatabaseSync(out);
  db.exec('PRAGMA journal_mode = WAL; PRAGMA synchronous = NORMAL;');
  characterTables(db);
  const rows = db.prepare('SELECT id, player, seq, obj, dead_at, updated_at FROM realm_characters ORDER BY updated_at').all();
  const counts = { characters: rows.length, imported: 0, empty: 0, unread: 0, items: 0, stacks: 0, minted: 0, strays: 0, differ: 0, saveBytes: 0 };
  for (const c of rows) {
    const file = typeof c.obj === 'string' ? fileOf(c.obj) : null;
    if (!file) {
      counts.empty++;
      continue;
    }
    let save = null;
    try {
      const bytes = readFileSync(file);
      counts.saveBytes += bytes.byteLength;
      save = openedSave(bytes);
    } catch {
      save = null;
    }
    if (!save || typeof save !== 'object' || Array.isArray(save)) {
      counts.unread++;
      log(`unread ${c.id}`);
      continue;
    }
    const wrote = writeCharacter(db, { charId: String(c.id), player: String(c.player), save, seq: Number(c.seq) || 0, savedAt: Math.floor(Number(c.updated_at) || 0), deadAt: c.dead_at == null ? null : Number(c.dead_at) }, { mint: mintItemId });
    counts.imported++;
    counts.items += wrote.items;
    counts.stacks += wrote.stacks;
    counts.minted += wrote.minted;
    const back = readCharacter(db, String(c.id));
    counts.strays += back?.strays ?? 0;
    if (!back || sameShape(back.save) !== sameShape(save)) {
      counts.differ++;
      log(`differs ${c.id}`);
    }
  }
  const unique = db.prepare('SELECT COUNT(*) AS n, COUNT(DISTINCT uid) AS u FROM character_items').get();
  db.exec('PRAGMA wal_checkpoint(TRUNCATE);');
  db.close();
  return { ...counts, ids: Number(unique.n), idsUnique: Number(unique.u), outBytes: statSync(out).size, ms: Math.round(performance.now() - t0) };
}

if (isMain(import.meta.url)) {
  const arg = (/** @type {string} */ name) => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 ? process.argv[i + 1] : null;
  };
  const src = arg('src');
  const out = arg('out');
  const data = arg('data');
  if (!data && (!src || !out)) {
    console.error('usage: node tools/importCharacters.mjs --src <dir> --out <file> | --data <dir>');
    process.exit(2);
  }
  const lines = [];
  const log = (/** @type {string} */ l) => lines.push(l);
  const counts = data ? importInto({ file: join(data, 'game.sqlite'), fileOf: underKeys(data), log }) : importCharacters({ src, out, log });
  for (const l of lines.slice(0, 20)) console.error(l);
  console.log(JSON.stringify(counts));
  process.exit(counts.differ || counts.ids !== counts.idsUnique ? 1 : 0);
}
