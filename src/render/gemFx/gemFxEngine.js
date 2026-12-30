// @ts-check
// Plays the looks of the special gems (gemLooks.js): it keeps those that run, moves their time on in steps as the game's
// own animations move, follows the bodies they are on, and paints one frame of them. It holds no GL and asks nothing of
// the scene but the records of bodies it was handed.
import { heldBetween, partWay, PICTURES_A_SECOND } from './fixedRandom.js';
import { drawBody } from './gemBodies.js';
import { GEM_LOOKS, playLook } from './gemLooks.js';
import { GHOST_FADES_S, GHOST_RISES_S } from './looks/bodyLooks.js';

/** @typedef {import('./gemLooks.js').Show} Show */
/** @typedef {import('./gemLooks.js').Live & { figure?: import('./gemBodies.js').ShownBody | null }} Live */
/** @typedef {import('./gemPainter.js').Place} Place */
/** @typedef {import('./gemBodies.js').BodyKind} BodyKind */
/** @typedef {{ feet: Place, yaw: number }} Standing where the player stands, and the way they look */

/** The most looks at once. The oldest goes first. */
const LIVE_MOST = 80;
/** Past the first distance from the eye a look is drawn half, and past the second not at all, in metres. */
const HALF_PAST_M = 18;
const NONE_PAST_M = 45;
/** How much of a look less motion leaves. */
const REDUCED = 0.5;
/** A man's height, and how much smaller or bigger than for one a look gets for a body, at most. */
const MAN_M = 1.8;
const SIZE_LEAST = 0.6;
const SIZE_MOST = 2.5;
/** How clear a copy of the player is, and a ghost, from 0 to 1. */
const COPY_GLASS = 0.38;
const GHOST_GLASS = 0.24;
/** How fast a ghost goes at an enemy, in metres a second, and how far off it stops, in metres. */
const GHOST_SPEED = 9;
const GHOST_STOPS_M = 0.9;
/** How far under the ground a ghost begins to rise, in metres. */
const GHOST_DEEP_M = 2.1;

/** A body of the scene as a look sees it. @param {any} record an enemy's, or an ally's with only its feet */
const bodyOf = (record) => ({
  feet: record.ai?.feet ?? record.feet,
  size: heldBetween((record.batch?.size?.h ?? record.ai?.height ?? MAN_M) / MAN_M, SIZE_LEAST, SIZE_MOST),
});
/** Which moving body an enemy is. @param {any} foe its record @returns {BodyKind} */
const kindOf = (foe) => ({ mobileType: foe?.mobileType, gender: foe?.mobile?.gender ?? 'male' });
/** A place of its own, which nothing else moves. @param {Place} place @returns {number[]} */
const kept = (place) => [place[0], place[1], place[2]];

export class GemFxEngine {
  /** @param {{ bodies: import('./gemBodies.js').GemBodies, ownBody: () => BodyKind, isReduced: () => boolean,
   *   hear: import('./gemLooks.js').Stage['hear'] }} means */
  constructor({ bodies, ownBody, isReduced, hear }) {
    this.bodies = bodies;
    this.hear = hear;
    this.ownBody = ownBody;
    this.isReduced = isReduced;
    /** @type {Live[]} */
    this.shown = [];
    this.clock = 0;
    this.lastStep = 0;
    this.seed = 0;
    /** @type {Standing} */
    this.standing = { feet: [0, 0, 0], yaw: 0 };
  }

  /** Has an effect or a technique show itself. @param {string} name @param {Show} [show] */
  play(name, show = {}) {
    playLook(this, name, show);
  }

  /** Starts one look. @param {string} name @param {Show} show @returns {Live | null} */
  start(name, show) {
    const look = GEM_LOOKS[name];
    if (!look) return null;
    if (look.alone)
      this.shown = this.shown.filter(
        (live) =>
          live.name !== name || live.show.by !== show.by || (look.alone === 'foe' && live.show.foe !== show.foe),
      );
    if (this.shown.length >= LIVE_MOST) this.shown.shift();
    /** @type {Live} */
    const live = {
      ...{ name, look, show, age: 0, count: show.count ?? 0, seed: this.seed++, memory: show.memory ?? {} },
      at: kept(show.at ?? this.standing.feet),
    };
    this.shown.push(live);
    this.hear(name, show);
    return live;
  }

  /** The looks of a name, the oldest first. @param {string} name */
  live(name) {
    return this.shown.filter((live) => live.name === name);
  }

  /** @param {Live} live */
  end = (live) => {
    this.shown = this.shown.filter((other) => other !== live);
  };

  /** Where the player stands. */
  player() {
    return this.standing.feet;
  }

  /** Lets time pass. @param {number} dt @param {Standing} standing */
  step(dt, standing) {
    this.standing = { feet: kept(standing.feet), yaw: standing.yaw };
    this.clock += dt;
    this.lastStep = dt;
    for (const live of this.shown) {
      live.age += dt;
      if (live.look.figure === 'ghost') stepGhost(live, dt);
    }
    this.shown = this.shown.filter(
      ({ look, show, age }) => age <= (typeof look.lasts === 'number' ? look.lasts : look.lasts(show)),
    );
  }

