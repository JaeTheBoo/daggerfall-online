// The store as the game server reaches it on the other machine: a character's rows asked of the database's door
// (infra/accounts/node/storeDoor.mjs) and its changes sent there, each request signed so the door knows the game
// server. It is the same two calls as the store on this machine (characterHost.js sqliteStore).
export const STORE_LOAD_PATH = '/v1/store/character/load';
export const STORE_SAVE_PATH = '/v1/store/character/save';
/** How long the door has to answer, ms. */
export const STORE_ASK_MS = 10_000;

/**
 * The store at `url`. `signed(body)` answers the headers that sign a request's exact bytes.
 * @param {{ url: string, signed: (body: Uint8Array) => Promise<Record<string, string>>, fetch?: typeof globalThis.fetch, clock?: () => number }} o
 */
export function remoteStore({ url, signed, fetch = globalThis.fetch, clock = Date.now }) {
  const base = url.replace(/\/+$/, '');
  /** One request: its answer's status and body. The moment it was made rides in it, so an old one cannot be sent again. */
  async function ask(/** @type {string} */ path, /** @type {Record<string, unknown>} */ what) {
    const body = Buffer.from(JSON.stringify({ ...what, at: clock() }), 'utf8');
    const res = await fetch(`${base}${path}`, { method: 'POST', headers: { 'content-type': 'application/json', ...(await signed(body)) }, body, signal: globalThis.AbortSignal.timeout(STORE_ASK_MS) });
    return { status: res.status, said: /** @type {any} */ (await res.json().catch(() => null)) };
  }
  return {
    /** @param {string} id @returns {Promise<import('./liveCharacter.js').LoadedCharacter | null>} */
    async load(id) {
      const { status, said } = await ask(STORE_LOAD_PATH, { id });
      if (status === 404 && said?.error === 'no-character') return null;
      if (status !== 200 || !said?.character) throw new Error(`the store answered ${status} ${said?.error ?? ''} for ${id}`);
      const c = said.character;
      return { ...c, parts: c.parts.map((/** @type {any} */ p) => ({ ...p, data: Buffer.from(p.data, 'base64') })) };
    },
    /** @param {string} id @param {number} base @param {import('./liveCharacter.js').Changes} changes */
    async save(id, base, changes) {
      const { status, said } = await ask(STORE_SAVE_PATH, { id, base, changes });
      if (status === 200 && said?.ok) return true;
      if (status === 409) return false;
      throw new Error(`the store answered ${status} ${said?.error ?? ''} to ${id}'s save`);
    },
  };
}
