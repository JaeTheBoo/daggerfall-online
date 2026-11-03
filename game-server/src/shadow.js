// Movement in shadow: the server replays each player's motor updates on its own collider and
// compares where that puts them with where their client says they are. The client still moves
// itself; this only reports. A batch starts from the last position the server accepted, so a
// small difference never builds up. The server may have less in a room than the client (a
// house's furniture), so a path that only went another way counts for nothing: a client must
// cover more ground than the server's body could, rise above it, or pass through a fixed wall.
// A batch the client calls free or anchored cannot be replayed, so it is held to a speed no
// honest body passes, to the walls, and to a few long jumps. That word is never an exemption.
import { PlayerMotor } from '../../src/player/motor.js';
import { inputOf } from '../../src/net/gsWire.js';
import { ActGate } from './acts.js';

/** Metres ahead, or above, summed over AHEAD_WINDOW_MS, that flag a player. */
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
/** Height a batch may gain past the server's before it counts: a step taken a frame apart. */
export const ABOVE_SLACK_M = 0.05;
/** The wall test's line runs this far up the body from the feet. */
export const CHEST = 0.75;
/** How far short of the client's position a wall must be to count as passed through. */
export const WALL_EPSILON_M = 0.02;
/** How far a building's turn as the client stood it may differ from the server's, per term. */
export const TURN_EPSILON = 1e-3;
/** Metres a second, over AHEAD_WINDOW_MS, that free and anchored batches may cover: past a full-speed, full-skill ride. */
export const FREE_M_PER_S = 25;
/** An anchor further than this is a jump. Long jumps are banked, a teleport's or a load's. */
export const JUMP_M = 2;
export const JUMP_BANK = 4;
export const JUMP_REFILL_MS = 15_000;
/** Height is not judged this long after a free or anchored batch: the server does not know the speed it left the body with. */
export const AIR_GRACE_MS = 2000;
/** How far outside everything solid in the room a body may be placed. */
export const OUTSIDE_M = 10;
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

/**
 * How far the client's `c1` stands above the server's `s1`. On a `loose` floor the client may stand
 * on something the server lacks, so only a rise from `s0` counts.
 */
