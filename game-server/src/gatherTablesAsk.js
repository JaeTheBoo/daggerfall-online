// @ts-check
// The game server's ask of the account service for the gathering tables in force and what the Jewelcrafting switches say
// (src/net/gsGatherTablesLaw.js). A room's thread keeps the answer as a page does (lootGround.js); the judge's threads
// are told the switches (gemWordPull.js).
import {
  sealGsGatherTables,
  GS_GATHER_TABLES_PATH,
  GS_GATHER_TABLES_SIG_HEADER,
} from '../../src/net/gsGatherTablesLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';

/** How long one read waits on the service. */
const TABLES_WAIT_MS = 8000;
/** A failing read is said at most this often. */
const FAIL_SAID_MS = 60 * 60_000;

/**
 * The ask of the service at `url`, signed with `key` (the grant key's private half) for `audience`: a function that
 * answers `{ ok, data }`.
 * @param {{ url: string, key: CryptoKey, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void,
 *   nowMs?: () => number, subtle?: SubtleCrypto, waitMs?: number }} options
 * @returns {() => Promise<{ ok: boolean, data?: any }>}
 */
export function createTablesAsk({
  url,
  key,
  audience = GS_GRANT_AUDIENCE_LIVE,
  fetch = globalThis.fetch,
  log = console.log,
  nowMs = Date.now,
  subtle = globalThis.crypto.subtle,
  waitMs = TABLES_WAIT_MS,
}) {
  let saidAt = -Infinity;
  const fail = (/** @type {string} */ why) => {
    if (nowMs() - saidAt >= FAIL_SAID_MS) {
      saidAt = nowMs();
      log(`gathering tables: the account service gave none (${why}); the loot draws by the tables it last read`);
    }
    return { ok: false };
  };
  return async () => {
    const sealed = await sealGsGatherTables(key, { subtle, nowMs: nowMs(), audience });
    if (!sealed) return fail('no key');
    try {
      const res = await fetch(`${url}${GS_GATHER_TABLES_PATH}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [GS_GATHER_TABLES_SIG_HEADER]: sealed.sig },
        body: sealed.body,
        signal: globalThis.AbortSignal.timeout(waitMs),
      });
      const data = await res.json().catch(() => null);
      return res.ok && Number.isSafeInteger(data?.until)
        ? { ok: true, data }
        : fail(data?.error ?? `status ${res.status}`);
    } catch (e) {
      return fail(/** @type {any} */ (e)?.name ?? 'error');
    }
  };
}

/**
 * The ask the environment sets: GS_GRANT_KEY signs for GS_GRANT_AUDIENCE (live when unset), to the service at `url`.
 * Null, said once, with no key or one that is no key.
 * @param {Record<string, string|undefined>} env @param {{ url: string, log?: (line: string) => void }} options
 */
export async function tablesAskFromEnv(env, { url, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: globalThis.crypto.subtle }) : null;
  if (!key) {
    log("gathering tables: off (no GS_GRANT_KEY): a body's herb and a pile's draw by the code's own tables");
    return null;
  }
  return createTablesAsk({ url, key, audience: /** @type {string} */ (audience), log });
}
