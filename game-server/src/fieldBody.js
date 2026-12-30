// A seat's body in a room the server has no walls for (levels.js fieldLevel): a cell of open country. The server
// cannot replay its steps there, so the body is where the page says, no faster than its character's pace allows: a
// report past it moves the believed body only as far as the pace allows, and it catches up at that pace. Whether the
// character may be there at all is its home's to judge, by the relay's own poses. A long placement is asked its cause
// (placeCause.js), or is a step of the journey the body walks; one with none is said, and under GS_PLACES=on it is
// held to the pace as any batch. Which pace is
// GS_CELL_PACE's (cellPace.js): a journey's top in the room (fieldMps), or the character's own, a journey's pace
// counted only for a step along the line of one its page named, at the pace the server decides for it (seatTrip.js).
import { CAPSULE_HEIGHT, EYE_HEIGHT } from '../../src/player/motor.js';
import { stepCeilings, STEP_SLACK_M } from '../../src/net/realm/stepLaw.js';
import { paceCapOf, CARRY_NEAR_M, CARRY_ALONE_MS } from '../../src/net/realm/paceLaw.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { PLACE_LAW } from './placeCause.js';
import { CELL_PACE, ownCeiling } from './cellPace.js';
import { sheetPaceMemo } from './sheetPaceMemo.js';
import { TIME_SLACK_S, TIME_BANK_MAX_S, TIME_WAIT_MAX_S } from './shadow.js';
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
/** The cause a long placement along a walked journey's line stands on: a step of the journey (_tripStep). */
export const TRIP_CAUSE = 'trip';
/**
 * Under the own law: the seconds of its pace a body's allowance holds past a batch's own, for a blow's push and the
 * grain of two motors; how stale a carrier's last batch may be, and the seconds two bodies' batches may lie apart,
 * for one body to carry another; and how often the log law says a batch the own law would hold.
 */
