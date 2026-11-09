// @ts-check
// GS_PASS_KEY as an HMAC key, for the relay's doors that read what the game server sealed (gsKin.js, characterHome.js
// gsRecDoor). Imported once an isolate, as the secret it was read from: a secret changes only with a restart.
import { importGsPassKey } from '../../src/net/gsPass.js';

let held = { raw: /** @type {unknown} */ (undefined), key: /** @type {Promise<CryptoKey|null>} */ (Promise.resolve(null)) };

/** The key for `env.GS_PASS_KEY`, null when it is unset or malformed. @param {any} env */
export function gsPassKeyOf(env) {
  const raw = env?.GS_PASS_KEY;
  if (raw !== held.raw) held = { raw, key: importGsPassKey(raw).catch(() => null) };
  return held.key;
}
