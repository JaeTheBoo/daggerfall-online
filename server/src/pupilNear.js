// @ts-check
// A pupil outside the rooms a game server runs. With a checkpoint, a training and a lesson the page names the relay
// room it stands in, and its home asks that room once whether a partner who mentors it stands there (gsKin.js
// pupilNearInternal). The answer holds as a seat's pupil state does, SEAT_QUIET_MS, and a seat that plays the
// character wins over it. A home asks no oftener than NEAR_ASK_MS and waits no longer than NEAR_WAIT_MS, so a slow
// room holds the home's queue that long at most.
import { cellCall } from './cellNodes.js';
import { isCellRoom, isWorldRoom, layerOf, layerName } from '../../src/net/wire.js';
import { PUPIL_ACTS } from '../../src/net/realm/actKinds.js';
import { seatPlays, SEAT_QUIET_MS } from '../../src/net/realm/ownSeats.js';

/** The room's door for a home's ask (index.js Room.fetch). */
export const PUPIL_NEAR_PATH = '/internal/pupil/near';
/** How soon a home asks again: as often as a game server's seat asks the relay (game-server/src/seatKin.js KIN_ASK_MS). */
export const NEAR_ASK_MS = 30_000;
/** How long a home waits on the room, which waits on the hub within it (gsKin.js NEAR_HUB_MS). */
export const NEAR_WAIT_MS = 2_500;
/** The highest mentor level an answer may name (ownSeats.js seatEventValid). */
const LEVEL_MAX = 1000;

/** @type {WeakMap<object, { ml: number, at: number }>} each owned copy's last answer, and when it was asked */
const heard = new WeakMap();

/** The room a frame names, `{ wr, ly }`: a cell or a place, and its layer. Null for none. @param {any} m */
export function roomNamed(m) {
  const wr = m?.wr;
  if (typeof wr !== 'string' || !(isCellRoom(wr) || isWorldRoom(wr))) return null;
  return { wr, ly: layerOf(m.ly) };
}

/**
 * A checkpoint's or an act's ask, at the home of held character `h`: the room frame `m` names is asked once whether a
 * mentor stands by. None is asked while a seat plays the character, for an act no mentor goes with, or within
 * NEAR_ASK_MS of the last ask. A frame that names no room leaves no answer.
 * @param {any} env @param {any} h @param {any} m @param {number} [nowMs]
 */
export async function nearAsked(env, h, m, nowMs = Date.now()) {
  const o = h?.owned;
  if (!o || (m?.t === 'do' && !PUPIL_ACTS.includes(m.k)) || seatPlays(o, nowMs)) return;
  const was = heard.get(o);
  if (was && nowMs - was.at < NEAR_ASK_MS) return;
  const room = roomNamed(m);
  if (!room) return void heard.delete(o);
  heard.set(o, { ml: await within(roomMentor(env, room, h.id), NEAR_WAIT_MS, 0), at: nowMs });
}

/**
 * The mentor's level the room's last answer names for owned copy `o`, while no seat plays it and for SEAT_QUIET_MS
 * after the ask, else 0. @param {any} o @param {number} [nowMs]
 */
export function nearMentor(o, nowMs = Date.now()) {
  const n = o ? heard.get(o) : null;
  return n && !seatPlays(o, nowMs) && nowMs - n.at <= SEAT_QUIET_MS ? n.ml : 0;
}

/**
 * The room's answer for character `ci`: a cell's from the node that holds it, a place's from its own object.
 * @param {any} env @param {{ wr: string, ly: number }} room @param {string} ci
 */
async function roomMentor(env, { wr, ly }, ci) {
  const body = { ci, wr };
  const rooms = env?.ROOMS;
  try {
    const res = isCellRoom(wr)
      ? await cellCall(env, wr, ly, PUPIL_NEAR_PATH, body, NEAR_WAIT_MS)
      : rooms?.idFromName && rooms?.get
        ? await rooms.get(rooms.idFromName(layerName(wr, ly))).fetch(
            new Request(`https://relay.internal${PUPIL_NEAR_PATH}`, {
              method: 'POST',
              body: JSON.stringify(body),
              signal: AbortSignal.timeout(NEAR_WAIT_MS),
            }),
          )
        : null;
    const a = res?.ok ? await res.json() : null;
    return Number.isSafeInteger(a?.ml) && a.ml >= 1 && a.ml <= LEVEL_MAX ? a.ml : 0;
  } catch {
    return 0;
  }
}

/** `p`'s value, or `none` once `ms` pass first. @template T @param {Promise<T>} p @param {number} ms @param {T} none */
function within(p, ms, none) {
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  const late = new Promise((resolve) => {
    timer = setTimeout(() => resolve(none), ms);
  });
  return Promise.race([p, late]).finally(() => clearTimeout(timer));
}
