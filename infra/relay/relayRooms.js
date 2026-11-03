// The relay's rooms across the processes of one box. Each process owns the rooms whose id hashes to
// it; a stub for a room another process owns sends its fetch to that process's door on 127.0.0.1,
// WebSocket upgrades included. Only relayEntry.js uses this: on Cloudflare one namespace holds every
// room, and the relay's own code never knows which process it runs in.

/** The door one process opens to the others. Under `/__`, which Caddy closes from outside. */
export const DOOR_PATH = '/__dfo/room';
/** The process's own points (env.METRICS), for the load tools. */
export const METRICS_PATH = '/__dfo/metrics';
/** Which process this is and how many there are: a runner's check that the config is the one it wrote. */
export const HEALTH_PATH = '/__dfo/health';

/** The shared secret every request to a door carries. The public socket strips it from what Caddy sends. */
export const KEY_HEADER = 'x-dfo-relay-key';
export const URL_HEADER = 'x-dfo-room-url';
export const ID_HEADER = 'x-dfo-room-id';
export const NAME_HEADER = 'x-dfo-room-name';
/** Which namespace the object is in: one of DOOR_NAMESPACES. */
export const NS_HEADER = 'x-dfo-room-ns';
/** The relay's Durable Object bindings a door opens: the rooms, the characters' homes and the vault lines. */
export const DOOR_NAMESPACES = Object.freeze(['ROOMS', 'CHARACTERS', 'VAULT_LINES']);
/** Set on a door's answer when the room threw: the stub throws again, with the runtime's flags. */
export const ERROR_HEADER = 'x-dfo-room-error';

/** The newest points a process keeps for the load tools; older ones are let go. */
export const POINTS_KEPT = 20_000;

const HEX_ID = /^[0-9a-f]{64}$/;
const DOOR_HEADERS = [KEY_HEADER, URL_HEADER, ID_HEADER, NAME_HEADER, NS_HEADER];

/**
 * The process, of `procs`, that owns the room whose id is `hex`. An id is an HMAC of the room's name,
 * so its first 32 bits spread the rooms evenly, and the migration can place a stored file by its name.
 * @param {string} hex @param {number} procs
 */
export function ownerOf(hex, procs) {
  if (!HEX_ID.test(hex)) throw new Error(`not a room id: ${hex}`);
  return procs > 1 ? parseInt(hex.slice(0, 8), 16) % procs : 0;
}

