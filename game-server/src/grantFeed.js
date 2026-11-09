// The game server's feed of grants to the account service (src/net/gsGrantLaw.js): each take the rooms' loot grants,
// written into the character's record there so a save that brings the piece is believed. `push` never waits: a grant
// joins a queue, and a timer sends the queue a batch at a time, signed, off the tick. A post that fails is tried again,
// waiting longer each time, and the queue keeps at most `queueMax` grants, the oldest dropped past it. A batch the
// service finds stale is signed again at the service's time. With a feed log (feedLog.js) the queue is kept on disk
// too, and a restart sends what the last run left. It runs on the main thread: room workers post their grants with
// their frames, so one key signs and one stream fills each batch. With no key the feed is off: it says so once and
// counts what it is handed. The homes' events go by a lane for each character (laneFeed.js), with its constants.
import { Buffer } from 'node:buffer';
import { setInterval, clearInterval } from 'node:timers';
import {
  sealGsGrants,
  gsGrantValid,
  gsGrantAudienceOf,
  GS_GRANT_AUDIENCE_LIVE,
  GS_GRANT_PATH,
  GS_GRANT_SIG_HEADER,
  GS_GRANT_BATCH_MAX,
  GS_GRANT_ITEM_MAX_BYTES,
  GS_GRANT_MAX_BYTES,
} from '../../src/net/gsGrantLaw.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { REPORT_MS } from './tick.js';
import { openFeedLog } from './feedLog.js';

/** How long a grant waits for others to join its batch; a full batch goes at once. */
export const FEED_WAIT_MS = 1000;
/** The most grants the feed holds while the service is not reached: hours of a busy beta's takes. */
export const FEED_QUEUE_MAX = 20_000;
/** A failed post waits this long, doubling to the most, give or take a fifth. */
export const FEED_RETRY_MS = 1000;
export const FEED_RETRY_MAX_MS = 60_000;
/** How long one post waits on the service's answer. */
export const FEED_POST_MS = 8000;
/** How long a closing feed goes on sending what it holds. */
export const FEED_DRAIN_MS = 2000;
/** How many times one batch is signed again at the service's time after the service finds it stale. */
export const FEED_STALE_TRIES = 2;
/** A dropped grant, or a uid the service holds for another grant, is said at most this often. */
const DROP_SAID_MS = 60_000;

/**
 * One feed's carrier: its lines' name, the far end, its records' noun and off line, the door and header, the batch's
 * bounds, a record's law and seal, a record as queued (null: no realm character), and the far end's answer counted.
 * @typedef {{ name: string, far: string, noun: string, off: string, path: string, header: string, batchMax: number, maxBytes: number, itemMaxBytes: number,
 *   valid: (rec: any) => boolean, seal: (recs: any[], key: CryptoKey, o: { subtle: SubtleCrypto, nowMs: number, audience: string }) => Promise<{ body: Uint8Array, sig: string } | null>,
 *   wire: (rec: any) => any, counts: Record<string, number>, report: (counts: Record<string, number>, waiting: number) => string,
 *   took: (answer: any, ctx: { counts: Record<string, number>, log: (line: string) => void, nowMs: () => number, said: Record<string, number> }) => void }} FeedSpec
 */

const { subtle: defaultSubtle } = globalThis.crypto;

/** The fields the law reads, in a record of their own, the item copied: nothing else the rooms put on a grant is
 *  sent, and a room on this thread that changes the piece after the take changes nothing queued. */
const wireOf = (/** @type {any} */ grant) => ({
  uid: grant.uid,
  account: grant.account,
  ci: grant.ci,
  room: grant.room,
  canon: grant.canon,
  g: grant.g,
  p: grant.p,
  bonus: grant.bonus,
  item: grant.item == null ? null : globalThis.structuredClone(grant.item),
  gold: grant.gold,
  worth: grant.worth,
  at: grant.at,
});

