// Movement in shadow: the server replays each player's motor updates on its own collider and
// compares where that puts them with where their client says they are. A batch starts from the
// last position the server accepted, so a small difference never builds up. The server may have
// less in a room than the client (a house's furniture), so a path that only went another way
// counts for nothing: a client must cover more ground than the server's body could, rise above
// it, or pass through a fixed wall. A batch the client calls free or anchored cannot be replayed,
// so it is held to its character's own top speed and to the walls. A long placement stands where
// the server knows its cause (placeCause.js); under GS_PLACES=on any other is a warp, and in the
// log mode it spends one of a few banked jumps. That word is never an exemption.
import { PlayerMotor, GROUNDED_JUMP_GATE_S, FIXED_DT, CROUCH_HEIGHT } from '../../src/player/motor.js';
import { inputOf, IN_FRAMES_MAX } from '../../src/net/gsWire.js';
import { SIM_TICK_MS } from '../../src/sim/index.js';
import { ActGate, stateOf } from './acts.js';
import { PlaceCauses, PLACE_LAW } from './placeCause.js';
import { sheetPaceMemo } from './sheetPaceMemo.js';
import { stepCeilings } from '../../src/net/realm/stepLaw.js';
import { airJumpsOf } from '../../src/systems/skills.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';

// With `enforce` the server is the authority on where a body stands: a flag that says the body
// stands where the server says it cannot puts the server's body back where it last believed it,
// and sends that place to the client as a `fix`.

/** Metres ahead, or above, summed over AHEAD_WINDOW_MS, that flag a player. */
export const AHEAD_FLAG_M = 0.5;
export const AHEAD_WINDOW_MS = 1000;
/**
 * GS_AHEAD_M: the leeway in force, in metres a window: AHEAD_FLAG_M where it names none, and never under it or past
 * AHEAD_MOST_M. A page's motor and the server's replay part by more than half a metre on stairs and ledges, and a
 * body put back there is a player pulled back mid-step; what the leeway allows is that much ground a second.
 */
export const AHEAD_MOST_M = 3;
/** The leeway named by `v`. @param {unknown} v */
export function aheadFromEnv(v) {
  if (v == null || v === '') return AHEAD_FLAG_M;
  const n = Number(v);
  if (!(n >= AHEAD_FLAG_M && n <= AHEAD_MOST_M)) throw new Error(`GS_AHEAD_M must be a number from ${AHEAD_FLAG_M} to ${AHEAD_MOST_M}`);
  return n;
}
/** The leeway this process judges a free body by. A held body's is AHEAD_FLAG_M always. */
export const AHEAD_M = aheadFromEnv(globalThis.process?.env?.GS_AHEAD_M);
/** Seconds of frames a client may claim before its clock has passed them, and the most it may bank. */
export const TIME_SLACK_S = 0.25;
export const TIME_BANK_MAX_S = 0.5;
/** Seconds a seat may wait on the network for its batches and still have all the time they carry. */
export const TIME_WAIT_MAX_S = 2;
/** Batches held between ticks; past this the two oldest become one. */
export const QUEUE_MAX = 40;
/** Frames held between ticks; past this the client is flooding, not the server behind, and the oldest batch goes. */
export const QUEUE_FRAMES_MAX = QUEUE_MAX * IN_FRAMES_MAX;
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
/** The least metres a second, over AHEAD_WINDOW_MS, that free and anchored batches may cover: past a full-speed,
 *  full-skill ride, and past every run but the fastest characters' (freePaceOf). */
export const FREE_M_PER_S = 25;
/**
 * Metres a second the free and anchored batches of the character on `sheet` may cover: its own top run (sheetPace.js)
 * at the relay's headroom (stepLaw.js stepCeilings), with TIME_SLACK_S more of it for the frames a client may claim
 * early, and never under FREE_M_PER_S. Running from worn pieces has no ceiling, so no fixed pace holds every runner.
 * @param {any} sheet the seat's sheet, or null when it has none @returns {number}
 */
export function freePaceOf(sheet) {
  if (!sheet) return FREE_M_PER_S;
  const windowS = AHEAD_WINDOW_MS / 1000;
  return Math.max(FREE_M_PER_S, (stepCeilings(paceOfSheet(sheet)).foot * (windowS + TIME_SLACK_S)) / windowS);
}
/** An anchor further than this is a jump. One with a cause stands, however many come (placeCause.js); in the log
 *  mode one with none spends a bank of a few, which refills slowly. */
