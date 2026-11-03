// The relay as our boxes run it: server/src/index.js unchanged, with its Durable Object namespaces reaching objects in
// the other processes (relayRooms.js) and env.METRICS kept in memory. Each process answers its peers on
// the /__dfo/ door; the config's public socket strips the key, so nothing from outside opens it.
// Only named exports a Worker may have live here: workerd reads each one as an entrypoint.
import relay, { Room as RelayRoom, Character as RelayCharacter, VaultLine as RelayVaultLine } from '../../server/src/index.js';
import { boxOf, crossRooms, roomDoor, sameKey, PointLog, DOOR_PATH, METRICS_PATH, HEALTH_PATH, KEY_HEADER, NS_HEADER, DOOR_NAMESPACES } from './relayRooms.js';

/** One log a process: every room in it writes here. */
const points = new PointLog();
/** The env each request and room sees, made once for each env the runtime hands in. */
const boxEnvs = new WeakMap();
/** One wrapper a namespace, so the relay's caches keyed on the binding stay warm. */
const nsOf = new WeakMap();

/** @param {any} env */
function boxEnv(env) {
  let out = boxEnvs.get(env);
  if (out) return out;
  const box = boxOf(env);
  out = { ...env, METRICS: points };
  for (const binding of DOOR_NAMESPACES) {
    const ns = env[binding];
    if (!ns) continue;
    let wrapped = nsOf.get(ns);
    if (!wrapped) {
      wrapped = box.procs > 1 ? crossRooms(ns, box, binding) : ns;
      nsOf.set(ns, wrapped);
    }
    out[binding] = wrapped;
  }
  boxEnvs.set(env, out);
  return out;
}

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** The door's three routes, for a request that carries the key. @param {Request} request @param {any} env @param {URL} url */
function doorAnswer(request, env, url) {
  const box = boxOf(env);
  if (!sameKey(request.headers.get(KEY_HEADER) ?? '', box.key)) return json({ error: 'not found' }, 404);
  if (url.pathname === DOOR_PATH) {
    const binding = request.headers.get(NS_HEADER) ?? 'ROOMS';
    if (!DOOR_NAMESPACES.includes(binding) || !env[binding]) return json({ error: 'no such namespace' }, 404);
    return roomDoor(request, env[binding], box);
  }
  if (url.pathname === METRICS_PATH) return json({ proc: box.self, seq: points.seq, points: points.after(Number(url.searchParams.get('after')) || 0) });
  if (url.pathname === HEALTH_PATH) return json({ ok: true, proc: box.self, procs: box.procs });
  return json({ error: 'not found' }, 404);
}

export class Room extends RelayRoom {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    super(state, boxEnv(env));
  }
}

export class Character extends RelayCharacter {
  constructor(/** @type {any} */ state, /** @type {any} */ env) {
    super(state, boxEnv(env));
  }
}

export class VaultLine extends RelayVaultLine {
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
