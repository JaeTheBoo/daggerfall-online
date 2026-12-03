// THE HUB'S EXPORT, for the live move to the box (the infra-to-server branch's infra/live-move/hubExport.mjs): every
// key of the hub's storage, a page at a time, each value in the tagged form the box's import reads
// (infra/relay/hubCopy.js there, whose encodeStored this is, unchanged). Read only, and only from the address
// HUB_EXPORT_FROM names: the box. This branch is deployed by hand after the freeze and never merged.
//
// This lives outside index.js because every named export of the entrypoint is read as an entrypoint.

/** The public door, and the hub's own route behind it. */
export const HUB_EXPORT_PATH = '/v1/hub/export';
export const HUB_EXPORT_INTERNAL = '/internal/hub/export';
/** How many keys a page carries. */
export const HUB_EXPORT_PAGE = 500;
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

const json = (/** @type {unknown} */ body, status = 200) => new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/**
 * The public door: a GET from HUB_EXPORT_FROM's address alone, which Cloudflare sets and no caller can, to the hub.
 * @param {Request} request @param {any} env @param {any} rooms the ROOMS namespace @param {string} hubKey the hub's name
 */
export function hubExportDoor(request, env, rooms, hubKey) {
  const from = String(env?.HUB_EXPORT_FROM ?? '');
  if (!from || request.method !== 'GET' || request.headers.get('cf-connecting-ip') !== from) return json({ error: 'not found' }, 404);
  const after = new URL(request.url).searchParams.get('after') ?? '';
  return rooms.get(rooms.idFromName(hubKey)).fetch(new Request(`https://relay.internal${HUB_EXPORT_INTERNAL}?after=${encodeURIComponent(after)}`));
}

/**
 * One page of the hub's keys after `after`, in order: `{ entries: [[key, tagged value]], next }`, `next` null at the end.
 * @param {any} storage the hub's storage @param {Request} request
 */
export async function hubExportPage(storage, request) {
  const after = new URL(request.url).searchParams.get('after') ?? '';
  const page = await storage.list({ ...(after ? { startAfter: after } : {}), limit: HUB_EXPORT_PAGE });
  const entries = [...page].map(([key, value]) => [key, encodeStored(value)]);
  return json({ entries, next: entries.length === HUB_EXPORT_PAGE ? entries[entries.length - 1][0] : null });
}
