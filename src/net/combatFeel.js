// @ts-check
// What a player feels of a fight online, measured on this page's own clock from the frames it sends and hears. It
// knows no socket and no scene: a page's host feeds it (scenes/combatFeelHost.js), and so does a bot of the load
// harness, so both measure one way. Each measure keeps its samples of the last window and answers p50, p95 and p99.
import { puppetLead } from '../scenes/puppetLead.js';
import { WIRE_LANDED } from '../ai/puppetBlows.js';

/** The window the percentiles are read over. */
export const FEEL_WINDOW_MS = 60_000;
/** The most samples one measure keeps: the oldest goes first. */
export const FEEL_SAMPLES_MAX = 2048;
/** A blow, shot or cast with no answer by then is counted unanswered: a miss, a refusal or a lost frame. */
export const ANSWER_WAIT_MS = 1500;
/** The share of the last round trip a blow must be older than to be the one a drop answers. */
export const ANSWER_LEAD_SHARE = 0.8;
/** A take with no verdict by then is counted unanswered. */
export const TAKE_WAIT_MS = 5000;
/** A wind-up whose blow never came is let go this long after its landing: its foe died, or its seat left. */
export const WINDUP_KEEP_MS = 2000;
/** The page counts as fighting this long after its last blow, harm, or foe hunting it. */
export const FIGHT_HOLD_MS = 5000;
/** How often a round trip is asked of a server that answers one. */
export const ROUND_TRIP_EVERY_MS = 1000;
/** A gap past this between two frames is a page put away, not a frame. */
export const FRAME_GAP_MAX_MS = 1000;
/** A record that moves a puppet further than this is drawn as a jump, not eased (the pools' PUPPET_SNAP). */
export const SNAP_FAR_M = 3;

/** Each measure and its unit. */
export const FEEL_MEASURES = Object.freeze({
  roundTrip: 'ms',
  blow: 'ms',
  shot: 'ms',
  cast: 'ms',
  take: 'ms',
  foeBlow: 'ms',
  foeGap: 'ms',
  snap: 'm',
  fix: 'm',
  frame: 'ms',
});

/** The value at share `share` of `sorted`, by nearest rank; null for none. */
export function percentileOf(/** @type {ArrayLike<number>} */ sorted, /** @type {number} */ share) {
  if (!sorted.length) return null;
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(share * sorted.length) - 1))];
}

/** p50, p95 and p99 of `values`, and their count. */
export function spreadOf(/** @type {number[]} */ values) {
  const sorted = Float64Array.from(values).sort();
  const round = (/** @type {number | null} */ value) => (value == null ? null : Math.round(value * 100) / 100);
  return {
    n: sorted.length,
    p50: round(percentileOf(sorted, 0.5)),
    p95: round(percentileOf(sorted, 0.95)),
    p99: round(percentileOf(sorted, 0.99)),
  };
}

/** One measure's samples: a ring of the last `max`, each stamped, read over the last `windowMs`. */
export class SampleWindow {
  constructor(windowMs = FEEL_WINDOW_MS, max = FEEL_SAMPLES_MAX) {
    this.windowMs = windowMs;
    this.max = max;
    this.values = new Float64Array(max);
    this.stamps = new Float64Array(max);
    this.head = 0;
    this.size = 0;
  }

  add(/** @type {number} */ value, /** @type {number} */ atMs) {
    if (!Number.isFinite(value)) return;
    this.values[this.head] = value;
    this.stamps[this.head] = atMs;
    this.head = (this.head + 1) % this.max;
    this.size = Math.min(this.size + 1, this.max);
  }

  /** The samples inside the window that ends at `nowMs`, oldest first. */
  live(/** @type {number} */ nowMs) {
    const out = [];
    const from = nowMs - this.windowMs;
    for (let k = 0; k < this.size; k++) {
      const slot = (this.head - this.size + k + this.max) % this.max;
      if (this.stamps[slot] >= from) out.push(this.values[slot]);
    }
    return out;
  }

  clear() {
    this.head = 0;
    this.size = 0;
  }
}

