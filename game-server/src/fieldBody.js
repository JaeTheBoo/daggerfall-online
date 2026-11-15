// A seat's body in a room the server has no walls for (levels.js fieldLevel): a cell of open country, a town's
// streets. The server cannot replay its steps there, so the body is where the page says, no faster than its
// character's own pace allows (fieldMps): a report past it moves the believed body only as far as the pace allows,
// and it catches up at that pace. Whether the character may be there at all is its home's to judge, by the relay's
// own poses. A long placement is asked its cause (placeCause.js): one with none is said, and under GS_PLACES=on it is
// held to the pace as any batch.
import { CAPSULE_HEIGHT, EYE_HEIGHT } from '../../src/player/motor.js';
import { stepCeilings, PACE_ASK_MS } from '../../src/net/realm/stepLaw.js';
import { paceCapOf } from '../../src/net/realm/paceLaw.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { PLACE_LAW } from './placeCause.js';
import { inputOf } from '../../src/net/gsWire.js';

/** The slack a report's lag is given, in metres. */
export const FIELD_SLACK_M = 5;
/** The most batches held between two steps. */
export const FIELD_QUEUE_MAX = 40;
/**
 * How far a placement moves the body before it is asked its cause. A blow's push, a carry on a boat and the world's
 * origin moving are placements of a few metres at most; a Recall, a rise or a journey's end goes further.
 */
export const FIELD_PLACE_M = 10;

/**
 * The most metres a second a body in the room `key` covers, for a character of pace `pace` (sheetPace.js): the
 * relay's own law (stepLaw.js stepCeilings) times the most a journey's pace counts for in that room (paceLaw.js
 * paceCapOf). A batch does not say what carries the body, so the fastest of its carriers counts: a journey may run
 * on a horse or a dragon. With no pace, the game's top speeds count.
 * @param {{ foot: number, ride: number, jump?: number } | null} pace @param {unknown} key
 */
export function fieldMps(pace, key) {
  const top = stepCeilings(pace);
  return Math.max(top.foot, top.ride, top.wing) * paceCapOf(key);
}

export class FieldBody {
  /**
   * @param {{ level?: any, clock?: (() => number)|null, trail?: { note: (atMs: number, pos: ArrayLike<number>, yaw: number) => void }|null }} deps
   *   `clock` stamps each batch as it arrives; `trail` (seatLag.js) is told where the body stood after it.
   */
  constructor({ level = null, clock = null, trail = null } = {}) {
    this.level = level;
    this.clock = clock;
    this.trail = trail;
    /** What the room's foes read of a body: where it stands, how tall, and where its eye is, standing. */
    this.motor = {
      pos: [0, 0, 0],
      height: CAPSULE_HEIGHT,
      movingLessThanHalfSpeed: false,
      get eye() {
        return [this.pos[0], this.pos[1] + EYE_HEIGHT, this.pos[2]];
      },
    };
    this.anchored = false;
    this.yaw = 0;
    this.sheathed = false;
    this.queue = [];
    this.nowMs = 0;
    this.atMs = null;
    this.judged = 0;
    this.far = 0;
    /** The seat's sheet, whose pace bounds the body (seats.js sets it), and the bound last read from it. */
    /** @type {(() => any) | null} */
    this.sheetOf = null;
    /** @type {{ sheet: any, at: number, mps: number } | null} */
    this.paced = null;
    /** What explains a long placement (seats.js sets it), the law one with none meets, and the room's log. */
    /** @type {import('./placeCause.js').PlaceCauses | null} */
    this.causes = null;
    this.placeLaw = PLACE_LAW;
    /** @type {((line: string) => void) | null} */
    this.said = null;
    this.caused = 0;
    this.uncaused = 0;
    /** Where each step's fatigue is owed (seats.js sets it: poolDue.js exerted). */
    /** @type {((m: any, dt: number) => void) | null} */
    this.exerted = null;
  }

  /** A body that has not said where it stands is not yet one to take loot by. */
  get unsettled() {
    return !this.anchored;
  }

  /** One line on how the seat was watched, for the log when it leaves. */
  summary() {
    return `${this.judged} batches taken as told, ${this.far} past the pace`;
  }

  push(batch) {
    if (this.clock) batch.at = this.clock();
    this.queue.push(batch);
    if (this.queue.length > FIELD_QUEUE_MAX) this.queue.shift();
  }

  /** A room with no walls has no doors and no locks. */
  act() {}

  pick() {}

  step(nowMs) {
    this.nowMs = nowMs;
    const batches = this.queue;
    this.queue = [];
    for (const b of batches) this._batch(b, b.at ?? nowMs);
  }

  /**
   * The most metres a second the body covers at `at`: its character's pace, read again when the seat's sheet
   * changes or each PACE_ASK_MS, so a buff or a piece put on reaches it.
   */
  mps(at) {
    const sheet = this.sheetOf?.() ?? null;
    const p = this.paced;
    if (p && p.sheet === sheet && at - p.at < PACE_ASK_MS) return p.mps;
    const mps = fieldMps(sheet ? paceOfSheet(sheet) : null, this.level?.roomKey);
    this.paced = { sheet, at, mps };
    return mps;
  }

  _batch(b, at) {
    this.judged++;
    // a batch of steps the page took on its own feet, from where the body stood: never a free or a placed one
    const stepped = !b.free && !b.anchor && this.anchored;
    const pos = this.motor.pos;
    const d = [b.pos[0] - pos[0], b.pos[1] - pos[1], b.pos[2] - pos[2]];
    const far = Math.hypot(d[0], d[1], d[2]);
    // A placed body (its first word, a journey's end, a portal) stands where it says: its home judges landings.
    const placed = !this.anchored || (b.anchor && this._caused(b, far, at));
    const most = placed ? Infinity : (this.mps(at) * Math.max(0, at - (this.atMs ?? at))) / 1000 + FIELD_SLACK_M;
    const k = far > most ? most / far : 1;
    if (k < 1) this.far++;
    pos[0] += d[0] * k;
    pos[1] += d[1] * k;
    pos[2] += d[2] * k;
    const last = b.frames.at(-1);
    if (last) this.yaw = last[1];
    this.sheathed = b.sheathed === true;
    this.anchored = true;
    this.atMs = at;
    this.trail?.note(at, pos, this.yaw);
    this.causes?.stand(pos);
    if (stepped && this.exerted) this._exert(b);
  }

  /**
   * Each frame of a batch as the game's band reads a body, at the least (poolDue.js stepDue): moving while its input
   * moves it, running while the run key is held with it out of the water, and jumping where its page said it jumped.
   */
  _exert(b) {
    const told = new Set(b.jumps ?? []);
    for (let i = 0; i < b.frames.length; i++) {
      const [dt, , , forward, strafe, bits] = b.frames[i];
      const moving = forward !== 0 || strafe !== 0;
      const run = moving && b.water == null && inputOf(forward, strafe, bits).run === true;
      this.exerted?.({ standing: !moving, isRunning: run, jumped: told.has(i), swimming: false, climb: null }, dt);
    }
  }

  /**
   * Whether a placement `far` metres from the body stands where it says. A short one does; a long one with a cause
   * the server knows does; one with none is said, and stands only under the log law.
   */
  _caused(b, far, at) {
    if (far <= FIELD_PLACE_M || !this.causes) return true;
    if (this.causes.of(b.pos, 0, at)) {
      this.caused++;
      return true;
    }
    this.uncaused++;
    this.said?.(`placed with no cause the server knows ${far.toFixed(1)} m at ${b.pos.map((v) => v.toFixed(1)).join(',')}`);
    return this.placeLaw !== 'on';
  }
}