export const JUMP_M = 2;
export const JUMP_BANK = 4;
export const JUMP_REFILL_MS = 15_000;
/**
 * How long a body stands where a jump or its first placement put it before the server trusts that place, and a
 * checked batch must have come since. A jump is checked against nothing but the bank, so a seat's loot reach reads
 * a jumped body only once it has stood this long: one that jumps to a pile and back waits there, in the open.
 */
export const SETTLE_MS = 1000;
/** Height is not judged this long after a free or anchored batch: the server does not know the speed it left the body with. */
export const AIR_GRACE_MS = 2000;
/** How far outside everything solid in the room a body may be placed. */
export const OUTSIDE_M = 10;
/** The flags that say a body stands where the server says it cannot: under `enforce`, each puts it back. */
export const FIX_WHY = Object.freeze(['ahead', 'up', 'wall', 'free', 'jump', 'outside', 'placed']);
/** The least time between two fixes to one seat, so a seat is never put back over and over. */
export const FIX_MIN_MS = 1000;
/** How long a fix may go unanswered before the seat is flagged for it: far past any honest round trip. */
export const FIX_ACK_MS = 5000;
/** How far above its own ground the server's body may be and still take a jump its client took: a landing a frame apart. */
export const STAND_M = 0.05;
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

/** Two batches in a row as one: every frame of both, ending where the later one ended. */
export function joined(a, b) {
  const jumps = a.jumps || b.jumps ? [...(a.jumps ?? []), ...(b.jumps ?? []).map((i) => i + a.frames.length)] : null;
  return { ...b, frames: a.frames.concat(b.frames), free: a.free || b.free, anchor: a.anchor || b.anchor, turn: b.turn ?? a.turn, jumps };
}

export class MovementShadow {
  /**
   * `enforce` makes the shadow correct as well as report; `send` takes the frames it corrects with. The body jumps with
   * the boost the stats carry, as the client's does from its Jumping skill. With a `clock` each batch is stamped as it
   * arrives; `trail` (seatLag.js) is told where the body stood after it, and `moved` of each replayed step (seatEvents.js).
   * `picked` hears how many locks the seat took off from within reach, the picks that snapped on them, and how many it
   * had counted before in `lot`, its character's picks in the room (acts.js, seatPicks.js).
   * @param {{ level: { collider: any, waterSurfaceYAt?: ((x: number, z: number) => number|null)|null }|null, stats: { jump?: number },
   *   report: (flag: object) => void, enforce?: boolean, send?: (frame: object) => void, clock?: (() => number)|null,
   *   trail?: { note: (atMs: number, pos: ArrayLike<number>, yaw: number) => void }|null, moved?: ((m: any, dt: number) => void)|null,
   *   picked?: ((n: number, snaps: number, again: number) => void)|null, lot?: any }} deps
   */
  constructor({ level, stats, report, enforce = false, send = () => {}, clock = null, trail = null, moved = null, picked = null, lot = null }) {
    this.clock = clock;
    this.trail = trail;
    this.moved = moved;
    this.picked = picked;
    this.level = level;
    this.motor = level ? new PlayerMotor(level.collider, { ...stats }, stats.jump ? { jumpBoost: () => stats.jump } : {}) : null;
    this.report = report;
    this.enforce = !!enforce;
    this.send = send;
    /** The last fix sent and when, the place a fix waits to go with, and whether its answer is awaited. */
    this.fixN = 0;
    this.fixMs = -Infinity;
    this.askedMs = -Infinity;
    this.due = null;
    this.waiting = false;
    this.fixes = 0;
    this.stale = 0;
    this.gate = level?.actions ? new ActGate(level.actions, { lot, boxes: level.boxes ?? null }) : null;
    this.queue = [];
    this.anchored = false;
    this.bank = TIME_SLACK_S;
    /** Seconds the seat has waited with no batch, up to TIME_WAIT_MAX_S. */
    this.waitedS = 0;
    this.lastMs = null;
    this.nowMs = 0;
    this.recent = new Map();
    this.shortS = 0;
    this.flags = 0;
    this.turnOk = true;
    this.jumps = JUMP_BANK;
    this.jumpAt = null;
    /** What explains a long placement of the body: the level's own spots until its seat says more (seats.js). */
    this.causes = new PlaceCauses({ level });
    /** The seat's sheet, whose own run bounds its free batches (seats.js sets it), and that bound read from it. */
    /** @type {(() => any) | null} */
    this.sheetOf = null;
    this.freePaceOfSheet = sheetPaceMemo(freePaceOf);
    /** The law placements are judged by (placeCause.js PLACE_LAWS), and a line for one the log mode lets stand. */
    this.placeLaw = PLACE_LAW;
    /** @type {((line: string) => void) | null} */
    this.said = null;
    /** Long placements a cause explained, and ones nothing explained. */
    this.caused = 0;
    this.uncaused = 0;
    /** When a jump or the first placement last put the body, and whether a checked batch has moved it since. */
    this.placedMs = -Infinity;
    this.checked = true;
    /** Seconds a jump the client told of is still owed to the server's body. */
    this.owed = 0;
    /** Whether the server's body owes a crouch press, to stand as the client's body stood at the last batch's end. */
    this.crouchOwed = false;
    this.airUntil = 0;
    this.out = false;
    /** Batches replayed and judged, batches the client called free, and batches that were placed. */
    this.judged = 0;
    this.free = 0;
    this.anchors = 0;
    /** The way the player looked at the end of its last batch, as the view's yaw: a foe's brain reads it as its facing. */
    this.yaw = 0;
  }

