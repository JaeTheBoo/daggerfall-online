// The game server's loot rates (src/systems/loot/lootLevelGate.js), read from the account service at start and then
// every LOOT_RATES_PULL_MS, on a timer of its own and never on a room's tick. Each read is handed to `post`, which
// installs it on every thread that rolls loot: the rooms and the judge. An ask is signed with the grant key
// (src/net/gsLootRatesLaw.js). The server waits on the first read before it takes a player, so a slow service costs
// a slower start, not ungated rolls. A read that fails keeps the rates the threads hold; until a first read lands, the
// next ask comes after LOOT_RATES_RETRY_MS, and the threads roll ungated. With no grant key there is no read.
import { sealGsLootRates, GS_LOOT_RATES_PATH, GS_LOOT_RATES_SIG_HEADER } from '../../src/net/gsLootRatesLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { lootRatesOf } from '../../src/systems/loot/lootLevelGate.js';

/** How often the rates are read: an Admin's change reaches every room within this. */
export const LOOT_RATES_PULL_MS = 60_000;
/** How soon a read is asked again while no read has landed since the start. */
export const LOOT_RATES_RETRY_MS = 15_000;
/** How long one read waits on the service. */
export const LOOT_RATES_WAIT_MS = 8000;
/** A failing read is said at most this often. */
const FAIL_SAID_MS = 60 * 60_000;

/** @typedef {import('../../src/systems/loot/lootLevelGate.js').LootRates} LootRates */

/**
 * The rates an answer of the service's door holds: `{ rates }`, the rates or null when none are set. Undefined for an
 * answer that is neither, which keeps what the threads hold.
 * @param {unknown} answer
 * @returns {LootRates | null | undefined}
 */
export function lootRatesFromAnswer(answer) {
  if (!answer || typeof answer !== 'object' || !('rates' in answer)) return undefined;
  const { rates } = /** @type {{ rates: unknown }} */ (answer);
  if (rates === null) return null;
  return lootRatesOf(rates) ?? undefined;
}

/**
 * Reads the rates from the service at `url` with `key` (the grant key's private half) for `audience`, and hands each
 * read to `post`. Answers `{ pull, first, close, stats }`: `pull()` reads now, one read at a time, and answers whether
 * rates were posted; `first` is the first read's answer, settled within `waitMs`; `close()` stops the timer.
 * @param {{ url: string, key: CryptoKey, post: (rates: LootRates | null) => void, audience?: string,
 *   fetch?: typeof globalThis.fetch, log?: (line: string) => void, nowMs?: () => number, subtle?: SubtleCrypto,
 *   pullMs?: number, retryMs?: number, waitMs?: number, start?: boolean }} options
 */
export function createLootRatesPull({
  url,
  key,
  post,
  audience = GS_GRANT_AUDIENCE_LIVE,
  fetch = globalThis.fetch,
  log = console.log,
  nowMs = Date.now,
  subtle = globalThis.crypto.subtle,
  pullMs = LOOT_RATES_PULL_MS,
  retryMs = LOOT_RATES_RETRY_MS,
  waitMs = LOOT_RATES_WAIT_MS,
  start = true,
}) {
  let reads = 0;
  let failed = 0;
  let busy = false;
  let closed = false;
  let failSaidAt = -Infinity;
  /** Whether the last rates posted were none, so a change between set and unset is said once. @type {boolean | null} */
  let lastWereNone = null;
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;

  const fail = (/** @type {string} */ why) => {
    failed++;
    if (nowMs() - failSaidAt < FAIL_SAID_MS) return;
    failSaidAt = nowMs();
    log(`loot rates: the account service gave none (${why}); ${reads ? 'the threads keep the last rates read' : 'loot rolls ungated until a read lands'}`);
  };
  const read = async () => {
    const sealed = await sealGsLootRates(key, { subtle, nowMs: nowMs(), audience });
    if (!sealed) return fail('no key');
    const response = await fetch(`${url}${GS_LOOT_RATES_PATH}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', [GS_LOOT_RATES_SIG_HEADER]: sealed.sig },
      body: sealed.body,
      signal: globalThis.AbortSignal.timeout(waitMs),
    });
    const answer = await response.json().catch(() => null);
    const rates = response.ok ? lootRatesFromAnswer(answer) : undefined;
    if (rates === undefined) return fail(answer?.error ?? `status ${response.status}`);
    reads++;
    failed = 0;
    if (lastWereNone !== (rates === null)) log(rates === null ? 'loot rates: none are set, so loot rolls ungated' : 'loot rates: read and installed');
    lastWereNone = rates === null;
    post(rates);
    return true;
  };
  const arm = () => {
    if (closed) return;
    timer = setTimeout(tick, reads ? pullMs : retryMs);
    timer.unref?.();
  };
  const pull = async () => {
    if (busy || closed) return false;
    busy = true;
    try {
      return (await read()) === true;
    } catch (error) {
      fail(/** @type {any} */ (error)?.name ?? 'error');
      return false;
    } finally {
      busy = false;
    }
  };
  const tick = () => {
    timer = null;
    const pulled = pull();
    pulled.finally(arm);
    return pulled;
  };
  const first = start ? tick() : Promise.resolve(false);
  return {
    pull,
    first,
    close() {
      closed = true;
      if (timer) clearTimeout(timer);
      timer = null;
    },
    /** How many reads landed, and how many failed since the last that did. */
    stats: () => ({ reads, failed }),
  };
}

/**
 * Where the game server's reads go. The judge has each read at once. The rooms start with the last read (`held()`),
 * which createGameServer installs before it takes a player, then have each read once `toRooms` names their post.
 * @param {{ judge?: { post: (name: string, value: unknown) => void } | null }} [options]
 */
export function lootRatesPosts({ judge = null } = {}) {
  /** The last read, or undefined before one lands. @type {LootRates | null | undefined} */
  let last;
  /** @type {((rates: LootRates | null) => void) | null} */
  let rooms = null;
  return {
    /** @param {LootRates | null} rates */
    post(rates) {
      last = rates;
      rooms?.(rates);
      judge?.post('loot-rates', rates);
    },
    held: () => last,
    /**
     * Names the rooms' post, and posts a read that landed after `startedWith` while the server was being made.
     * @param {(rates: LootRates | null) => void} post @param {LootRates | null | undefined} startedWith
     */
    toRooms(post, startedWith) {
      rooms = post;
      if (last !== undefined && last !== startedWith) post(last);
    },
  };
}

/**
 * The read the environment asks for: GS_GRANT_KEY signs it for GS_GRANT_AUDIENCE (live when unset), to the service at
 * `url`. Null, said once, with no key or one that is no key: the threads then roll ungated.
 * @param {Record<string, string | undefined>} env
 * @param {{ url: string, post: (rates: LootRates | null) => void, log?: (line: string) => void }} options
 */
export async function lootRatesPullFromEnv(env, { url, post, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: globalThis.crypto.subtle }) : null;
  if (!key) {
    log('loot rates: off (no GS_GRANT_KEY): loot rolls ungated');
    return null;
  }
  return createLootRatesPull({ url, key, post, audience: /** @type {string} */ (audience), log });
}
