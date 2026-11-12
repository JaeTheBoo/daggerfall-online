// @ts-check
// FISHING'S ACT: the rod at the water, ticked with the use key, attack's edge and the look (`view`, degrees). Pure.
//   WIND  hold the key: the rod draws back; let go and the cast flies 3-12 m along the look.
//   WAIT  5-30 s by the hour and the weather; the float is nibbled now and then. A strike before the bite scares the
//         fish, and the wait runs longer.
//   TUG   the bite: strike in its window to hook the fish; missed, the line comes in plain.
//   HAUL  a small fish comes straight in, clean. A fighter darts and rests by its kind: hold the reel with it in the
//         catch zone and it tires; off it the line strains; let go and it recovers. Tired, it comes in clean; at full
//         strain the hook slips. Gentle acts have no moment: the line comes in plain after its wait.
import { FISH_ACT, fishZone, tugWindow, waitMult, throwM } from '../net/professionLaw.js';
import { firmActMult } from './firmamentLive.js'; // the Firmament's patient line (act.fishing)

/** How long the cast is in the air, seconds. */
export const FLY_S = 0.6;
/** A wind held past this is cast at its longest - a key forgotten down is no act held forever. */
export const WIND_HOLD_S = 4;
/** How long a nibble dips the float, seconds. */
export const NIBBLE_S = 0.35;
/** A snatch of the reel this soon after letting it go is a jerk the fish feels, seconds. */
export const JERK_S = 0.3;
/** Where the fish ends up as it is reeled in, metres from the angler. */
export const LINE_NEAR_M = 1.5;

/** The shortest signed angle a - b, degrees. */
const wrap = (degrees) => {
  let x = degrees % 360;
  if (x > 180) x -= 360;
  if (x <= -180) x += 360;
  return x;
};

/**
 * @param {{ rank?: number, band?: number, angler?: boolean, hour?: number, storm?: boolean, gentle?: boolean, fight?: number,
 *   darts?: { hold: [number, number], speed: number }, rng?: () => number, schoolAt?: ((m: number) => (0|1|null)) | null,
 *   onTug?: (() => void) | null }} o `band` the attribute band's widening (professionLaw actBand); `hour` the game clock's
 *   hour at the cast; `fight` how hard the fish on the hook fights, 0 to 1 (scenes/fishHost.js fishFight); `darts` how it
 *   runs - its rests between runs, seconds, and its speed; `schoolAt(m)` which of the day's schools a cast of `m` metres
 *   lands in, or null; `onTug` the bite (the host's buzz)
 */
