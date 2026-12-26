// The server's flight core: a sphere flown once a room tick on the client's own missile law. A step meets the walls
// through the client's flightStop, then tests the swept segment against the bodies it may strike: the room's foes and
// the seats' believed bodies. A player's flight meets a foe along the trail its client's puppet shows too; a foe's
// meets them where they stand. The bodies a step meets are struck nearest first, so none is struck through another.
// The owner's handler says what a contact does, so a shaft and a spell's missile fly the same way. While flights are
// live, each tick lays the foes on a coarse grid once, so a step tests only the foes in the cells it crosses.
import { missileReach, sweptSphereContact, MISSILE_COLLIDER_RADIUS, MISSILE_LIFESPAN_S, BODY_CAPSULE_RADIUS, PLAYER_BODY_RADIUS } from '../../src/systems/spellcast.js';
import { flightStop } from '../../src/systems/flightStop.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';
import { TROLL_BODY_MIDDLE_M, TROLL_TRIGGER_RADIUS } from '../../src/systems/enemyExpansion/trollBody.js';
import { bodyBurns } from './downBody.js';

/** The most flights one owner keeps in the air: past it the owner's oldest is dropped. */
export const FLIGHTS_PER_OWNER_MAX = 8;
/** The most flights one room keeps in the air: past it the launching owner's oldest is dropped, or the launch refused. */
export const FLIGHTS_PER_ROOM_MAX = 64;
/** A flight strikes the room's foes. */
export const VS_FOES = 1;
/** A flight strikes the seats' believed bodies. */
export const VS_SEATS = 2;
/** A flight strikes the bodies that may yet get up (downBody.js), each within its own trigger. */
export const VS_BODIES = 4;
/** A foe's height where its motor states none. */
const FOE_HEIGHT = 1.8;
/** The broad phase's cell on the ground, in metres: about two steps of a shaft, and a foe with its trail in one or two. */
const CELL_M = 4;
/** The buckets the cells hash into, a power of two. A step that crosses more cells than this tests every foe. */
const BUCKETS = 512;

/** A cell's bucket. */
const bucketOf = (cellX, cellZ) => (Math.imul(cellX, 73856093) ^ Math.imul(cellZ, 19349663)) & (BUCKETS - 1);
/** The cell a coordinate stands in. */
const cellOf = (coord) => Math.floor(coord / CELL_M);

/**
 * The room's foes laid on the ground's cells for one tick, each in every cell its body and its trail cross. A query
 * answers the foes a box of the ground may touch, each once, in the order of the room's list: the foes the full scan
 * would have met. Its arrays grow and are kept, so laying and asking it build nothing once warm.
 */
class FoeCells {
  constructor() {
    this.head = new Int32Array(BUCKETS);
    this.next = new Int32Array(256);
    this.entry = new Int32Array(256);
    this.used = 0;
    this.seen = new Int32Array(128);
    this.found = new Int32Array(128);
    this.stamp = 0;
    this.count = 0;
  }

  /** Lays the live ones of `foes`, and the bodies that may yet get up, on the cells by their index in the list. */
  build(foes) {
    this.head.fill(-1);
    this.used = 0;
    this.count = foes.length;
    if (this.seen.length < foes.length) {
      this.seen = new Int32Array(foes.length * 2);
      this.found = new Int32Array(foes.length * 2);
      this.stamp = 0;
    }
    for (let index = 0; index < foes.length; index++) {
      const foe = foes[index];
      if (foe.dead && !bodyBurns(foe)) continue;
      const feet = foe.ai.feet;
      const radius = foe.dead ? TROLL_TRIGGER_RADIUS : (foe.ai.radius ?? BODY_CAPSULE_RADIUS);
      let minX = feet[0], maxX = feet[0], minZ = feet[2], maxZ = feet[2];
      const trail = foe.trail;
      const places = trail ? Math.min(foe.trailN ?? 0, trail.length / 3) : 0;
      for (let k = 0; k < places; k++) {
        minX = Math.min(minX, trail[k * 3]);
        maxX = Math.max(maxX, trail[k * 3]);
        minZ = Math.min(minZ, trail[k * 3 + 2]);
        maxZ = Math.max(maxZ, trail[k * 3 + 2]);
      }
      const x0 = cellOf(minX - radius), x1 = cellOf(maxX + radius), z0 = cellOf(minZ - radius), z1 = cellOf(maxZ + radius);
      for (let cellX = x0; cellX <= x1; cellX++) for (let cellZ = z0; cellZ <= z1; cellZ++) this._add(bucketOf(cellX, cellZ), index);
    }
  }