/** @type {FeedSpec} */
const GRANTS = {
  name: 'grant feed',
  far: 'the account service',
  noun: 'grants',
  off: 'grant feed: off (no GS_GRANT_KEY): the account service records no grant from this server',
  path: GS_GRANT_PATH,
  header: GS_GRANT_SIG_HEADER,
  batchMax: GS_GRANT_BATCH_MAX,
  maxBytes: GS_GRANT_MAX_BYTES,
  itemMaxBytes: GS_GRANT_ITEM_MAX_BYTES,
  valid: gsGrantValid,
  seal: (recs, key, o) => sealGsGrants(recs, key, o),
  wire: (grant) => (grant.ci == null ? null : wireOf(grant)),
  counts: { written: 0, known: 0, clash: 0, refused: 0 },
  took(answer, { counts, log, nowMs, said }) {
    counts.written += Number(answer?.written) || 0;
    counts.known += Number(answer?.known) || 0;
    counts.refused += Number(answer?.refused) || 0;
    counts.bad += Number(answer?.bad) || 0;
    const clash = Number(answer?.clash) || 0;
    counts.clash += clash;
    if (clash && nowMs() - (said.clash ?? -Infinity) >= DROP_SAID_MS) {
      said.clash = nowMs();
      log(`grant feed: ${counts.clash} grants named a uid the account service holds for another grant`);
    }
  },
  report: (c, waiting) =>
    `grant feed: taken ${c.taken} sent ${c.sent} written ${c.written} waiting ${waiting} dropped ${c.dropped + c.stale} bad ${c.bad + c.rejected} clash ${c.clash} no record ${c.unseated}`,
};

/**
 * A feed to `url` for `spec`, signing with `key` (Ed25519 private, or null: off) for `audience`, its queue on disk in
 * `store` when there is one. Answers `{ on, push, flush, close, stats }`: `push(rec)` takes a record, `flush()` sends
 * what waits, `close()` sends what it can within FEED_DRAIN_MS and leaves the rest to the store. Past `log`, a test's.
 * @param {FeedSpec} spec
 * @param {{ url: string, key: CryptoKey|null, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void, nowMs?: () => number, subtle?: SubtleCrypto,
 *   waitMs?: number, queueMax?: number, retryMs?: number, retryMaxMs?: number, postMs?: number, reportMs?: number, random?: () => number, store?: import('./feedLog.js').FeedLog | null }} options
 */
