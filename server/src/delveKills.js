// @ts-check
// A Delve's kills as the game server tells them (src/net/eventKillLaw.js). A site's foe carries its plan, its site, the
// wave it was stood for and the layer of the room its page stands in, and the captain its page's naming (`er`). Its
// kill names the dungeon's room, which is no cell, so the Worker's door (eventKills.js) calls that room's layer by
// name. Under `server` a kill is the site's ledger's: a wave's death on its own wave, and the captain's fall
// (delveLaw.js foldDelveKill); a word says neither (delveRoom.js delveFrame). Under `log` the wave's deaths are
// counted beside the machine's word, and a count that differs is logged once.
import { delveOfKillTag, foldDelveKill, DELVE_ENDS, DP } from '../../src/net/delve/delveLaw.js';
import { eventKillOf, eventKindOfTag, eventKillFresh, eventTally, eventDisagreement, EVENT_ROLE_NAMED, EVENT_ROOM_MAX } from '../../src/net/eventKillLaw.js';
import { isWorldRoom, layerName, LAYERS_MAX } from './relay.js';
import { eventKillsMode } from './eventKillsMode.js';
import { ROOM_CALL_MS } from './relayScale.js';
import { delveOf, recOf, settle, endAttempt } from './delveRoom.js';

/** The most kills one call to a dungeon's room carries: a batch of the game server's events at most. */
const DELVE_KILLS_MAX = 128;
const LAYERED = /^(.+?)(?:#([1-9]))?$/;

/** The room a Delve's kill is for: its dungeon's room `q` in the layer its tag names, or null for any other kill.
 *  @param {unknown} q @param {unknown} tag */
export function delvePlaceOf(q, tag) {
  const t = eventKindOfTag(tag) === 'delve' ? delveOfKillTag(tag) : null;
  if (!t || typeof q !== 'string' || !q.startsWith('dungeon:') || !isWorldRoom(q) || t.ly >= LAYERS_MAX) return null;
  return layerName(q, t.ly);
}
/** Whether a name is a dungeon's room or one of its layers. @param {unknown} name */
export function isDelvePlace(name) {
  const m = typeof name === 'string' && name.length <= EVENT_ROOM_MAX + 2 ? LAYERED.exec(name) : null;
  return !!m && m[1].startsWith('dungeon:') && isWorldRoom(m[1]) && (m[2] == null || Number(m[2]) < LAYERS_MAX);
}

/** The Worker's call to a dungeon's room: tried twice, then given up, as a cell is (eventKills.js tellRoom).
 *  @param {any} env @param {string} name @param {object} body @param {string} path the rooms' door for kills */
export async function tellDelvePlace(env, name, body, path) {
  const rooms = env?.ROOMS;
  let why = 'no rooms';
  for (let attempt = 0; attempt < 2 && rooms?.idFromName && rooms?.get; attempt++) {
    try {
      const res = await rooms.get(rooms.idFromName(name)).fetch(new Request(`https://relay.internal${path}`, { method: 'POST', body: JSON.stringify(body), signal: AbortSignal.timeout(ROOM_CALL_MS) }));
      if (res?.ok) return true;
      why = `status ${res?.status}`;
    } catch (e) {
      why = String(/** @type {any} */ (e)?.message ?? e);
    }
  }
  console.warn(`[event kills] ${name} did not take its kills (${why}): kept to be sent again`);
  return false;
}

/**
 * A dungeon room's half: the kills of one batch at its sites. Answers the door's reply.
 * @param {any} room the dungeon's Room (index.js) @param {any} body `{ p, q, kills }`
 */
export async function delveKillsAt(room, body) {
  if (typeof body?.p !== 'string' || !Array.isArray(body.kills)) return { ok: false };
  const now = Date.now();
  const mode = await eventKillsMode(room.env, now);
  if (mode === 'page') return { ok: true, taken: 0 };
  const q = String(body.q).replace(/#\d$/, '');
  const kills = body.kills
    .slice(0, DELVE_KILLS_MAX)
    .map((/** @type {any} */ k) => eventKillOf({ ...k, k: 'kill', q }))
    .filter((/** @type {any} */ k) => k && eventKindOfTag(k.e) === 'delve');
  return { ok: true, taken: await delveKills(room, body.p, kills, mode, now) };
}

/**
 * The kills at this room's sites, each once a ledger, folded by the setting. Answers how many were taken.
 * @param {any} room @param {string} producer @param {any[]} kills @param {string} mode `log` or `server` @param {number} now
 */
export async function delveKills(room, producer, kills, mode, now) {
  const dv = await delveOf(room);
  let taken = 0;
  for (const kill of kills) {
    const t = delveOfKillTag(kill.e);
    const P = t ? dv.plans.get(t.h) : null;
    const site = P && t ? P.sites.get(t.i) : null;
    const rec = site && t ? recOf(P, t.i) : null;
    const led = rec?.led;
    if (!t || !led || led.p === DP.won || !eventKillFresh(led, producer, kill)) continue;
    taken++;
    const chief = kill.r === EVENT_ROLE_NAMED;
    if (mode === 'server') {
      const { ev, moved } = foldDelveKill(led, t.w, chief, now);
      if (ev.some((e) => DELVE_ENDS.includes(e.k))) endAttempt(rec, ev, now);
      await settle(room, P, site, rec, ev, moved, null, '', now);
      continue;
    }
    const sk = eventTally(led);
    if (sk.w !== led.w) Object.assign(sk, { w: led.w, kn: 0 });
    if (!chief && led.p === DP.wave && t.w === led.w) sk.kn = Math.min((sk.kn | 0) + 1, led.wz);
    const line = eventDisagreement(led, `wave ${led.w}`, led.kn, sk.kn, now);
    if (line) console.log(`[event kills] delve ${t.h}.${t.i}: ${line}`);
    await settle(room, P, site, rec, [], false, null, '', now);
  }
  return taken;
}
