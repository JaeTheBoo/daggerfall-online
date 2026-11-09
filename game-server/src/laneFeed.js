// The game server's feed to the characters' homes, a lane for each character (homeFeed.js). A post carries the lanes
// that are due, and the relay's door answers each home on its own (characterHome.js gsEvDoor), so a home that fails
// waits out its own backoff and goes again in a post of its own kind while the other lanes go on. A lane has one post
// out at a time, so a character's events reach its home in order. A home keeps its owned copy in memory until a mark
// asks it to store, so a lane holds what its home applied and has not stored, asks for a store once it holds
// LANE_HOLD_MAX or has held one LANE_HOLD_MS, and sends again what a home that came back from storage lost. A record
// leaves the feed's log (feedLog.js) once its home stored it or did not apply it, read a new copy off the save or held
// no character, or once the relay refused it or the queue's bound dropped it.
import { Buffer } from 'node:buffer';
import { setInterval, clearInterval } from 'node:timers';
import { GS_GRANT_AUDIENCE_LIVE } from '../../src/net/gsGrantLaw.js';
import { GS_EV_LIFE_RE } from '../../src/net/gsEvLaw.js';
import { REPORT_MS } from './tick.js';
import { FEED_WAIT_MS, FEED_QUEUE_MAX, FEED_RETRY_MS, FEED_RETRY_MAX_MS, FEED_POST_MS, FEED_DRAIN_MS, FEED_STALE_TRIES } from './grantFeed.js';

/** The most events a home holds unstored before its lane asks it to store its copy, and the longest it holds one, ms. */
export const LANE_HOLD_MAX = 60;
export const LANE_HOLD_MS = 60_000;
/** The most posts out at once. */
export const LANE_POSTS_MAX = 4;
/** A batch's bytes around its events, and one lane's mark in it, at most. */
const BATCH_WRAP = 128;
const MARK_BYTES = 80;
/** A dropped record, or a home that failed, is said at most this often. */
const SAID_MS = 60_000;
/** Past its bound the feed drops down to this share of it, so it reads its lanes once for many records. */
const TRIM_TO = 0.95;

/**
 * One feed's carrier, as grantFeed.js FeedSpec has it, for records that carry their character (`ci`) and a sequence
 * (`s`) that rises as they are pushed. `seal` signs the records with each lane's mark, `[life, at, keep]` by character.
 * @typedef {{ name: string, far: string, noun: string, off: string, path: string, header: string, batchMax: number, maxBytes: number, itemMaxBytes: number,
 *   valid: (rec: any) => boolean, wire: (rec: any) => any,
 *   seal: (recs: any[], key: CryptoKey, o: { subtle: SubtleCrypto, nowMs: number, audience: string, hs: Record<string, [string, number, number]> }) => Promise<{ body: Uint8Array, sig: string } | null>,
 *   report: (counts: Record<string, number>, now: { waiting: number, holding: number, failing: number }) => string }} LaneSpec
 */
const { subtle: defaultSubtle } = globalThis.crypto;

/**
 * A feed to `url` for `spec`, signing with `key` (Ed25519 private, or null: off) for `audience`, its records on disk in
 * `store` when there is one. Answers `{ on, push, flush, close, stats }`: `push(rec)` takes a record, `flush()` sends
 * what waits and the stores due, `close()` asks every home to store and sends what it can within FEED_DRAIN_MS.
 * @param {LaneSpec} spec @param {{ url: string, key: CryptoKey|null, audience?: string, fetch?: typeof globalThis.fetch, log?: (line: string) => void,
 *   nowMs?: () => number, subtle?: SubtleCrypto, waitMs?: number, queueMax?: number, retryMs?: number, retryMaxMs?: number, postMs?: number, reportMs?: number,
 *   random?: () => number, store?: import('./feedLog.js').FeedLog | null, holdMax?: number, holdMs?: number, postsMax?: number,
 *   answered?: ((ci: string, answer: any) => void) | null }} options
 */