  /** Whether the body stands where a jump or its first placement put it, under SETTLE_MS ago or with no checked batch since. */
  get unsettled() {
    return !this.checked || this.nowMs - this.placedMs < SETTLE_MS;
  }

  /** One line on how the seat was watched, for the log when it leaves. */
  summary() {
    const turn = this.level?.interior ? (this.turnOk ? ', building stood alike' : ', building stood otherwise') : '';
    const fixes = this.enforce ? `, ${this.fixes} fixes, ${this.stale} batches from before one` : '';
    return `${this.judged} batches judged, ${this.free} free, ${this.anchors} anchored, ${this.flags} flags${fixes}${turn}`;
  }

  /**
   * Holds a batch for the next step. A queue past QUEUE_MAX means the server fell behind, so the two
   * oldest become one and no frame the client ran is lost: a lost frame would leave the server's body
   * short of an honest client, and its step clock out of phase. Only a flood past QUEUE_FRAMES_MAX,
   * or a batch from before a fix, is let go.
   */
  push(batch) {
    if (this.clock) batch.at = this.clock();
    this.queue.push(batch);
    if (this.queue.length <= QUEUE_MAX) return;
    const [a, b] = this.queue;
    const fits = a.fix === b.fix && a.frames.length + b.frames.length <= QUEUE_FRAMES_MAX;
    this.queue.splice(0, 2, fits ? joined(a, b) : b);
  }

  /** Door and platform records this seat sent: `sole` when no other seat shares the room. */
  act(records, sole) {
    if (!this.gate) return;
    const { admitted, refused, picked, snaps, again } = this.gate.admit(records, { at: this.anchored ? this.motor.pos : null, sole, nowMs: this.nowMs });
    if (picked > 0 || again > 0) this.picked?.(picked, snaps, again);
    this.level.actions.applyRemote(admitted);
    for (const r of refused) this._flag('act', r.metres, [...this.motor.pos]);
    // A refused record leaves the client's object as the room's is not, so the room's own goes back.
    if (this.enforce && refused.length) this.send({ t: 'state', a: stateOf(this.level.actions, refused.map((r) => r.key)) });
  }

  /** A lock this seat opened in its window, and the picks that snapped on it (acts.js pick). */
  pick(read) {
    if (!this.gate) return;
    const { picked, snaps, again = 0 } = this.gate.pick(read, { at: this.anchored ? this.motor.pos : null, nowMs: this.nowMs });
    if (picked > 0 || again > 0) this.picked?.(picked, snaps, again);
  }

  step(nowMs) {
    let gap = 0;
    if (this.lastMs !== null) {
      // A step the server ran late, or one after the network held a seat's batches, finds batches that
      // carry the time they were away; the cap takes none of it from them.
      gap = (nowMs - this.lastMs) / 1000;
      this.bank = Math.min(TIME_BANK_MAX_S + this.waitedS + Math.max(0, gap - SIM_TICK_MS / 1000), this.bank + gap);
    }
    this.lastMs = this.nowMs = nowMs;
    const batches = this.queue;
    this.queue = [];
    for (const b of batches) {
      this._batch(b, nowMs);
      if (this.anchored) this.trail?.note(b.at ?? nowMs, this.motor.pos, this.yaw);
      if (this.anchored) this.causes?.stand(this.motor.pos);
    }
    // Only a seat that sent nothing may bank past TIME_BANK_MAX_S: one that keeps sending cannot save time up.
    this.waitedS = batches.length ? 0 : Math.min(TIME_WAIT_MAX_S, this.waitedS + gap);
    this.bank = Math.min(TIME_BANK_MAX_S + this.waitedS, this.bank);
    this._fixDue(nowMs);
  }

