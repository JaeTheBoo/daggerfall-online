// @ts-check
// A held ally and the foes whose brains the server runs (foes.js): a dungeon's layout and a rest's encounters. An
// ally its page asked for, a summon among them, fights them, never a player. Each such foe hunts the ally as it hunts
// a seat: the nearest body of the two kinds, or the one that struck it last. Its brain runs at the ally's feet, and
// at its damage frame the server rolls its blow on the ally's sheet and lands it there. The ally's page is told what
// landed (`maul` with `fo`). The ally's own blow on such a foe is its page's word that it came due (heldBlows.js), so
// neither side of the fight is a page's number.
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { bumpAtkCount } from '../../src/characters/enemy/enemyTargets.js';
import { chooseEnemyWeapon, dropWeaponIfTargetImmune } from '../../src/combat/formulas.js';
import { foeMeleeReaches } from '../../src/scenes/hostCombat.js';
import { blowScaled, withBlowRoom } from '../../src/ai/foeBlows.js';
import { noteLocalPlayer, withTacticsScope } from '../../src/ai/tactics.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';
import { heldAlly, HELD_SHAFT_M } from './heldBlows.js';
import { mindOnAlly } from './seatSenses.js';

/** A foe hunts the ally that struck it last for this long, whoever stands nearer, as it hunts a seat that struck it. */
export const ALLY_STRUCK_MS = 5000;
/** A foe turns between an ally and a seat only when the other stands this much nearer, as between two seats. */
export const ALLY_SWITCH_M = 3;
/** The height of a body's chest over its feet, where a shaft's sight runs. */
const CHEST_M = 1;

const far = (/** @type {ArrayLike<number>} */ a, /** @type {ArrayLike<number>} */ b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);

/**
 * The room's held allies a foe of the server's own may hunt this step: each living one its page leads.
 * @param {any} room the room's foes @returns {any[]}
 */
export function heldAllies(room) {
  const out = [];
  for (const a of room.rest.values()) if (a.led && !a.dead && heldAlly(a)) out.push(a);
  return out;
}

/**
 * The ally foe `f` hunts, or null where it hunts a seat. The ally that struck it last, while that is fresh and no
 * seat struck it since; else none while a seat that struck it is fresh. Else the nearest body of all: an ally it
 * hunted holds unless a seat stands much nearer, and an ally takes it from a seat only when much nearer.
 * @param {any} f @param {{ seat: any, feet: ArrayLike<number> }[]} bodies the seats' @param {any[]} allies @param {number} nowMs
 */
export function allyHunted(f, bodies, allies, nowMs) {
  // a chained beast of the arena's undercroft hunts nobody
  if (f.chained) return null;
  if (!allies.length || f.ai.isHostile === false) return null;
  const a = f.allyBy;
  if (a && allies.includes(a) && nowMs - f.allyByMs < ALLY_STRUCK_MS && !(f.byMs > f.allyByMs)) return a;
  if (f.by && nowMs - f.byMs < ALLY_STRUCK_MS && bodies.some((b) => b.seat === f.by)) return null;
  let seatD = Infinity;
  for (const b of bodies) seatD = Math.min(seatD, far(b.feet, f.ai.feet));
  if (f.huntAlly && allies.includes(f.huntAlly)) return seatD + ALLY_SWITCH_M < far(f.huntAlly.ai.feet, f.ai.feet) ? null : f.huntAlly;
  let best = null;
  let bestD = Infinity;
  for (const ally of allies) {
    const d = far(ally.ai.feet, f.ai.feet);
    if (d < bestD) [best, bestD] = [ally, d];
  }
  return best && bestD + (f.target != null ? ALLY_SWITCH_M : 0) < seatD ? best : null;
}

