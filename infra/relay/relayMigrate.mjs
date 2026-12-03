#!/usr/bin/env node
// Lays the relay's stored objects (rooms and characters' homes) out for a count of processes: each
// object's files go to the directory of the process that owns it, and each process's alarm file holds
// only its own objects' alarms (a process wakes every object its alarm file names). Run it with every
// relay process stopped.
//
//   once, from wrangler dev's layout (copies; the old directory stays as it was):
//     node infra/relay/relayMigrate.mjs --from /srv/dfo/beta/state/v3/do/daggerfall-online-Room \
//       --to /srv/dfo/beta/state/relay --procs 16
//   to change the count (moves, in place):
//     node infra/relay/relayMigrate.mjs --to /srv/dfo/beta/state/relay --procs 24
//
// --dry-run says what it would do. It refuses while anything answers on a relay port.
import { copyFileSync, existsSync, mkdirSync, readdirSync, renameSync, statSync } from 'node:fs';
import { createConnection } from 'node:net';
import { basename, join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';

import { isMain } from '../../tools/lib/isMain.mjs';
import { ownerOf } from './relayRooms.js';
import { readLayout, writeLayout, PUBLIC_PORT, DOOR_PORT, ROOM_CLASS, ROOM_FILE, DO_CLASSES } from './relayConfig.mjs';

/** The alarm file workerd keeps beside a namespace's rooms. */
export const ALARMS_FILE = 'metadata.sqlite';
/** The ports a stopped relay leaves closed: wrangler dev's, and every process's up to this many. */
export const PORTS_CHECKED = 64;
const WRANGLER_DEV_PORT = 8788;

/** Each process's namespace directory under `to`. @param {string} to @param {number} n @param {string} uniqueKey */
export const procDir = (to, n, uniqueKey) => join(to, `p${n}`, uniqueKey);

/** The namespace directories already under `to` (p0, p1, ...). @param {string} to @param {string} uniqueKey */
export function laidDirs(to, uniqueKey) {
  if (!existsSync(to)) return [];
  return readdirSync(to)
    .filter((name) => /^p\d+$/.test(name) && existsSync(join(to, name, uniqueKey)))
    .map((name) => join(to, name, uniqueKey));
}

/** Every room's files in `dir`, by id. @param {string} dir */
export function roomFiles(dir) {
  const rooms = new Map();
  for (const name of readdirSync(dir)) {
    const m = ROOM_FILE.exec(name);
    if (!m) continue;
    if (!rooms.has(m[1])) rooms.set(m[1], []);
    rooms.get(m[1]).push(name);
  }
  return rooms;
}

/**
 * The alarm rows of a namespace directory, its file left checkpointed. workerd keeps an alarm's time in nanoseconds,
 * past the largest whole number a JavaScript number holds, so every integer is read as a bigint and written back as
 * one, the same to the nanosecond.
 * @param {string} dir
 */
export function alarmsOf(dir) {
  const file = join(dir, ALARMS_FILE);
  if (!existsSync(file)) return [];
  const db = new DatabaseSync(file);
  try {
    const has = db.prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_cf_ALARM'").get();
    /** @type {Record<string, unknown>[]} */
    let rows = [];
    if (has) {
      const alarmRows = db.prepare('SELECT * FROM _cf_ALARM');
      alarmRows.setReadBigInts(true);
      rows = alarmRows.all();
    }
    db.exec('PRAGMA wal_checkpoint(TRUNCATE)');
    return rows.map((row) => ({ ...row }));
  } finally {
    db.close();
  }
}

/**
 * The plan: where each room's files go, and which alarms each process keeps. A room found in two
 * source directories, or already at a target it is copied to, is refused: one of them is stale.
 * @param {{ sources: string[], to: string, procs: number, uniqueKey: string, copy: boolean }} o
 */
export function planLayout({ sources, to, procs, uniqueKey, copy }) {
  const moves = [];
  const seen = new Map();
  for (const dir of sources) {
    for (const [id, names] of roomFiles(dir)) {
      if (seen.has(id)) throw new Error(`room ${id} is stored twice: ${seen.get(id)} and ${dir}`);
      seen.set(id, dir);
      const target = procDir(to, ownerOf(id, procs), uniqueKey);
      if (target === dir) continue;
      if (existsSync(join(target, `${id}.sqlite`))) throw new Error(`room ${id} is already at ${target}: the ${copy ? 'copy' : 'move'} would overwrite it`);
      moves.push({ id, from: dir, to: target, names });
    }
  }
  const alarms = Array.from({ length: procs }, () => /** @type {any[]} */ ([]));
  for (const dir of sources) for (const row of alarmsOf(dir)) alarms[ownerOf(String(row.actor_id), procs)].push(row);
  return { rooms: seen.size, moves, alarms };
}

/** Writes process `n`'s alarm file: `base` copied when it has none, then only its own rows. */
function layAlarms(/** @type {string} */ dir, /** @type {any[]} */ rows, /** @type {string|null} */ base) {
  mkdirSync(dir, { recursive: true });
  const file = join(dir, ALARMS_FILE);
  if (!existsSync(file) && base) copyFileSync(base, file);
  const db = new DatabaseSync(file);
  try {
    db.exec('CREATE TABLE IF NOT EXISTS _cf_ALARM (actor_id TEXT PRIMARY KEY, scheduled_time INTEGER, actor_name TEXT) WITHOUT ROWID');
    db.exec('BEGIN');
    db.exec('DELETE FROM _cf_ALARM');
    for (const row of rows) {
      const cols = Object.keys(row);
      db.prepare(`INSERT INTO _cf_ALARM (${cols.join(', ')}) VALUES (${cols.map(() => '?').join(', ')})`).run(...cols.map((c) => row[c]));
    }
    db.exec('COMMIT');
    db.exec('PRAGMA wal_checkpoint(TRUNCATE)');
  } finally {
    db.close();
  }
}

/** The namespaces laid out under `to`: each relay class's directory any process holds. @param {string} to */
export function laidKeys(to) {
  if (!existsSync(to)) return [];
  const ends = Object.values(DO_CLASSES).map((cls) => `-${cls}`);
  const keys = new Set();
  for (const p of readdirSync(to).filter((name) => /^p\d+$/.test(name)))
    for (const d of readdirSync(join(to, p), { withFileTypes: true }))
      if (d.isDirectory() && ends.some((e) => d.name.endsWith(e))) keys.add(d.name);
  return [...keys].sort();
}

/**
 * Lays the stored objects out. Copies from `from` (wrangler dev's directory); moves when re-laying `to`'s own. A count
 * change with no `uniqueKey` re-lays every namespace under `to`, rooms and characters' homes alike, so no object
 * stays with a process that no longer owns it. Answers each namespace's plan by its key.
 * @param {{ from?: string, to: string, procs: number, uniqueKey?: string, move?: boolean, dryRun?: boolean, log?: (s: string) => void }} o
 */
export function migrate({ from, to, procs, uniqueKey, move = false, dryRun = false, log = () => {} }) {
  if (!(Number.isSafeInteger(procs) && procs >= 1)) throw new Error(`--procs must be a whole number from 1, not ${procs}`);
  const room = `daggerfall-online-${ROOM_CLASS}`;
  const keys = uniqueKey ? [uniqueKey] : from ? [basename(from)] : laidKeys(to).length ? laidKeys(to) : [room];
  // every namespace is read and checked before any file moves, so a refusal leaves the whole layout as it was
  const planned = keys.map((key) => planNamespace({ from, to, procs, key, move, log }));
  if (!dryRun) {
    for (const namespace of planned) layNamespace({ from, to, procs, ...namespace });
    writeLayout(to, procs);
  }
  return /** @type {Record<string, ReturnType<typeof planLayout>>} */ (Object.fromEntries(planned.map((namespace) => [namespace.key, namespace.plan])));
}

/** One namespace's plan for `procs`, read and checked, nothing written. @param {{ from?: string, to: string, procs: number, key: string, move: boolean, log: (s: string) => void }} o */
function planNamespace({ from, to, procs, key, move, log }) {
  const laid = laidDirs(to, key);
  const sources = from ? [from, ...laid] : laid;
  for (const dir of sources) if (!statSync(dir).isDirectory()) throw new Error(`${dir} is not a directory`);
  const copy = Boolean(from) && !move;
  const plan = planLayout({ sources, to, procs, uniqueKey: key, copy });
  const was = readLayout(to);
  log(`${key}: ${plan.rooms} objects in ${sources.length} directories; ${plan.moves.length} to ${copy ? 'copy' : 'move'}; laid out for ${was?.procs ?? 'no count'} processes, now ${procs}`);
  for (let n = 0; n < procs; n++)
    log(`  p${n}: ${plan.moves.filter((m) => m.to === procDir(to, n, key)).length} rooms in, ${plan.alarms[n].length} alarms`);
  return { key, plan, laid, sources, copy };
}

/**
 * One namespace's objects laid out as planned.
 * @param {{ from?: string, to: string, procs: number, key: string, plan: ReturnType<typeof planLayout>, laid: string[], sources: string[], copy: boolean }} o
 */
function layNamespace({ from, to, procs, key, plan, laid, sources, copy }) {
  const base = sources.map((dir) => join(dir, ALARMS_FILE)).find((file) => existsSync(file)) ?? null;
  for (let n = 0; n < procs; n++) mkdirSync(procDir(to, n, key), { recursive: true });
  // only wrangler dev's directory is copied from; a room already under `to` is moved, so it is never in two places
  for (const m of plan.moves)
    for (const name of m.names) {
      if (copy && m.from === from) copyFileSync(join(m.from, name), join(m.to, name));
      else renameSync(join(m.from, name), join(m.to, name));
    }
  for (let n = 0; n < procs; n++) layAlarms(procDir(to, n, key), plan.alarms[n], base);
  // a directory past the new count keeps no alarm, so nothing wakes there if it is ever started again
  for (const dir of laid) if (!Array.from({ length: procs }, (_, n) => procDir(to, n, key)).includes(dir)) layAlarms(dir, [], null);
  return plan;
}

/** Is anything listening on 127.0.0.1:`port`? @param {number} port */
const listening = (port) =>
  new Promise((resolve) => {
    const s = createConnection({ host: '127.0.0.1', port });
    s.setTimeout(1000);
    s.once('connect', () => {
      s.destroy();
      resolve(true);
    });
    s.once('timeout', () => {
      s.destroy();
      resolve(true);
    });
    s.once('error', () => resolve(false));
  });

/** The relay ports something answers on: a relay that is still up. */
export async function openRelayPorts(publicPort = PUBLIC_PORT, doorPort = DOOR_PORT) {
  const ports = [WRANGLER_DEV_PORT];
  for (let n = 0; n < PORTS_CHECKED; n++) ports.push(publicPort + n, doorPort + n);
  const open = await Promise.all(ports.map(listening));
  return ports.filter((_, i) => open[i]);
}

/** `--name value` pairs and bare flags. @param {string[]} argv */
function argsOf(argv) {
  const out = /** @type {Record<string, string|boolean>} */ ({});
  for (let i = 0; i < argv.length; i++) {
    const m = /^--([a-z-]+)(?:=(.*))?$/.exec(argv[i]);
    if (!m) throw new Error(`unknown argument ${argv[i]}`);
    if (m[1] === 'dry-run' || m[1] === 'move') out[m[1]] = true;
    else out[m[1]] = m[2] ?? argv[++i];
  }
  return out;
}

if (isMain(import.meta.url)) {
  const a = argsOf(process.argv.slice(2));
  if (typeof a.to !== 'string') throw new Error('--to <dir> names where the processes keep their rooms');
  const open = await openRelayPorts(Number(a.port ?? PUBLIC_PORT), Number(a['door-port'] ?? DOOR_PORT));
  if (open.length && !a['dry-run']) {
    console.error(`something answers on ${open.join(', ')}: stop every relay process first`);
    process.exit(1);
  }
  migrate({
    from: typeof a.from === 'string' ? a.from : undefined,
    to: a.to,
    procs: Number(a.procs ?? process.env.RELAY_PROCS),
    uniqueKey: typeof a['unique-key'] === 'string' ? a['unique-key'] : undefined,
    move: a.move === true,
    dryRun: a['dry-run'] === true,
    log: (s) => console.log(s),
  });
  if (!a['dry-run']) console.log('done');
}
