// @ts-check
// A station in another player's caravan, worked by a visitor (actKinds.js stationFee `cv`). The caravan's owner tells
// its room what stands in it (index.js, the `caravan` frame), and the room keeps that document. A visitor's save holds
// none of those pieces, so at the fee the visitor's home asks the caravan's room once. If the visitor's character sits
// in that room and the owner's pieces hold the station, the station is free, as one in the character's own rooms is.
// A room that does not answer in time counts as a no, and the station's fee is taken.
import { CARAVAN_DECOR_KEY, PARK_TTL_MS } from '../../src/net/wire.js';
import { caravanRoomOf } from '../../src/net/privateInterior.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { decorStationOf, stationOk } from '../../src/net/stationLaw.js';
import { readCaravanDecor } from '../../src/systems/caravanVisit.js';
import { seatsCharacter } from './homeSeats.js';

/** The caravan room's door for a home's ask (index.js Room.fetch). */
export const CARAVAN_STATION_PATH = '/internal/caravan/station';
/** How long a home waits on the room, which reads only its own storage: a slow room holds the home's acts no longer. */
export const CARAVAN_STATION_WAIT_MS = 2_500;

/**
 * Whether the owner's document `kept` (the room's stored `{ at, d }`) holds station `station` at time `nowMs`. A
 * document past PARK_TTL_MS is one the room's alarm is about to forget, so it holds nothing.
 * @param {any} kept @param {string} station @param {number} nowMs
 */
export function caravanDocHoldsStation(kept, station, nowMs) {
  if (!kept || !(nowMs - (Number(kept.at) || 0) < PARK_TTL_MS)) return false;
  const wanted = decorStationOf(station);
  return (readCaravanDecor(kept.d) ?? []).some((piece) => piece.station === wanted);
}

/**
 * The caravan room's answer to a home's ask: `{ ok: true, here }`, where `here` is true when a socket of the room
 * seats realm character `ci` and the owner's pieces hold station `f`. The body is `{ ci, f }`.
 * @param {any} room the relay's Room @param {Request} request
 */
export async function caravanStationInternal(room, request) {
  const body = await request.json().catch(() => null);
  const ci = body?.ci;
  const station = body?.f;
  if (typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci) || !stationOk(station)) return Response.json({ error: 'ask' }, { status: 400 });
  if (!seatsCharacter(room, ci)) return Response.json({ ok: true, here: false });
  const kept = await room.state.storage.get(CARAVAN_DECOR_KEY);
  return Response.json({ ok: true, here: caravanDocHoldsStation(kept, station, Date.now()) });
}

/**
 * Whether the caravan whose owner's park key is `parkKey` holds station `f` while realm character `ci` sits in its room,
 * as that room answers. False for a key no caravan's room has, and for a room that fails or is slow to answer.
 * @param {any} env the relay's env @param {unknown} parkKey @param {string} ci @param {string} f
 * @returns {Promise<boolean>}
 */
export async function caravanHoldsStation(env, parkKey, ci, f) {
  const roomKey = caravanRoomOf(parkKey);
  const rooms = env?.ROOMS;
  if (!roomKey || !rooms?.idFromName || !rooms?.get) return false;
  try {
    const res = await rooms.get(rooms.idFromName(roomKey)).fetch(
      new Request(`https://relay.internal${CARAVAN_STATION_PATH}`, {
        method: 'POST',
        body: JSON.stringify({ ci, f }),
        signal: AbortSignal.timeout(CARAVAN_STATION_WAIT_MS),
      }),
    );
    const answer = res?.ok ? await res.json() : null;
    return answer?.here === true;
  } catch {
    return false;
  }
}
