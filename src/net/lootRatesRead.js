// @ts-check
// The loot rates an online page rolls its own loot by (src/systems/loot/lootLevelGate.js), read from the account
// service with the page's session (server-account/src/lootRates.js pageLootRates): when the world boots, every
// LOOT_RATES_READ_MS after, and soon after a room names rates this page never held. A read that fails keeps the rates
// installed and is asked again after LOOT_RATES_RETRY_MS. An offline page reads none, and rolls ungated.
import { lootRatesOf, onUnknownLootStamp, setLootRates } from '../systems/loot/lootLevelGate.js';
import { accountLootRates } from './accountClient.js';
import { appStorage } from '../systems/appStorage.js';
import { isOnlinePage } from '../systems/online/onlineLane.js';

/** How often an online page reads the rates again: an Admin's change reaches every page within this. */
export const LOOT_RATES_READ_MS = 10 * 60_000;
/** How soon a read that failed is asked again. */
export const LOOT_RATES_RETRY_MS = 60_000;
/** The least time between two reads asked for by a room's stamp this page never held. */
export const LOOT_RATES_ASK_GAP_MS = 30_000;

/**
 * The rates an answer of the page's door holds: the rates, null when none are set, or undefined for an answer that is
 * neither, which keeps the rates installed.
 * @param {any} answer `call`'s shape
 */
export function lootRatesOfAnswer(answer) {
  const said = answer?.ok && answer.data && typeof answer.data === 'object' && 'rates' in answer.data ? answer.data.rates : undefined;
  if (said === null) return null;
  return said === undefined ? undefined : (lootRatesOf(said) ?? undefined);
}

/**
 * A page's reader. `start()` reads now and on its timer, and asks again when a room names rates never held here;
 * `stop()` ends both and takes the rates away. `ask()` reads now, one read at a time, and answers whether it landed.
 * @param {{ read: () => Promise<any>, install?: (rates: unknown) => boolean, nowMs?: () => number, everyMs?: number,
 *   retryMs?: number, gapMs?: number, setTimer?: (fn: () => void, ms: number) => any, clearTimer?: (timer: any) => void }} options
 */
export function createLootRatesRead({
  read,
  install = setLootRates,
  nowMs = Date.now,
  everyMs = LOOT_RATES_READ_MS,
  retryMs = LOOT_RATES_RETRY_MS,
  gapMs = LOOT_RATES_ASK_GAP_MS,
  setTimer = setTimeout,
  clearTimer = clearTimeout,
}) {
  /** @type {Promise<boolean> | null} */
  let busy = null;
  let askedAt = -Infinity;
  let failed = false;
  let on = false;
  /** Counts each stop, so a read that lands after one installs nothing. */
  let stops = 0;
  /** @type {any} */
  let timer = null;

  const readOnce = async () => {
    const stopsAtAsk = stops;
    askedAt = nowMs();
    const rates = lootRatesOfAnswer(await read().catch(() => null));
    failed = rates === undefined;
    if (rates === undefined || stops !== stopsAtAsk) return false;
    install(rates);
    return true;
  };
  const ask = () => {
    busy ??= readOnce().finally(() => {
      busy = null;
    });
    return busy;
  };
  const arm = () => {
    if (on) timer = setTimer(tick, failed ? retryMs : everyMs);
  };
  const tick = () => {
    timer = null;
    ask().finally(arm);
  };
  return {
    ask,
    start() {
      if (on) return;
      on = true;
      onUnknownLootStamp(() => {
        if (on && nowMs() - askedAt >= gapMs) ask();
      });
      tick();
    },
    stop() {
      if (!on) return;
      on = false;
      stops++;
      if (timer) clearTimer(timer);
      timer = null;
      onUnknownLootStamp(null);
      install(null);
    },
  };
}

/** @type {ReturnType<typeof createLootRatesRead> | null} */
let pageRead = null;

/**
 * Starts the page's reader when the world boots online, and stops it when the world boots again offline.
 * @param {string} [search] the boot's query, online when it says so
 */
export function lootRatesReadForPage(search = globalThis.location?.search ?? '') {
  if (!isOnlinePage(search)) return pageRead?.stop();
  pageRead ??= createLootRatesRead({ read: accountLootRates({ fetch: (url, init) => globalThis.fetch(url, init), storage: appStorage() }).read });
  pageRead.start();
}
