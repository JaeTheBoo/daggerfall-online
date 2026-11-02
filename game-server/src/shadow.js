// Movement in shadow: the server replays each player's motor updates on its own collider and
// compares where that puts them with where their client says they are. The client still moves
// itself; this only reports. A batch starts from the last position the server accepted, so a
// small difference never builds up. The server may have less in a room than the client (a
// house's furniture), so two signals count, and neither fires on a path that only went another
// way: a client that covered more ground than the server's body could, and a client whose
// straight way between two batches passed through one of the server's fixed walls.
import { PlayerMotor } from '../../src/player/motor.js';
import { inputOf } from '../../src/net/gsWire.js';

/** Metres ahead, summed over AHEAD_WINDOW_MS, that flag a player. */
export const AHEAD_FLAG_M = 0.5;
export const AHEAD_WINDOW_MS = 1000;
/** Seconds of frames a client may claim before its clock has passed them, and the most it may bank. */
export const TIME_SLACK_S = 0.25;
export const TIME_BANK_MAX_S = 0.5;
/** Batches held between ticks; past this the oldest go. */
export const QUEUE_MAX = 40;
/** How close to a moving door or platform a player's batch goes unjudged. */
export const MOVER_NEAR_M = 2;
/** Ground a batch may cover past the server's before it counts: the two motors' rounding. */
export const AHEAD_SLACK_M = 0.01;
/** The wall test's line runs this far up the body from the feet. */
export const CHEST = 0.75;
/** How far short of the client's position a wall must be to count as passed through. */
export const WALL_EPSILON_M = 0.02;
/** How far a building's turn as the client stood it may differ from the server's, per term. */
export const TURN_EPSILON = 1e-3;
/** How far under the surface the capsule's middle must be to swim: 50 classic units less 0.95 m, as the host has it. */
const SWIM_DEPTH = 50 * 0.025 - 0.95;

const dist = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/** Whether a client stood its building as the server built it: `turn` is the room's [m0, m2, m8, m10]. */
export const sameTurn = (a, b) => Array.isArray(a) && Array.isArray(b) && a.length === 4 && a.every((v, i) => Math.abs(v - b[i]) <= TURN_EPSILON);

/** How much more ground the client's `c1` covered than the server's `s1`, both from `s0`, measured flat. */
export function aheadBy(s0, s1, c1) {
  const flat = (p) => Math.hypot(p[0] - s0[0], p[2] - s0[2]);
  return Math.max(0, flat(c1) - flat(s1) - AHEAD_SLACK_M);
}

function place(motor, p) {
  for (let i = 0; i < 3; i++) motor.pos[i] = motor._prevPos[i] = p[i];
}

export class MovementShadow {
  /**
   * @param {{ level: { collider: any, waterSurfaceYAt?: ((x: number, z: number) => number|null)|null }|null,
   *   stats: object, report: (flag: object) => void }} deps
   */
  constructor({ level, stats, report }) {
    this.level = level;
    this.motor = level ? new PlayerMotor(level.collider, stats) : null;
    this.report = report;
    this.queue = [];
    this.anchored = false;
    this.bank = TIME_SLACK_S;
    this.lastMs = null;
    this.recent = [];
    this.shortS = 0;
    this.flags = 0;
    /** A building's room is judged only while the client says it stands the building as the server does. */
    this.turnOk = !level?.interior;
    /** Batches replayed and judged, and batches that only re-anchored. */
    this.judged = 0;
    this.anchors = 0;
  }

  /** One line on how the seat was watched, for the log when it leaves. */
  summary() {
    const turn = this.level?.interior ? (this.turnOk ? ', building stood alike' : ', building stood otherwise') : '';
    return `${this.judged} batches judged, ${this.anchors} anchored, ${this.flags} flags${turn}`;
  }

  push(batch) {
    this.queue.push(batch);
    if (this.queue.length > QUEUE_MAX) this.queue.shift();
  }

