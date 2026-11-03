// The relay as our boxes run it: server/src/index.js unchanged, with env.ROOMS reaching rooms in the
// other processes (relayRooms.js) and env.METRICS kept in memory. Each process answers its peers on
// the /__dfo/ door; the config's public socket strips the key, so nothing from outside opens it.
// Only named exports a Worker may have live here: workerd reads each one as an entrypoint.
import relay, { Room as RelayRoom } from '../../server/src/index.js';
import { boxOf, crossRooms, roomDoor, sameKey, PointLog, DOOR_PATH, METRICS_PATH, HEALTH_PATH, KEY_HEADER } from './relayRooms.js';

/** One log a process: every room in it writes here. */
const points = new PointLog();
/** The env each request and room sees, made once for each env the runtime hands in. */
const boxEnvs = new WeakMap();
/** One ROOMS a namespace, so the relay's caches keyed on the binding stay warm. */
const roomsOf = new WeakMap();

/** @param {any} env */
function boxEnv(env) {
  let out = boxEnvs.get(env);
  if (out) return out;
  const box = boxOf(env);
  let rooms = roomsOf.get(env.ROOMS);
  if (!rooms) {
    rooms = box.procs > 1 ? crossRooms(env.ROOMS, box) : env.ROOMS;
    roomsOf.set(env.ROOMS, rooms);
  }
  out = { ...env, ROOMS: rooms, METRICS: points };
  boxEnvs.set(env, out);
  return out;
}

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** The door's three routes, for a request that carries the key. @param {Request} request @param {any} env @param {URL} url */
function doorAnswer(request, env, url) {
  const box = boxOf(env);
  if (!sameKey(request.headers.get(KEY_HEADER) ?? '', box.key)) return json({ error: 'not found' }, 404);
  if (url.pathname === DOOR_PATH) return roomDoor(request, env.ROOMS, box);
  if (url.pathname === METRICS_PATH) return json({ proc: box.self, seq: points.seq, points: points.after(Number(url.searchParams.get('after')) || 0) });
  if (url.pathname === HEALTH_PATH) return json({ ok: true, proc: box.self, procs: box.procs });
  return json({ error: 'not found' }, 404);
}

export class Room extends RelayRoom {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    super(state, boxEnv(env));
  }
}

export default {
  fetch(/** @type {Request} */ request, /** @type {any} */ env, /** @type {any} */ ctx) {
    const url = new URL(request.url);
    if (url.pathname.startsWith('/__dfo/')) return doorAnswer(request, env, url);
    return relay.fetch(request, boxEnv(env), ctx);
  },
};
