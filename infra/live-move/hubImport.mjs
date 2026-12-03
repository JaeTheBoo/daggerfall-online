// Writes the copy of Cloudflare's hub (hubExport.mjs) into the hub of the relay on this box, through the relay's door
// (infra/relay/relayEntry.js). It adds each Abyss Dungeon lane's highest slot that live's database counted a kill on:
// the box's hub would otherwise number its Hollows from 1 again, and a Hollow numbered as an old one pays no spoils to
// anyone who broke the old one. A hub that serves accounts already is refused unless --force.
//
//   node infra/live-move/hubImport.mjs <hub directory> <live database> <relay env file> [--force]
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { HUB_IMPORT_PATH, HUB_IMPORT_REQUEST_MAX, encodeStored, decodeStored } from '../relay/hubCopy.js';
import { KEY_HEADER } from '../relay/relayRooms.js';
import { DOOR_PORT } from '../relay/relayConfig.mjs';
import { SD_LANE_SPAN, SD_SLOT_KEY, sdLaneKey } from '../../src/net/wire.js';
import { HUB_FILE, HUB_DONE } from './hubExport.mjs';
import { isMain } from '../../tools/lib/isMain.mjs';

/** The first relay process's door: any process takes a hub request to the one that holds the hub. */
export const HUB_DOOR = `http://127.0.0.1:${DOOR_PORT}`;

/**
 * Each Abyss Dungeon lane's highest slot live's database counted a kill on, as the hub's keys name them.
 * @param {string} databasePath
 * @returns {Map<string, number>}
 */
export function abyssSlotFloors(databasePath) {
  const database = new DatabaseSync(databasePath, { readOnly: true });
  try {
    if (!database.prepare("SELECT 1 FROM sqlite_master WHERE name = 'sd_kills'").get()) return new Map();
    const rows = database.prepare(`SELECT CAST(slot / ${SD_LANE_SPAN} AS INTEGER) AS lane, MAX(slot) AS top FROM sd_kills GROUP BY lane`).all();
    return new Map(rows.map((row) => [sdLaneKey(SD_SLOT_KEY, Number(row.lane)), Number(row.top)]));
  } finally {
    database.close();
  }
}

/**
 * The hub's entries with each floor laid in: a slot the hub kept stands if it is higher.
 * @param {Array<[string, unknown]>} entries @param {Map<string, number>} floors
 * @returns {Array<[string, unknown]>}
 */
export function withSlotFloors(entries, floors) {
  const merged = entries.map(([key, value]) => {
    if (!floors.has(key)) return /** @type {[string, unknown]} */ ([key, value]);
    const kept = decodeStored(value);
    const floor = /** @type {number} */ (floors.get(key));
    return /** @type {[string, unknown]} */ ([key, encodeStored(Number.isSafeInteger(kept) && /** @type {number} */ (kept) > floor ? kept : floor)]);
  });
  const named = new Set(entries.map(([key]) => key));
  for (const [key, floor] of floors) if (!named.has(key)) merged.push([key, encodeStored(floor)]);
  return merged;
}

/** The hub's copy as hubExport.mjs wrote it, or null where no whole copy was taken. @param {string} directory */
export function readHubCopy(directory) {
  if (!existsSync(join(directory, HUB_DONE))) return null;
  return readFileSync(join(directory, HUB_FILE), 'utf8')
    .split('\n')
    .filter(Boolean)
    .map((line) => /** @type {[string, unknown]} */ (JSON.parse(line)));
}

/** The door's key from the relay's env file. @param {string} envFile */
export function relayKeyOf(envFile) {
  const key = /^RELAY_PEER_KEY=(.+)$/m.exec(readFileSync(envFile, 'utf8'))?.[1]?.trim();
  if (!key) throw new Error(`${envFile} names no RELAY_PEER_KEY`);
  return key;
}

/**
 * Sends the entries to the hub, a request at a time, once the hub is seen not to serve accounts yet (or `force`).
 * @param {{ entries: Array<[string, unknown]>, key: string, door?: string, force?: boolean, post?: (url: string, init: RequestInit) => Promise<Response>, log?: (...words: unknown[]) => void }} o
 */
export async function importHub({ entries, key, door = HUB_DOOR, force = false, post = (url, init) => fetch(url, init), log = () => {} }) {
  const send = async (/** @type {unknown} */ body) => {
    const response = await post(`${door}${HUB_IMPORT_PATH}`, { method: 'POST', headers: { 'content-type': 'application/json', [KEY_HEADER]: key }, body: JSON.stringify(body) });
    const answer = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(`the relay's door answered ${response.status} ${JSON.stringify(answer)}`);
    return answer;
  };
  const { serving } = await send({ check: true });
  if (serving && !force) throw new Error("the box's hub serves accounts already: pass --force to write over it");
  let put = 0;
  for (let start = 0; start < entries.length; start += HUB_IMPORT_REQUEST_MAX) {
    put += (await send({ entries: entries.slice(start, start + HUB_IMPORT_REQUEST_MAX), force: true })).put ?? 0;
    log(`${put} of ${entries.length} keys in the hub`);
  }
  return put;
}

/** Waits for the relay's door to answer, up to `seconds`. @param {string} key */
async function doorUp(key, seconds = 120) {
  for (let waited = 0; waited < seconds; waited += 2) {
    const up = await fetch(`${HUB_DOOR}/__dfo/health`, { headers: { [KEY_HEADER]: key } }).then((r) => r.ok, () => false);
    if (up) return;
    await new Promise((resolve) => setTimeout(resolve, 2000));
  }
  throw new Error(`the relay's door at ${HUB_DOOR} did not answer`);
}

if (isMain(import.meta.url)) {
  const words = process.argv.slice(2);
  const force = words.includes('--force');
  const [directory, databasePath, envFile] = words.filter((word) => word !== '--force');
  if (!directory || !databasePath || !envFile) {
    console.error('node infra/live-move/hubImport.mjs <hub directory> <live database> <relay env file> [--force]');
    process.exit(2);
  }
  const log = (/** @type {unknown[]} */ ...said) => console.log(new Date().toISOString(), ...said);
  const copy = readHubCopy(directory);
  if (!copy) log(`no whole copy of the hub in ${directory}: only the Abyss Dungeons' slots go in`);
  const floors = abyssSlotFloors(databasePath);
  for (const [slotKey, floor] of floors) log(`${slotKey}: at least ${floor}`);
  const entries = withSlotFloors(copy ?? [], floors);
  const key = relayKeyOf(envFile);
  await doorUp(key);
  const put = await importHub({ entries, key, force, log });
  log(`${put} keys in the hub`);
}