export const FIELD_HOLD_S = 0.5;
export const FIELD_CARRY_FRESH_MS = 250;
export const FIELD_CARRY_SKEW_S = 0.05;
export const FIELD_SAY_MS = 10_000;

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
    /** What the room reads of a body: where it stands, how tall, where its eye is, standing, and whether its last
     *  batch ran. The server knows no ground here, so a jump lasts until the page says it landed (`landed`). */
    this.motor = {
      pos: [0, 0, 0],
      height: CAPSULE_HEIGHT,
      movingLessThanHalfSpeed: false,
      isRunning: false,
      standing: true,
      grounded: true,
      jumping: false,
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
    /** When a batch held to the pace was last said (_pastSaid). */
    this.pastSaidAt = -Infinity;
    /** The seat's sheet, whose pace bounds the body (seats.js sets it), and the bound read from it. */
    /** @type {(() => any) | null} */
    this.sheetOf = null;
    this.mpsOfSheet = sheetPaceMemo((sheet) => fieldMps(sheet ? paceOfSheet(sheet) : null, this.level?.roomKey));
    /** What explains a long placement (seats.js sets it), the law one with none meets, and the room's log. */
    /** @type {import('./placeCause.js').PlaceCauses | null} */
    this.causes = null;
    this.placeLaw = PLACE_LAW;
    /** @type {((line: string) => void) | null} */
    this.said = null;
    this.caused = 0;
    this.uncaused = 0;
    /** Told of each batch held to the pace and each placement held (seats.js sets it, for the staff's measure). */
    /** @type {((why: string, metres: number) => void) | null} */
    this.flagged = null;
    /** Where each step's fatigue is owed (seats.js sets it: poolDue.js exerted). */
    /** @type {((m: any, dt: number) => void) | null} */
    this.exerted = null;
    /** The law the body is held by (cellPace.js), the journey's pace the server lets count for a step from one point
     *  to another (seats.js sets it: seatTrip.js tripPace), and the room's other seats, one of which may carry it. */
    this.cellPace = CELL_PACE;
    /** @type {((atMs: number, from: ArrayLike<number>, to: ArrayLike<number>) => number) | null} */
    this.tripOf = null;
    /** Whether a point lies on the line of a journey the body walks (seats.js sets it: seatTrip.js onTripLine). */
    /** @type {((atMs: number, to: ArrayLike<number>) => boolean) | null} */
    this.tripOn = null;
    /** @type {(() => Iterable<any>) | null} */
    this.peersOf = null;
    /** Under the own law: the seconds of frames the clock allows, the metres the body may still cover, the bound
     *  last read off the sheet, the last report and when, when another body last carried it, and whether it stands
     *  short of its report. The log law judges its own allowance (`dry`) alike, and counts what it would hold. */
    this.bank = TIME_SLACK_S;
    this.waitedS = 0;
    this.lastMs = null;
    this.have = 0;
    this.dry = { have: 0, saidAt: -Infinity, held: 0 };
    this.ownTopOfSheet = sheetPaceMemo(ownCeiling);
    /** @type {{ pos: number[], at: number } | null} */
    this.told = null;
    this.rodeAt = -Infinity;
    this.lagging = false;
  }

  /** A body that has not said where it stands is not yet one to take loot by. */
  get unsettled() {
    return !this.anchored;
  }

  /** One line on how the seat was watched, for the log when it leaves. */
  summary() {
    const dry = this.cellPace === 'log' ? `, ${this.dry.held} its own pace would hold` : '';
    return `${this.judged} batches taken as told, ${this.far} past the pace${dry}`;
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
    let gap = 0;
    // the clock's time since the last step, which the batches' frames may spend: a seat the network held back has
    // the time it was away, as a replayed body has (shadow.js step)
    if (this.lastMs !== null) {
      gap = Math.max(0, nowMs - this.lastMs) / 1000;
      this.bank = Math.min(TIME_BANK_MAX_S + this.waitedS + Math.max(0, gap - SIM_TICK_MS / 1000), this.bank + gap);
    }
    this.lastMs = this.nowMs = nowMs;
    const batches = this.queue;
    this.queue = [];
    for (const b of batches) this._batch(b, b.at ?? nowMs);
    this.waitedS = batches.length ? 0 : Math.min(TIME_WAIT_MAX_S, this.waitedS + gap);
    this.bank = Math.min(TIME_BANK_MAX_S + this.waitedS, this.bank);
  }

  /**
   * The most metres a second the body covers at `at`: its character's pace, read again when the seat's sheet
   * changes or each PACE_ASK_MS, so a buff or a piece put on reaches it.
   */
  mps(at) {
    return this.mpsOfSheet(this.sheetOf?.() ?? null, at);
  }

  /**
   * The own law's bound at `at` for a step to `to`: the character's own pace on the fastest carrier its record holds
   * (cellPace.js ownCeiling), read again as `mps` reads it, times the pace the server lets a journey's step count at.
   * @param {number} at @param {ArrayLike<number>} [to] @returns {{ mps: number, up: number }}
   */
  ownTop(at, to = this.motor.pos) {
    const top = this.ownTopOfSheet(this.sheetOf?.() ?? null, at);
    const pace = this.tripOf?.(at, this.motor.pos, to) ?? 1;
    return { mps: top.mps * pace, up: top.up * pace };
  }

  _batch(b, at) {
    this.judged++;
    // a batch of steps the page took on its own feet, from where the body stood: never a free or a placed one
    const stepped = !b.free && !b.anchor && this.anchored;
    const pos = this.motor.pos;
    const d = [b.pos[0] - pos[0], b.pos[1] - pos[1], b.pos[2] - pos[2]];
    const far = Math.hypot(d[0], d[1], d[2]);
    const got = this._spend(b);
    // a long placement is asked its cause once; a body with no causes to ask stands where it is placed
    const long = this.anchored && b.anchor && far > FIELD_PLACE_M;
    const cause = long ? ((this.causes ? this.causes.of(b.pos, 0, at) : 'none') ?? this._tripStep(b, far, at, got)) : null;
    if (cause && this.causes) this.caused++;
    // a staff member's body is held by the journey's law: its powers move it as no character's pace does
    const own = this.cellPace === 'own' && !this.causes?.staff;
    let k = 1;
    if (own) k = this._ownShare(b, d, far, at, got, this, long, cause);
    else {
      // A placed body (its first word, a journey's end, a portal) stands where it says: its home judges landings.
      const placed = !this.anchored || (b.anchor && (!long || !!cause || this._uncaused(b, far)));
      const most = placed ? Infinity : this._journeyReach(at, got);
      k = far > most ? most / far : 1;
      // the own law asks a journey's step no cause: its pace judges it
      if (this.cellPace === 'log' && !this.causes?.staff) this._dryJudged(b, d, far, at, got, long, cause === TRIP_CAUSE ? null : cause);
    }
    if (k < 1) this.far++;
    if (k < 1) this.flagged?.('speed', far * (1 - k));
    if (k < 1) this._pastSaid(b, far, k, at);
    // under the own law a fall is the ground's, and costs the body's pace nothing
    const fall = own && d[1] < 0;
    pos[0] += d[0] * k;
    pos[1] += fall ? d[1] : d[1] * k;
    pos[2] += d[2] * k;
    this.lagging = k < 1;
    this.told = { pos: b.pos.slice(), at };
    const last = b.frames.at(-1);
    if (last) this.yaw = last[1];
    this.sheathed = b.sheathed === true;
    this.anchored = true;
    this.atMs = at;
    this.trail?.note(at, pos, this.yaw);
    this.causes?.stand(pos);
    this._strode(stepped ? b : null);
    if (stepped && this.exerted) this._exert(b);
  }

  /** The body's page says that it came down from its jump. */
  landed() {
    this.motor.jumping = false;
  }

  /** What the motor says of the last batch: whether it ran, stood, and jumped. A body that something carries, or that is
   *  placed, does none of them. @param {any} batch null for such a body */
  _strode(batch) {
    const last = batch?.frames.at(-1);
    const isMoving = !!last && (last[3] !== 0 || last[4] !== 0);
    this.motor.standing = !isMoving;
    this.motor.isRunning = isMoving && isRunFrame(batch, last);
    if (batch?.jumps?.length) this.motor.jumping = true;
    else if (!batch) this.motor.jumping = false;
  }

  /**
   * How far the journey's law lets one batch carry the body: its pace over the longer of the time since the batch
   * before and `got`, the time of its own frames the clock allows (_spend, out of a bank only real time fills), and
   * the slack. Batches the network held and let go together arrive at once, and their frames still carry their time.
   * @param {number} at @param {number} got @returns {number}
   */
  _journeyReach(at, got) {
    const since = Math.max(0, at - (this.atMs ?? at)) / 1000;
    return this.mps(at) * Math.max(since, got) + FIELD_SLACK_M;
  }

  /**
   * TRIP_CAUSE for a long placement that ends on the line of the journey the body walks, no further than the
   * journey's law lets a batch go (_journeyReach), or null. A fast journey's page places its body as it goes, and at
   * a journey's pace one such placement passes FIELD_PLACE_M within a second. The own law takes none: its pace judges
   * such a step.
   * @param {{ pos: number[] }} b @param {number} far @param {number} at @param {number} got @returns {string | null}
   */
  _tripStep(b, far, at, got) {
    if ((this.cellPace === 'own' && !this.causes?.staff) || this.tripOn?.(at, b.pos) !== true) return null;
    return far <= this._journeyReach(at, got) ? TRIP_CAUSE : null;
  }

  /**
   * A batch held to the pace, said at most once in FIELD_SAY_MS with the count so far: how far it went and how far it
   * was let, the time since the batch before it and the time its own frames cover, what moved it (its page's steps,
   * a placement, or a way the server does not model), and whether it ended on its journey's line. Frames that cover
   * more than the time between two batches count only as far as the clock gave that time (_journeyReach).
   * @param {{ pos: number[], frames: number[][], anchor?: boolean, free?: boolean }} b @param {number} far @param {number} k @param {number} at
   */
  _pastSaid(b, far, k, at) {
    if (at - this.pastSaidAt < FIELD_SAY_MS) return;
    this.pastSaidAt = at;
    const after = Math.round(at - (this.atMs ?? at));
    const frames = Math.round(b.frames.reduce((s, f) => s + f[0], 0) * 1000);
    const moved = b.anchor ? 'placed' : b.free ? 'free' : 'stepped';
    const line = this.tripOn?.(at, b.pos) === true ? ' on its journey' : '';
    this.said?.(`past the pace: ${far.toFixed(1)} m with ${(far * k).toFixed(1)} m allowed, ${after} ms after the batch before, its frames ${frames} ms, ${moved}${line}, ${this.far} so far`);
  }

  /** The seconds of a batch's frames the clock allows, out of the bank (shadow.js holds its replay to the same). */
  _spend(b) {
    const dt = b.frames.reduce((/** @type {number} */ s, /** @type {number[]} */ f) => s + f[0], 0);
    const got = Math.min(dt, this.bank);
    this.bank -= got;
    return got;
  }

  /**
   * The share of a batch's step the own law lets the body take, on the allowance `st.have`: whole for the first
   * word and a placement with a cause; else as far as the allowance, which fills at the body's own pace over the
   * frames the clock allows and holds FIELD_HOLD_S of it. A step costs its run or its rise, the greater, as the
   * relay's law counts one (stepLaw.js stepOver), and a fall nothing. Past it a body another carries takes the
   * whole, and a long placement with no cause stands only under the log placement law. `dry` judges and moves
   * nothing the body keeps.
   */
  _ownShare(b, d, far, at, got, st, long, cause, dry = false) {
    const top = this.ownTop(at, b.pos);
    const hold = top.mps * FIELD_HOLD_S + STEP_SLACK_M;
    if (!this.anchored || cause) {
      st.have = hold;
      return 1;
    }
    st.have = Math.min(st.have + top.mps * got, Math.max(hold, top.mps * got + STEP_SLACK_M));
    const run = Math.hypot(d[0], d[2]);
    const rise = Math.max(0, d[1]);
    const len = Math.max(run, (rise * top.mps) / Math.max(top.mps, top.up, 1e-9));
    this.lastOwn = { len, have: st.have, mps: top.mps };
    if (len <= st.have) {
      st.have -= len;
      return 1;
    }
    if (this._carried(b, at)) {
      if (!dry) this.rodeAt = at;
      return 1;
    }
    if (long && (dry ? this.placeLaw !== 'on' : this._uncaused(b, far))) return 1;
    const k = st.have / len;
    st.have = 0;
    return k;
  }

  /** The log law: the own law judged on the body as the journey's law moves it, and what it would hold said. */
  _dryJudged(b, d, far, at, got, long, cause) {
    if (this._ownShare(b, d, far, at, got, this.dry, long, cause, true) >= 1) return;
    this.dry.held++;
    if (at - this.dry.saidAt < FIELD_SAY_MS) return;
    this.dry.saidAt = at;
    const o = this.lastOwn;
    this.said?.(`its own pace would hold it: a step of ${o.len.toFixed(1)} m with ${o.have.toFixed(1)} m allowed at ${o.mps.toFixed(1)} m/s, ${this.dry.held} batches so far`);
  }

  /**
   * Whether another seat's body carried this one over the step to `b`, as a wagon's seat or a deck does: a cell's
   * body of the room that stands at its own report, said one within FIELD_CARRY_FRESH_MS, was carried by nobody
   * within CARRY_ALONE_MS, and stood within CARRY_NEAR_M of this body's last report then and of this one now. Two
   * bodies' batches come a little apart, so the step's own speed widens the reach by that while.
   */
  _carried(b, at) {
    const from = this.told;
    if (!from || !this.peersOf) return false;
    const mps = across(b.pos, from.pos) / (Math.max(at - from.at, SIM_TICK_MS) / 1000);
    for (const seat of this.peersOf()) {
      const o = seat?.shadow;
      if (!(o instanceof FieldBody) || o === this || !o.anchored || o.lagging || typeof o.trail?.seen !== 'function') continue;
      const stale = Math.abs(at - (o.atMs ?? -Infinity));
      if (stale > FIELD_CARRY_FRESH_MS || at - o.rodeAt < CARRY_ALONE_MS) continue;
      const near = CARRY_NEAR_M + mps * (FIELD_CARRY_SKEW_S + stale / 1000);
      const then = o.trail.seen(from.at)?.feet;
      const now = o.trail.seen(at)?.feet;
      if (then && now && across(from.pos, then) <= near && across(b.pos, now) <= near) return true;
    }
    return false;
  }

  /**
   * Each frame of a batch as the game's band reads a body, at the least (poolDue.js stepDue): moving while its input
   * moves it, running while the run key is held with it out of the water, and jumping where its page said it jumped.
   */
  _exert(b) {
    const told = new Set(b.jumps ?? []);
    for (let i = 0; i < b.frames.length; i++) {
      const [dt, , , forward, strafe] = b.frames[i];
      const moving = forward !== 0 || strafe !== 0;
      const run = moving && isRunFrame(b, b.frames[i]);
      this.exerted?.({ standing: !moving, isRunning: run, jumped: told.has(i), swimming: false, climb: null }, dt);
    }
  }

  /** A long placement no cause explains: counted and said. Answers whether it stands, as the log law lets it. */
  _uncaused(b, far) {
    this.uncaused++;
    if (this.placeLaw === 'on') this.flagged?.('placed', far);
    this.said?.(`placed with no cause the server knows ${far.toFixed(1)} m at ${b.pos.map((/** @type {number} */ v) => v.toFixed(1)).join(',')}`);
    return this.placeLaw !== 'on';
  }
}

/** Whether the run key is held on a batch's frame, out of the water. @param {any} batch @param {any[]} frame */
const isRunFrame = (batch, [, , , forward, strafe, bits]) =>
  batch.water == null && inputOf(forward, strafe, bits).run === true;

/** How far apart two points stand across the ground. @param {ArrayLike<number>} a @param {ArrayLike<number>} b */
const across = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
