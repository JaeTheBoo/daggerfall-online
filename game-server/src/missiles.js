// The server's flight core: a sphere flown once a room tick on the client's own missile law. A step meets the walls
// through the client's flightStop, then tests the swept segment against the bodies it may strike: the room's foes,
// at their place and along the trail a client's puppet shows, and the seats' believed bodies. The owner's handler
// says what a contact does, so a shaft and a spell's missile fly the same way. The loop keeps its own scratch, so a
// step allocates nothing of its own; the shared geometry it calls is the client's.
import { missileReach, sweptSphereOverlapsCapsule, MISSILE_COLLIDER_RADIUS, MISSILE_LIFESPAN_S, BODY_CAPSULE_RADIUS, PLAYER_BODY_RADIUS } from '../../src/systems/spellcast.js';
import { flightStop } from '../../src/scenes/hostMagic.js';
import { CAPSULE_HEIGHT } from '../../src/player/motor.js';

/** The most flights one owner keeps in the air: past it the owner's oldest is dropped. */
export const FLIGHTS_PER_OWNER_MAX = 8;
/** The most flights one room keeps in the air: past it the room's oldest is dropped. */
export const FLIGHTS_PER_ROOM_MAX = 64;
/** A flight strikes the room's foes. */
export const VS_FOES = 1;
/** A flight strikes the seats' believed bodies. */
export const VS_SEATS = 2;
/** A foe's height where its motor states none. */
const FOE_HEIGHT = 1.8;

/**
 * @typedef {{ owner: any, from: number[], dir: number[], speed: number, radius?: number, life?: number, vs?: number,
 *   swept?: boolean, skip?: any, data?: any,
 *   onHit: (flight: Flight, kind: 'foe'|'seat', body: any) => boolean,
 *   onWall?: ((flight: Flight, at: number[]) => void)|null, onEnd?: ((flight: Flight, why: string) => void)|null }} FlightSpec
 * `dir` is the aim, flown as the client flies it (a crouch dip may leave it longer than 1). `vs` says which bodies it
 * strikes, `skip` one it never strikes (its shooter). `swept` meets a wall by touch, as the client's player shaft
 * does. `onHit` answers true when the contact spends the flight, false to fly on through.
 * @typedef {FlightSpec & { pos: number[], age: number, dead: boolean, struck: any[]|null, unit: number[], reach: number, stepLen: number, dt: number }} Flight
 */

export class Flights {
  /** @param {{ collider: any, perOwner?: number, perRoom?: number }} deps the room's walls */
  constructor({ collider, perOwner = FLIGHTS_PER_OWNER_MAX, perRoom = FLIGHTS_PER_ROOM_MAX }) {
    this.collider = collider;
    this.perOwner = perOwner;
    this.perRoom = perRoom;
    /** @type {Flight[]} in launch order, so the oldest is first */
    this.live = [];
    this.owned = new Map();
    /** Flights dropped for a cap, and the contact tests the cheap bound let through. */
    this.dropped = 0;
    this.tested = 0;
    // A step's start as sweepFrom shapes it: the collider rides it, so no contact reaches through a wall.
    this._from = Object.assign([0, 0, 0], collider?.raycast ? { collider } : {});
    this._feet = [0, 0, 0];
  }

  get size() {
    return this.live.length;
  }

  /** Puts a flight in the air, dropping the owner's oldest or the room's oldest past a cap. Answers the flight. */
  launch(/** @type {FlightSpec} */ spec) {
    if ((this.owned.get(spec.owner) ?? 0) >= this.perOwner) this._drop(this.live.findIndex((f) => f.owner === spec.owner));
    if (this.live.length >= this.perRoom) this._drop(0);
    /** @type {Flight} */
    const flight = {
      radius: MISSILE_COLLIDER_RADIUS,
      life: MISSILE_LIFESPAN_S,
      vs: VS_FOES,
      swept: true,
      skip: null,
      data: null,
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
   */
  step(dt, foes, seats, collider = this.collider) {
    this.collider = collider;
    if (collider?.raycast) this._from.collider = collider;
    let w = 0;
    for (let r = 0; r < this.live.length; r++) {
      const flight = this.live[r];
      if (!flight.dead) this._fly(flight, dt, foes, seats);
      if (!flight.dead) this.live[w++] = flight;
    }
    this.live.length = w;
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
    const cs = flightStop(this.collider, p, flight.unit, flight.reach, flight.stepLen, flight.swept);
    if (Number.isFinite(cs.stop) && cs.stop <= flight.reach) {
      const u = flight.unit;
      flight.onWall?.(flight, [p[0] + u[0] * cs.stop, p[1] + u[1] * cs.stop, p[2] + u[2] * cs.stop]);
      return this._end(flight, 'wall');
    }
    const a = this._from;
    a[0] = p[0];
    a[1] = p[1];
    a[2] = p[2];
    const adv = step * cs.advance;
    p[0] += flight.dir[0] * adv;
    p[1] += flight.dir[1] * adv;
    p[2] += flight.dir[2] * adv;
    if (flight.vs & VS_SEATS) {
      for (const b of seats) {
        if (b.seat === flight.skip || !this._meets(flight, b.feet, b.height ?? CAPSULE_HEIGHT, PLAYER_BODY_RADIUS)) continue;
        if (this._hit(flight, 'seat', b.seat)) return undefined;
      }
    }
    if (flight.vs & VS_FOES) {
      for (const f of foes) {
        if (f.dead || f === flight.skip || !this._meetsFoe(flight, f)) continue;
        if (this._hit(flight, 'foe', f)) return undefined;
      }
    }
    return undefined;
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

  /** The foe at its place, or anywhere along its trail. */
  _meetsFoe(flight, f) {
    const ai = f.ai;
    const h = ai.height ?? FOE_HEIGHT;
    const br = ai.radius ?? BODY_CAPSULE_RADIUS;
    if (this._meets(flight, ai.feet, h, br)) return true;
    const trail = f.trail;
    const n = trail ? Math.min(f.trailN ?? 0, trail.length / 3) : 0;
    const q = this._feet;
    for (let k = 0; k < n; k++) {
      q[0] = trail[k * 3];
      q[1] = trail[k * 3 + 1];
      q[2] = trail[k * 3 + 2];
      if (this._meets(flight, q, h, br)) return true;
    }
    return false;
  }

  /** The step's swept sphere meets the capsule standing on `feet`. A bounding sphere turns the far ones away first. */
  _meets(flight, feet, height, bodyRadius) {
    const a = this._from;
    const b = flight.pos;
    const half = height / 2;
    const cx = (a[0] + b[0]) / 2 - feet[0];
    const cy = (a[1] + b[1]) / 2 - feet[1] - half;
    const cz = (a[2] + b[2]) / 2 - feet[2];
    const bound = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]) / 2 + flight.radius + half + bodyRadius;
    if (cx * cx + cy * cy + cz * cz > bound * bound) return false;
    this.tested++;
    return sweptSphereOverlapsCapsule(a, b, flight.radius, feet, height, bodyRadius);
  }
}