export function createFeed(
  spec,
  {
    url,
    key,
    audience = GS_GRANT_AUDIENCE_LIVE,
    fetch = globalThis.fetch,
    log = console.log,
    nowMs = Date.now,
    subtle = defaultSubtle,
    waitMs = FEED_WAIT_MS,
    queueMax = FEED_QUEUE_MAX,
    retryMs = FEED_RETRY_MS,
    retryMaxMs = FEED_RETRY_MAX_MS,
    postMs = FEED_POST_MS,
    reportMs = REPORT_MS,
    random = Math.random,
    store = null,
  },
) {
  /** @type {Record<string, number>} */
  const counts = { taken: 0, unseated: 0, sent: 0, bad: 0, rejected: 0, stale: 0, dropped: 0, ...spec.counts };
  const stats = () => ({ ...counts, waiting: queue.length - head + (inflight ? inflight.size : 0), failing: fails });
  /** @type {any[]} */
  let queue = [];
  let head = 0;
  let fails = 0;
  /** @type {{ size: number, done: Promise<void> } | null} */
  let inflight = null;
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;
  /** The timer is set to send at once: a full batch waits on nothing. */
  let soon = false;
  let closed = false;
  let droppedSaidAt = -Infinity;
  /** The far end's clock less this one's, ms, as its last stale answer said. */
  let skew = 0;
  let reported = '';
  const ctx = { counts, log, nowMs, said: {} };

  if (!key || !url) {
    log(spec.off);
    return {
      on: false,
      push: () => {
        counts.taken++;
      },
      flush: async () => {},
      close: async () => {},
      stats,
    };
  }

  const waiting = () => queue.length - head;
  const compact = () => {
    if (head > 1024 && head * 2 > queue.length) {
      queue = queue.slice(head);
      head = 0;
    }
  };
  /** Past its bound the queue loses its oldest records: a long outage costs the oldest, never the newest. */
  const trim = () => {
    const over = waiting() - queueMax;
    if (over <= 0) return;
    store?.took(queue.slice(head, head + over));
    head += over;
    counts.dropped += over;
    compact();
    if (nowMs() - droppedSaidAt >= DROP_SAID_MS) {
      droppedSaidAt = nowMs();
      log(`${spec.name}: ${counts.dropped} ${spec.noun} dropped past the queue's ${queueMax} while ${spec.far} is not reached`);
    }
  };
  /** A full batch cuts a batch's wait short, never a failed post's. */
  const arm = (/** @type {number} */ ms) => {
    if (inflight || closed || !waiting()) return;
    if (timer && (ms > 0 || soon || fails)) return;
    if (timer) clearTimeout(timer);
    soon = ms === 0;
    timer = setTimeout(() => {
      timer = null;
      soon = false;
      sendOne();
    }, ms);
    timer.unref?.();
  };
  const backoff = () => Math.min(retryMaxMs, retryMs * 2 ** Math.max(0, fails - 1)) * (0.8 + 0.4 * random());

  /** The next batch off the head of the queue: up to the spec's batch within its bytes. */
  const take = () => {
    /** @type {any[]} */
    const batch = [];
    let bytes = 64;
    while (head < queue.length && batch.length < spec.batchMax) {
      const rec = queue[head];
      const size = spec.valid(rec) ? Buffer.byteLength(JSON.stringify(rec)) : -1;
      if (size < 0 || size > spec.itemMaxBytes) {
        head++;
        counts.bad++;
        store?.took([rec]);
        continue;
      }
      if (bytes + size + 1 > spec.maxBytes) break;
      batch.push(rec);
      bytes += size + 1;
      head++;
    }
    compact();
    return batch;
  };

  /** One post: 'sent', 'drop' (the far end refused the batch's shape, which no try mends) or 'retry'. A stale answer
   *  signs the batch again at the far end's time, FEED_STALE_TRIES times at most. */
  const post = async (/** @type {any[]} */ batch) => {
    for (let tries = 0; ; tries++) {
      const sealed = await spec.seal(batch, key, { subtle, nowMs: nowMs() + skew, audience }).catch(() => null);
      if (!sealed) {
        counts.bad += batch.length;
        return 'drop';
      }
      let res = null;
      try {
        res = await fetch(`${url}${spec.path}`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', [spec.header]: sealed.sig },
          body: sealed.body,
          signal: globalThis.AbortSignal.timeout(postMs),
        });
      } catch (e) {
        return failed(`is not reached (${e?.message ?? e})`);
      }
      const answer = await res.json().catch(() => null);
      if (res.ok) {
        counts.sent += batch.length;
        spec.took(answer, ctx);
        if (fails) log(`${spec.name}: ${spec.far} is reached again after ${fails} failed tries`);
        fails = 0;
        return 'sent';
      }
      if (answer?.error !== 'gs-stale') return refusal(res.status, answer, batch.length);
      const theirs = Number(answer?.now);
      if (Number.isSafeInteger(theirs) && theirs > 0) skew = theirs - nowMs();
      if (tries < FEED_STALE_TRIES) continue;
      counts.stale += batch.length;
      log(`${spec.name}: ${spec.far} found a batch of ${batch.length} stale ${tries + 1} times; dropped`);
      return 'drop';
    }
  };
  const refusal = (/** @type {number} */ status, /** @type {any} */ answer, /** @type {number} */ size) => {
    if (status === 400 || status === 413) {
      counts.rejected += size;
      log(`${spec.name}: ${spec.far} refused a batch of ${size} (${status} ${answer?.error ?? ''})`);
      return 'drop';
    }
    return failed(`answered ${status} ${answer?.error ?? ''}`.trim());
  };
  const failed = (/** @type {string} */ why) => {
    fails++;
    if (fails === 1) log(`${spec.name}: ${spec.far} ${why}; trying again with ${waiting()} more waiting`);
    return 'retry';
  };

  /** Sends one batch, and arms the next: at once while a full batch waits, after the backoff when the post failed. */
  const sendOne = () => {
    if (inflight || !waiting()) return inflight?.done ?? Promise.resolve();
    store?.flush();
    const batch = take();
    if (!batch.length) return Promise.resolve();
    const done = post(batch).then((outcome) => {
      inflight = null;
      if (outcome === 'retry') {
        queue = [...batch, ...queue.slice(head)];
        head = 0;
        trim();
        arm(backoff());
      } else {
        store?.took(batch);
        arm(waiting() >= spec.batchMax ? 0 : waitMs);
      }
    });
    inflight = { size: batch.length, done };
    return done;
  };

  const report =
    reportMs > 0
      ? setInterval(() => {
          const line = spec.report(counts, stats().waiting);
          if (line !== reported) log(line);
          reported = line;
        }, reportMs)
      : null;
  report?.unref?.();
  log(`${spec.name}: on, to ${url}${spec.path}`);
  if (store?.pending.length) {
    queue = [...store.pending];
    log(`${spec.name}: ${queue.length} ${spec.noun} left by the last run go first`);
    trim();
    arm(waitMs);
  }

  /** Sends every batch waiting now, one after another, and stops at a failure. */
  const flush = async () => {
    if (timer) clearTimeout(timer);
    timer = null;
    soon = false;
    for (let guard = 0; guard < 1000; guard++) {
      if (inflight) await inflight.done;
      else if (!waiting() || closed) break;
      else {
        const before = counts.sent + counts.bad + counts.rejected + counts.stale;
        await sendOne();
        if (counts.sent + counts.bad + counts.rejected + counts.stale === before) break;
      }
    }
  };
  /** Sends what it holds for `drainMs` at most, then takes no more; what is left waits on disk for the next run. */
  const close = async (drainMs = FEED_DRAIN_MS) => {
    if (report) clearInterval(report);
    /** @type {ReturnType<typeof setTimeout> | undefined} */
    let stop;
    await Promise.race([flush(), new Promise((resolve) => (stop = setTimeout(resolve, drainMs)))]);
    clearTimeout(stop);
    closed = true;
    if (timer) clearTimeout(timer);
    timer = null;
    soon = false;
    store?.flush();
  };
  /** Takes one record; never waits and never throws. */
  const push = (/** @type {any} */ rec) => {
    counts.taken++;
    if (closed) return;
    if (!rec || typeof rec !== 'object') {
      counts.unseated++;
      return;
    }
    let wire = null;
    try {
      wire = spec.wire(rec);
    } catch {
      counts.bad++;
      return;
    }
    if (wire == null) {
      counts.unseated++;
      return;
    }
    queue.push(wire);
    store?.add(wire);
    trim();
    arm(waiting() >= spec.batchMax ? 0 : waitMs);
  };
  return { on: true, push, flush, close, stats };
}

/**
 * The grant feed to the account service at `url`. See createFeed for its options.
 * @param {Parameters<typeof createFeed>[1]} options
 */
export const createGrantFeed = (options) => createFeed(GRANTS, options);

/**
 * The feed the environment asks for: GS_GRANT_KEY, the game server's private half (base64 PKCS8, as
 * tools/mintGateKeys.mjs mints a pair), signing for the account service at `url` in GS_GRANT_AUDIENCE (live when
 * unset), its queue kept under GS_FEED_DIR when that is set. Off with no key, a bad one, or an audience that is no name.
 * @param {Record<string, string|undefined>} env @param {{ url: string, log?: (line: string) => void }} options
 */
export async function grantFeedFromEnv(env, { url, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: defaultSubtle }) : null;
  if (raw && !audience) log('grant feed: GS_GRANT_AUDIENCE is no audience (a-z, 0-9 and -)');
  else if (raw && !key) log('grant feed: GS_GRANT_KEY is no Ed25519 private key');
  const store = key && env.GS_FEED_DIR ? openFeedLog(`${env.GS_FEED_DIR}/grants.log`, { log }) : null;
  return createGrantFeed({ url, key, audience: audience ?? GS_GRANT_AUDIENCE_LIVE, log, store });
}