  /**
   * Sends the fix that waits once FIX_MIN_MS has passed since the last. A seat that does not answer
   * one is flagged each FIX_ACK_MS until it does; its batches count for nothing meanwhile, so the
   * server's body stays at the fix.
   */
  _fixDue(nowMs) {
    if (this.due && nowMs - this.fixMs >= FIX_MIN_MS) {
      this.fixN++;
      this.fixes++;
      this.fixMs = this.askedMs = nowMs;
      this.waiting = true;
      this.send({ t: 'fix', n: this.fixN, p: this.due.p, why: this.due.why });
      this.due = null;
    }
    if (this.waiting && nowMs - this.askedMs > FIX_ACK_MS) {
      this.askedMs = nowMs;
      this._flag('unfixed', 0, Array.from(this.motor.pos));
    }
  }

  /**
   * Puts the server's body back at `to`, from rest as the client's placement leaves it, and holds the
   * seat's batches until the fix goes. A fix is numbered: batches stamped with an older number were
   * sent before the client heard it and count for nothing, and the first at the new one starts from
   * it. A home is only reported, since its placed pieces are not on the server and its owner may
   * honestly stand where the server's body cannot.
   */
  _correct(to, why) {
    if (!this.enforce || this.level.looseFloor || this.due) return;
    this.motor.spawn(to[0], to[1], to[2]);
    this.due = { p: Array.from(this.motor.pos), why };
    this.recent.clear();
    this.out = false;
    this.airUntil = 0;
    this.owed = 0;
  }

  /** Where a body first stands in the room, for a fix before any position was believed; null when the level does not say. */
  _wayIn() {
    const start = this.level.dungeon?.startMarker;
    const enter = this.level.enter?.[0];
    return start ? [start.x, start.y, start.z] : enter ? Array.from(enter) : null;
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
    // Sent before the client heard the last fix, or while one waits to go: the server's body stays put.
    // Unenforced, the stamp is never read, so a client cannot stamp its way out of judgement.
    if (this.enforce && (this.due || (b.fix ?? 0) !== this.fixN)) {
      this.stale++;
      return;
    }
    this.waiting = false;
    // The hand the client says it holds sheathed, for a language check (seatSenses.js): any player may sheathe it.
    this.sheathed = b.sheathed === true;
    if (b.frames.length) this.yaw = b.frames[b.frames.length - 1][1];
    if (b.anchor && this.level.interior) this._turn(b.turn, b.pos);
    if (!this.anchored || b.free || b.anchor) {
      for (const f of b.frames) this._spend(f[0]);
      const from = this.anchored ? Array.from(m.pos) : this._wayIn();
      const jumped = !this.anchored || (b.anchor && dist(from, b.pos) > JUMP_M);
      if (this.anchored) this._placed(b, nowMs, from);
      else this._arrived(b, nowMs, from);
      this._inside(b.pos, from);
      this.anchored = true;
      if (this.due) return;
      place(m, b.pos);
      this.checked = !jumped;
      if (jumped) this.placedMs = nowMs;
      this._phase(m, b);
      this._stance(m, b);
      this.airUntil = nowMs + AIR_GRACE_MS;
      return;
    }
    const s0 = Array.from(m.pos);
    const told = b.jumps ? new Set(b.jumps) : null;
    // what it wears may change in the room, so its sheet says how often the body jumps in mid-air
    m.stats.airJumps = airJumpsOf(this.sheetOf?.());
    for (let i = 0; i < b.frames.length; i++) {
      const [dt, yaw, pitch, forward, strafe, bits] = b.frames[i];
      this._water(m, b.water);
      const got = this._spend(dt);
      if (!(got > 0)) continue;
      // a seat the server holds paralysed moves by no input, as its page's own motor takes none
      const input = this.held?.(b.at ?? nowMs) ? inputOf(0, 0, 0) : inputOf(forward, strafe, bits);
      if (told) input.jump = this._asTold(m, got, input.jump && told.has(i));
      // the owed press goes with the first frame stepped; with a press of the client's own, the two make none
      if (this.crouchOwed) {
        input.crouch = !input.crouch;
        this.crouchOwed = false;
      }
      m.update(got, input, yaw, pitch);
      if (told) this.owed = m.jumped ? 0 : Math.max(0, this.owed - got);
      this.moved?.(m, got);
    }
    if (!this._nearMover([s0, b.pos])) {
      this.judged++;
      // From where the server's own body ended: the motor itself may push a body out through a thin face.
      if (this._throughWall(m.pos, b.pos)) this._flag('wall', dist(s0, b.pos), b.pos, s0);
      else {
        this._note('ahead', aheadBy(s0, m.pos, b.pos), AHEAD_M, nowMs, b.pos, s0);
        if (nowMs >= this.airUntil) this._note('up', aboveBy(s0, m.pos, b.pos, !!this.level.looseFloor), AHEAD_M, nowMs, b.pos, s0);
      }
    }
    if (!this.due) place(m, b.pos);
    this.checked = true;
    this._stance(m, b);
  }

