// What a thread's seats feel of a fight, as the server sees it cheaply: how long a blow, shot, cast or take waits for
// its answer frame, how long its verdict runs, how far each seat's movement runs behind, the wind-ups held for a seat's
// lag, and the fixes, harms and bytes sent. Each sample lands in a bucket, so a tick adds a few counts and allocates
// nothing. A thread says it in one line beside its tick report.

/** The buckets' tops, in ms or bytes a second: a percentile reads as the top of the bucket it falls in. */
export const FEEL_EDGES = Object.freeze([
  0.05, 0.1, 0.25, 0.5, 1, 2, 5, 10, 20, 30, 50, 75, 100, 150, 200, 250, 300, 500, 1000, 2000, 5000,
]);

/** The frame each kind of frame is answered by: a blow, shot or cast by the foes stream, a take by the loot. */
export const ANSWERED_BY = Object.freeze({ hit: 'foes', shot: 'foes', cast: 'foes', claim: 'loot' });

/** The round trip a page asks: `{"t":"rt","n":N}`, N a whole number up to 65535. */
const ROUND_TRIP_ASK = /^\{"t":"rt","n":(\d{1,5})\}$/;
/** The most round trips a socket is answered a second, and banked. */
export const ROUND_TRIPS_HZ = 4;

/** Samples counted by bucket: cheap to add to, read as a bucket's top at a share. */
export class FeelHistogram {
  constructor(edges = FEEL_EDGES) {
    this.edges = edges;
    this.bins = new Uint32Array(edges.length + 1);
    this.n = 0;
    this.most = 0;
  }

  add(/** @type {number} */ value) {
    if (!(value >= 0)) return;
    let k = 0;
    while (k < this.edges.length && value > this.edges[k]) k++;
    this.bins[k]++;
    this.n++;
    if (value > this.most) this.most = value;
  }

  /** The top of the bucket holding share `share` of the samples (the largest sample past the last edge); null for none. */
  at(/** @type {number} */ share) {
    if (!this.n) return null;
    const want = Math.max(1, Math.ceil(share * this.n));
    let seen = 0;
    for (let k = 0; k < this.bins.length; k++) {
      seen += this.bins[k];
      if (seen >= want) return k < this.edges.length ? Math.min(this.edges[k], this.most) : this.most;
    }
    return this.most;
  }

  clear() {
    this.bins.fill(0);
    this.n = 0;
    this.most = 0;
  }
}

/** A seat's own share of its thread's feel: what waits for an answer, and the bytes it was sent. */
export class SeatFeel {
  constructor(/** @type {ThreadFeel} */ thread, /** @type {() => number} */ clock) {
    this.thread = thread;
    this.clock = clock;
    this.bytes = 0;
    /** The arrival of the oldest frame each answer frame owes, or NaN for none. */
    this.owed = { foes: NaN, loot: NaN };
    /** Whether the frame being read is one whose verdict is timed. */
    this.timing = false;
  }

  /** A frame of type `type` arrived: one a blow, shot, cast or take waits on is owed its answer. */
  arrived(/** @type {string} */ type) {
    const answer = ANSWERED_BY[type];
    this.timing = !!answer;
    if (answer && Number.isNaN(this.owed[answer])) this.owed[answer] = this.clock();
  }

  /** The verdict of the frame read since `startedAt` is done. */
  judged(/** @type {number} */ startedAt) {
    if (!this.timing) return;
    this.timing = false;
    this.thread.verdict.add(this.clock() - startedAt);
  }

  /** A frame goes to the seat. */
  sent(/** @type {any} */ frame) {
    const type = frame?.t;
    if (type === 'foes' || type === 'loot') {
      const since = this.owed[type];
      if (Number.isNaN(since)) return;
      this.thread.answer.add(this.clock() - since);
      this.owed[type] = NaN;
    } else if (type === 'harm') this.thread.harms++;
    else if (type === 'fix') this.thread.fixes++;
  }

  /** The seat's batches before its shadow steps at `nowMs`: the oldest one's wait is how far its movement runs behind. */
  queued(/** @type {Array<{ at?: number }> | undefined} */ queue, /** @type {number} */ nowMs) {
    const oldest = queue?.[0]?.at;
    if (oldest != null) this.thread.queue.add(nowMs - oldest);
  }

  /** A wind-up at this seat was held `holdMs` for its lag. */
  held(/** @type {number} */ holdMs) {
    this.thread.held++;
    this.thread.hold.add(holdMs);
  }
}

/** One thread's feel, summed over its seats and said once a report. */
export class ThreadFeel {
  constructor() {
    this.answer = new FeelHistogram();
    this.verdict = new FeelHistogram();
    this.queue = new FeelHistogram();
    this.hold = new FeelHistogram();
    this.held = 0;
    this.fixes = 0;
    this.harms = 0;
  }

  /** A seat's share, on `clock`. */
  seat(/** @type {() => number} */ clock) {
    return new SeatFeel(this, clock);
  }

  /**
   * The line for `label` over the seats it holds, `spanMs` since the last, or null with no seat. Each seat's bytes go
   * back to nought, and so does every count.
   * @param {string} label @param {Iterable<{ feel?: SeatFeel | null }>} seats @param {number} spanMs
   */
  line(label, seats, spanMs) {
    const rates = new FeelHistogram([...FEEL_EDGES.filter((edge) => edge >= 100), 10_000, 20_000, 50_000, 100_000]);
    let n = 0;
    let most = 0;
    for (const seat of seats) {
      if (!seat.feel) continue;
      const rate = seat.feel.bytes / Math.max(0.001, spanMs / 1000);
      rates.add(rate);
      most = Math.max(most, rate);
      seat.feel.bytes = 0;
      n++;
    }
    if (!n) return null;
    const two = (/** @type {FeelHistogram} */ hist) => `p50 ${shown(hist.at(0.5))} p99 ${shown(hist.at(0.99))}`;
    const text =
      `${label} feel: seats ${n} answer ${two(this.answer)} ms (${this.answer.n}) verdict ${two(this.verdict)} ms` +
      ` queue ${two(this.queue)} ms held ${this.held} hold ${two(this.hold)} ms fixes ${this.fixes} harms ${this.harms}` +
      ` out p50 ${shown(rates.at(0.5))} p99 ${shown(rates.at(0.99))} max ${Math.round(most)} B/s a seat`;
    for (const hist of [this.answer, this.verdict, this.queue, this.hold]) hist.clear();
    this.held = 0;
    this.fixes = 0;
    this.harms = 0;
    return text;
  }
}

/** A number for the line: '-' for none, whole from 10, else two places. */
const shown = (/** @type {number | null} */ value) =>
  value == null ? '-' : value >= 10 ? String(Math.round(value)) : String(Math.round(value * 100) / 100);

/** The answer to a page's round trip ask, as text, or null for any other frame. */
export function roundTripAnswer(/** @type {string} */ text) {
  if (text.length > 24) return null;
  const asked = ROUND_TRIP_ASK.exec(text);
  return asked && Number(asked[1]) <= 0xffff ? `{"t":"rt","n":${Number(asked[1])}}` : null;
}
