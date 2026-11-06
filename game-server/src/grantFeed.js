// The game server's feed of grants to the account service (src/net/gsGrantLaw.js): each take the rooms' loot grants,
// written into the character's record there so a save that brings the piece is believed. `push` never waits: a grant
// joins a queue, and a timer sends the queue a batch at a time, signed, off the tick. A post that fails is tried again,
// waiting longer each time, and the queue keeps at most `queueMax` grants, the oldest dropped past it. A batch the
// service finds stale is signed again at the service's time. It runs on the main thread: room workers post their
// grants with their frames, so one key signs and one stream fills each batch. With no key the feed is off: it says so
// once and counts what it is handed.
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

/**
 * A feed to the account service at `url`, signing with `key` (an Ed25519 private CryptoKey, or null: off) for its
 * `audience` (the service's environment). Answers `{ on, push, flush, close, stats }`. `push(grant)` takes one grant
 * record as the loot hands it; a seat with no realm character (`ci` null) is counted and sent nowhere. `flush()` sends
 * what waits now; `close()` sends what it can within FEED_DRAIN_MS and stops. Every number past `log` is a test's.
 * @param {{ url: string, key: CryptoKey|null, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void,
 *   nowMs?: () => number, subtle?: SubtleCrypto, waitMs?: number, queueMax?: number, retryMs?: number,
 *   retryMaxMs?: number, postMs?: number, reportMs?: number, random?: () => number }} options
 */
