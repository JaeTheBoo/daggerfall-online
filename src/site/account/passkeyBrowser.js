// @ts-check
// The browser's side of a passkey ceremony: the service's answer turned into what `navigator.credentials` takes, and
// what it gives back turned into the body the service reads. The credentials object is handed in, so the page's own
// is used in a browser and a stand-in anywhere else.

const fromBase64Url = (/** @type {string} */ text) => {
  const raw = globalThis.atob(String(text).replace(/-/g, '+').replace(/_/g, '/'));
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return bytes;
};
const toBase64Url = (/** @type {ArrayBuffer|Uint8Array|null|undefined} */ buffer) => {
  if (!buffer) return null;
  let text = '';
  for (const byte of new Uint8Array(/** @type {ArrayBuffer} */ (buffer))) text += String.fromCharCode(byte);
  return globalThis.btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
};

/** Whether this browser can hold and use a passkey. @param {any} scope the page's window */
export const passkeysHere = (scope) => typeof scope?.PublicKeyCredential === 'function' && typeof scope?.navigator?.credentials?.create === 'function';

/** What the browser is asked when a passkey is made. @param {any} started the service's answer to the start */
export function creationOptions(started) {
  return {
    publicKey: {
      challenge: fromBase64Url(started.challenge),
      rp: { id: started.rp.id, name: started.rp.name },
      user: { id: fromBase64Url(started.user.id), name: started.user.name, displayName: started.user.name },
      pubKeyCredParams: started.algs.map((/** @type {number} */ alg) => ({ type: 'public-key', alg })),
      excludeCredentials: started.exclude.map((/** @type {string} */ id) => ({ type: 'public-key', id: fromBase64Url(id) })),
      authenticatorSelection: { residentKey: 'required', userVerification: 'preferred' },
      attestation: 'none',
      timeout: started.timeout,
    },
  };
}

/** What the browser is asked when a passkey signs in. @param {any} started the service's answer to the start */
export function requestOptions(started) {
  return { publicKey: { challenge: fromBase64Url(started.challenge), rpId: started.rpId, userVerification: 'preferred', timeout: started.timeout } };
}

/**
 * Make a passkey. Answers `{ ok: true, body }`, the body the service's finish reads, or `passkey-cancelled` when the
 * person closed the browser's prompt or the browser refused.
 * @param {any} credentials @param {any} started @param {string|null} label
 * @returns {Promise<{ ok: boolean, body?: any, error?: string }>}
 */
export async function makePasskey(credentials, started, label) {
  try {
    const made = await credentials.create(creationOptions(started));
    if (!made?.response?.attestationObject) return { ok: false, error: 'passkey-cancelled' };
    return { ok: true, body: { clientData: toBase64Url(made.response.clientDataJSON), attestation: toBase64Url(made.response.attestationObject), label } };
  } catch {
    return { ok: false, error: 'passkey-cancelled' };
  }
}

/**
 * Sign in with a passkey. Answers `{ ok: true, body }`, or `passkey-cancelled`.
 * @param {any} credentials @param {any} started @param {string|null} label
 * @returns {Promise<{ ok: boolean, body?: any, error?: string }>}
 */
export async function usePasskey(credentials, started, label) {
  try {
    const got = await credentials.get(requestOptions(started));
    if (!got?.response?.signature) return { ok: false, error: 'passkey-cancelled' };
    return {
      ok: true,
      body: {
        id: toBase64Url(got.rawId),
        clientData: toBase64Url(got.response.clientDataJSON),
        authData: toBase64Url(got.response.authenticatorData),
        signature: toBase64Url(got.response.signature),
        userHandle: toBase64Url(got.response.userHandle),
        label,
      },
    };
  } catch {
    return { ok: false, error: 'passkey-cancelled' };
  }
}
