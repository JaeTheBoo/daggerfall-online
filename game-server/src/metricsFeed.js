// @ts-check
// The staff's measure on its way to the account service (src/net/gsMetricsLaw.js): each minute's batches, signed with
// the key that signs the grants and posted one after another, off the tick. A measure is worth little late, so this
// is no grant feed: a batch the service is not reached for is tried once more and then dropped, one the service
// refuses is dropped at once, and each is counted. Past a short queue the oldest batch goes. STAFF_METRICS=on turns
// it on, with the main thread's tally and its keep (measure.js, measureKeep.js).
import { setTimeout as sleep } from 'node:timers/promises';
import { sealGsMetrics, GS_METRICS_PATH, GS_METRICS_SIG_HEADER } from '../../src/net/gsMetricsLaw.js';
import { metricsFromEnv } from '../../src/net/metricsLaw.js';
import { gsGrantAudienceOf, GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { setMeasure } from './measure.js';
import { createMeasureKeep } from './measureKeep.js';

/** How long one post waits on the service's answer, and how long a batch waits for its second try. */
export const METRICS_POST_MS = 8000;
export const METRICS_RETRY_MS = 5000;
/** The most batches that wait their turn: a few minutes' worth. */
export const METRICS_QUEUE_MAX = 24;
/** How long a closing feed goes on sending what it holds. */
export const METRICS_DRAIN_MS = 2000;
/** A batch refused or dropped is said at most this often, with the counts so far. */
const SAID_MS = 60_000;

const { subtle: defaultSubtle } = globalThis.crypto;

/** Whether an answer's status says the service refused the batch itself, which no second try mends. @param {number} status */
const refusedBy = (status) => status >= 400 && status < 500 && status !== 408 && status !== 429;

/**
 * A feed of batches to the door at `url`, signed with `key` for `audience`. Answers `{ send, close, stats }`:
 * `send(batch)` never waits and never throws, `close()` sends what it can within `drainMs`.
 * @param {{ url: string, key: CryptoKey, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void, nowMs?: () => number,
 *   subtle?: SubtleCrypto, postMs?: number, retryMs?: number, queueMax?: number }} o
 */
export function createMetricsFeed({ url, key, audience = GS_GRANT_AUDIENCE_LIVE, fetch = globalThis.fetch, log = console.log, nowMs = Date.now, subtle = defaultSubtle, postMs = METRICS_POST_MS, retryMs = METRICS_RETRY_MS, queueMax = METRICS_QUEUE_MAX }) {
  const counts = { taken: 0, sent: 0, refused: 0, dropped: 0, bad: 0 };
  /** @type {any[]} */
  const queue = [];
  /** @type {Promise<void> | null} */
  let running = null;
  let closed = false;
  let saidAt = -Infinity;
  let failing = false;

  const say = (/** @type {string} */ what) => {
    if (nowMs() - saidAt < SAID_MS) return;
    saidAt = nowMs();
    log(`metrics feed: ${what}; sent ${counts.sent} refused ${counts.refused} dropped ${counts.dropped} bad ${counts.bad}`);
  };

  /** One batch: sent, refused by the service, or dropped after its second try. */
  const post = async (/** @type {any} */ batch) => {
    for (let tries = 0; tries < 2; tries++) {
      const sealed = await sealGsMetrics(batch, key, { subtle, nowMs: nowMs(), audience }).catch(() => null);
      if (!sealed) {
        counts.bad++;
        return say('a batch that is none, or too old to tell, was not sent');
      }
      let res = null;
      let why = '';
      try {
        res = await fetch(url, { method: 'POST', headers: { 'content-type': 'application/json', [GS_METRICS_SIG_HEADER]: sealed.sig }, body: sealed.body, signal: globalThis.AbortSignal.timeout(postMs) });
      } catch (e) {
        why = `is not reached (${/** @type {any} */ (e)?.message ?? e})`;
      }
      const answer = res ? await res.json().catch(() => null) : null;
      if (res?.ok) {
        counts.sent++;
        if (failing) log('metrics feed: the account service is reached again');
        failing = false;
        return undefined;
      }
      if (res && refusedBy(res.status)) {
        counts.refused++;
        return say(`the account service refused a batch (${res.status} ${answer?.error ?? ''})`.replace(' )', ')'));
      }
      if (res) why = `answered ${res.status}`;
      if (tries === 0 && !closed) await sleep(retryMs, undefined, { ref: false });
      else {
        counts.dropped++;
        failing = true;
        return say(`the account service ${why}, a batch dropped`);
      }
    }
    return undefined;
  };

  const pump = async () => {
    while (queue.length) await post(queue.shift()).catch(() => void counts.dropped++);
    running = null;
  };

  return {
    send(/** @type {any} */ batch) {
      counts.taken++;
      if (closed) return;
      queue.push(batch);
      while (queue.length > queueMax) {
        queue.shift();
        counts.dropped++;
      }
      running ??= pump();
    },
    async close(drainMs = METRICS_DRAIN_MS) {
      closed = true;
      /** @type {ReturnType<typeof setTimeout> | undefined} */
      let stop;
      await Promise.race([running ?? Promise.resolve(), new Promise((resolve) => (stop = setTimeout(resolve, drainMs)))]);
      clearTimeout(stop);
    },
    stats: () => ({ ...counts, waiting: queue.length }),
  };
}

/** The door the environment names: GS_METRICS_URL whole, else the grant feed's address with the metrics' path. @param {Record<string, string|undefined>} env @param {string} url */
export const metricsDoorOf = (env, url) => env.GS_METRICS_URL || `${String(url).replace(/\/+$/, '')}${GS_METRICS_PATH}`;

/**
 * The staff's measure the environment asks for. STAFF_METRICS=on with GS_GRANT_KEY (and GS_GRANT_AUDIENCE, live when
 * unset) starts this thread's tally, the keep and the feed: `heard` takes each thread's report. Off, or with no key
 * to sign with, nothing is counted and `heard` is null. A STAFF_METRICS that is no mode stops the start.
 * @param {Record<string, string|undefined>} env @param {{ url: string, log?: (line: string) => void, fetch?: typeof globalThis.fetch, reportMs?: number }} o
 */
export async function staffMeasureFromEnv(env, { url, log = console.log, fetch = globalThis.fetch, reportMs = undefined }) {
  const off = { on: false, heard: null, minute: () => [], close: async () => {} };
  if (metricsFromEnv(env.STAFF_METRICS) !== 'on') return off;
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: defaultSubtle }) : null;
  if (!key) {
    log('staff measure: STAFF_METRICS=on counts and sends nothing without GS_GRANT_KEY and its audience');
    return off;
  }
  const door = metricsDoorOf(env, url);
  const feed = createMetricsFeed({ url: door, key, audience: audience ?? GS_GRANT_AUDIENCE_LIVE, log, fetch });
  setMeasure('on');
  const keep = createMeasureKeep({ send: feed.send, log, ...(reportMs ? { reportMs } : {}) });
  keep.start();
  log(`staff measure: on, a batch a minute to ${door}`);
  return {
    on: true,
    heard: keep.heard,
    minute: keep.minute,
    close: async () => {
      keep.close();
      await feed.close();
      setMeasure('off');
    },
  };
}