export function createGrantFeed({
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
}) {
  const counts = {
    taken: 0,
    unseated: 0,
    sent: 0,
    written: 0,
    known: 0,
    clash: 0,
    refused: 0,
    bad: 0,
    rejected: 0,
    stale: 0,
    dropped: 0,
  };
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
  let clashSaidAt = -Infinity;
  /** The service's clock less this one's, ms, as its last stale answer said. */
  let skew = 0;
  let reported = '';

  if (!key || !url) {
    log('grant feed: off (no GS_GRANT_KEY): the account service records no grant from this server');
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
  /** Past its bound the queue loses its oldest grants: a long outage costs the oldest takes, never the newest. */
  const trim = () => {
    const over = waiting() - queueMax;
    if (over <= 0) return;
    head += over;
    counts.dropped += over;
    compact();
    if (nowMs() - droppedSaidAt >= DROP_SAID_MS) {
      droppedSaidAt = nowMs();
      log(`grant feed: ${counts.dropped} grants dropped past the queue's ${queueMax} while the account service is not reached`);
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

  /** The next batch off the head of the queue: up to GS_GRANT_BATCH_MAX grants within GS_GRANT_MAX_BYTES. */
  const take = () => {
    /** @type {any[]} */
    const batch = [];
    let bytes = 64;
    while (head < queue.length && batch.length < GS_GRANT_BATCH_MAX) {
      const grant = queue[head];
      const size = gsGrantValid(grant) ? Buffer.byteLength(JSON.stringify(grant)) : -1;
      if (size < 0 || size > GS_GRANT_ITEM_MAX_BYTES) {
        head++;
        counts.bad++;
        continue;
      }
      if (bytes + size + 1 > GS_GRANT_MAX_BYTES) break;
      batch.push(grant);
      bytes += size + 1;
      head++;
    }
    compact();
    return batch;
  };

  /** One post: 'sent', 'drop' (the service refused the batch's shape, which no try mends) or 'retry'. A stale answer
   *  signs the batch again at the service's time, FEED_STALE_TRIES times at most. */
  const post = async (/** @type {any[]} */ batch) => {
    for (let tries = 0; ; tries++) {
      const sealed = await sealGsGrants(batch, key, { subtle, nowMs: nowMs() + skew, audience }).catch(() => null);
      if (!sealed) {
        counts.bad += batch.length;
        return 'drop';
      }
      let res = null;
      try {
        res = await fetch(`${url}${GS_GRANT_PATH}`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', [GS_GRANT_SIG_HEADER]: sealed.sig },
          body: sealed.body,
          signal: globalThis.AbortSignal.timeout(postMs),
        });
      } catch (e) {
        return failed(`is not reached (${e?.message ?? e})`);
      }
      const answer = await res.json().catch(() => null);
      if (res.ok) {
        took(answer, batch.length);
        if (fails) log(`grant feed: the account service is reached again after ${fails} failed tries`);
        fails = 0;
        return 'sent';
      }
      if (answer?.error !== 'gs-stale') return refusal(res.status, answer, batch.length);
      const theirs = Number(answer?.now);
      if (Number.isSafeInteger(theirs) && theirs > 0) skew = theirs - nowMs();
      if (tries < FEED_STALE_TRIES) continue;
      counts.stale += batch.length;
      log(`grant feed: the account service found a batch of ${batch.length} stale ${tries + 1} times; dropped`);
      return 'drop';
    }
  };
  /** A post the service took: its counts, and a uid it holds for another grant said once a minute at most. */
  const took = (/** @type {any} */ answer, /** @type {number} */ size) => {
    counts.sent += size;
    counts.written += Number(answer?.written) || 0;
    counts.known += Number(answer?.known) || 0;
    counts.refused += Number(answer?.refused) || 0;
    counts.bad += Number(answer?.bad) || 0;
    const clash = Number(answer?.clash) || 0;
    counts.clash += clash;
    if (clash && nowMs() - clashSaidAt >= DROP_SAID_MS) {
      clashSaidAt = nowMs();
      log(`grant feed: ${counts.clash} grants named a uid the account service holds for another grant`);
    }
  };
  const refusal = (/** @type {number} */ status, /** @type {any} */ answer, /** @type {number} */ size) => {
    if (status === 400 || status === 413) {
      counts.rejected += size;
      log(`grant feed: the account service refused a batch of ${size} (${status} ${answer?.error ?? ''})`);
      return 'drop';
    }
    return failed(`answered ${status} ${answer?.error ?? ''}`.trim());
  };
  const failed = (/** @type {string} */ why) => {
    fails++;
    if (fails === 1) log(`grant feed: the account service ${why}; trying again with ${waiting()} more waiting`);
    return 'retry';
  };

  /** Sends one batch, and arms the next: at once while a full batch waits, after the backoff when the post failed. */
  const sendOne = () => {
    if (inflight || !waiting()) return inflight?.done ?? Promise.resolve();
    const batch = take();
    if (!batch.length) return Promise.resolve();
    const done = post(batch).then((outcome) => {
      inflight = null;
      if (outcome === 'retry') {
        queue = [...batch, ...queue.slice(head)];
        head = 0;
        trim();
        arm(backoff());
      } else arm(waiting() >= GS_GRANT_BATCH_MAX ? 0 : waitMs);
    });
    inflight = { size: batch.length, done };
    return done;
  };

  const report = reportMs > 0 ? setInterval(() => {
    const line = `grant feed: taken ${counts.taken} sent ${counts.sent} written ${counts.written} waiting ${stats().waiting} dropped ${counts.dropped + counts.stale} bad ${counts.bad + counts.rejected} clash ${counts.clash} no record ${counts.unseated}`;
    if (line !== reported) log(line);
    reported = line;
  }, reportMs) : null;
  report?.unref?.();
  log(`grant feed: on, to ${url}${GS_GRANT_PATH}`);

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
  /** Sends what it holds for `drainMs` at most, then takes no more. */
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
  };
  /** Takes one grant; never waits and never throws. */
  const push = (/** @type {any} */ grant) => {
    counts.taken++;
    if (closed) return;
    if (!grant || typeof grant !== 'object' || grant.ci == null) {
      counts.unseated++;
      return;
    }
    let wire = null;
    try {
      wire = wireOf(grant);
    } catch {
      counts.bad++;
      return;
    }
    queue.push(wire);
    trim();
    arm(waiting() >= GS_GRANT_BATCH_MAX ? 0 : waitMs);
  };
  return { on: true, push, flush, close, stats };
}

/**
 * The feed the environment asks for: GS_GRANT_KEY, the game server's private half (base64 PKCS8, as
 * tools/mintGateKeys.mjs mints a pair), signing for the account service at `url` in GS_GRANT_AUDIENCE (live when
 * unset). Off with no key, a bad one, or an audience that is no name.
 * @param {Record<string, string|undefined>} env @param {{ url: string, log?: (line: string) => void }} options
 */
export async function grantFeedFromEnv(env, { url, log = console.log }) {
  const raw = env.GS_GRANT_KEY ?? '';
  const audience = gsGrantAudienceOf(env);
  const key = raw && audience ? await importReceiptKey(raw, { subtle: defaultSubtle }) : null;
  if (raw && !audience) log('grant feed: GS_GRANT_AUDIENCE is no audience (a-z, 0-9 and -)');
  else if (raw && !key) log('grant feed: GS_GRANT_KEY is no Ed25519 private key');
  return createGrantFeed({ url, key, audience: audience ?? GS_GRANT_AUDIENCE_LIVE, log });
}
