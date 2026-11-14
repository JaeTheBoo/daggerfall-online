// A seat's body in a room the server has no walls for (levels.js fieldLevel): a cell of open country, a town's
// streets. The server cannot replay its steps there, so the body is where the page says, no faster than the open
// world's pace: a report past it moves the believed body only as far as the pace allows, and it catches up at that
// pace. Whether the character may be there at all is its home's to judge, by the relay's own poses.
import { CAPSULE_HEIGHT, EYE_HEIGHT } from '../../src/player/motor.js';
import { STEP_PACE_MAX } from '../../src/net/realm/stepLaw.js';

/** The slack a report's lag is given, in metres. */
export const FIELD_SLACK_M = 5;
/** The most batches held between two steps. */
export const FIELD_QUEUE_MAX = 40;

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

  _batch(b, at) {
    this.judged++;
    const pos = this.motor.pos;
    const d = [b.pos[0] - pos[0], b.pos[1] - pos[1], b.pos[2] - pos[2]];
    const far = Math.hypot(d[0], d[1], d[2]);
    // A placed body (its first word, a journey's end, a portal) stands where it says: its home judges landings.
    const placed = !this.anchored || b.anchor;
    const most = placed ? Infinity : (STEP_PACE_MAX * Math.max(0, at - (this.atMs ?? at))) / 1000 + FIELD_SLACK_M;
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
  }
}