  /**
   * Owes the server's body a crouch press where it stands otherwise than the client said its body ended the batch, and
   * no change of its stance is under way. A press the server did not step (in a free or anchored batch, a held seat's,
   * a frame past the time bank) toggled the client's stance alone. A crouched body runs slower, so from then on the
   * client was ahead whenever it stood. The press is the motor's own, so a stand still needs the headroom.
   */
  _stance(motor, batch) {
    this.crouchOwed = batch.crouched != null && batch.crouched !== motor.crouching && !motor.heightAction;
  }

  /**
   * The jump key for a frame of a client that says where its body jumped: down only there. Left to its
   * own key and gate, the server's body lands a frame apart from the client's, jumps a frame apart, and
   * stays out of step. The jump is owed for one fixed step's time, as the two motors' steps may fall in
   * different frames. The gate opens by the frame's last step, or sooner where the server's own time on
   * the ground opens it, and only a body on the server's own ground may take it.
   */
  _asTold(m, dt, jumped) {
    if (jumped) this.owed = FIXED_DT;
    if (!(this.owed > 0)) return false;
    const steps = Math.floor(((m._acc ?? 0) + dt) / FIXED_DT);
    if (steps < 1) return true;
    if (!m.grounded) m.grounded = this._standing(m);
    m.groundedTime = Math.max(m.groundedTime, GROUNDED_JUMP_GATE_S - steps * FIXED_DT + 1e-9);
    return true;
  }

  /**
   * Stands the server's step clock where the client's is after a batch it did not replay. Out of
   * phase, the two run a step apart at a batch's end, and a body running at full speed is ahead of
   * the server by a step in every other batch. The client's word moves it less than one step, on a
   * batch already held to the free rules; without it, the clock runs on by the batch's frames.
   */
  _phase(m, b) {
    const ran = b.frames.reduce((sum, f) => sum + f[0], m._acc ?? 0);
    m._acc = b.phase != null ? Math.min(b.phase, FIXED_DT - 1e-9) : ran % FIXED_DT;
  }

  /** Whether the server's body stands on its own ground, or within STAND_M above it. */
  _standing(m) {
    return !!this.level.collider.move(Array.from(m.pos), 0, -STAND_M, 0, m.height, false)?.grounded;
  }

  /** A batch the server cannot replay, from `from`: a long jump spends the bank, and anything shorter is held to the speed and the walls. */
  _placed(b, nowMs, from) {
    const moved = dist(from, b.pos);
    if (b.anchor) this.anchors++;
    else this.free++;
    if (b.anchor && moved > JUMP_M) return this._jump(moved, nowMs, b.pos, from, b);
    if (this._nearMover([from, b.pos])) return undefined;
    // the server's body did not step these frames, so its height is stale: the client may have crouched or swum
    if (this._throughWall(from, b.pos, CROUCH_HEIGHT)) return this._flag('wall', moved, b.pos, from);
    // a seat the server holds paralysed moves by nothing of its own: its free batch gets the replay's margin
    const most = this.held?.(b.at ?? nowMs) ? AHEAD_FLAG_M : this._freePace(nowMs) * (AHEAD_WINDOW_MS / 1000);
    return this._note('free', moved, most, nowMs, b.pos, from);
  }

  /** A long placement stands where the server knows its cause. Under the law any other is a warp; in the log mode it spends the bank. */
  _jump(metres, nowMs, at, from, b) {
    if (this._caused(b, nowMs)) return undefined;
    if (this.placeLaw === 'on') return this._flag('jump', metres, at, from);
    this._uncaused(metres, at);
    if (this.jumpAt !== null) {
      const earned = Math.floor((nowMs - this.jumpAt) / JUMP_REFILL_MS);
      this.jumps = Math.min(JUMP_BANK, this.jumps + earned);
      this.jumpAt += earned * JUMP_REFILL_MS;
    }
    this.jumpAt ??= nowMs;
    if (this.jumps > 0) this.jumps--;
    else this._flag('jump', metres, at, from);
    return undefined;
  }