  /** The scene's middle moved. @param {Place} offset */
  shift(offset) {
    const moved = new Set();
    /** @param {any} place */
    const move = (place) => {
      if (!place || moved.has(place)) return;
      moved.add(place);
      for (const axis of [0, 1, 2]) place[axis] += offset[axis];
    };
    for (const { at, memory } of this.shown) {
      for (const place of [at, memory.feet, memory.stands]) move(place);
      memory.lit?.forEach((/** @type {any} */ star) => {
        if (star?.at && !moved.has(star.at)) move((star.at = kept(star.at)));
      });
    }
  }

  clear() {
    this.shown = [];
  }

  /** How much of a look is drawn from so far away. @param {Live} live @param {Place} eye */
  #amount({ look, show, at }, eye) {
    const middle = look.lasts === Infinity ? this.standing.feet : (show.foe?.ai?.feet ?? at);
    const away = Math.hypot(middle[0] - eye[0], middle[1] - eye[1], middle[2] - eye[2]);
    if (away > NONE_PAST_M) return 0;
    return (away > HALF_PAST_M ? 0.5 : 1) * (this.isReduced() ? REDUCED : 1);
  }

  /** Paints what runs now. @param {import('./gemPainter.js').GemPainter} brush a frame that has begun
   *  @param {boolean} isInside whether the eye is the player's own */
  paint(brush, isInside) {
    const inPictures = (/** @type {number} */ time) => Math.floor(time * PICTURES_A_SECOND + 1e-6) / PICTURES_A_SECOND;
    for (const live of this.shown) {
      const amount = this.#amount(live, brush.eye);
      if (!amount) continue;
      const { look, show, age, count, seed, memory, at } = live;
      look.draw(brush, {
        ...{ amount, count, seed, memory, at, exact: age },
        isInside: isInside && !show.by,
        time: inPictures(age),
        clock: inPictures(this.clock),
        seconds: show.seconds ?? 0,
        element: show.element ?? null,
        foe: show.foe?.ai?.feet ? bodyOf(show.foe) : null,
        foes: (show.foes ?? []).map(bodyOf).filter(({ feet }) => feet),
        player: (show.by ?? this.standing).feet,
        yaw: (show.by ?? this.standing).yaw,
      });
      if (look.figure) this.#paintFigure(brush, live, isInside);
    }
  }

  /** The body that goes with a look. @param {import('./gemPainter.js').GemPainter} brush @param {Live} live
   *  @param {boolean} isInside */
  #paintFigure(brush, live, isInside) {
    const { show, age, memory, at } = live;
    const isGhost = live.look.figure === 'ghost';
    live.figure ??= this.bodies.make(isGhost ? kindOf(show.foe) : this.ownBody());
    if (!live.figure) return;
    const seconds = show.seconds ?? 0;
    if (isGhost) {
      const rise = heldBetween(age / GHOST_RISES_S);
      const pose = {
        ...{ feet: memory.stands ?? at, yaw: memory.yaw ?? this.standing.yaw, dt: this.lastStep },
        ...{ moving: memory.isMoving === true, striking: age - (memory.struckAt ?? -Infinity) < 0.25 },
        lift: -GHOST_DEEP_M * (1 - rise) ** 2 + Math.sin(age * 3) * 0.04 * rise,
      };
      const fade = heldBetween((age - seconds + GHOST_FADES_S) / GHOST_FADES_S);
      drawBody(brush, live.figure, pose, { colour: 'spectre', glass: GHOST_GLASS + 0.05 * Math.sin(age * 6), fade });
      return;
    }
    const fade = Math.max(heldBetween((age - seconds) / 0.35), isInside ? 1 - heldBetween(age / 0.3) : 0);
    memory.yaw ??= this.standing.yaw;
    drawBody(brush, live.figure, { feet: at, yaw: memory.yaw, dt: this.lastStep }, { glass: COPY_GLASS, fade });
  }
}

/** Takes a ghost to the enemy it strikes. @param {Live} live @param {number} dt */
function stepGhost(live, dt) {
  const { memory, at } = live;
  const prey = memory.prey?.ai?.feet;
  memory.stands ??= kept(at);
  memory.isMoving = false;
  if (!prey) return;
  const [east, north] = [prey[0] - memory.stands[0], prey[2] - memory.stands[2]];
  const away = Math.hypot(east, north);
  if (away > 0) memory.yaw = Math.atan2(east, north);
  const far = Math.min(away - GHOST_STOPS_M, GHOST_SPEED * dt);
  if (far <= 0.01) return;
  memory.isMoving = true;
  memory.stands[0] += (east / away) * far;
  memory.stands[2] += (north / away) * far;
  memory.stands[1] = partWay(memory.stands[1], prey[1], far / Math.max(away, far));
}