/** Two keys compared in time that does not depend on where they differ. @param {string} a @param {string} b */
export function sameKey(a, b) {
  if (typeof a !== 'string' || typeof b !== 'string' || !a || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

/** An error as a room's stub throws it, with the flags the relay's askRoom reads. @param {string} kind @param {string} message */
function roomError(kind, message) {
  const error = /** @type {Error & { retryable?: boolean, overloaded?: boolean }} */ (new Error(message || kind));
  if (kind === 'retryable') error.retryable = true;
  if (kind === 'overloaded') error.overloaded = true;
  return error;
}

/** @param {string} kind @param {string} message */
const errorAnswer = (kind, message) =>
  new Response(message || kind, { status: 503, headers: { [ERROR_HEADER]: kind, 'content-type': 'text/plain' } });

/**
 * A stub for a room that process `peer` owns: its fetch goes to that process's door with the
 * original URL, method, headers and body. A 101 answer comes back with its WebSocket, which the
 * runtime pumps between the two processes.
 * @param {{ fetch: (input: any, init?: any) => Promise<Response> }} peer @param {any} id @param {string|undefined} name @param {string} key
 * @param {string} binding the namespace's binding, one of DOOR_NAMESPACES
 */
function remoteStub(peer, id, name, key, binding) {
  return {
    id,
    name,
    async fetch(/** @type {any} */ input, /** @type {any} */ init) {
      const request = new Request(input, init);
      const headers = new Headers(request.headers);
      headers.set(KEY_HEADER, key);
      headers.set(URL_HEADER, request.url);
      headers.set(ID_HEADER, id.toString());
      headers.set(NS_HEADER, binding);
      if (name != null) headers.set(NAME_HEADER, encodeURIComponent(name));
      const body = request.method === 'GET' || request.method === 'HEAD' ? null : request.body;
      const answer = await peer.fetch(`http://relay${DOOR_PATH}`, {
        method: request.method,
        headers,
        body,
        signal: request.signal,
        redirect: 'manual',
        duplex: 'half',
      });
      const failed = answer.headers.get(ERROR_HEADER);
      if (failed) throw roomError(failed, await answer.text());
      return answer;
    },
  };
}

/**
 * A namespace for process `self` of `procs`: env.ROOMS, or another of DOOR_NAMESPACES by `binding`. Ids are the
 * runtime's own, so `state.id.equals(...)` still holds, and every process derives the same id from a name. `peerOf(n)`
 * is process n's door.
 * @param {any} ns the runtime's namespace @param {{ self: number, procs: number, key: string, peerOf: (n: number) => any }} box
 * @param {string} [binding] the namespace's binding, which the peer's door opens
 */
export function crossRooms(ns, { self, procs, key, peerOf }, binding = 'ROOMS') {
  const names = new WeakMap();
  const rooms = {
    idFromName(/** @type {string} */ name) {
      const id = ns.idFromName(name);
      names.set(id, name);
      return id;
    },
    idFromString: (/** @type {string} */ hex) => ns.idFromString(hex),
    newUniqueId: (/** @type {any} */ options) => ns.newUniqueId(options),
    get(/** @type {any} */ id, /** @type {any} */ options) {
      const owner = ownerOf(id.toString(), procs);
      if (owner === self) return ns.get(id, options);
      const peer = peerOf(owner);
      if (!peer) throw roomError('failed', `no door to relay process ${owner}`);
      return remoteStub(peer, id, names.get(id) ?? id.name ?? undefined, key, binding);
    },
    getByName: (/** @type {string} */ name, /** @type {any} */ options) => rooms.get(rooms.idFromName(name), options),
  };
  return rooms;
}

/**
 * The namespace a door's request names (NS_HEADER; ROOMS for a peer that names none), or null for one this process has
 * not bound. @param {Request} request @param {any} env
 */
export function doorNamespace(request, env) {
  const binding = request.headers.get(NS_HEADER) ?? 'ROOMS';
  return DOOR_NAMESPACES.includes(binding) && env[binding] ? env[binding] : null;
}

/**
 * The door's answer to a peer whose key the entry checked: the room this process owns, asked with
 * the original request. One for a room another process owns says so, which only happens while two
 * processes were started with different counts.
 * @param {Request} request @param {any} ns @param {{ self: number, procs: number }} box
 */
export async function roomDoor(request, ns, { self, procs }) {
  const hex = request.headers.get(ID_HEADER) ?? '';
  const target = request.headers.get(URL_HEADER) ?? '';
  const named = request.headers.get(NAME_HEADER);
  if (!HEX_ID.test(hex) || !target) return new Response('bad door request', { status: 400 });
  let id;
  try {
    id = named != null ? ns.idFromName(decodeURIComponent(named)) : ns.idFromString(hex);
  } catch {
    return new Response('bad room id', { status: 400 });
  }
  if (id.toString() !== hex) return new Response('the name is not its id', { status: 400 });
  if (ownerOf(hex, procs) !== self) return errorAnswer('misdirected', `relay process ${self} does not own ${hex}`);
  const headers = new Headers(request.headers);
  for (const name of DOOR_HEADERS) headers.delete(name);
  const body = request.method === 'GET' || request.method === 'HEAD' ? null : request.body;
  try {
    return await ns.get(id).fetch(new Request(target, { method: request.method, headers, body, redirect: 'manual', duplex: 'half' }));
  } catch (e) {
    const err = /** @type {{ retryable?: boolean, overloaded?: boolean, message?: string }} */ (e ?? {});
    return errorAnswer(err.overloaded ? 'overloaded' : err.retryable ? 'retryable' : 'failed', String(err.message ?? e));
  }
}

/**
 * env.METRICS on a box: the newest POINTS_KEPT points in memory, each numbered, read back through
 * the door by the load tools. Writing one costs a push.
 */
export class PointLog {
  constructor(max = POINTS_KEPT) {
    this.max = max;
    this.seq = 0;
    /** @type {any[]} */
    this.ring = [];
  }
  /** The Analytics Engine call the relay makes. @param {{ indexes?: string[], blobs?: string[], doubles?: number[] }} point */
  writeDataPoint(point) {
    const kept = { seq: ++this.seq, at: Date.now(), indexes: point?.indexes ?? [], blobs: point?.blobs ?? [], doubles: point?.doubles ?? [] };
    this.ring[(kept.seq - 1) % this.max] = kept;
  }
  /** The kept points after `seq`, oldest first. @param {number} seq */
  after(seq) {
    const out = [];
    for (let s = Math.max(seq + 1, this.seq - this.max + 1, 1); s <= this.seq; s++) out.push(this.ring[(s - 1) % this.max]);
    return out;
  }
}

/** The box's settings from the bindings the config writes (relayConfig.mjs). @param {any} env */
export function boxOf(env) {
  const procs = Number(env?.RELAY_PROCS ?? 1);
  const self = Number(env?.RELAY_PROC ?? 0);
  if (!Number.isSafeInteger(procs) || procs < 1 || !Number.isSafeInteger(self) || self < 0 || self >= procs)
    throw new Error(`bad relay process ${env?.RELAY_PROC} of ${env?.RELAY_PROCS}`);
  const key = typeof env?.RELAY_PEER_KEY === 'string' ? env.RELAY_PEER_KEY : '';
  if (procs > 1 && !key) throw new Error('RELAY_PEER_KEY is not set: the processes cannot open their doors');
  return { self, procs, key, peerOf: (/** @type {number} */ n) => env?.[`RELAY_PEER_${n}`] ?? null };
}