  /**
   * The first placement of a body in a dungeon stands where the server knows its cause: the way in, where the
   * character stood or was saved, its anchor. Under the law any other is put back at the way in; the log mode lets
   * it stand. A building is entered at a door or the spot a save names in the town's frame, which the server does
   * not have: only its walls hold.
   */
  _arrived(b, nowMs, wayIn) {
    if (!wayIn || !this.level.dungeon?.blocks?.length || this._caused(b, nowMs)) return;
    if (this.placeLaw === 'on') this._flag('placed', dist(wayIn, b.pos), b.pos, wayIn);
    else this._uncaused(dist(wayIn, b.pos), b.pos);
  }

  /** A placement nothing explains, which the log mode lets stand: counted, and said for the log. */
  _uncaused(metres, at) {
    this.uncaused++;
    this.said?.(`placed with no cause the server knows ${Math.round(metres * 100) / 100} m at ${at.map((v) => Math.round(v * 100) / 100).join(',')}`);
  }

  /** The metres a second this seat's free batches may cover at `nowMs`: its sheet's own (freePaceOf). */
  _freePace(nowMs) {
    return this.freePaceOfSheet(this.sheetOf?.() ?? null, nowMs);
  }

  /** Whether a cause explains the batch's placement, the ground its frames ran after it allowed. */
  _caused(b, nowMs) {
    const run = b.frames.reduce((s, f) => s + f[0], 0) * this._freePace(nowMs);
    if (!this.causes?.of(b.pos, run, b.at ?? nowMs)) return false;
    this.caused++;
    return true;
  }

  /** Flags a client that says it stands a building otherwise, when it starts to. It is judged all the same. */
  _turn(turn, at) {
    const ok = sameTurn(turn, this.level.interior.turn);
    if (!ok && this.turnOk) this._flag('turn', 0, at);
    this.turnOk = ok;
  }

  /** Flags a body placed outside everything solid in the room, when it leaves; `from` is where it was believed before. */
  _inside(at, from) {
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
    const was = this.out;
    this.out = out;
    if (out && !was) this._flag('outside', 0, at, from);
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
      if (o.running || o.state === 'forward' || o.state === 'reverse' || o.moveState === 'forward' || o.moveState === 'reverse') moving.add(o.key);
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
   * Whether the straight line from `a` to `b`, at the chest of a body `height` tall, passes through a wall of the
   * server's that never moves. Doors and platforms are left out: their state is still the client's word.
   */
  _throughWall(a, b, height = this.motor.height) {
    const d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    const len = Math.hypot(d[0], d[1], d[2]);
    if (len < WALL_EPSILON_M) return false;
    this.movers ??= new Set(this.level.actions ? this.level.actions.objects.keys() : []);
    const from = [a[0], a[1] + height * CHEST, a[2]];
    const hit = this.level.collider.raycast(from, d.map((v) => v / len), len, { skip: this.movers });
    return hit < len - WALL_EPSILON_M;
  }

  /**
   * Adds `amount`, a batch's gain from `from`, to the window of `why`, and flags when the window's sum passes
   * `limit`. The fix goes back to the start of the window's oldest gain, so none of it is kept.
   */
  _note(why, amount, limit, nowMs, at, from) {
    const recent = this.recent.get(why) ?? [];
    this.recent.set(why, recent);
    while (recent.length && nowMs - recent[0][0] > AHEAD_WINDOW_MS) recent.shift();
    if (amount > 0) recent.push([nowMs, amount, from]);
    const sum = recent.reduce((s, r) => s + r[1], 0);
    if (sum <= limit) return;
    const start = recent[0][2];
    recent.length = 0;
    this._flag(why, sum, at, start);
  }

  /** Reports a flag; under `enforce`, one of FIX_WHY puts the body back at `from`, where the server last believed it. */
  _flag(why, metres, at, from = null) {
    this.flags++;
    this.report({ why, metres: Math.round(metres * 100) / 100, shortS: Math.round(this.shortS * 100) / 100, at: at.map((v) => Math.round(v * 100) / 100) });
    if (from && FIX_WHY.includes(why)) this._correct(from, why);
  }
}
