// A seat's lag and where its body stood lately, so a foe's landing is judged where the seat stood when its own screen
// showed the landing (windups.js). The main thread pings each socket, and a browser answers a ping by itself, so the
// round trip needs no frame of the client's. The trail keeps the believed body at each batch's arrival, on the
// server's own clock: a client's word on its time moves nothing here.
import { setInterval, clearInterval } from 'node:timers';

/** How often the main thread pings a seat's socket. */
export const LAG_PING_MS = 1000;
/** The round trips a seat's lag is the median of. */
export const LAG_SAMPLES = 5;
/** A pong later than this is a stalled socket's, not a measure. */
export const LAG_MAX_MS = 2000;
/**
 * How long a socket may answer no ping before it is ended: twenty pings. A browser answers a ping by itself, even in a
 * tab out of sight, so only a line that is gone stays silent this long; a slow or stalled one answers late, and any
 * pong, late or not, counts as an answer.
 */
export const PONG_DEAD_MS = 20 * LAG_PING_MS;
/** The batches a trail keeps: about 0.8 s at the client's 20 batches a second. */
export const TRAIL_NOTES = 16;

const median = (xs) => {
  const s = [...xs].sort((a, b) => a - b);
  return s.length % 2 ? s[(s.length - 1) / 2] : (s[s.length / 2 - 1] + s[s.length / 2]) / 2;
};

/** One socket's round trips: the ping out, and the median of the last LAG_SAMPLES answered. */
export class LagMeter {
  constructor() {
    this.n = 0;
    /** @type {{ n: number, at: number } | null} */
    this.out = null;
    /** @type {number[]} */
    this.samples = [];
  }

  /** A ping goes now: answers its number, which its pong carries back. */
  ping(nowMs) {
    this.n = (this.n + 1) & 0xffff;
    this.out = { n: this.n, at: nowMs };
    return this.n;
  }

  /** A pong came now with number `n`: answers the seat's lag in ms, or null for a pong that measures nothing. */
  pong(n, nowMs) {
    const sent = this.out;
    if (!sent || sent.n !== n) return null;
    this.out = null;
    const rtt = nowMs - sent.at;
    if (!(rtt >= 0 && rtt <= LAG_MAX_MS)) return null;
    this.samples.push(rtt);
    if (this.samples.length > LAG_SAMPLES) this.samples.shift();
    return median(this.samples);
  }
}

/**
 * Pings `ws` now and every `every` ms, and hands each new measure of its round trip to `onLag`. A pong with no ping
 * out, or not the last one's, measures nothing. A socket that answers no ping for `deadMs` is ended, and `onDead` told,
 * so a line that is gone leaves its seat. Answers the stop.
 * @param {any} ws @param {(ms: number) => void} onLag @param {() => number} clock
 * @param {number} [every] @param {number} [deadMs] @param {(() => void)|null} [onDead]
 */
export function pingSeat(ws, onLag, clock = () => performance.now(), every = LAG_PING_MS, deadMs = PONG_DEAD_MS, onDead = null) {
  const meter = new LagMeter();
  // silence is timed on the machine's own clock, as the pings go: a clock a test moves at its own pace says
  // nothing of the line
  let heard = performance.now();
  const onPong = (data) => {
    heard = performance.now();
    const ms = meter.pong(Number(String(data)), clock());
    if (ms != null) onLag(ms);
  };
  const ping = () => {
    if (ws.readyState !== ws.OPEN) return;
    if (performance.now() - heard >= deadMs) {
      onDead?.();
      ws.terminate();
      return;
    }
    ws.ping(String(meter.ping(clock())));
  };
  ws.on('pong', onPong);
  ping();
  const timer = setInterval(ping, every);
  timer.unref?.();
  return () => {
    clearInterval(timer);
    ws.off('pong', onPong);
  };
}

/** A seat's measured round trip, in ms. Anything that is no time leaves the seat with none. */
export function noteLag(seat, ms) {
  if (seat && typeof ms === 'number' && Number.isFinite(ms) && ms >= 0) seat.lagMs = ms;
}

/** Where the server believed a seat's body, and the way it looked, as each of its last batches arrived. */
export class SeatTrail {
  constructor(size = TRAIL_NOTES) {
    this.size = size;
    this.at = new Float64Array(size);
    this.pos = new Float64Array(size * 3);
    this.yaw = new Float64Array(size);
    this.n = 0;
    this.head = 0;
  }

  /** The body stood at `pos`, looking along `yaw`, at `atMs`. A note older than the last is let go. */
  note(atMs, pos, yaw = 0) {
    if (!Number.isFinite(atMs) || !pos) return;
    if (this.n && atMs < this.at[(this.head + this.size - 1) % this.size]) return;
    const k = this.head;
    this.at[k] = atMs;
    this.pos[k * 3] = pos[0];
    this.pos[k * 3 + 1] = pos[1];
    this.pos[k * 3 + 2] = pos[2];
    this.yaw[k] = Number.isFinite(yaw) ? yaw : 0;
    this.head = (k + 1) % this.size;
    this.n = Math.min(this.n + 1, this.size);
  }

  /**
   * Where the body stood at `atMs`: between the two notes about it, the last note past them all, the first before.
   * Null with no note.
   * @returns {{ feet: number[], yaw: number } | null}
   */
  seen(atMs) {
    if (!this.n) return null;
    const slot = (i) => (this.head - this.n + i + this.size) % this.size;
    let after = 0;
    while (after < this.n && this.at[slot(after)] <= atMs) after++;
    if (after === 0 || after === this.n) {
      const end = slot(after === 0 ? 0 : this.n - 1);
      return { feet: [this.pos[end * 3], this.pos[end * 3 + 1], this.pos[end * 3 + 2]], yaw: this.yaw[end] };
    }
    const from = slot(after - 1);
    const to = slot(after);
    const span = this.at[to] - this.at[from];
    const share = span > 0 ? (atMs - this.at[from]) / span : 1;
    const feet = [0, 1, 2].map((axis) => this.pos[from * 3 + axis] + (this.pos[to * 3 + axis] - this.pos[from * 3 + axis]) * share);
    return { feet, yaw: this.yaw[from] };
  }
}
