// @ts-check
// The rolls the game server lays a rerolled dungeon's room from (levels.js). A page names a day's room only after the
// account service gave it that day's roll, so the server asks the service for the same row (src/net/gsDayRollLaw.js)
// when the room is first built, off the tick. A drawn roll never changes, so each one read is kept for the thread, the
// oldest let go past READS_KEPT_MAX. An ask that fails keeps nothing, and the room stands without a level, so no layout
// foe, until it empties and is built again. With no grant key there is no read: it says so once.
import { sealGsDayRoll, GS_DAY_ROLL_PATH, GS_DAY_ROLL_SIG_HEADER } from '../../src/net/gsDayRollLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';

/** The rolls a thread keeps: a province's lairs over the days a quest or a save may hold one. */
export const READS_KEPT_MAX = 4096;
/** How long one ask waits on the service. */
export const READ_WAIT_MS = 8000;
/** A failing ask is said at most this often. */
const FAIL_SAID_MS = 60 * 60_000;

/**
 * The reader of the service at `url`, its asks signed with `key` (the grant key's private half) for `audience`.
 * `rollOf(id, day)` answers the roll kept for dungeon `id` on `day`, or null where the service keeps none or is not
 * reached; one ask at a time a roll. `stats()` counts the rolls kept and the asks failed.
 * @param {{ url: string, key: CryptoKey, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void,
 *   nowMs?: () => number, subtle?: SubtleCrypto, waitMs?: number, keptMax?: number }} options
 */
export function createDayRollReads({
  url,
  key,
  audience = GS_GRANT_AUDIENCE_LIVE,
  fetch = globalThis.fetch,
  log = console.log,
  nowMs = Date.now,
  subtle = globalThis.crypto.subtle,
  waitMs = READ_WAIT_MS,
  keptMax = READS_KEPT_MAX,
}) {
  /** @type {Map<string, object>} the rolls read, oldest first */
  const kept = new Map();
  /** @type {Map<string, Promise<object | null>>} the asks on their way */
  const asking = new Map();
  let failed = 0;
  let saidAt = -Infinity;
  const fail = (/** @type {string} */ why) => {
    failed++;
    if (nowMs() - saidAt < FAIL_SAID_MS) return null;
    saidAt = nowMs();
    log(`day rolls: the account service gave none (${why}); a day's dungeon room waits for its roll`);
    return null;
  };
  /** One ask of the service. @param {number} id @param {number} day @returns {Promise<object | null>} */
  const ask = async (id, day) => {
    const sealed = await sealGsDayRoll(key, { id, day }, { subtle, nowMs: nowMs(), audience });
    if (!sealed) return fail('no key');
    const res = await fetch(`${url}${GS_DAY_ROLL_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [GS_DAY_ROLL_SIG_HEADER]: sealed.sig },
      body: sealed.body,
      signal: globalThis.AbortSignal.timeout(waitMs),
    });
    const out = await res.json().catch(() => null);
    if (!res.ok || out?.day !== day) return fail(out?.error ?? `status ${res.status}`);
    return out.roll && typeof out.roll === 'object' ? out.roll : null;
  };
  /** The roll kept, after its ask lands. @param {string} rollKey @param {object | null} roll */
  const keep = (rollKey, roll) => {
    if (!roll) return null;
    kept.set(rollKey, roll);
    while (kept.size > keptMax) kept.delete(kept.keys().next().value ?? '');
    return roll;
  };
  return {
    /** @param {number} id @param {number} day @returns {Promise<object | null>} */
    rollOf(id, day) {
      const rollKey = `${id}:${day}`;
      const had = kept.get(rollKey);
      if (had) return Promise.resolve(had);
      if (!asking.has(rollKey)) {
        const asked = ask(id, day)
          .catch((e) => fail(/** @type {any} */ (e)?.name ?? 'error'))
          .then((roll) => keep(rollKey, roll))
          .finally(() => asking.delete(rollKey));
        asking.set(rollKey, asked);
      }
      return /** @type {Promise<object | null>} */ (asking.get(rollKey));
    },
    /** The rolls kept, and the asks failed since the start. */
    stats: () => ({ kept: kept.size, failed }),
  };
}

/**
 * The reader the environment asks for: GS_GRANT_KEY signs for GS_GRANT_AUDIENCE (live when unset), to the service at
 * `url`. Null, said once, with no key or one that is no key.
 * @param {Record<string, string|undefined>} env
 * @param {{ url: string, log?: (line: string) => void }} options
 */
export async function dayRollReadsFromEnv(env, { url, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: globalThis.crypto.subtle }) : null;
  if (!key) {
    log('day rolls: off (no GS_GRANT_KEY): no rerolled dungeon\'s day room is built here');
    return null;
  }
  return createDayRollReads({ url, key, audience: /** @type {string} */ (audience), log });
}
