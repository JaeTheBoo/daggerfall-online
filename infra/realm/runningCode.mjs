#!/usr/bin/env node
// The files each of a box's services runs, and one fingerprint of them, so a deploy restarts only the services whose
// own files changed (realm-stack.sh). Restarting the relay drops every player, and restarting the game server stops
// its judge until its room workers are up, so a merge that touched neither must restart neither.
// A service's files are what its entries import (tools/lib/importGraph.mjs), the files it reads as data, and the lock
// files, since a dependency can change any service. Each is taken as the checked-out commit holds it. A file the commit
// does not hold, such as a generated one, is left out. An import() that names its module only at run time makes the
// fingerprint `unknown`, which realm-stack.sh restarts on.
//   node infra/realm/runningCode.mjs                 each service and its fingerprint, one a line
//   node infra/realm/runningCode.mjs --list gs       the files behind one service's fingerprint
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { importClosure } from '../../tools/lib/importGraph.mjs';
import { isMain } from '../../tools/lib/isMain.mjs';

/**
 * What each service runs. `entries` are the modules it starts from (a pattern ending in `.js` takes every such file
 * it matches). `data` are the files it reads that no import names. Patterns are git's: `*` crosses folders, and a
 * trailing `/` takes the whole folder. `dependencyImports` are files whose run-time import() loads a dependency from
 * node_modules alone, which the lock files already cover.
 */
export const SERVICES = Object.freeze({
  relay: Object.freeze({
    entries: Object.freeze(['infra/relay/relayEntry.js', 'infra/relay/relayConfig.mjs']),
    data: Object.freeze([]),
    dependencyImports: Object.freeze([]),
  }),
  accounts: Object.freeze({
    // run.mjs reads entry.js and storeHop.js as text into the workerd config it writes, and the store applies the
    // migrations as it starts
    entries: Object.freeze(['infra/accounts/run.mjs', 'infra/accounts/entry.js', 'infra/accounts/storeHop.js', 'server-account/src/index.js']),
    data: Object.freeze(['server-account/migrations/']),
    // it loads wrangler's API and miniflare by the paths it resolves them to
    dependencyImports: Object.freeze(['infra/accounts/run.mjs']),
  }),
  gs: Object.freeze({
    // every module under its source is an entry: the room and judge workers start from files no import names
    entries: Object.freeze(['game-server/src/*.js']),
    data: Object.freeze(['game-server/', 'server/wrangler.toml', 'vendor/roads-hazelnut/', 'vendor/*/WorldDataPack/', 'vendor/*/DungeonPack/']),
    dependencyImports: Object.freeze([]),
  }),
});

/** The files every service reads: a changed dependency can change any of them. */
export const EVERY_SERVICE_READS = Object.freeze(['package-lock.json', 'server/package-lock.json']);

/** A git pattern as a test of a path: `*` crosses folders, and a trailing `/` takes everything under it. @param {string} pattern */
export function patternTest(pattern) {
  const escaped = pattern.replace(/[.+?^${}()|[\]\\]/g, '\\$&').replace(/\*/g, '.*');
  const whole = pattern.endsWith('/') ? new RegExp(`^${escaped}`) : new RegExp(`^${escaped}$`);
  return (path) => whole.test(path);
}

/**
 * Every file of a commit with its blob id, as `git ls-tree` gives them.
 * @param {string} commit @param {string} [cwd] @returns {Map<string, string>}
 */
export function commitFiles(commit = 'HEAD', cwd = process.cwd()) {
  const listing = execFileSync('git', ['ls-tree', '-r', '-z', '--full-tree', commit], { cwd, encoding: 'utf8', maxBuffer: 512 * 1024 * 1024 });
  const files = new Map();
  for (const entry of listing.split('\0')) {
    const tab = entry.indexOf('\t');
    if (tab < 0) continue;
    const [, type, blob] = entry.slice(0, tab).split(' ');
    if (type === 'blob') files.set(entry.slice(tab + 1), blob);
  }
  return files;
}

/**
 * The files behind one service and its fingerprint: the sha256 of each held file's path and blob id, in path order,
 * or `unknown` when an import() outside its dependency imports names its module only at run time.
 * @param {{ entries: readonly string[], data: readonly string[], dependencyImports: readonly string[] }} service
 * @param {{ files: Map<string, string>, read: (file: string) => string | null }} commit what the commit holds, and a
 *   file's text from the checkout (null when the checkout has no such file)
 * @returns {{ fingerprint: string, held: string[], missing: string[], dynamic: string[] }}
 */
export function serviceFingerprint(service, { files, read }) {
  const paths = [...files.keys()];
  const entries = service.entries.flatMap((pattern) => (pattern.includes('*') ? paths.filter(patternTest(pattern)) : [pattern]));
  const dynamic = [];
  const missing = [];
  const code = importClosure(entries, {
    read: (file) => {
      const text = read(file);
      if (text === null) missing.push(file);
      return text ?? '';
    },
    onDynamic: (file) => {
      if (!service.dependencyImports.includes(file)) dynamic.push(file);
    },
  });
  const data = service.data.flatMap((pattern) => paths.filter(patternTest(pattern)));
  const held = [...new Set([...code, ...data, ...EVERY_SERVICE_READS])].filter((path) => files.has(path)).sort();
  for (const path of code) if (!files.has(path) && !missing.includes(path)) missing.push(path);
  const hash = createHash('sha256');
  for (const path of held) hash.update(`${path} ${files.get(path)}\n`);
  return { fingerprint: dynamic.length > 0 ? 'unknown' : hash.digest('hex'), held, missing, dynamic };
}

/** A file's text from the checkout in the working folder, or null. @param {string} file */
const readCheckout = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : null);

if (isMain(import.meta.url)) {
  const files = commitFiles();
  const listed = process.argv[2] === '--list' ? process.argv[3] : null;
  if (listed !== null && !Object.hasOwn(SERVICES, listed)) {
    console.error(`--list takes one of: ${Object.keys(SERVICES).join(', ')}`);
    process.exit(1);
  }
  for (const [name, service] of Object.entries(SERVICES)) {
    if (listed !== null && name !== listed) continue;
    const { fingerprint, held, missing, dynamic } = serviceFingerprint(service, { files, read: readCheckout });
    if (listed === null) {
      console.log(`${name} ${fingerprint}`);
      for (const file of dynamic) console.error(`${name}: ${file} names a module only at run time, so its fingerprint is unknown`);
      continue;
    }
    for (const path of held) console.log(`${files.get(path)} ${path}`);
    for (const path of missing) console.log(`(not in the commit) ${path}`);
    for (const path of dynamic) console.log(`(names a module at run time) ${path}`);
    console.log(`${name} ${fingerprint}: ${held.length} files`);
  }
}
