// @ts-check
// The relay's doors for a world event's kills (src/net/eventKillLaw.js). The game server tells each kill of a held
// foe to the character's home through the Worker's door (characterHome.js gsEvDoor). A kill of a foe its page
// tagged for a world event is handed on from that door to the room that keeps the event's ledger: the cell the
// foe fell in. The ledger credits it by the setting `eventKills`: not at all (`page`), beside the page's word and
// only to compare (`log`), or in place of the page's word (`server`). A room that does not take a kill is tried
// once more; then its characters' homes are answered as failed, so the game server keeps the kill and sends it again
// (characterHome.js gsEvDoor): a home and a ledger each take an event once by its sequence.
import { eventKillOf, eventKindOfTag, EVENT_ROOM_MAX } from '../../src/net/eventKillLaw.js';
import { isCellRoom } from './relay.js';
import { eventKillsMode } from './eventKillsMode.js';
import { cellCall } from './cellNodes.js';
import { ROOM_CALL_MS } from './relayScale.js';
import { staffEventKills } from './staffEvents.js';
import { raidKills } from './raidKills.js';
import { starKills } from './starKills.js';
import { riteKills } from './riteKills.js';
import { delvePlaceOf, isDelvePlace, tellDelvePlace, delveKillsAt } from './delveKills.js';
import { colossusKills } from './colossusKills.js';

/** A room's door for the kills the Worker's door hands it. */
export const EVENT_KILLS_INTERNAL = '/internal/event/kills';
/** The most kills one call to a room carries: a batch of the game server's events at most. */
const KILLS_MAX = 128;

const json = (/** @type {any} */ o, status = 200) =>
  new Response(JSON.stringify(o), { status, headers: { 'content-type': 'application/json' } });

/** One room handed its kills: tried twice, then given up. @param {any} env @param {string} cell @param {object} body */
async function tellRoom(env, cell, body) {
  if (!isCellRoom(cell)) return tellDelvePlace(env, cell, body, EVENT_KILLS_INTERNAL);   // a Delve's dungeon, called by its room's name
  let why = 'no answer';
  for (let attempt = 0; attempt < 2; attempt++) {
    try {
      const res = await cellCall(env, cell, 0, EVENT_KILLS_INTERNAL, body, ROOM_CALL_MS);
      if (res?.ok) return true;
      why = res ? `status ${res.status}` : 'no rooms';
    } catch (e) {
      why = String(/** @type {any} */ (e)?.message ?? e);
    }
  }
  console.warn(`[event kills] ${cell} did not take its kills (${why}): kept to be sent again`);
  return false;
}

/**
 * The Worker's half: the tagged kills of one batch of the game server's events, handed to the cells they fell in.
 * Nothing is handed on under `page`, for a tag no ledger reads, or for a room that is no cell: every ledger read
 * here is a cell's. Answers how many kills were handed on; `untold` takes the character of each kill a room did not.
 * @param {any} env @param {string} producer the batch's @param {any[]} evs its events, each one valid
 * @param {number} [now] @param {Set<string>|null} [untold]
 */
export async function tellEventKills(env, producer, evs, now = Date.now(), untold = null) {
  /** @type {Map<string, any[]>} */
  const byCell = new Map();
  for (const ev of evs) {
    const kill = eventKillOf(ev);
    const place = kill ? delvePlaceOf(ev.q, kill.e) : null;   // a Delve's foe: its dungeon's room, in its page's layer
    if (place) {
      byCell.set(place, [...(byCell.get(place) ?? []), kill]);
      continue;
    }
    if (!kill || !eventKindOfTag(kill.e) || !isCellRoom(ev.q)) continue;
    byCell.set(ev.q, [...(byCell.get(ev.q) ?? []), kill]);
  }
  if (!byCell.size || (await eventKillsMode(env, now)) === 'page') return 0;
  const told = await Promise.all([...byCell].map(([cell, kills]) => tellRoom(env, cell, { p: producer, q: cell, kills }).then((ok) => (ok ? kills.length : 0))));
  [...byCell.values()].forEach((kills, i) => told[i] || kills.forEach((k) => untold?.add(k.ci)));
  return told.reduce((n, k) => n + k, 0);
}

/**
 * A room's half: the kills that fell in cell `q`, each given to its event's ledger here: a staff event's
 * (staffEvents.js) or a raid's (raidKills.js). The room reads the setting itself, so a kill and a page's word are
 * credited by one rule. @param {any} room the cell's Room (index.js) @param {Request} request
 */
export async function eventKillsInternal(room, request) {
  let body = null;
  try {
    body = await request.json();
  } catch {
    /* refused below */
  }
  const cell = body?.q;
  const delve = isDelvePlace(cell) ? await delveKillsAt(room, body) : null;   // a Delve's dungeon, not a cell
  if (delve) return json(delve, delve.ok ? 200 : 400);
  if (typeof body?.p !== 'string' || typeof cell !== 'string' || cell.length > EVENT_ROOM_MAX || !isCellRoom(cell) || !Array.isArray(body.kills)) return json({ ok: false }, 400);
  const now = Date.now();
  const mode = await eventKillsMode(room.env, now);
  if (mode === 'page') return json({ ok: true, taken: 0 });
  const kills = body.kills.slice(0, KILLS_MAX).map((/** @type {any} */ k) => eventKillOf({ ...k, k: 'kill', q: cell })).filter(Boolean);
  const of = (/** @type {string} */ kind) => kills.filter((/** @type {any} */ k) => eventKindOfTag(k.e) === kind);
  const staff = of('staff').length ? await staffEventKills(room, cell, body.p, of('staff'), mode, now) : 0;
  const raid = of('raid').length ? await raidKills(room, cell, body.p, of('raid'), mode, now) : 0;
  const star = of('star').length ? await starKills(room, cell, body.p, of('star'), mode, now) : 0;
  const rite = of('rite').length ? await riteKills(room, cell, body.p, of('rite'), mode, now) : 0;
  const colossus = of('colossus').length ? await colossusKills(room, cell, body.p, of('colossus'), mode, now) : 0;
  return json({ ok: true, taken: staff + raid + star + rite + colossus });
}