export function aboveBy(s0, s1, c1, loose = false) {
  return Math.max(0, c1[1] - (loose ? Math.max(s0[1], s1[1]) : s1[1]) - ABOVE_SLACK_M);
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
    this.gate = level?.actions ? new ActGate(level.actions) : null;
    this.queue = [];
    this.anchored = false;
    this.bank = TIME_SLACK_S;
    this.lastMs = null;
    this.nowMs = 0;
    this.recent = new Map();
    this.shortS = 0;
    this.flags = 0;
    this.turnOk = true;
    this.jumps = JUMP_BANK;
    this.jumpAt = null;
    this.airUntil = 0;
    this.out = false;
    /** Batches replayed and judged, batches the client called free, and batches that were placed. */
    this.judged = 0;
    this.free = 0;
    this.anchors = 0;
  }

  /** One line on how the seat was watched, for the log when it leaves. */
  summary() {
    const turn = this.level?.interior ? (this.turnOk ? ', building stood alike' : ', building stood otherwise') : '';
    return `${this.judged} batches judged, ${this.free} free, ${this.anchors} anchored, ${this.flags} flags${turn}`;
  }

  push(batch) {
    this.queue.push(batch);
    if (this.queue.length > QUEUE_MAX) this.queue.shift();
  }

  /** Door and platform records this seat sent: `sole` when no other seat shares the room. */
  act(records, sole) {
    if (!this.gate) return;
    const { admitted, refused } = this.gate.admit(records, { at: this.anchored ? this.motor.pos : null, sole, nowMs: this.nowMs });
    this.level.actions.applyRemote(admitted);
    for (const r of refused) this._flag('act', r.metres, [...this.motor.pos]);
  }

  step(nowMs) {
    if (this.lastMs !== null) this.bank = Math.min(TIME_BANK_MAX_S, this.bank + (nowMs - this.lastMs) / 1000);
    this.lastMs = this.nowMs = nowMs;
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
    if (b.anchor && this.level.interior) this._turn(b.turn, b.pos);
    if (!this.anchored || b.free || b.anchor) {
      for (const f of b.frames) this._spend(f[0]);
      if (this.anchored) this._placed(b, nowMs);
      this._inside(b.pos);
      place(m, b.pos);
      this.anchored = true;
      this.airUntil = nowMs + AIR_GRACE_MS;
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
      else {
        this._note('ahead', aheadBy(s0, m.pos, b.pos), AHEAD_FLAG_M, nowMs, b.pos);
        if (nowMs >= this.airUntil) this._note('up', aboveBy(s0, m.pos, b.pos, !!this.level.looseFloor), AHEAD_FLAG_M, nowMs, b.pos);
      }
    }
    place(m, b.pos);
  }

  /** A batch the server cannot replay: a long jump spends the bank, and anything shorter is held to the speed and the walls. */
  _placed(b, nowMs) {
    const from = this.motor.pos;
    const moved = dist(from, b.pos);
    if (b.anchor) this.anchors++;
    else this.free++;
    if (b.anchor && moved > JUMP_M) return this._jump(moved, nowMs, b.pos);
    if (this._nearMover([from, b.pos])) return undefined;
    if (this._throughWall(from, b.pos)) return this._flag('wall', moved, b.pos);
    return this._note('free', moved, FREE_M_PER_S * (AHEAD_WINDOW_MS / 1000), nowMs, b.pos);
  }

  _jump(metres, nowMs, at) {
    if (this.jumpAt !== null) {
      const earned = Math.floor((nowMs - this.jumpAt) / JUMP_REFILL_MS);
      this.jumps = Math.min(JUMP_BANK, this.jumps + earned);
      this.jumpAt += earned * JUMP_REFILL_MS;
    }
    this.jumpAt ??= nowMs;
    if (this.jumps > 0) this.jumps--;
    else this._flag('jump', metres, at);
  }

  /** Flags a client that says it stands a building otherwise, when it starts to. It is judged all the same. */
  _turn(turn, at) {
    const ok = sameTurn(turn, this.level.interior.turn);
    if (!ok && this.turnOk) this._flag('turn', 0, at);
    this.turnOk = ok;
  }

  /** Flags a body placed outside everything solid in the room, when it leaves. */
  _inside(at) {
    if (!this.box) {
      const min = [Infinity, Infinity, Infinity];
      const max = [-Infinity, -Infinity, -Infinity];
      for (const b of this.level.collider.bucketBoxes()) {
        for (let k = 0; k < 3; k++) {
          min[k] = Math.min(min[k], b.min[k]);
          max[k] = Math.max(max[k], b.max[k]);
        }
      }
      this.box = { min, max };
    }
    const { min, max } = this.box;
    const out = min[0] <= max[0] && [0, 1, 2].some((k) => at[k] < min[k] - OUTSIDE_M || at[k] > max[k] + OUTSIDE_M);
    if (out && !this.out) this._flag('outside', 0, at);
    this.out = out;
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

  /** Adds `amount` to the window of `why`, and flags when the window's sum passes `limit`. */
  _note(why, amount, limit, nowMs, at) {
    const recent = this.recent.get(why) ?? [];
    this.recent.set(why, recent);
    while (recent.length && nowMs - recent[0][0] > AHEAD_WINDOW_MS) recent.shift();
    if (amount > 0) recent.push([nowMs, amount]);
    const sum = recent.reduce((s, r) => s + r[1], 0);
    if (sum <= limit) return;
    this._flag(why, sum, at);
    recent.length = 0;
  }

  _flag(why, metres, at) {
    this.flags++;
    this.report({ why, metres: Math.round(metres * 100) / 100, shortS: Math.round(this.shortS * 100) / 100, at: at.map((v) => Math.round(v * 100) / 100) });
  }
}
