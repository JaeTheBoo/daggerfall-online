// Reads the hub of Cloudflare's relay into a file, through the export door that relay is deployed with after the
// freeze (the branch feature/cloudflare-hub-export). The door answers this box's address alone, so every request goes
// out over IPv4. Each line of the file is one stored key and its value in the tagged form (infra/relay/hubCopy.js).
//
//   node infra/live-move/hubExport.mjs <relay origin> <directory>
import { mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { preferIpv4 } from './liveDatabase.mjs';
import { decodeStored } from '../relay/hubCopy.js';
import { isMain } from '../../tools/lib/isMain.mjs';

/** The door on Cloudflare's relay, and how many keys it answers a page. */
export const HUB_EXPORT_PATH = '/v1/hub/export';
export const HUB_EXPORT_PAGE = 500;
/** The file of stored keys, and the mark written once the whole hub is in it. */
export const HUB_FILE = 'hub.jsonl';
export const HUB_DONE = 'hub.done';

/**
 * Every key of the hub, a page at a time from the first, as `[key, tagged value]`.
 * @param {{ origin: string, fetchPage?: (url: string) => Promise<Response>, log?: (...words: unknown[]) => void }} o
 * @returns {Promise<Array<[string, unknown]>>}
 */
export async function readHub({ origin, fetchPage = (url) => fetch(url), log = () => {} }) {
  /** @type {Array<[string, unknown]>} */
  const entries = [];
  let after = '';
  for (;;) {
    const url = `${origin}${HUB_EXPORT_PATH}${after ? `?after=${encodeURIComponent(after)}` : ''}`;
    const response = await fetchPage(url);
    if (!response.ok) throw new Error(`the export door answered ${response.status} at ${after || 'the first key'}`);
    const page = await response.json();
    if (!Array.isArray(page?.entries)) throw new Error('the export door answered no entries');
    entries.push(...page.entries);
    log(`read ${entries.length} keys`);
    if (!page.next) return entries;
    if (page.next <= after) throw new Error(`the export door went back from ${after} to ${page.next}`);
    after = page.next;
  }
}

/**
 * How many keys of each kind (the part before the first colon), for the log: a hub with no `acct` keys was read
 * from the wrong place.
 * @param {Array<[string, unknown]>} entries
 */
export function keyKinds(entries) {
  const kinds = new Map();
  for (const [key] of entries) {
    const kind = key.includes(':') ? key.slice(0, key.indexOf(':')) : key;
    kinds.set(kind, (kinds.get(kind) ?? 0) + 1);
  }
  return [...kinds].sort((a, b) => b[1] - a[1]);
}

/** Writes the hub's keys into `directory`, the done mark last. @param {string} directory @param {Array<[string, unknown]>} entries */
export function writeHub(directory, entries) {
  mkdirSync(directory, { recursive: true, mode: 0o700 });
  const file = join(directory, HUB_FILE);
  writeFileSync(`${file}.part`, entries.map((entry) => JSON.stringify(entry)).join('\n') + (entries.length ? '\n' : ''), { mode: 0o600 });
  renameSync(`${file}.part`, file);
  writeFileSync(join(directory, HUB_DONE), `${JSON.stringify({ keys: entries.length, at: new Date().toISOString() })}\n`, { mode: 0o600 });
}

if (isMain(import.meta.url)) {
  const [origin, directory] = process.argv.slice(2);
  if (!origin || !directory) {
    console.error('node infra/live-move/hubExport.mjs <relay origin> <directory>');
    process.exit(2);
  }
  preferIpv4();
  const log = (/** @type {unknown[]} */ ...words) => console.log(new Date().toISOString(), ...words);
  const entries = await readHub({ origin: origin.replace(/\/+$/, ''), log });
  for (const [kind, count] of keyKinds(entries)) log(`${kind}: ${count}`);
  const settings = entries.find(([key]) => key === 'relaycfg');
  log("the relay's settings:", settings ? JSON.stringify(decodeStored(settings[1])) : 'none kept');
  writeHub(directory, entries);
  log(`${entries.length} keys in ${join(directory, HUB_FILE)}`);
}