export function createLaneFeed(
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
    holdMax = LANE_HOLD_MAX,
    holdMs = LANE_HOLD_MS,
    postsMax = LANE_POSTS_MAX,
    answered = null,
  },
) {
  /** @type {Record<string, number>} */
  const counts = { taken: 0, unseated: 0, sent: 0, applied: 0, unheld: 0, resent: 0, bad: 0, rejected: 0, stale: 0, dropped: 0 };
  /**
   * A character's lane: what waits to go (since when), how many of those at its front are owed, whether a post holds it,
   * what its home applied and has not stored (since when), its failed tries and when it may go again, its home's copy as
   * last heard (its name, the last sequence applied and the last stored), the last sequence a gap sent again, and the
   * count of posts failed whole when its home last answered.
   * @typedef {{ ci: string, q: any[], owed: number, since: number, out: boolean, held: any[], heldAt: number, fails: number,
   *   until: number, life: string, at: number, kept: number, resentTo: number, heard: number }} Lane
   */
  /** @type {Map<string, Lane>} */
  const lanes = new Map();
  const stats = () => {
    let holding = 0;
    let failing = 0;
    for (const lane of lanes.values()) {
      holding += lane.held.length;
      if (lane.fails) failing++;
    }
    return { ...counts, waiting: unsent + flying, holding, failing };
  };
  /** Records in the lanes' queues, those in a post, and those in lanes that failed when the lanes were last read. */
  let unsent = 0;
  let flying = 0;
  let stuck = 0;
  /** Records owed: the last run's, and those a home lost. The bound never drops one, as its home may have applied it. */
  let owing = 0;
  /** Posts that failed whole, since the start; store asks a home answered without a store. */
  let failedPosts = 0;
  let unkept = 0;
  /**
   * A lane's records in one post: whether it carries only an event its home applied (`again`), whether it asks a store,
   * how many of its records were owed, and whether it carries the last a gap sent again.
   * @typedef {{ lane: Lane, recs: any[], again: boolean, keep: boolean, owed: number, resent: boolean }} Part
   */
  /** @type {WeakMap<object, number>} each record's bytes */
  const sizes = new WeakMap();
  /** @type {Set<Promise<void>>} */
  const posts = new Set();
  /** @type {ReturnType<typeof setTimeout> | null} */
  let timer = null;
  let timerAt = Infinity;
  let closed = false;
  /** A closing feed asks every home it sends to to store its copy. */
  let keepAll = false;
  /** @type {Set<Lane> | null} while a flush runs: the lanes that failed in it, which it sends no more */
  let flushing = null;
  /** The far end's clock less this one's, ms, as its last stale answer said; posts failed in a row. */
  let skew = 0;
  let down = 0;
  let homesFailed = 0;
  const said = { drop: -Infinity, home: -Infinity, keep: -Infinity };
  let reported = '';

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

  /** @param {string} ci */
  const laneOf = (ci) => {
    let lane = lanes.get(ci);
    if (!lane) {
      lane = { ci, q: [], owed: 0, since: 0, out: false, held: [], heldAt: 0, fails: 0, until: 0, life: '', at: 0, kept: 0, resentTo: 0, heard: failedPosts };
      lanes.set(ci, lane);
    }
    return lane;
  };
  /** A lane with nothing in it is forgotten: its home's next answer says where its copy stands. @param {Lane} lane */
  const forget = (lane) => {
    if (!lane.q.length && !lane.held.length && !lane.out && !lane.fails) lanes.delete(lane.ci);
  };
  /**
   * A record into its lane, or counted bad and taken: its law and its bytes. One the last run left (`stored`) is owed,
   * as its home may hold it unstored, and the last run's go before any new one.
   * @param {any} rec @param {boolean} stored
   */
  const admit = (rec, stored) => {
    const size = spec.valid(rec) ? Buffer.byteLength(JSON.stringify(rec)) : -1;
    if (size < 0 || size > spec.itemMaxBytes) {
      counts.bad++;
      if (stored) store?.took([rec]);
      return;
    }
    if (!stored) store?.add(rec);
    sizes.set(rec, size);
    const lane = laneOf(rec.ci);
    if (!lane.q.length) lane.since = nowMs();
    lane.q.push(rec);
    unsent++;
    if (stored) {
      lane.owed++;
      owing++;
    }
  };
  /**
   * Past its bound the feed drops its oldest records that are not owed, down to TRIM_TO of the bound: a long outage
   * costs the oldest, never the newest. Past its owed ones each lane's records rise by sequence, so a heap of the lanes
   * by the next to drop finds the oldest of all.
   */
  const trim = () => {
    if (unsent - owing <= queueMax) return;
    let drop = unsent - owing - Math.floor(queueMax * TRIM_TO);
    /** @type {{ lane: Lane, cut: number }[]} */
    const cuts = [];
    for (const lane of lanes.values()) if (lane.q.length > lane.owed) cuts.push({ lane, cut: lane.owed });
    const heap = cuts.slice();
    const seqAt = (/** @type {number} */ i) => heap[i].lane.q[heap[i].cut].s;
    const sift = (/** @type {number} */ i) => {
      for (;;) {
        let low = i;
        if (2 * i + 1 < heap.length && seqAt(2 * i + 1) < seqAt(low)) low = 2 * i + 1;
        if (2 * i + 2 < heap.length && seqAt(2 * i + 2) < seqAt(low)) low = 2 * i + 2;
        if (low === i) return;
        [heap[i], heap[low]] = [heap[low], heap[i]];
        i = low;
      }
    };
    for (let i = (heap.length >> 1) - 1; i >= 0; i--) sift(i);
    for (; drop > 0 && heap.length; drop--) {
      if (++heap[0].cut >= heap[0].lane.q.length) {
        const end = /** @type {{ lane: Lane, cut: number }} */ (heap.pop());
        if (heap.length) heap[0] = end;
      }
      if (heap.length) sift(0);
    }
    /** @type {any[]} */
    const gone = [];
    for (const { lane, cut } of cuts) {
      if (cut === lane.owed) continue;
      for (const rec of lane.q.splice(lane.owed, cut - lane.owed)) gone.push(rec);
      forget(lane);
    }
    unsent -= gone.length;
    if (!gone.length) return;
    store?.took(gone);
    counts.dropped += gone.length;
    if (nowMs() - said.drop >= SAID_MS) {
      said.drop = nowMs();
      log(`${spec.name}: ${counts.dropped} ${spec.noun} dropped past the queue's ${queueMax} while ${spec.far} is not reached`);
    }
  };
  const backoff = (/** @type {number} */ fails) => Math.min(retryMaxMs, retryMs * 2 ** Math.max(0, fails - 1)) * (0.8 + 0.4 * random());

  /** Whether a lane's home is to be asked to store now. @param {Lane} lane @param {number} now */
  const keepDue = (lane, now) => lane.held.length > 0 && (keepAll || lane.held.length >= holdMax || lane.heldAt + holdMs <= now);
  /** When a lane is next due: what waits once it has waited, a store, a failed home's backoff. @param {Lane} lane */
  const dueOf = (lane) => {
    if (lane.out) return Infinity;
    let due = lane.q.length ? lane.since + waitMs : Infinity;
    if (lane.held.length) due = Math.min(due, keepAll || lane.held.length >= holdMax ? 0 : lane.heldAt + holdMs);
    return lane.fails ? Math.max(due, lane.until) : due;
  };
  /** @param {number} at */
  const arm = (at) => {
    if (closed || !Number.isFinite(at) || (timer && timerAt <= at)) return;
    if (timer) clearTimeout(timer);
    timerAt = at;
    timer = setTimeout(
      () => {
        timer = null;
        timerAt = Infinity;
        pump();
      },
      Math.max(0, at - nowMs()),
    );
    timer.unref?.();
  };

  /**
   * Starts every post it may. A lane goes when it is due, or with the others while a full batch waits or a flush runs;
   * lanes whose homes failed go in posts of their own, so a home that failed holds no other's events. A slow home that
   * answers within the door's wait holds its post until it does.
   */
  const pump = () => {
    if (closed) return;
    const now = nowMs();
    let ready = 0;
    stuck = 0;
    for (const lane of lanes.values()) if (!lane.out) lane.fails ? (stuck += lane.q.length) : (ready += lane.q.length);
    const full = ready >= spec.batchMax;
    /** @type {Lane[]} */
    const well = [];
    /** @type {Lane[]} */
    const failed = [];
    for (const lane of lanes.values()) {
      if (lane.out) continue;
      const go = flushing
        ? !flushing.has(lane) && (lane.q.length > 0 || keepDue(lane, now))
        : dueOf(lane) <= now || (full && !lane.fails && lane.q.length > 0);
      if (go) (lane.fails ? failed : well).push(lane);
    }
    for (const kind of [well, failed]) for (let i = 0; i < kind.length && posts.size < postsMax; ) i = start(kind, i, now);
    if (posts.size >= postsMax) return;
    let next = Infinity;
    for (const lane of lanes.values()) next = Math.min(next, dueOf(lane));
    arm(Math.max(next, now + 10));
  };

  /** One post of the lanes from `from` on, as many as one batch holds; answers where it stopped. @param {Lane[]} kind @param {number} from @param {number} now */
  const start = (kind, from, now) => {
    /** @type {Part[]} */
    const parts = [];
    let n = 0;
    let bytes = BATCH_WRAP;
    let i = from;
    for (; i < kind.length && n < spec.batchMax; i++) {
      const lane = kind[i];
      let room = bytes + MARK_BYTES;
      // after a post failed whole, a lane that holds events first sends the oldest alone: a relay that came back may be
      // an old one, whose home would apply a newer event and then skip what the lane holds (oldHome)
      const probe = lane.held.length > 0 && lane.heard < failedPosts;
      /** @type {any[]} */
      const recs = [];
      if (!probe)
        for (const rec of lane.q) {
          const size = sizes.get(rec) ?? spec.itemMaxBytes;
          if (n + recs.length >= spec.batchMax || room + size + 1 > spec.maxBytes) break;
          recs.push(rec);
          room += size + 1;
        }
      // a store asked with nothing new carries the oldest event the home applied, which it applies no more
      const again = probe || (!recs.length && keepDue(lane, now));
      if (again) {
        const first = lane.held[0];
        const size = sizes.get(first) ?? spec.itemMaxBytes;
        if (room + size + 1 <= spec.maxBytes) {
          recs.push(first);
          room += size + 1;
        }
      }
      if (!recs.length) {
        if (parts.length) break;
        continue;
      }
      const owed = again ? 0 : Math.min(lane.owed, recs.length);
      if (!again) {
        lane.q.splice(0, recs.length);
        unsent -= recs.length;
        flying += recs.length;
        lane.owed -= owed;
        owing -= owed;
      }
      lane.out = true;
      n += recs.length;
      bytes = room;
      const resent = !again && lane.resentTo > 0 && recs[recs.length - 1].s >= lane.resentTo;
      const keep = keepAll || keepDue(lane, now) || resent || (!again && lane.held.length + recs.length >= holdMax);
      parts.push({ lane, recs, again, keep, owed, resent });
    }
    if (parts.length) send(parts);
    return i > from ? i : from + 1;
  };

  /** @param {Part[]} parts */
  const send = (parts) => {
    store?.flush();
    const p = post(parts)
      .then(
        (outcome) => settle(parts, outcome),
        (e) => settle(parts, { fail: `failed (${e?.message ?? e})` }),
      )
      .finally(() => {
        posts.delete(p);
        pump();
      });
    posts.add(p);
  };

  /**
   * One post: `{ answer }`, `{ drop }` (the far end refused the batch's shape, which no try mends, or found it stale
   * past FEED_STALE_TRIES) or `{ fail }`. A stale answer signs the batch again at the far end's time.
   * @param {Part[]} parts @returns {Promise<{ answer?: any, drop?: 'bad' | 'rejected' | 'stale', fail?: string }>}
   */
  const post = async (parts) => {
    const recs = parts.flatMap((part) => part.recs).sort((a, b) => a.s - b.s);
    /** @type {Record<string, [string, number, number]>} */
    const hs = {};
    for (const { lane, keep } of parts) hs[lane.ci] = [lane.life, lane.at, keep ? 1 : 0];
    for (let tries = 0; ; tries++) {
      const sealed = await spec.seal(recs, key, { subtle, nowMs: nowMs() + skew, audience, hs }).catch(() => null);
      if (!sealed) return { drop: 'bad' };
      let res = null;
      try {
        res = await fetch(`${url}${spec.path}`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', [spec.header]: sealed.sig },
          body: sealed.body,
          signal: globalThis.AbortSignal.timeout(postMs),
        });
      } catch (e) {
        return { fail: `is not reached (${e?.message ?? e})` };
      }
      const answer = await res.json().catch(() => null);
      if (res.ok) return { answer };
      if (answer?.error !== 'gs-stale') {
        if (res.status !== 400 && res.status !== 413) return { fail: `answered ${res.status} ${answer?.error ?? ''}`.trim() };
        log(`${spec.name}: ${spec.far} refused a batch of ${recs.length} (${res.status} ${answer?.error ?? ''})`);
        return { drop: 'rejected' };
      }
      const theirs = Number(answer?.now);
      if (Number.isSafeInteger(theirs) && theirs > 0) skew = theirs - nowMs();
      if (tries < FEED_STALE_TRIES) continue;
      log(`${spec.name}: ${spec.far} found a batch of ${recs.length} stale ${tries + 1} times; dropped`);
      return { drop: 'stale' };
    }
  };

  /** A lane whose post failed: its records go back first, and it waits out its own backoff. @param {Part} part @param {number} now */
  const failLane = (part, now) => {
    const { lane } = part;
    if (!part.again) {
      if (!lane.q.length) lane.since = now;
      lane.q.unshift(...part.recs);
      unsent += part.recs.length;
      lane.owed += part.owed;
      owing += part.owed;
    }
    lane.fails++;
    lane.until = now + backoff(lane.fails);
    flushing?.add(lane);
  };
  /** What a home lost goes back to the front of its lane, owed, and goes at once. @param {Lane} lane @param {any[]} back @param {number} now */
  const requeue = (lane, back, now) => {
    lane.q.unshift(...back);
    lane.owed += back.length;
    owing += back.length;
    unsent += back.length;
    lane.since = now - waitMs;
    counts.resent += back.length;
  };
  /**
   * A lane whose home answered as an old relay's does: that home stores each event it applies and names no copy, and one
   * back from a rollback lacks what the lane held. That goes again first, owed, and the home applies what is past its
   * sequence. @param {Lane} lane @param {number} now
   */
  const oldHome = (lane, now) => {
    const back = lane.held;
    Object.assign(lane, { held: [], heldAt: 0, life: '', at: 0, kept: 0, resentTo: 0, heard: failedPosts });
    if (back.length) requeue(lane, back, now);
    forget(lane);
  };

  /** @param {Part[]} parts @param {{ answer?: any, drop?: 'bad' | 'rejected' | 'stale', fail?: string }} outcome */
  const settle = (parts, outcome) => {
    const now = nowMs();
    for (const part of parts) {
      part.lane.out = false;
      if (!part.again) flying -= part.recs.length;
    }
    if (outcome.fail) {
      down++;
      failedPosts++;
      if (down === 1) log(`${spec.name}: ${spec.far} ${outcome.fail}; trying again with ${unsent + flying} more waiting`);
      for (const part of parts) failLane(part, now);
      return;
    }
    if (down) log(`${spec.name}: ${spec.far} is reached again after ${down} failed tries`);
    down = 0;
    if (outcome.drop) {
      for (const part of parts) {
        if (part.again) failLane(part, now);
        else {
          counts[outcome.drop] += part.recs.length;
          store?.took(part.recs);
          forget(part.lane);
        }
      }
      return;
    }
    const answer = outcome.answer;
    counts.bad += Number(answer?.bad) || 0;
    const each = answer?.r && typeof answer.r === 'object' ? answer.r : null;
    if (each) {
      for (const part of parts) {
        const a = each[part.lane.ci];
        // a lane the door does not name had no event it found good: they are counted bad and go no more, and a store
        // asked with one waits out the lane's backoff
        if (a !== undefined) settleLane(part, a, now);
        else if (!part.again) store?.took(part.recs);
        else failLane(part, now);
        forget(part.lane);
      }
      return;
    }
    // an old relay answers once for the batch, when every home has: its homes store each event they apply
    counts.applied += Number(answer?.applied) || 0;
    counts.unheld += Number(answer?.unheld) || 0;
    for (const part of parts) {
      if (!part.again) {
        counts.sent += part.recs.length;
        store?.took(part.recs);
      }
      Object.assign(part.lane, { fails: 0, until: 0 });
    }
    for (const lane of lanes.values()) if (!lane.out) oldHome(lane, now);
  };

  /** One home's answer for its lane's part (characterHome.js Character _events). @param {Part} part @param {any} a @param {number} now */
  const settleLane = (part, a, now) => {
    const { lane } = part;
    if (a?.ok !== true) {
      homesFailed++;
      if (now - said.home >= SAID_MS) {
        said.home = now;
        log(`${spec.name}: ${homesFailed} answers from ${spec.far} failed; each waits and goes again alone`);
      }
      return failLane(part, now);
    }
    const sent = part.again ? [] : part.recs;
    const fails = lane.fails;
    Object.assign(lane, { fails: 0, until: 0, heard: failedPosts });
    answered?.(lane.ci, a);
    counts.sent += sent.length;
    counts.applied += Number(a.applied) || 0;
    if (a.held === false) {
      counts.unheld++;
      store?.took([...lane.held, ...sent]);
      Object.assign(lane, { held: [], heldAt: 0, life: '', at: 0, kept: 0, resentTo: 0 });
      return forget(lane);
    }
    // a home that answers no sequence is an old relay's, and stored what it applied
    if (!Number.isSafeInteger(a.at)) {
      store?.took(sent);
      return oldHome(lane, now);
    }
    // a name past the law would make the seal refuse every post that carries the lane
    const life = typeof a.life === 'string' && GS_EV_LIFE_RE.test(a.life) ? a.life : '';
    const at = a.at;
    const kept = Number.isSafeInteger(a.kept) ? a.kept : 0;
    // a copy checked out afresh was read off the save, which already holds what the last copy applied
    let held = lane.held;
    if (life !== lane.life) {
      store?.took(held);
      held = [];
    }
    Object.assign(lane, { life, at, kept });
    const all = held.concat(sent);
    if (a.gap) {
      // the home came back from storage behind the mark: what it lost goes again first, in order, and the post that
      // carries the last of it asks a store, so a home that goes again soon loses no more
      const back = all.filter((r) => r.s > at);
      store?.took(all.filter((r) => r.s <= at));
      Object.assign(lane, { held: [], heldAt: 0 });
      if (back.length) {
        requeue(lane, back, now);
        lane.resentTo = Math.max(lane.resentTo, back[back.length - 1].s);
      }
      return;
    }
    if (part.resent) lane.resentTo = 0;
    const still = all.filter((r) => r.s > kept && r.s <= at);
    store?.took(all.filter((r) => r.s <= kept || r.s > at));
    lane.heldAt = !still.length ? 0 : held.length ? lane.heldAt : now;
    lane.held = still;
    // a store asked and not made: the lane waits out its backoff before it asks again
    if (part.keep && still.length) {
      lane.fails = fails + 1;
      lane.until = now + backoff(lane.fails);
      flushing?.add(lane);
      unkept++;
      if (now - said.keep >= SAID_MS) {
        said.keep = now;
        log(`${spec.name}: ${unkept} store asks to ${spec.far} were answered with no store; each lane waits and asks again`);
      }
    }
    forget(lane);
  };

  const report =
    reportMs > 0
      ? setInterval(() => {
          const s = stats();
          const line = spec.report(counts, s);
          if (line !== reported) log(line);
          reported = line;
        }, reportMs)
      : null;
  report?.unref?.();
  log(`${spec.name}: on, to ${url}${spec.path}`);
  if (store?.pending.length) {
    for (const rec of store.pending) admit(rec, true);
    log(`${spec.name}: ${store.pending.length} ${spec.noun} left by the last run go first`);
    arm(nowMs() + waitMs);
  }

  /** Sends what waits and the stores due, round after round, each lane until it fails once. */
  const flush = async () => {
    if (closed) return;
    if (timer) clearTimeout(timer);
    timer = null;
    timerAt = Infinity;
    flushing = new Set();
    try {
      for (let guard = 0; guard < 10_000; guard++) {
        pump();
        if (!posts.size) break;
        await Promise.all([...posts]);
      }
    } finally {
      flushing = null;
    }
  };
  /** Asks every home to store and sends what it holds for `drainMs` at most; what is left waits on disk for the next run. */
  const close = async (drainMs = FEED_DRAIN_MS) => {
    if (report) clearInterval(report);
    keepAll = true;
    /** @type {ReturnType<typeof setTimeout> | undefined} */
    let stop;
    await Promise.race([flush(), new Promise((resolve) => (stop = setTimeout(resolve, drainMs)))]);
    clearTimeout(stop);
    closed = true;
    if (timer) clearTimeout(timer);
    timer = null;
    store?.flush();
  };
  /** Takes one record; never waits and never throws. */
  const push = (/** @type {any} */ ev) => {
    counts.taken++;
    if (closed) return;
    if (!ev || typeof ev !== 'object') {
      counts.unseated++;
      return;
    }
    let rec = null;
    try {
      rec = spec.wire(ev);
    } catch {
      counts.bad++;
      return;
    }
    if (rec == null) {
      counts.unseated++;
      return;
    }
    admit(rec, false);
    trim();
    // a flush waits on its slowest post: what comes meanwhile goes beside it
    if (flushing) return pump();
    arm(unsent - stuck >= spec.batchMax ? nowMs() : nowMs() + waitMs);
  };
  return { on: true, push, flush, close, stats };
}
