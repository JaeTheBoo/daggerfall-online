// @ts-check
// A character home's request to the account service's vault (src/net/realm/vaultWire.js), apart from the home itself:
// a prover that asks the vault imports it here, so importing the prover never runs the home's module first.
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';

/**
 * A request to the vault: through the ACCOUNTS binding where the Worker has it, else to VAULT_URL. Answers the vault's
 * JSON, or `{ error }`: 'offline' for no answer, 'server' for a 5xx that said nothing.
 * @param {any} env @param {string} path @param {unknown} body an object, or the JSON text already made
 */
export async function vaultAsk(env, path, body) {
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: String(env.VAULT_KEY ?? '') },
    body: typeof body === 'string' ? body : JSON.stringify(body),
  };
  try {
    const svc = env.ACCOUNTS;
    const res =
      typeof svc?.fetch === 'function'
        ? await svc.fetch(new Request(`https://vault${path}`, init))
        : await fetch(`${env.VAULT_URL}${path}`, init);
    const out = await res.json().catch(() => null);
    if (!out || typeof out !== 'object') return { error: 'server' };
    return res.status >= 500 && !out.error ? { error: 'server' } : out;
  } catch {
    return { error: 'offline' };
  }
}
