// The game server's door to the characters in the one database. It reads a character's rows for the game server to
// hold in memory, and takes back the changes the game server made. Only the game server may knock: `allowed` checks
// each request's signature, and a request it does not pass is answered as if the door were not there.
import { readFileSync } from 'node:fs';
import { loadCharacter, applyChanges, writeCharacter } from '../../../game-server/src/store/characterStore.js';
import { mintItemId } from '../../../src/systems/item/itemIds.js';
import { openedSave } from '../../../tools/importCharacters.mjs';
import { objectPath } from './objects.mjs';

export const STORE_LOAD_PATH = '/v1/store/character/load';
export const STORE_SAVE_PATH = '/v1/store/character/save';
export const STORE_PATHS = new Set([STORE_LOAD_PATH, STORE_SAVE_PATH]);
/** The most one request's body may be, bytes: a save that carries a character's largest parts. */
export const STORE_BODY_MAX = 16 * 1024 * 1024;
const ID_RE = /^r[0-9a-f]{20}$/;

const json = (/** @type {unknown} */ body, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json', 'cache-control': 'no-store' } });

/**
 * A character's rows. While the page still saves a character as one object, that object is the truth and its row in
 * `realm_characters` says how new it is: rows that are missing or of another save are written again from it first.
 * Where the game server is the one that saves (`writes`), the rows are the truth once they are there, and only a
 * character that has none yet is taken over from its save. Null where the realm has no such character.
 * @param {any} raw the database's own handle @param {string} objects the objects' folder @param {string} id @param {boolean} [writes]
 */
export function characterRows(raw, objects, id, writes = false) {
  const held = raw.prepare('SELECT player, seq, obj, dead_at, updated_at FROM realm_characters WHERE id = ?').get(id);
  if (!held) return null;
  const rows = raw.prepare('SELECT seq FROM characters WHERE char_id = ?').get(id);
  if ((!rows || (!writes && rows.seq !== held.seq)) && typeof held.obj === 'string') {
    let save = null;
    try {
      save = openedSave(readFileSync(objectPath(objects, held.obj)));
    } catch {
      save = null;
    }
    if (!save || typeof save !== 'object' || Array.isArray(save)) return rows ? loadCharacter(raw, id) : null;
    writeCharacter(raw, { charId: id, player: String(held.player), save, seq: Number(held.seq) || 0, savedAt: Math.floor(Number(held.updated_at) || 0), deadAt: held.dead_at == null ? null : Number(held.dead_at) }, { mint: mintItemId });
  }
  return loadCharacter(raw, id);
}

/** A character as the door sends it: its packed parts as text. @param {NonNullable<ReturnType<typeof loadCharacter>>} c */
const sent = (c) => ({ ...c, parts: c.parts.map((p) => ({ ...p, data: Buffer.from(p.data.buffer, p.data.byteOffset, p.data.byteLength).toString('base64') })) });

/**
 * The door. Answers a Response, or null for a path that is not its own. `writes` says the game server is the one
 * that saves characters: while the page's own saves still are, a save here is refused, so the two never both write.
 * @param {{ raw: any, objects: string, allowed: (body: Uint8Array, request: Request) => Promise<boolean>, writes?: boolean }} at
 * @param {Request} request
 */
export async function storeDoor({ raw, objects, allowed, writes = false }, request) {
  const path = new URL(request.url).pathname;
  if (!STORE_PATHS.has(path)) return null;
  const hidden = () => json({ error: 'not-found' }, 404);
  if (request.method !== 'POST') return hidden();
  if (Number(request.headers.get('content-length') ?? 0) > STORE_BODY_MAX) return hidden();
  const body = new Uint8Array(await request.arrayBuffer());
  if (body.byteLength > STORE_BODY_MAX || !(await allowed(body, request))) return hidden();
  let asked = null;
  try {
    asked = JSON.parse(new TextDecoder().decode(body));
  } catch {
    asked = null;
  }
  const id = asked?.id;
  if (typeof id !== 'string' || !ID_RE.test(id)) return json({ error: 'body' }, 400);
  if (path === STORE_LOAD_PATH) {
    const c = characterRows(raw, objects, id, writes);
    return c ? json({ ok: true, character: sent(c) }) : json({ error: 'no-character' }, 404);
  }
  if (!writes) return json({ error: 'store-read-only' }, 403);
  if (!Number.isSafeInteger(asked.base) || !Number.isSafeInteger(asked.changes?.n) || asked.changes.n <= asked.base) return json({ error: 'body' }, 400);
  return applyChanges(raw, id, asked.base, asked.changes) ? json({ ok: true }) : json({ error: 'stale' }, 409);
}