  _add(bucket, index) {
    if (this.used === this.entry.length) {
      const entry = new Int32Array(this.used * 2), next = new Int32Array(this.used * 2);
      entry.set(this.entry);
      next.set(this.next);
      this.entry = entry;
      this.next = next;
    }
    this.entry[this.used] = index;
    this.next[this.used] = this.head[bucket];
    this.head[bucket] = this.used++;
  }

  /** The foes the ground box may touch, into `found` in the list's order. Answers how many. */
  query(x0, z0, x1, z1) {
    if (++this.stamp > 0x3fffffff) {
      this.seen.fill(0);
      this.stamp = 1;
    }
    const cellX0 = cellOf(x0), cellX1 = cellOf(x1), cellZ0 = cellOf(z0), cellZ1 = cellOf(z1);
    let n = 0;
    if ((cellX1 - cellX0 + 1) * (cellZ1 - cellZ0 + 1) > BUCKETS) {
      for (let index = 0; index < this.count; index++) this.found[n++] = index;
      return n;
    }
    for (let cellX = cellX0; cellX <= cellX1; cellX++) {
      for (let cellZ = cellZ0; cellZ <= cellZ1; cellZ++) {
        for (let at = this.head[bucketOf(cellX, cellZ)]; at >= 0; at = this.next[at]) {
          const index = this.entry[at];
          if (this.seen[index] === this.stamp) continue;
          this.seen[index] = this.stamp;
          let place = n++;
          while (place > 0 && this.found[place - 1] > index) {
            this.found[place] = this.found[place - 1];
            place--;
          }
          this.found[place] = index;
        }
      }
    }
    return n;
  }
}

/**
 * @typedef {{ owner: any, from: number[], dir: number[], speed: number, radius?: number, life?: number, vs?: number,
 *   swept?: boolean, skip?: any, data?: any, rewind?: boolean,
 *   onHit: (flight: Flight, kind: 'foe'|'seat'|'body', body: any) => boolean,
 *   onWall?: ((flight: Flight, at: number[]) => void)|null, onEnd?: ((flight: Flight, why: string) => void)|null }} FlightSpec
 * `dir` is the aim, flown as the client flies it (a crouch dip may leave it longer than 1). `vs` says which bodies it
 * strikes, `skip` one it never strikes (its shooter). `swept` meets a wall by touch, as the client's player shaft
 * does. `rewind` (a player's flight, the default) meets a foe along its trail too, where the player saw it; a foe's
 * flight passes `false`. `onHit` answers true when the contact spends the flight, false to fly on through.
 * @typedef {FlightSpec & { pos: number[], age: number, dead: boolean, struck: any[]|null, unit: number[], reach: number, stepLen: number, dt: number }} Flight
 */

export class Flights {
  /** @param {{ collider: any, perOwner?: number, perRoom?: number, log?: ((line: string) => void)|null }} deps the room's walls and log */
  constructor({ collider, perOwner = FLIGHTS_PER_OWNER_MAX, perRoom = FLIGHTS_PER_ROOM_MAX, log = null }) {
    this.collider = collider;
    this.perOwner = perOwner;
    this.perRoom = perRoom;
    this.log = log;
    /** @type {Flight[]} in launch order, so the oldest is first */
    this.live = [];
    this.owned = new Map();
    /** Flights dropped for a cap, launches refused for a full room, and the contact tests the cheap bound let through. */
    this.dropped = 0;
    this.refused = 0;
    this.tested = 0;
    /** Flights whose own step threw, each ended alone. */
    this.faults = 0;
    // A step's start as sweepFrom shapes it: the collider rides it, so no contact reaches through a wall.
    this._from = Object.assign([0, 0, 0], collider?.raycast ? { collider } : {});
    // The same start with no walls: a trail's places are weighed by their shapes first, and only the nearest by a ray.
    this._bare = [0, 0, 0];
    this._feet = [0, 0, 0];
    this._cells = new FoeCells();
    this._stop = { stop: Infinity, advance: 1 };
    // A step's contacts, nearest first: how far along it each is met, what it is, and the body.
    this._alongs = [];
    this._kinds = [];
    this._bodies = [];
  }

