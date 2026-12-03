// The hub's storage carried from Cloudflare's relay to the box's, as the live move takes it (infra/live-move/).
// Friend lists, parties, the rewards the hub holds for players who were away, the Abyss Dungeons' slots, the staff
// events and the relay's settings live in the hub's storage alone, and nothing else moves them.
//
// A stored value is anything structured clone takes, and JSON takes less, so each value travels in a tagged form: a
// Map, a Set, bytes, a date, a bigint, undefined or an odd number is an object whose `$` names it, and a plain object
// that has a `$` key of its own is wrapped. Cloudflare's export door writes it; the box's door reads it.
// It runs in the relay's bundle and in node alike, so it uses nothing either lacks.

/** The box relay's door route that takes a batch into the hub, behind the door's key (relayEntry.js). */
export const HUB_IMPORT_PATH = '/__dfo/hub-import';
/** The most keys one storage write takes. */
export const HUB_IMPORT_BATCH = 128;
/** The most entries one request to the door carries. */
export const HUB_IMPORT_REQUEST_MAX = 2048;
/** The prefix of an account's record in the hub (server/src/index.js acctKey): one marks a hub that already serves. */
export const HUB_ACCOUNT_PREFIX = 'acct:';

const TYPED_ARRAYS = {
  Int8Array, Uint8Array, Uint8ClampedArray, Int16Array, Uint16Array, Int32Array, Uint32Array,
  Float32Array, Float64Array, BigInt64Array, BigUint64Array, DataView,
};

/** Bytes as base64, in both runtimes. @param {Uint8Array} bytes */
function base64Of(bytes) {
  let text = '';
  for (let start = 0; start < bytes.length; start += 0x8000) text += String.fromCharCode(...bytes.subarray(start, start + 0x8000));
  return globalThis.btoa(text);
}

/** Base64 as bytes, in both runtimes. @param {string} text */
function bytesOf(text) {
  const raw = globalThis.atob(text);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return bytes;
}

/**
 * A stored value in its tagged JSON form. Anything structured clone would refuse, or that this form does not name,
 * throws, so an export stops rather than drop part of a value.
 * @param {unknown} value
 * @returns {unknown}
 */
export function encodeStored(value) {
  if (value === null || typeof value === 'boolean' || typeof value === 'string') return value;
  if (value === undefined) return { $: 'undefined' };
  if (typeof value === 'number') {
    if (Number.isFinite(value) && !Object.is(value, -0)) return value;
    return { $: 'number', v: Object.is(value, -0) ? '-0' : String(value) };
  }
  if (typeof value === 'bigint') return { $: 'bigint', v: value.toString() };
  if (Array.isArray(value)) return Array.from(value, (item) => encodeStored(item));
  if (value instanceof Date) return { $: 'date', v: value.getTime() };
  if (value instanceof Map) return { $: 'map', v: [...value].map(([key, item]) => [encodeStored(key), encodeStored(item)]) };
  if (value instanceof Set) return { $: 'set', v: [...value].map((item) => encodeStored(item)) };
  if (value instanceof ArrayBuffer) return { $: 'buffer', v: base64Of(new Uint8Array(value)) };
  if (ArrayBuffer.isView(value)) {
    const kind = Object.keys(TYPED_ARRAYS).find((name) => value.constructor === TYPED_ARRAYS[/** @type {keyof typeof TYPED_ARRAYS} */ (name)]);
    if (!kind) throw new TypeError(`a stored view of an unknown kind: ${value.constructor?.name}`);
    return { $: 'view', t: kind, v: base64Of(new Uint8Array(value.buffer, value.byteOffset, value.byteLength)) };
  }
  if (typeof value === 'object' && Object.getPrototypeOf(value) === Object.prototype) {
    const fields = Object.fromEntries(Object.entries(value).map(([key, item]) => [key, encodeStored(item)]));
    return Object.hasOwn(value, '$') ? { $: 'object', v: fields } : fields;
  }
  throw new TypeError(`a stored value of a kind this copy does not carry: ${Object.prototype.toString.call(value)}`);
}

/**
 * A stored value read back from its tagged JSON form (encodeStored).
 * @param {unknown} value
 * @returns {unknown}
 */
export function decodeStored(value) {
  if (value === null || typeof value !== 'object') return value;
  if (Array.isArray(value)) return value.map((item) => decodeStored(item));
  const tagged = /** @type {Record<string, any>} */ (value);
  if (!Object.hasOwn(tagged, '$')) return Object.fromEntries(Object.entries(tagged).map(([key, item]) => [key, decodeStored(item)]));
  switch (tagged.$) {
    case 'undefined': return undefined;
    case 'number': return tagged.v === '-0' ? -0 : Number(tagged.v);
    case 'bigint': return BigInt(tagged.v);
    case 'date': return new Date(tagged.v);
    case 'map': return new Map(tagged.v.map((/** @type {[unknown, unknown]} */ [key, item]) => [decodeStored(key), decodeStored(item)]));
    case 'set': return new Set(tagged.v.map((/** @type {unknown} */ item) => decodeStored(item)));
    case 'buffer': return bytesOf(tagged.v).buffer;
    case 'view': {
      const View = TYPED_ARRAYS[/** @type {keyof typeof TYPED_ARRAYS} */ (tagged.t)];
      if (!View) throw new TypeError(`a stored view of an unknown kind: ${tagged.t}`);
      const bytes = bytesOf(tagged.v);
      if (View === DataView) return new DataView(bytes.buffer);
      return new View(bytes.buffer, 0, bytes.byteLength / View.BYTES_PER_ELEMENT);
    }
    case 'object': return Object.fromEntries(Object.entries(tagged.v).map(([key, item]) => [key, decodeStored(item)]));
    default: throw new TypeError(`a tagged value of an unknown kind: ${tagged.$}`);
  }
}

/**
 * Takes a batch into a room's storage. `{ check: true }` answers whether the hub serves accounts already, and writes
 * nothing. `{ entries, force }` writes each `[key, tagged value]`, HUB_IMPORT_BATCH at a time; without `force` a hub
 * that serves accounts already is refused, so a second import cannot overwrite what players did since.
 * @param {{ get: Function, put: Function, list: Function }} storage a Durable Object's storage
 * @param {{ check?: boolean, force?: boolean, entries?: unknown }} body
 * @returns {Promise<{ status: number, answer: Record<string, unknown> }>}
 */
export async function importHubEntries(storage, body) {
  const serving = (await storage.list({ prefix: HUB_ACCOUNT_PREFIX, limit: 1 })).size > 0;
  if (body?.check === true) return { status: 200, answer: { serving } };
  const entries = body?.entries;
  if (!Array.isArray(entries) || entries.length > HUB_IMPORT_REQUEST_MAX) return { status: 400, answer: { error: 'entries' } };
  if (!entries.every((entry) => Array.isArray(entry) && entry.length === 2 && typeof entry[0] === 'string' && entry[0].length > 0)) {
    return { status: 400, answer: { error: 'entry' } };
  }
  if (serving && body.force !== true) return { status: 409, answer: { error: 'serving' } };
  const decoded = entries.map(([key, value]) => [key, decodeStored(value)]);
  for (let start = 0; start < decoded.length; start += HUB_IMPORT_BATCH) {
    await storage.put(Object.fromEntries(decoded.slice(start, start + HUB_IMPORT_BATCH)));
  }
  return { status: 200, answer: { put: decoded.length } };
}