/**
 * One step of foe `f` of the server's own, where it hunts a held ally: its brain at the ally's feet, its attack's
 * clock, its sprite, and its blow or shaft at the ally at the frame its sprite deals it. It casts at no ally. Answers
 * whether it hunted one, so the room's step runs nothing more of it.
 * @param {any} room @param {any} f @param {{ seat: any, feet: ArrayLike<number> }[]} bodies @param {any[]} allies @param {number} dt @param {number} nowMs
 */
export function huntsAlly(room, f, bodies, allies, dt, nowMs) {
  const a = allyHunted(f, bodies, allies, nowMs);
  f.huntAlly = a;
  if (!a) return false;
  f.target = null;
  if (f.scope !== a) room._unscope(f);
  f.scope = a;
  const feet = [a.ai.feet[0], a.ai.feet[1], a.ai.feet[2]];
  const held = f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity);
  // a wind-up aims where the ally stands, as at a seat it aims where the seat stands
  noteLocalPlayer(feet, [Math.sin(a.ai.yaw ?? 0), 0, Math.cos(a.ai.yaw ?? 0)]);
  f.ai.seatHeight = a.ai.height;
  mindOnAlly(f, a);
  withBlowRoom(room, () =>
    withTacticsScope(a, () => {
      f.ai.update(dt, feet, null, held);
      if (!held) f.attack.update(dt, f.ai, feet);
    }),
  );
  if (held) return true;
  const swung = f.attack.swingSeq !== f.swings;
  if (swung) {
    f.swings = f.attack.swingSeq;
    f.a = bumpAtkCount(f.a, f.attack.firedRanged);
  }
  const ranged = !!f.attack.firedRanged;
  f.mobile.update(dt, { moving: f.ai.moving, striking: swung && !ranged, rangedStriking: swung && ranged, hurting: !!(f.ai.hurtKnock || f.ai.staggered), hold: f.ai._blowHold ?? false }, f.ai.yaw, f.ai.feet, feet);
  if (f.mobile.doMeleeDamage) {
    f.mobile.doMeleeDamage = false;
    allyBlow(room, f, a, nowMs, false);
  } else if (f.mobile.shootArrow) {
    f.mobile.shootArrow = false;
    allyBlow(room, f, a, nowMs, true);
  }
  return true;
}

/**
 * Foe `f`'s blow at held ally `a`, or its shaft at it: the melee reach rule the server's foe meets a seat by, or a
 * shaft's flight with nothing between. The roll is the room's one roll of a foe's blow, weighed as its page weighs
 * one foe's blow at another. It lands as nobody's blow, and the ally's asker is told by `maul`. Answers that frame.
 * @param {any} room @param {any} f @param {any} a @param {number} nowMs @param {boolean} shaft
 */
export function allyBlow(room, f, a, nowMs, shaft) {
  if (f.dead || a.dead) return null;
  const maul = { t: 'maul', fo: f.i, ...(f.enc ? { xs: 1 } : {}), at: a.i, d: 0 };
  const chest = (/** @type {ArrayLike<number>} */ p) => [p[0], p[1] + CHEST_M, p[2]];
  const reaches = shaft ? far(f.ai.feet, a.ai.feet) <= HELD_SHAFT_M && room.sees(chest(f.ai.feet), chest(a.ai.feet)) : foeMeleeReaches(f.ai, a.ai.feet);
  if (!reaches) maul.far = 1;
  else {
    const weapon = shaft ? f.entity.weapon : chooseEnemyWeapon(dropWeaponIfTargetImmune(f.entity.weapon, a.entity), ENEMY_BASICS[f.t]);
    let dose = null;
    const rolled = room.blowRoll(f, a.entity, weapon, { onInflictPoison: (/** @type {any} */ _f, /** @type {any} */ _t, /** @type {any} */ poison) => (dose = poison) });
    maul.d = room._land(a, null, blowScaled(f.ai, Math.max(0, rolled)), nowMs, { kind: shaft ? 'arrow' : 'melee', weapon });
    if (dose != null) room._dose(a, null, dose);
  }
  a.askSeat?.send?.(maul);
  return maul;
}