  get size() {
    return this.live.length;
  }

  /**
   * Whether a launch by `owner` would be refused now: the room is full, and the owner holds none of its flights. One
   * it would is counted as a refused launch, so its caller refuses the shot before it spends anything on it.
   */
  refuses(owner) {
    if (this.live.length < this.perRoom || this.owned.has(owner)) return false;
    this.refused++;
    return true;
  }

  /**
   * Puts a flight in the air, past a cap dropping the owner's own oldest, so no owner's launches end another's. Answers
   * the flight, or null when the room is full and the owner holds none of its flights.
   */
  launch(/** @type {FlightSpec} */ spec) {
    if ((this.owned.get(spec.owner) ?? 0) >= this.perOwner) this._drop(this._oldestOf(spec.owner));
    if (this.live.length >= this.perRoom) {
      const oldest = this._oldestOf(spec.owner);
      if (oldest < 0) {
        this.refused++;
        return null;
      }
      this._drop(oldest);
    }
    /** @type {Flight} */
    const flight = {
      radius: MISSILE_COLLIDER_RADIUS,
      life: MISSILE_LIFESPAN_S,
      vs: VS_FOES,
      swept: true,
      skip: null,
      data: null,
      rewind: true,
      onWall: null,
      onEnd: null,
      ...spec,
      pos: spec.from.slice(),
      age: 0,
      dead: false,
      struck: null,
      unit: spec.dir,
      reach: 0,
      stepLen: 0,
      dt: -1,
    };
    this.live.push(flight);
    this.owned.set(spec.owner, (this.owned.get(spec.owner) ?? 0) + 1);
    return flight;
  }

  /** Takes every flight of `owner` out of the air, as for a seat that left. Called between steps, never from a handler. */
  forget(owner) {
    let kept = 0;
    for (let k = 0; k < this.live.length; k++) {
      const flight = this.live[k];
      if (flight.owner !== owner) this.live[kept++] = flight;
      else if (!flight.dead) this._end(flight, 'gone');
    }
    this.live.length = kept;
  }

  /** Where in `live` the owner's oldest flight is, or -1. */
  _oldestOf(owner) {
    for (let k = 0; k < this.live.length; k++) if (this.live[k].owner === owner) return k;
    return -1;
  }

  _drop(i) {
    if (i < 0) return;
    const [flight] = this.live.splice(i, 1);
    this.dropped++;
    this._end(flight, 'cap');
  }

  _end(flight, why) {
    flight.dead = true;
    const n = (this.owned.get(flight.owner) ?? 1) - 1;
    if (n > 0) this.owned.set(flight.owner, n);
    else this.owned.delete(flight.owner);
    flight.onEnd?.(flight, why);
  }

  /**
   * One tick of every flight. `foes` are the room's foe records (each `ai` with feet, height and radius, and its
   * `trail`); `seats` the bodies of the seats that stand, as `{ seat, feet, height }`; `collider` the room's walls now.
   * A flight whose own step throws ends there (`_fault`), and the others fly on: the list is kept whole either way.
   */
  step(dt, foes, seats, collider = this.collider) {
    this.collider = collider;
    if (collider?.raycast) this._from.collider = collider;
    if (!this.live.length) return;
    this._cells.build(foes);
    let w = 0;
    for (let r = 0; r < this.live.length; r++) {
      const flight = this.live[r];
      if (!flight.dead) {
        try {
          this._fly(flight, dt, foes, seats);
        } catch (e) {
          this._fault(flight, e);
        }
      }
      if (!flight.dead) this.live[w++] = flight;
    }
    this.live.length = w;
  }