const freshCounts = () => ({
  blows: 0,
  unanswered: 0,
  shots: 0,
  casts: 0,
  takes: 0,
  takesRefused: 0,
  takesUnanswered: 0,
  harms: 0,
  windups: 0,
  fixes: 0,
  cuts: 0,
  cutHealth: 0,
  deaths: 0,
  foesFrames: 0,
  snapsFar: 0,
  roundTrips: 0,
});

/** A foe's key in the stream: a layout foe by its index, a rest encounter by its number. */
export const foeKey = (/** @type {number} */ index, /** @type {boolean} */ encounter) =>
  encounter ? `x${index}` : `${index}`;

const distance = (/** @type {ArrayLike<number>} */ from, /** @type {ArrayLike<number>} */ to) =>
  Math.hypot(to[0] - from[0], to[1] - from[1], to[2] - from[2]);

/**
 * The measures of one player. `now` is this page's clock in ms; `rid()` its relay id, which names it in a foe's
 * target; `pos()` where its body stands in the room's frame, for how far a fix moves it.
 * @param {{ now?: () => number, rid?: () => string | null, pos?: () => ArrayLike<number> | null, windowMs?: number, max?: number }} [opts]
 */
export function createCombatFeel({
  now = () => performance.now(),
  rid = () => null,
  pos = () => null,
  windowMs = FEEL_WINDOW_MS,
  max = FEEL_SAMPLES_MAX,
} = {}) {
  /** @type {Record<string, SampleWindow>} */
  const windows = Object.fromEntries(Object.keys(FEEL_MEASURES).map((name) => [name, new SampleWindow(windowMs, max)]));
  let counts = freshCounts();
  const startedAt = now();
  /** What the stream last said of each foe: its health, its feet and its puppet's lead. */
  const foes = new Map();
  /** Blows, shots and casts sent and not yet answered, oldest first. */
  let pending = /** @type {{ kind: string, key: string | null, at: number, n?: number }[]} */ ([]);
  /** Takes sent, by claim id. */
  const claims = new Map();
  /** The landing of each wind-up at this player, on this page's clock, by foe. */
  const windups = new Map();
  let lastFoesAt = null;
  let fightAt = -Infinity;
  let served = false;
  let answersRoundTrip = false;
  let roundTripN = 0;
  /** @type {{ n: number, at: number } | null} */
  let roundTripOut = null;
  let roundTripAt = -Infinity;
  let lastRoundTrip = 0;

  const fight = (/** @type {number} */ at) => {
    fightAt = at;
  };

  /**
   * A drop on foe `key` at `at` answers the newest blow, shot or cast on it sent most of a round trip before, since
   * the server judges a seat's blows in order. Older ones on that foe showed nothing, so they missed.
   */
  const answered = (/** @type {string} */ key, /** @type {number} */ at) => {
    const onFoe = pending.filter((open) => open.key === key && open.at <= at);
    if (!onFoe.length) return;
    const lead = at - lastRoundTrip * ANSWER_LEAD_SHARE;
    let hit = onFoe[0];
    for (const open of onFoe) if (open.at <= lead) hit = open;
    windows[hit.kind].add(at - hit.at, at);
    const missed = onFoe.filter((open) => open.at < hit.at);
    counts.unanswered += missed.length;
    pending = pending.filter((open) => open !== hit && !missed.includes(open));
  };

  const expire = (/** @type {number} */ at) => {
    const kept = [];
    for (const open of pending) {
      if (at - open.at <= ANSWER_WAIT_MS) kept.push(open);
      else counts.unanswered += 1;
    }
    pending = kept;
    for (const [id, sentAt] of claims) {
      if (at - sentAt <= TAKE_WAIT_MS) continue;
      claims.delete(id);
      counts.takesUnanswered += 1;
    }
    for (const [key, windup] of windups) if (at - windup.landAt > WINDUP_KEEP_MS) windups.delete(key);
  };

  /** One foe's record: its health, its puppet's correction, and a wind-up at this player. */
  const record = (
    /** @type {any} */ rec,
    /** @type {boolean} */ encounter,
    /** @type {number | null} */ ownerTm,
    /** @type {number} */ at,
  ) => {
    if (!rec || !Number.isInteger(rec.i)) return;
    const key = foeKey(rec.i, encounter);
    let foe = foes.get(key);
    if (!foe) foes.set(key, (foe = { health: null, feet: null, puppet: { moving: false, tm: null } }));
    const health = Number.isFinite(rec.h) ? rec.h : rec.d === 1 ? 0 : null;
    if (health != null) {
      if (foe.health != null && health < foe.health) answered(key, at);
      foe.health = health;
    }
    if (Array.isArray(rec.f) && rec.f.length === 3 && rec.f.every(Number.isFinite)) {
      const feet = [rec.f[0], rec.f[1], rec.f[2]];
      const atS = at / 1000;
      if (foe.feet && rec.d !== 1 && (foe.puppet.moving || rec.m === 1)) {
        const led = Array.from(puppetLead(foe.puppet, foe.feet, atS));
        const snap = distance(led, feet);
        windows.snap.add(snap, at);
        if (snap > SNAP_FAR_M) counts.snapsFar += 1;
      }
      foe.puppet.moving = rec.m === 1;
      foe.puppet.tm = ownerTm;
      puppetLead(foe.puppet, feet, atS);
      foe.feet = feet;
    }
    const me = rid();
    if (me && rec.g === me && rec.d !== 1) fight(at);
    if (me && rec.g === me && Number.isInteger(rec.wk) && (rec.wk & WIRE_LANDED) === 0 && Number.isFinite(rec.wl)) {
      const was = windups.get(key);
      if (!was || was.serial !== rec.wn) {
        windups.set(key, { serial: rec.wn, landAt: at + rec.wl });
        counts.windups += 1;
      }
    }
  };

  const feel = {
    get served() {
      return served;
    },
    /** A room's foes frame, from the game server or the relay's host. */
    foesFrame(/** @type {any} */ data) {
      if (!data || typeof data !== 'object') return;
      const at = now();
      counts.foesFrames += 1;
      if (lastFoesAt != null) windows.foeGap.add(at - lastFoesAt, at);
      lastFoesAt = at;
      const ownerTm = Number.isInteger(data.tm) ? data.tm : null;
      for (const rec of Array.isArray(data.f) ? data.f : []) record(rec, false, ownerTm, at);
      for (const rec of Array.isArray(data.x) ? data.x : []) record(rec, true, ownerTm, at);
      expire(at);
    },
    /**
     * A blow this page's own hand landed on a foe the room shares, as the dungeon tells the relay: `kind` melee, arrow
     * or spell. While the game server runs the foes a melee blow is its `hit` frame instead, and a shaft's or a spell's
     * landing names the foe of the oldest shot or cast still unnamed.
     */
    blowLanded(/** @type {number} */ index, /** @type {boolean} */ encounter, kind = 'melee') {
      const at = now();
      const key = foeKey(index, encounter);
      fight(at);
      if (kind === 'melee') {
        if (served) return;
        counts.blows += 1;
        pending.push({ kind: 'blow', key, at });
        return;
      }
      const wanted = kind === 'arrow' ? 'shot' : 'cast';
      const open = pending.find((one) => one.kind === wanted && one.key == null);
      if (open) open.key = key;
      else pending.push({ kind: wanted, key, at });
    },
    /** A frame this page sent the game server. */
    said(/** @type {any} */ frame) {
      if (!frame || typeof frame !== 'object') return;
      const at = now();
      if (frame.t === 'hit' && Number.isInteger(frame.i)) {
        counts.blows += 1;
        fight(at);
        pending.push({ kind: 'blow', key: foeKey(frame.i, frame.xs === 1), at });
      } else if (frame.t === 'shot' || frame.t === 'cast') {
        counts[frame.t === 'shot' ? 'shots' : 'casts'] += 1;
        fight(at);
        pending.push({ kind: frame.t, key: null, at, n: frame.n });
      } else if (frame.t === 'claim' && frame.w && typeof frame.w === 'object') {
        for (const claim of [...(frame.w.q ?? []), ...(frame.w.bq ?? [])]) {
          if (typeof claim?.id !== 'string' || claims.has(claim.id)) continue;
          claims.set(claim.id, at);
          counts.takes += 1;
        }
      }
    },
    /** A frame the game server sent this page. */
    heard(/** @type {any} */ frame) {
      if (!frame || typeof frame !== 'object') return;
      const at = now();
      if (frame.t === 'welcome') {
        served = frame.foes === true;
        answersRoundTrip = frame.rt === 1;
        foes.clear();
        windups.clear();
        pending = [];
        lastFoesAt = null;
      } else if (frame.t === 'foes') feel.foesFrame(frame.data);
      else if (frame.t === 'harm') {
        counts.harms += 1;
        fight(at);
        const key = foeKey(frame.i, frame.xs === 1);
        const windup = frame.k === 'arrow' || frame.sp != null ? null : windups.get(key);
        if (windup) {
          windows.foeBlow.add(at - windup.landAt, at);
          windups.delete(key);
        }
      } else if (frame.t === 'loot' && Array.isArray(frame.l)) {
        for (const word of frame.l) {
          for (const verdict of Array.isArray(word?.y) ? word.y : []) {
            const sentAt = claims.get(verdict?.[0]);
            if (sentAt == null) continue;
            claims.delete(verdict[0]);
            windows.take.add(at - sentAt, at);
            if (!(verdict[1] > 0)) counts.takesRefused += 1;
          }
        }
      } else if (frame.t === 'fix' && Array.isArray(frame.p) && frame.p.length === 3) {
        counts.fixes += 1;
        const body = pos();
        if (body) windows.fix.add(distance(body, frame.p), at);
      } else if (frame.t === 'vit') {
        if (frame.c > 0) {
          counts.cuts += 1;
          counts.cutHealth += frame.c;
        }
        if (frame.d === 1) counts.deaths += 1;
      } else if (frame.t === 'rt' && roundTripOut && frame.n === roundTripOut.n) {
        feel.roundTrip(at - roundTripOut.at);
        roundTripOut = null;
      }
    },
    /** A round trip measured another way, such as a socket's own ping. */
    roundTrip(/** @type {number} */ elapsedMs) {
      counts.roundTrips += 1;
      lastRoundTrip = elapsedMs;
      windows.roundTrip.add(elapsedMs, now());
    },
    /** The round trip's ask, when one is due and the server answers it; null otherwise. */
    due() {
      const at = now();
      if (!answersRoundTrip || at - roundTripAt < ROUND_TRIP_EVERY_MS) return null;
      roundTripAt = at;
      roundTripN = (roundTripN % 0xffff) + 1;
      roundTripOut = { n: roundTripN, at };
      return { t: 'rt', n: roundTripN };
    },
    /** One frame drawn `elapsedMs` after the last: kept only while this page fights. */
    frame(/** @type {number} */ elapsedMs) {
      const at = now();
      if (elapsedMs > 0 && elapsedMs < FRAME_GAP_MAX_MS && at - fightAt <= FIGHT_HOLD_MS)
        windows.frame.add(elapsedMs, at);
    },
    /** Whether this page fought within FIGHT_HOLD_MS. */
    fighting() {
      return now() - fightAt <= FIGHT_HOLD_MS;
    },
    /** Each measure's samples inside the window, for a caller that merges many players. */
    samples() {
      const at = now();
      expire(at);
      return Object.fromEntries(Object.keys(windows).map((name) => [name, windows[name].live(at)]));
    },
    /** Every measure and count from nought. */
    reset() {
      for (const one of Object.values(windows)) one.clear();
      counts = freshCounts();
      pending = [];
      claims.clear();
      windups.clear();
      lastFoesAt = null;
    },
    get counts() {
      return { ...counts };
    },
    /** The measures as one plain object, for the readout and for a tester to copy. */
    snapshot() {
      const at = now();
      expire(at);
      const minutes = Math.max(1 / 60, Math.min(windowMs, at - startedAt) / 60_000);
      const measures = Object.fromEntries(
        Object.entries(FEEL_MEASURES).map(([name, unit]) => [name, { unit, ...spreadOf(windows[name].live(at)) }]),
      );
      return {
        windowS: Math.round(windowMs / 1000),
        served,
        fighting: at - fightAt <= FIGHT_HOLD_MS,
        measures,
        counts: { ...counts, fixesPerMinute: Math.round((counts.fixes / minutes) * 100) / 100 },
      };
    },
  };
  return feel;
}