  step(nowMs) {
    if (this.lastMs !== null) this.bank = Math.min(TIME_BANK_MAX_S, this.bank + (nowMs - this.lastMs) / 1000);
    this.lastMs = nowMs;
    const batches = this.queue;
    this.queue = [];
    for (const b of batches) this._batch(b, nowMs);
  }

  _spend(dt) {
    const got = Math.min(dt, this.bank);
    this.bank -= got;
    this.shortS += dt - got;
    return got;
  }

  _batch(b, nowMs) {
    const m = this.motor;
    if (!m) return;
    if (b.anchor && this.level.interior) this.turnOk = sameTurn(b.turn, this.level.interior.turn);
    if (b.anchor && b.home) this.level.homeOpened?.();
    if (!this.anchored || b.free || b.anchor || !this.turnOk) {
      for (const f of b.frames) this._spend(f[0]);
      place(m, b.pos);
      this.anchored = true;
      this.anchors++;
      return;
    }
    const s0 = m.pos.slice();
    for (const [dt, yaw, pitch, forward, strafe, bits] of b.frames) {
      this._water(m, b.water);
      const got = this._spend(dt);
      if (got > 0) m.update(got, inputOf(forward, strafe, bits), yaw, pitch);
    }
    if (!this._nearMover([s0, b.pos])) {
      this.judged++;
      if (this._throughWall(s0, b.pos)) this._flag('wall', dist(s0, b.pos), b.pos);
      else this._note(aheadBy(s0, m.pos, b.pos), nowMs, b.pos);
    }
    place(m, b.pos);
  }

  /**
   * Whether a door or platform is moving within MOVER_NEAR_M of any of `points`. The client's swing
   * started before the server heard of it, so until both are at rest the two can honestly differ.
   */
  _nearMover(points) {
    const actions = this.level.actions;
    if (!actions) return false;
    const moving = new Set();
    for (const o of actions.objects.values()) {
      if (o.state === 'forward' || o.state === 'reverse' || o.moveState === 'forward' || o.moveState === 'reverse') moving.add(o.key);
    }
    if (!moving.size) return false;
    const near = (box, p) => [0, 1, 2].every((k) => p[k] >= box.min[k] - MOVER_NEAR_M && p[k] <= box.max[k] + MOVER_NEAR_M);
    return this.level.collider.bucketBoxes().some((box) => moving.has(box.key) && points.some((p) => near(box, p)));
  }

  /** The water and the swim, as the dungeon host sets them before each motor update; the level's own when it has one. */
  _water(m, clientWater) {
    const surf = this.level.waterSurfaceYAt ? this.level.waterSurfaceYAt(m.pos[0], m.pos[2]) : clientWater;
    m.waterSurfaceY = surf;
    m.isPlayerSwimming = m.swimming = surf != null && m.pos[1] + m.height / 2 + SWIM_DEPTH < surf;
  }

  /**
   * Whether the straight line from `a` to `b`, at the chest, passes through a wall of the server's
   * that never moves. Doors and platforms are left out: their state is still the client's word.
   */
  _throughWall(a, b) {
    const d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const len = Math.hypot(d[0], d[1], d[2]);
    if (len < WALL_EPSILON_M) return false;
    this.movers ??= new Set(this.level.actions ? this.level.actions.objects.keys() : []);
    const from = [a[0], a[1] + this.motor.height * CHEST, a[2]];
    const hit = this.level.collider.raycast(from, d.map((v) => v / len), len, { skip: this.movers });
    return hit < len - WALL_EPSILON_M;
  }

  _note(ahead, nowMs, at) {
    while (this.recent.length && nowMs - this.recent[0][0] > AHEAD_WINDOW_MS) this.recent.shift();
    if (ahead > 0) this.recent.push([nowMs, ahead]);
    const sum = this.recent.reduce((s, r) => s + r[1], 0);
    if (sum <= AHEAD_FLAG_M) return;
    this._flag('ahead', sum, at);
    this.recent = [];
  }

  _flag(why, metres, at) {
    this.flags++;
    this.report({ why, metres: Math.round(metres * 100) / 100, shortS: Math.round(this.shortS * 100) / 100, at: at.map((v) => Math.round(v * 100) / 100) });
  }
}
