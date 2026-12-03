#!/usr/bin/env node
// Which parts of a deploy the files changed since a commit move, so a deploy skips a part none of its files moved.
// The client is the page every copy of the game loads, the desktop app and the private relay the game carries. The
// server is the services a box runs and the box's own scripts. A path may move both. A path this file cannot place
// moves the client, and a commit it cannot read moves both, so a skipped part is never a guess.
//   node infra/realm/deployParts.mjs <commit>               client= and server=, for the files changed since it
//   node infra/realm/deployParts.mjs --page-after <commit>  the commit the page is built from once this one deploys
// The other end is always the checked-out commit: its import graph says which shared modules each part reaches.
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { importClosure } from '../../tools/lib/importGraph.mjs';
import { isMain } from '../../tools/lib/isMain.mjs';
import { EVERY_SERVICE_READS, SERVICES, commitFiles, patternTest, serviceFingerprint } from './runningCode.mjs';

/** Folders the client is never built from. A module in one still moves the client when the client imports it. */
export const NOT_CLIENT_FOLDERS = Object.freeze([
  '.claude/',
  '.github/',
  'bible/',
  'game-server/',
  'infra/',
  'server/',
  'server-account/',
  'test/',
  'tools/',
]);

/** Files at the root the client is never built from: the repository's own documents and the checkers' settings. */
const NOT_CLIENT_ROOT_FILE = /^(?:[^/]+\.md|LICENSE|\.gitignore|\.git-blame-ignore-revs|\.prettierignore|\.prettierrc\.json|eslint\.config\.js)$/;

/**
 * Files outside the client's folders that the client is built from all the same: the packages the private relay is
 * bundled with (scripts/privateRelay.mjs), and the workflows that build and publish the page and the desktop app.
 */
export const CLIENT_READS = Object.freeze([
  'server/package.json',
  'server/package-lock.json',
  '.github/workflows/deploy.yml',
  '.github/workflows/release-desktop.yml',
]);

/** The module the private relay is bundled from, which the game carries (scripts/privateRelay.mjs). */
const PRIVATE_RELAY_ENTRY = 'server/src/index.js';

/** Folders the server's deploy takes whole: the box's scripts and each service's own folder. */
export const SERVER_FOLDERS = Object.freeze(['infra/', 'server/', 'server-account/', 'game-server/']);

/** Files outside those folders that the server's deploy runs: its workflow, and the shop's ways to pay it turns on. */
export const SERVER_READS = Object.freeze(['.github/workflows/deploy.yml', 'tools/stripeMethods.mjs']);

/** Each service's data patterns, as tests of a path: a deleted data file moves its service too. */
const SERVICE_DATA_TESTS = Object.values(SERVICES).flatMap((service) => service.data.map(patternTest));

/** Whether a path is a JavaScript module the import graph can walk. @param {string} path */
const isModule = (path) => /\.m?js$/.test(path);

/** Whether a path lies outside every folder and root file the client is never built from. @param {string} path */
export const inClientFolders = (path) =>
  !NOT_CLIENT_FOLDERS.some((folder) => path.startsWith(folder)) && !NOT_CLIENT_ROOT_FILE.test(path);

/**
 * @typedef {{ client: Set<string>, server: Set<string>, serverUnknown: string[] }} PartModules the modules each part
 *   reaches at a commit, and the files whose import() names its module only at run time, which no walk can follow
 */

/**
 * The modules each part reaches at a commit. The client starts from every module of its folders and from the private
 * relay. The server starts from each service's entries (runningCode.mjs) and from every module of the box's scripts.
 * @param {{ files: Map<string, string>, read: (file: string) => string | null }} commit what the commit holds, and a
 *   file's text from the checkout (null when the checkout has no such file)
 * @returns {PartModules}
 */
export function partModules({ files, read }) {
  const paths = [...files.keys()];
  const readOrEmpty = (file) => read(file) ?? '';
  const clientEntries = [...paths.filter((path) => isModule(path) && inClientFolders(path)), PRIVATE_RELAY_ENTRY];
  const client = new Set(importClosure(clientEntries, { read: readOrEmpty }));
  const server = new Set();
  const serverUnknown = [];
  for (const service of Object.values(SERVICES)) {
    const { held, missing, dynamic } = serviceFingerprint(service, { files, read });
    for (const path of [...held, ...missing]) server.add(path);
    serverUnknown.push(...dynamic);
  }
  const boxScripts = paths.filter((path) => isModule(path) && path.startsWith('infra/'));
  for (const path of importClosure([...boxScripts, ...SERVER_READS.filter(isModule)], { read: readOrEmpty })) server.add(path);
  return { client, server, serverUnknown };
}