  /** A flight's step threw, in its handler or its walls: it ends with no handler of its own, counted, and the first is logged. */
  _fault(flight, e) {
    this._bodies.fill(null);
    if (this.faults++ === 0) this.log?.(`flights: a flight's step threw and the flight ended: ${String(e?.stack ?? e).split('\n').slice(0, 2).join(' | ')}`);
    if (flight.dead) return;
    flight.onEnd = null;
    this._end(flight, 'fault');
  }

  _fly(flight, dt, foes, seats) {
    flight.age += dt;
    if (flight.age > flight.life) return this._end(flight, 'life');
    const step = flight.speed * dt;
    if (flight.dt !== dt) {
      // The client's reach for the step, at this flight's own radius; a tick of the same length reuses it.
      const { unit, reach } = missileReach(flight.dir, step);
      flight.unit = unit;
      flight.reach = reach - MISSILE_COLLIDER_RADIUS + flight.radius;
      flight.stepLen = step * (Math.hypot(flight.dir[0], flight.dir[1], flight.dir[2]) || 1);
      flight.dt = dt;
    }
    const p = flight.pos;
    const cs = flightStop(this.collider, p, flight.unit, flight.reach, flight.stepLen, flight.swept, null, this._stop);
    if (Number.isFinite(cs.stop) && cs.stop <= flight.reach) {
      const u = flight.unit;
      flight.onWall?.(flight, [p[0] + u[0] * cs.stop, p[1] + u[1] * cs.stop, p[2] + u[2] * cs.stop]);
      return this._end(flight, 'wall');
    }
    const a = this._from;
    a[0] = this._bare[0] = p[0];
    a[1] = this._bare[1] = p[1];
    a[2] = this._bare[2] = p[2];
    const adv = step * cs.advance;
    p[0] += flight.dir[0] * adv;
    p[1] += flight.dir[1] * adv;
    p[2] += flight.dir[2] * adv;
    let met = 0;
    if (flight.vs & VS_SEATS) {
      for (const b of seats) {
        if (b.seat === flight.skip) continue;
        met = this._met(met, this._contact(flight, b.feet, b.height ?? CAPSULE_HEIGHT, PLAYER_BODY_RADIUS, Infinity), 'seat', b.seat);
      }
    }
    if (flight.vs & (VS_FOES | VS_BODIES)) {
      const cells = this._cells;
      const pad = flight.radius;
      const near = cells.query(Math.min(a[0], p[0]) - pad, Math.min(a[2], p[2]) - pad, Math.max(a[0], p[0]) + pad, Math.max(a[2], p[2]) + pad);
      for (let k = 0; k < near; k++) {
        const f = foes[cells.found[k]];
        if (f === flight.skip) continue;
        if (!f.dead && flight.vs & VS_FOES) met = this._met(met, this._foeContact(flight, f), 'foe', f);
        else if (flight.vs & VS_BODIES && bodyBurns(f)) met = this._met(met, this._bodyContact(flight, f), 'body', f);
      }
    }
    const bodies = this._bodies;
    let spent = false;
    for (let k = 0; k < met; k++) {
      if (!spent) spent = this._hit(flight, this._kinds[k], bodies[k]);
      bodies[k] = null;
    }
    return undefined;
  }

  /** Files a contact `along` the step (Infinity: none) among the step's `met` so far, nearest first. Answers the count. */
  _met(met, along, kind, body) {
    if (along === Infinity) return met;
    const alongs = this._alongs, kinds = this._kinds, bodies = this._bodies;
    let place = met;
    while (place > 0 && alongs[place - 1] > along) {
      alongs[place] = alongs[place - 1];
      kinds[place] = kinds[place - 1];
      bodies[place] = bodies[place - 1];
      place--;
    }
    alongs[place] = along;
    kinds[place] = kind;
    bodies[place] = body;
    return met + 1;
  }