export function createFishAct({
  rank = 0,
  band = 1,
  angler = false,
  hour = 12,
  storm = false,
  gentle = false,
  fight = 0.5,
  darts = { hold: [1.4, 2.6], speed: 1 },
  rng = Math.random,
  schoolAt = null,
  onTug = null,
}) {
  let strength = Math.max(0, Math.min(1, Number(fight) || 0));
  const st = {
    kind: /** @type {'fish'} */ ('fish'),
    phase: /** @type {'wind'|'fly'|'wait'|'tug'|'haul'} */ ('wind'),
    t: 0,
    done: false,
    cancelled: false,
    clean: false,
    why: /** @type {string|null} */ (null),
    /** a Gentle act: no bite to strike, the line comes in plain after its wait */
    gentle,
    /** the wind held, 0 to 1 of its range, the throw it made (m), and the look's bearing it was cast along (degrees) */
    wind: 0,
    windS: 0,
    throwM: 0,
    castYaw: 0,
    /** the wait, what is left of it, the float's nibble now (0 to 1) and the nibbles to come; the fish scared off */
    waitS: 0,
    waitLeft: 0,
    nibble: 0,
    nibbleAt: /** @type {number[]} */ ([]),
    spooks: 0,
    /** the bite's window and what is left of it */
    tugS: tugWindow(angler) * firmActMult('fishing') * band,
    tugLeft: 0,
    tugged: false,
    /** the fight: whether the fish runs, how hard, its bearing off the cast (degrees), where it runs to and its rest */
    fight: strength,
    fighting: false,
    fishDeg: 0,
    fishTo: 0,
    rest: 0,
    darting: false,
    /** the look against the cast's line, the catch zone either side of it, whether the fish is in it */
    look: 0,
    zone: fishZone(rank) * band * firmActMult('fishing'),
    onFish: false,
    reeling: false,
    /** the fish's strength left and the line's strain, 0 to 1; how far out it is; the last reel let go */
    stamina: 1,
    tension: 0,
    lineM: 0,
    releasedAt: -Infinity,
    jerks: 0,
    /** the reel-in of a small or a tired fish: seconds left of it and its whole, and how far out it began (m); the
     *  fight's clock; the hook slipped */
    reelLeft: 0,
    reelOf: 0,
    reelFromM: 0,
    /** how far the rod's buck has run, its own seconds: quicker as the line strains (combat/toolForge.js rodHand) */
    buck: 0,
    haulS: 0,
    slipped: false,
    fill: 0,
    /** the school the cast landed in, or null */
    school: /** @type {0|1|null} */ (null),
    wasHeld: true,
  };
  const land = (clean, why = null) => {
    st.done = true;
    st.clean = clean;
    st.why = why;
  };
  let staminaS = 1,
    runSpeed = 1;
  const [holdMin, holdMax] = Array.isArray(darts?.hold) ? darts.hold : [1.4, 2.6];

  function cast(view) {
    st.throwM = throwM(st.windS);
    st.castYaw = Number(view?.yaw) || 0;
    st.school = schoolAt ? schoolAt(st.throwM) : null;
    st.phase = 'fly';
    st.t = 0;
    st.releasedAt = -Infinity; // the wind's let-go is on the old clock: never a snatch of the reel
  }
  /** The reel-in begins, `seconds` long, from where the fish is now. */
  function reelIn(seconds) {
    st.reelLeft = seconds;
    st.reelOf = seconds;
    st.reelFromM = st.lineM;
  }
  function beginWait(extra = 0) {
    st.phase = 'wait';
    st.waitS = (FISH_ACT.waitMinS + rng() * (FISH_ACT.waitMaxS - FISH_ACT.waitMinS)) * waitMult(hour, storm) + extra;
    st.waitLeft = st.waitS;
    const n = Math.floor(rng() * (FISH_ACT.nibbles + 1));
    st.nibbleAt = Array.from({ length: n }, () => st.waitS * (0.2 + 0.7 * rng())).sort((a, b) => b - a);
  }
  function hook() {
    st.tugged = true;
    st.phase = 'haul';
    st.lineM = st.throwM;
    // a school's fish are the bigger and the bolder
    if (st.school === 0 || st.school === 1) strength = Math.min(1, strength + FISH_ACT.schoolFight);
    st.fight = strength;
    staminaS = FISH_ACT.staminaS + FISH_ACT.staminaFight * strength;
    runSpeed = (8 + 26 * strength) * Math.max(0.3, Number(darts?.speed) || 1);
    if (strength < FISH_ACT.smallFight) {
      reelIn(FISH_ACT.reelS);
      return;
    }
    st.fighting = true;
    st.fishDeg = 0;
    st.fishTo = 0;
    st.rest = holdMin * 0.5;
  }

  return {
    state: st,
    /** How far the act has come, 0 to 1 - the phase's own share. */
    get progress() {
      if (st.phase === 'wind') return st.wind;
      if (st.phase === 'wait') return st.waitS ? 1 - st.waitLeft / st.waitS : 0;
      if (st.phase === 'tug') return st.tugS ? 1 - st.tugLeft / st.tugS : 0;
      if (st.phase === 'haul') return st.fill;
      return 0;
    },
    /**
     * One frame. `held` - the use key held (the reel); `attack` - attack pressed this frame (an edge); `view` - the look,
     * degrees (`yaw` to the right).
     * @param {number} dt seconds
     * @param {{ held?: boolean, attack?: boolean, view?: { yaw: number, pitch: number } | null }} input
     */
    tick(dt, { held = false, attack = false, view = null } = {}) {
      if (st.done || st.cancelled) return st;
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      const pressed = attack || (held && !st.wasHeld);
      if (!held && st.wasHeld) st.releasedAt = st.t;
      st.wasHeld = held;
      st.t += step;
      if (st.phase === 'wind') {
        if (held && st.windS < WIND_HOLD_S) {
          st.windS += step;
          st.wind = Math.max(0, Math.min(1, (st.windS - FISH_ACT.windMinS) / (FISH_ACT.windMaxS - FISH_ACT.windMinS)));
        } else cast(view);
        return st;
      }
      if (st.phase === 'fly') {
        if (st.t >= FLY_S) beginWait();
        return st;
      }
      if (st.phase === 'wait') {
        st.waitLeft -= step;
        if (pressed && !gentle) {
          // a strike at nothing: the fish nearby take fright, the nibble under way ends, and the wait runs spookS longer
          st.spooks++;
          st.nibbleAt = st.nibbleAt.filter((at) => at < st.waitLeft).map((at) => at + FISH_ACT.spookS);
          st.waitLeft += FISH_ACT.spookS;
          st.waitS += FISH_ACT.spookS;
          st.nibble = 0;
          return st;
        }
        // a nibble dips the float from the moment it comes (a time left on the wait) for NIBBLE_S
        while (st.nibbleAt.length && st.waitLeft <= st.nibbleAt[0] - NIBBLE_S) st.nibbleAt.shift();
        const next = st.nibbleAt[0];
        st.nibble =
          next != null && st.waitLeft <= next ? Math.sin(Math.PI * Math.min(1, (next - st.waitLeft) / NIBBLE_S)) : 0;
        if (st.waitLeft <= 0) {
          if (gentle) {
            land(false);
            return st;
          }
          st.phase = 'tug';
          st.tugLeft = st.tugS;
          try {
            onTug?.();
          } catch {
            /* the host's own */
          }
        }
        return st;
      }
      if (st.phase === 'tug') {
        if (pressed) {
          hook();
          return st;
        }
        st.tugLeft -= step;
        if (st.tugLeft <= 0) land(false, 'missed');
        return st;
      }
      // THE HAUL
      st.haulS += step;
      st.buck += step * (st.fighting ? 0.6 + 1.6 * st.tension : 1);
      if (!st.fighting) {
        // the line drawn in from where the fish was, its bearing easing onto the line's as it comes
        st.reeling = true;
        const was = st.reelLeft;
        st.reelLeft -= step;
        const left = Math.max(0, st.reelLeft) / Math.max(1e-6, st.reelOf);
        st.fill = Math.min(1, st.fill + step / FISH_ACT.reelS);
        st.lineM = LINE_NEAR_M + (st.reelFromM - LINE_NEAR_M) * left;
        st.fishDeg *= was > 0 ? Math.max(0, st.reelLeft) / was : 0;
        if (st.reelLeft <= 0) land(true);
        return st;
      }
      // the fish runs: a dart to a new bearing, then a rest, by its kind - slower as it tires
      const tire = 0.35 + 0.65 * st.stamina;
      if (st.darting) {
        const gap = st.fishTo - st.fishDeg;
        const move = runSpeed * tire * step;
        if (Math.abs(gap) <= move) {
          st.fishDeg = st.fishTo;
          st.darting = false;
          st.rest = holdMin + rng() * (holdMax - holdMin);
        } else st.fishDeg += Math.sign(gap) * move;
      } else {
        st.rest -= step;
        st.fishDeg += (rng() * 2 - 1) * 2 * step; // it holds against the line, never quite still
        if (st.rest <= 0) {
          const side = st.fishDeg >= 0 ? -1 : 1; // the next run mostly crosses the water
          const far = FISH_ACT.spreadDeg * (0.4 + 0.6 * rng()) * (0.5 + 0.5 * st.stamina);
          st.fishTo = (rng() < 0.75 ? side : -side) * far;
          st.darting = true;
        }
      }
      st.fishDeg = Math.max(-FISH_ACT.spreadDeg, Math.min(FISH_ACT.spreadDeg, st.fishDeg));
      st.look = wrap((Number(view?.yaw) || 0) - st.castYaw);
      st.onFish = Math.abs(st.look - st.fishDeg) <= st.zone;
      st.reeling = held;
      if (pressed && st.t - st.releasedAt <= JERK_S) {
        st.jerks++;
        st.stamina = Math.min(1, st.stamina + FISH_ACT.jerk);
      }
      if (held && st.onFish) {
        st.stamina = Math.max(0, st.stamina - step / staminaS);
        st.tension += (st.darting ? 0.25 * strength : -FISH_ACT.tensionDown * 0.5) * step;
      } else if (held) {
        st.tension += FISH_ACT.tensionUp * (0.6 + 0.8 * strength) * step;
      } else {
        st.tension -= FISH_ACT.tensionDown * step;
        st.stamina = Math.min(1, st.stamina + FISH_ACT.recover * step);
      }
      st.tension = Math.max(0, Math.min(1, st.tension));
      st.lineM = LINE_NEAR_M + (st.throwM - LINE_NEAR_M) * st.stamina;
      st.fill = 1 - st.stamina;
      if (st.tension >= 1) {
        st.slipped = true;
        land(false, 'slipped');
      } else if (st.stamina <= 0) {
        st.fighting = false;
        reelIn(FISH_ACT.reelS * 0.5);
      } else if (st.haulS >= FISH_ACT.haulS) land(false, 'slow');
      return st;
    },
    /** Esc: the act ends with nothing lost. */
    cancel() {
      if (!st.done) st.cancelled = true;
      return st;
    },
    /** The report a finished act's harvest carries (the service reads it, bounded): a clean catch, the school it was
     *  cast into; the bite's and the slip's words for the toast. Null before the end or after a cancel. */
    report() {
      if (!st.done || st.cancelled) return null;
      return {
        clean: !gentle && st.clean === true,
        tugged: st.tugged,
        slipped: st.slipped,
        why: st.why,
        ...(st.school === 0 || st.school === 1 ? { school: st.school } : {}),
        throwM: Math.round(st.throwM * 10) / 10,
      };
    },
  };
}
