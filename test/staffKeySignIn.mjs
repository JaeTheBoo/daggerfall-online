// A staff session opened through the extension's own door (/v1/staff/login), for a pin whose subject is what a staff
// session does rather than how one opens. The handle is made an owner whose first key the config names (OWNER_KEYS),
// as the first owner signs in, and the login is signed by that key.
import { staffWords } from '../server-account/src/staff.js';

/** The password test/accountDb.mjs's `registered` gives every account. */
export const STAFF_PASSWORD = 'a good long one';
const encoder = new TextEncoder();
const base64url = (/** @type {Uint8Array} */ bytes) => Buffer.from(bytes).toString('base64url');

/** An extension's key: its public half, and a signer of the words a staff door asks for. */
export async function extensionKey() {
  const { subtle } = globalThis.crypto;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = base64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (/** @type {string} */ what, /** @type {string} */ handle) => {
    const ts = Math.max(Math.floor(Date.now() / 1000), last + 1);
    last = ts;
    const words = encoder.encode(staffWords(what, handle.toLowerCase(), ts));
    return { pub, ts, sig: base64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, words))) };
  };
  return { pub, proof };
}

/**
 * Sign `handle` (registered, and on a staff list) in to the staff tools with an owner's config key: the answer's
 * `{ status, body }`, the body holding `session`. Adds the handle to OWNER_HANDLES and OWNER_KEYS.
 * @param {any} service test/accountDb.mjs standService's answer @param {string} handle
 */
export async function ownerStaffSession(service, handle) {
  const key = await extensionKey();
  const env = service.env;
  env.OWNER_HANDLES = [env.OWNER_HANDLES, handle].filter(Boolean).join(',');
  env.OWNER_KEYS = [env.OWNER_KEYS, `${handle}:${key.pub}`].filter(Boolean).join(',');
  const body = { handle, password: STAFF_PASSWORD, ...(await key.proof('login', handle)) };
  const response = await service.fetch('https://accounts.invalid/v1/staff/login', {
    method: 'POST',
    headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.40' },
    body: JSON.stringify(body),
  });
  return { status: response.status, body: await response.json().catch(() => null) };
}