  /** A contact, unless the flight struck that body already. Answers whether the flight is spent. */
  _hit(flight, kind, body) {
    if (flight.struck?.includes(body)) return false;
    if (!flight.onHit(flight, kind, body)) {
      (flight.struck ??= []).push(body);
      return false;
    }
    this._end(flight, kind);
    return true;
  }

  /**
   * How far along the step the flight meets the foe: at its place, and for a rewound flight the nearest of its place and
   * its trail. Each place is weighed by the shapes alone, and the nearest is then held to the walls by one ray.
   */
  _foeContact(flight, f) {
    const ai = f.ai;
    const height = ai.height ?? FOE_HEIGHT;
    const bodyRadius = ai.radius ?? BODY_CAPSULE_RADIUS;
    const trail = flight.rewind ? f.trail : null;
    const places = trail ? Math.min(f.trailN ?? 0, trail.length / 3) : 0;
    if (!places) return this._contact(flight, ai.feet, height, bodyRadius, Infinity, this._from);
    let along = this._contact(flight, ai.feet, height, bodyRadius, Infinity, this._bare);
    let nearest = -1;
    for (let k = 0; k < places && along > 0; k++) {
      const met = this._contact(flight, this._placeOf(trail, k), height, bodyRadius, along, this._bare);
      if (met < along) {
        along = met;
        nearest = k;
      }
    }
    if (along === Infinity) return Infinity;
    const seen = this._contact(flight, nearest < 0 ? ai.feet : this._placeOf(trail, nearest), height, bodyRadius, Infinity, this._from);
    if (seen !== Infinity) return seen;
    // The nearest place stands behind a wall from the shaft, which is rare: every place is held to the walls.
    along = this._contact(flight, ai.feet, height, bodyRadius, Infinity, this._from);
    for (let k = 0; k < places; k++) along = Math.min(along, this._contact(flight, this._placeOf(trail, k), height, bodyRadius, along, this._from));
    return along;
  }

  /** How far along the step the flight meets a body's trigger: the sphere about the ground it lies on, as a capsule as tall as it is wide. */
  _bodyContact(flight, f) {
    const at = this._feet;
    at[0] = f.ai.feet[0];
    at[1] = f.ai.feet[1] + TROLL_BODY_MIDDLE_M - TROLL_TRIGGER_RADIUS;
    at[2] = f.ai.feet[2];
    return this._contact(flight, at, 2 * TROLL_TRIGGER_RADIUS, TROLL_TRIGGER_RADIUS, Infinity, this._from);
  }

  /** The trail's place `k`, in the one scratch point. */
  _placeOf(trail, k) {
    const place = this._feet;
    place[0] = trail[k * 3];
    place[1] = trail[k * 3 + 1];
    place[2] = trail[k * 3 + 2];
    return place;
  }

  /**
   * How far along the step from `a` its swept sphere meets the capsule standing on `feet`, as a share of the step:
   * Infinity when it does not, or not before `best`. The capsule's bounding sphere turns away a step that never comes
   * near it, and one that enters it no sooner than `best`, before the exact test. The walls are those `a` carries.
   */
  _contact(flight, feet, height, bodyRadius, best, a = this._from) {
    const b = flight.pos;
    const half = height / 2;
    const wx = feet[0] - a[0];
    const wy = feet[1] + half - a[1];
    const wz = feet[2] - a[2];
    const sx = b[0] - a[0];
    const sy = b[1] - a[1];
    const sz = b[2] - a[2];
    const ss = sx * sx + sy * sy + sz * sz;
    const ws = wx * sx + wy * sy + wz * sz;
    const ww = wx * wx + wy * wy + wz * wz;
    const bound = flight.radius + half + bodyRadius;
    const t = ss > 1e-18 ? Math.max(0, Math.min(1, ws / ss)) : 0;
    if (ww - 2 * t * ws + t * t * ss > bound * bound) return Infinity;
    if (best !== Infinity && ss > 1e-18 && (ws - Math.sqrt(Math.max(0, ws * ws - ss * (ww - bound * bound)))) / ss >= best) return Infinity;
    this.tested++;
    return sweptSphereContact(a, b, flight.radius, feet, height, bodyRadius);
  }
}
