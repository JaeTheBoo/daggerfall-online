// Led foes: a foe stood in a room the server has no walls for (a cell of open country, a town's streets). The server
// builds it and holds its sheet, its health, every blow on it, every blow it lands and its body's loot. Its page moves
// it and says when its blow comes due, since only a page has the ground it walks on. So a page cannot say what a foe
// is worth, how hard it was hit or how hard it hits, but it can still keep its own foe away from itself.
import { take } from './bucket.js';
import { bumpAtkCount } from '../../src/characters/enemy/enemyTargets.js';
import { HIT_HZ_MAX } from '../../src/net/wire.js';
import { entityIsParalyzed } from '../../src/systems/effects.js';

/** How far from its asker's body a led foe may be stood, in metres: a camp at the edge of sight. */
export const LED_STAND_M = 250;
/** The fastest a led foe's body is believed to move, in metres a second, and the slack a report's lag is given. */
export const LED_PACE_MPS = 40;
export const LED_SLACK_M = 3;
/** How near a led foe's feet must be to a seat's for its blow to reach, level and upward, in metres. */
export const LED_REACH_M = 4;
export const LED_UP_M = 3;
/** The least time between one led foe's blows at one seat, in seconds. */
export const LED_SWING_S = 0.5;
/** The most led foes one report names. */
export const LED_REPORT_MAX = 16;

/** Why a led foe is not stood where it is asked, or null: it stands near the body that asks for it. */
export function ledStandRefusal(body, ask) {
  return Math.hypot(ask.p[0] - body[0], ask.p[1] - body[1], ask.p[2] - body[2]) > LED_STAND_M ? 'too far from the asker' : null;
}

/**
 * A seat's report of where the led foes it asked for stand (gsWire.js readGsLed). Only its own are moved, and none
 * faster than a foe goes: a report past that moves the body as far as the pace allows. Answers how many it moved.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number, p: number[], y: number|null }[]} list @param {number} nowMs
 */
export function ledMoved(room, seat, list, nowMs) {
  const who = seat.account ?? seat;
  let moved = 0;
  for (const r of list) {
    const f = room.rest.get(r.i);
    if (!f?.led || f.dead || f.asker !== who) continue;
    const feet = f.ai.feet;
    const d = [r.p[0] - feet[0], r.p[1] - feet[1], r.p[2] - feet[2]];
    const far = Math.hypot(d[0], d[1], d[2]);
    const most = (LED_PACE_MPS * Math.max(0, nowMs - (f.ledAt ?? nowMs))) / 1000 + LED_SLACK_M;
    const k = far > most ? most / far : 1;
    if (k < 1) f.ledFar = (f.ledFar ?? 0) + 1;
    feet[0] += d[0] * k;
    feet[1] += d[1] * k;
    feet[2] += d[2] * k;
    if (r.y != null) f.ai.yaw = r.y;
    f.ai.moving = far > 0.05;
    f.ledAt = nowMs;
    moved++;
  }
  return moved;
}

/**
 * A blow on a led foe that is no melee blow: a shaft or a spell its page resolved. The server flies none of these
 * at a led foe from a page's own pool yet, so the page's number is taken as told, to the wire's bound and the
 * seat's blow rate, and counted on the seat for its leave line. Answers the damage that landed, or null.
 * @param {any} room the room's foes @param {any} f @param {any} seat @param {any} s the seat's tally @param {{ kind: string, dmg: number }} hit @param {number} nowMs
 */
export function ledDeclared(room, f, seat, s, hit, nowMs) {
  if (!take(s.bank, nowMs, HIT_HZ_MAX, HIT_HZ_MAX)) return room._refuse(s);
  s.declared = (s.declared ?? 0) + hit.dmg;
  s.landed++;
  return room._land(f, seat, Math.max(0, hit.dmg), nowMs, { kind: hit.kind, weapon: null });
}

/** Whether a led foe's blow reaches a body at `feet`: the bodies the server believes, a foe's reach apart. */
export function ledReaches(f, feet) {
  const at = f.ai.feet;
  return Math.hypot(feet[0] - at[0], feet[2] - at[2]) <= LED_REACH_M && Math.abs(feet[1] - at[1]) <= LED_UP_M;
}

/**
 * A seat's word that a led foe's blow at it came due (gsWire.js readGsSwing): the page that draws the foe sees its
 * swing, and the server rolls it on its own sheets (foes.js blow). No quicker than LED_SWING_S a foe and seat.
 * A foe that stood calm and swings has turned, as its page leads it: it is hostile from then on. A foe the server
 * holds paralysed swings at nobody.
 * Answers the `harm` frame the seat was sent, or null for a swing refused.
 * @param {any} room the room's foes @param {any} seat @param {{ i: number }} swing @param {number} nowMs
 */
export function ledSwing(room, seat, swing, nowMs) {
  const f = room.rest.get(swing.i);
  if (!f?.led || f.dead) return null;
  if (f.entity.activeEffects?.length > 0 && entityIsParalyzed(f.entity)) return null;
  let bank = (f.ledBanks ??= new WeakMap()).get(seat);
  if (!bank) f.ledBanks.set(seat, (bank = { n: 1, at: nowMs }));
  if (!take(bank, nowMs, 1 / LED_SWING_S, 1)) return null;
  f.ai.isHostile = true;
  f.target = seat;
  f.a = bumpAtkCount(f.a, false);
  return room.blow(f, seat, nowMs);
}