/**
 * Whether one changed path moves the client, the server, or both.
 * @param {string} path @param {PartModules} modules
 * @returns {{ client: boolean, server: boolean }}
 */
export function partsOfPath(path, modules) {
  const client = inClientFolders(path) || modules.client.has(path) || CLIENT_READS.includes(path);
  const server =
    modules.serverUnknown.length > 0 ||
    modules.server.has(path) ||
    SERVER_FOLDERS.some((folder) => path.startsWith(folder)) ||
    SERVER_READS.includes(path) ||
    EVERY_SERVICE_READS.includes(path) ||
    SERVICE_DATA_TESTS.some((matches) => matches(path));
  return { client, server };
}

/**
 * The changed paths that move each part. A part with none is the same at both commits.
 * @param {string[]} changedPaths @param {PartModules} modules
 * @returns {{ client: string[], server: string[] }}
 */
export function partsMoved(changedPaths, modules) {
  const moved = { client: [], server: [] };
  for (const path of changedPaths) {
    const parts = partsOfPath(path, modules);
    if (parts.client) moved.client.push(path);
    if (parts.server) moved.server.push(path);
  }
  return moved;
}

/** A git command's output in the working folder, or null when git refuses it. @param {string[]} args */
function gitOutput(args) {
  try {
    return execFileSync('git', args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], maxBuffer: 512 * 1024 * 1024 });
  } catch {
    return null;
  }
}

/** A commit's full id when this clone holds it, or null. @param {string} commit */
export function knownCommit(commit) {
  if (!/^[0-9a-f]{7,40}$/.test(commit)) return null;
  return gitOutput(['rev-parse', '--verify', '--quiet', `${commit}^{commit}`])?.trim() || null;
}

/**
 * The paths that differ between a commit and the checked-out one. A rename is its old path and its new one.
 * @param {string} commit a commit this clone holds
 */
export function pathsChangedSince(commit) {
  const listing = gitOutput(['diff', '--name-only', '--no-renames', '-z', commit, 'HEAD']);
  if (listing === null) throw new Error(`git could not compare ${commit} with HEAD`);
  return listing.split('\0').filter(Boolean);
}

/**
 * What the checked-out commit moves since `from`: every part when `from` is empty or not a commit this clone holds.
 * @param {string} from
 * @returns {{ from: string | null, changed: string[], client: string[], server: string[] }}
 */
export function partsMovedSince(from) {
  const fromCommit = knownCommit(from);
  if (fromCommit === null) return { from: null, changed: [], client: ['*'], server: ['*'] };
  const changed = pathsChangedSince(fromCommit);
  if (changed.length === 0) return { from: fromCommit, changed, client: [], server: [] };
  const read = (file) => (existsSync(file) ? readFileSync(file, 'utf8') : null);
  return { from: fromCommit, changed, ...partsMoved(changed, partModules({ files: commitFiles(), read })) };
}

/**
 * The commit the page is built from once the checked-out commit deploys: the page's own while no file the client is
 * built from changed since it, else the checked-out one.
 * @param {{ from: string | null, client: string[] }} moved what partsMovedSince said of the page's commit
 * @param {string} head the checked-out commit
 */
export const pageCommitAfter = (moved, head) => (moved.from !== null && moved.client.length === 0 ? moved.from : head);

/** A part's line for a person: how many changed files move it, and the first few. @param {string} part @param {string[]} paths */
function partSaid(part, paths) {
  if (paths.length === 0) return `${part}: stays, none of its files changed`;
  const shown = paths.slice(0, 5).join(', ');
  return `${part}: moves, ${paths.length} of its files changed (${shown}${paths.length > 5 ? ', ...' : ''})`;
}

if (isMain(import.meta.url)) {
  const pageAfter = process.argv[2] === '--page-after';
  const from = (pageAfter ? process.argv[3] : process.argv[2]) ?? '';
  const moved = partsMovedSince(from);
  if (pageAfter) {
    const head = gitOutput(['rev-parse', 'HEAD'])?.trim();
    if (!head) throw new Error('this folder is no git checkout');
    console.log(pageCommitAfter(moved, head));
  } else {
    console.log(`client=${moved.client.length > 0}`);
    console.log(`server=${moved.server.length > 0}`);
  }
  if (moved.from === null) {
    console.error(`'${from}' is no commit this clone holds: every part moves`);
  } else {
    console.error(`since ${moved.from}, ${moved.changed.length} files changed`);
    console.error(partSaid('client', moved.client));
    console.error(partSaid('server', moved.server));
  }
}
