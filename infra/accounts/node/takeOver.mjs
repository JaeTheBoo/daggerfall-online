#!/usr/bin/env node
// Takes the account service's data, as Cloudflare's runtime kept it on disk, over into the data folder the Node host
// runs on: the database copied whole into one file, and every saved object written as a file under its key. Nothing
// in the source is changed, and a data folder that already holds a database is never written over.
//
//   node infra/accounts/node/takeOver.mjs --state <the service's state folder> --data <the new data folder>
//
// Prints one line of counts as JSON, and exits 1 when an object the index names could not be copied whole.
import { copyFileSync, existsSync, mkdirSync, readdirSync, statSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

import { isMain } from '../../../tools/lib/isMain.mjs';
import { objectPath } from './objects.mjs';
import { DATABASE_FILE, OBJECTS_DIR } from './settings.mjs';

/** The one `.sqlite` file in `dir` that is not the runtime's own index of its objects. @param {string} dir */
function oneDatabase(dir) {
  const found = readdirSync(dir).filter((f) => f.endsWith('.sqlite') && f !== 'metadata.sqlite');
  if (found.length !== 1) throw new Error(`${dir}: one database expected, ${found.length} found`);
  return join(dir, found[0]);
}

/**
 * Where the source keeps its database, its objects' index and their bytes: the runtime's own layout under `v3/`, or
 * a copy of it under plain names (`accounts.sqlite`, `objects.sqlite`, `blobs/`). @param {string} state
 */
export function sourceOf(state) {
  if (existsSync(join(state, 'accounts.sqlite'))) {
    const index = join(state, 'objects.sqlite');
    return { database: join(state, 'accounts.sqlite'), index: existsSync(index) ? index : null, blobs: join(state, 'blobs') };
  }
  const r2 = join(state, 'v3', 'r2');
  const buckets = existsSync(r2) ? readdirSync(r2).filter((d) => d !== 'miniflare-R2BucketObject') : [];
  if (buckets.length > 1) throw new Error(`${r2}: one bucket expected, ${buckets.length} found`);
  return {
    database: oneDatabase(join(state, 'v3', 'd1', 'miniflare-D1DatabaseObject')),
    index: buckets.length ? oneDatabase(join(r2, 'miniflare-R2BucketObject')) : null,
    blobs: buckets.length ? join(r2, buckets[0], 'blobs') : null,
  };
}

/** The data taken over. Answers the counts. @param {{ state: string, data: string }} o */
export function takeOver({ state, data }) {
  const t0 = performance.now();
  const src = sourceOf(state);
  const out = join(data, DATABASE_FILE);
  if (existsSync(out)) throw new Error(`${out} is already there: this never writes over a database`);
  mkdirSync(join(data, OBJECTS_DIR), { recursive: true });
  // a copy made by the database itself is whole even while the service runs
  const from = new DatabaseSync(src.database, { readOnly: true });
  from.prepare('VACUUM INTO ?').run(out);
  from.close();
  const db = new DatabaseSync(out);
  // the runtime's own tables mean nothing outside it
  for (const t of db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE '\\_cf\\_%' ESCAPE '\\'").all()) db.exec(`DROP TABLE "${t.name}"`);
  db.exec('PRAGMA journal_mode = WAL;');
  const tables = Number(db.prepare("SELECT COUNT(*) AS n FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite\\_%' ESCAPE '\\'").get().n);
  const migrations = Number(db.prepare('SELECT COUNT(*) AS n FROM d1_migrations').get().n);
  db.close();
  const counts = { tables, migrations, objects: 0, objectBytes: 0, missing: 0 };
  if (src.index && src.blobs) {
    const index = new DatabaseSync(src.index, { readOnly: true });
    for (const o of index.prepare('SELECT key, blob_id, size FROM _mf_objects').all()) {
      const blob = o.blob_id ? join(src.blobs, String(o.blob_id)) : null;
      if (!blob || !existsSync(blob) || statSync(blob).size !== Number(o.size)) {
        counts.missing++;
        continue;
      }
      const file = objectPath(join(data, OBJECTS_DIR), o.key);
      mkdirSync(dirname(file), { recursive: true });
      copyFileSync(blob, file);
      counts.objects++;
      counts.objectBytes += Number(o.size);
    }
    index.close();
  }
  return { ...counts, databaseBytes: statSync(out).size, ms: Math.round(performance.now() - t0) };
}

if (isMain(import.meta.url)) {
  const arg = (/** @type {string} */ name) => {
    const i = process.argv.indexOf(`--${name}`);
    return i >= 0 ? process.argv[i + 1] : null;
  };
  const state = arg('state');
  const data = arg('data');
  if (!state || !data) {
    console.error('usage: node infra/accounts/node/takeOver.mjs --state <dir> --data <dir>');
    process.exit(2);
  }
  const counts = takeOver({ state, data });
  console.log(JSON.stringify(counts));
  process.exit(counts.missing ? 1 : 0);
}
