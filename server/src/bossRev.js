// @ts-check
// A character's home tells the big boss rooms that read its record (bossDoor.js) the record's revision each time it
// moves: a page's save, a fold, a gain. The room keeps the newest revision told for each character, and its door reads
// the record again only when that revision is not the one it last read: a piece sold stops with the next blow, and a
// stale blow reads the home once a change, not once a blow. A tell is never waited on: a room gone or slow holds no home.
import { cellCall } from './cellNodes.js';
import { ROOM_CALL_MS } from './relayScale.js';
import { isCellRoom, layerName, layerOf } from '../../src/net/wire.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';

/** The room's door for a home's tell (index.js Room.fetch). */
export const BOSS_REV_PATH = '/internal/boss/rev';
/** The boss rooms a home tells: the newest that read its record. A character fights in one, and a moment in two. */
export const BOSS_ROOMS_MOST = 4;
/** The characters whose told revision a room keeps: a crowded court's, and room for the ones just gone. */
export const BOSS_REVS_MOST = 512;
/** A room's key as a home may name it to tell it: a place's, a fight's or a cell's, without its layer. */
const BOSS_ROOM_RE = /^[a-z]{1,16}:[\w.:~-]{1,160}$/;
/** A revision as a home names it (characterHome.js digest16), or a test's. */
const REV_RE = /^[\w.-]{1,64}$/;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** The revisions told to `room`, by character. @param {any} room @returns {Map<string, string>} */
export const bossRevsOf = (room) => (room._bossRevs ??= new Map());

/**
 * Where character `ci` plays in `room`, `[key, layer]`, from its socket: the room its home tells. Null when no socket
 * of the room plays it. @param {any} room @param {string} ci
 */
export function bossSeatOf(room, ci) {
  const reals = typeof room?._reals === 'function' ? room._reals() : null;
  if (!reals) return null;
  for (const [, b] of reals) if (b?.ci === ci && typeof b.key === 'string' && BOSS_ROOM_RE.test(b.key)) return [b.key, layerOf(b.ly)];
  return null;
}

/** A home's tell at `room`: the revision `rev` of character `ci`'s record. @param {any} room @param {Request} request */
export async function bossRevInternal(room, request) {
  const body = await request.json().catch(() => null);
  const ci = body?.ci;
  const rev = body?.rev;
  if (typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci) || typeof rev !== 'string' || !REV_RE.test(rev)) return json({ error: 'ask' }, 400);
  const revs = bossRevsOf(room);
  revs.delete(ci);
  revs.set(ci, rev);
  if (revs.size > BOSS_REVS_MOST) revs.delete(/** @type {string} */ (revs.keys().next().value));
  return json({ ok: true });
}

/**
 * A boss room's read of the record, at the home: the room `rm` (bossSeatOf) is kept with the revision it read, the
 * newest BOSS_ROOMS_MOST. A read that named no room or got no record keeps nothing.
 * @param {Map<string, { wr: string, ly: number, rev: string }>} rooms @param {unknown} rm @param {any} answer
 */
export function bossRoomRead(rooms, rm, answer) {
  if (!Array.isArray(rm) || typeof rm[0] !== 'string' || !BOSS_ROOM_RE.test(rm[0]) || !answer?.held || typeof answer.rev !== 'string') return;
  const ly = layerOf(rm[1]);
  const name = layerName(rm[0], ly);
  rooms.delete(name);
  rooms.set(name, { wr: rm[0], ly, rev: answer.rev });
  if (rooms.size > BOSS_ROOMS_MOST) rooms.delete(/** @type {string} */ (rooms.keys().next().value));
}

/**
 * The home's record of character `ci` stands at revision `rev`: each room kept that last heard another is told, unawaited.
 * @param {any} env @param {Map<string, { wr: string, ly: number, rev: string }>} rooms @param {string} ci @param {string} rev
 * @param {(env: any, wr: string, ly: number, body: any) => Promise<any>} [send]
 */
export function bossRevTell(env, rooms, ci, rev, send = sendRoom) {
  for (const r of rooms.values()) {
    if (r.rev === rev) continue;
    r.rev = rev;
    void Promise.resolve()
      .then(() => send(env, r.wr, r.ly, { ci, rev }))
      .catch(() => null);
  }
}

/** One tell to room `wr` at layer `ly`: a cell's through the node that holds it, any other room's to its own object. */
async function sendRoom(/** @type {any} */ env, /** @type {string} */ wr, /** @type {number} */ ly, /** @type {any} */ body) {
  if (isCellRoom(wr)) return cellCall(env, wr, ly, BOSS_REV_PATH, body, ROOM_CALL_MS);
  const rooms = env?.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return null;
  return rooms.get(rooms.idFromName(layerName(wr, ly))).fetch(new Request(`https://relay.internal${BOSS_REV_PATH}`, { method: 'POST', body: JSON.stringify(body), signal: AbortSignal.timeout(ROOM_CALL_MS) }));
}
