// @ts-check
// The relay's watch on how fast a realm character moves (src/net/realm/stepLaw.js). Each pose a place room or a world
// cell takes is judged against the last from that socket, under the character's own ceilings. A step past its
// allowance is held STEP_GRACE_MS and judged again under the ceilings in force then, so a buff reaches the pace
// first. What is still over and the jumps are counted and told to the character's home, at most each STEP_TELL_MS.
// The relay setting `moves`: `log` counts; `on` puts a body still over back where it last stood within its pace,
// its poses unheard until it stands there. Each ask of the pace says where the pose stands (leapLaw.js). A journey's
// pace counts for no more than the room allows, and a body another carries is that one's (paceLaw.js).
import { askHome, charHomesOn } from './characterHome.js';
import { inCover } from './cellNodes.js';
import { seatRoomOk } from './homeSeats.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { relayCfgValue } from '../../src/net/relayCfg.js';
import {
  stepJudged, stepOver, stepCeilings, stepApart, paceOk, STEP_MPS, STEP_PACE_MS, STEP_GRACE_MS, STEP_REASK_MS, STEP_JUMP_M,
  STEP_TOLD_MOST, STEP_TOLD_MS, STEP_PIN_M, STEP_REPIN_MS, STEP_SAY_MS,
} from '../../src/net/realm/stepLaw.js';
import { paceCapOf, carriedBy, CARRY_FRESH_MS } from '../../src/net/realm/paceLaw.js';
import { LEAP_LOCAL_M } from '../../src/net/realm/leapLaw.js';
import { cellRoomOfWire, isCellRoom, mapPixelOfWire, nativePoseRoom } from '../../src/net/wire.js';

/** The fewest milliseconds between two tells of one socket's counts, and the most steps a socket holds to judge again. */
export const STEP_TELL_MS = 10_000;
export const STEP_HELD_MAX = 64;

/** @typedef {{ x: number, y: number, z: number }} Place */
/**
 * @typedef {{ state: any, f: number, j: number, d: number, b: number, o: number, v: number, at: number, top: { foot: number, ride: number, wing: number, up?: number }, asked: number, held: { at: number, step: import('../../src/net/realm/stepLaw.js').Step, mps: number }[], good: Place | null, pin: Place | null, pinSaid: number, tolds: number[], ci: string, cap: number, pace: number, mps: number, rode: number, ridePace: number }} Watched
 *   a socket's counts since its last tell (`f` too fast, `j` jumps nobody declared, `d` declared, `b` put back, `o`
 *   metres over, `v` top speed), its ceilings, the steps held, where it last stood within its pace, its pin, its
 *   declared jumps' times, its character, the room's pace cap, its last step's pace and speed, its last carriage
 * @type {WeakMap<object, Watched>}
 */
const watched = new WeakMap();

/**
 * The body in `room` that carries the one whose socket is `ws` (paceLaw.js carriedBy), or null: another character's,
 * near the pose, moving as fast, within its own pace and carried by nobody. A step past its allowance that such a
 * body explains is the carrier's to answer for. @param {any} room @param {any} ws @param {Watched} w
 * @param {any} pose @param {number} now @param {boolean} native @param {number} mps the step's speed
 */
function carrierOf(room, ws, w, pose, now, native, mps) {
  const socks = room?.state?.getWebSockets?.();
  if (!Array.isArray(socks)) return null;
  for (const s of socks) {
    const o = s === ws ? null : watched.get(s);
    if (!o?.state || o.ci === w.ci) continue;
    const apart = stepApart(pose, o.state, native);
    if (carriedBy({ apart, mps, carrierMps: o.mps, age: now - o.state.at, held: o.held.length, pinned: !!o.pin, rode: now - o.rode })) return o;
  }
  return null;
}

/** The word that puts a body back at `at`. @param {any} room @param {any} ws @param {Place} at */
const putBack = (room, ws, at) => room._send?.(ws, JSON.stringify({ t: 'back', p: at }));

/**
 * A pose a room took, judged and counted. Answers whether the room is to hear it: false for a pose of a body that is
 * pinned and does not stand where it was put back. A halo's socket is not watched: the cell whose cover holds the
 * pose is. @param {any} room the relay's Room @param {any} ws @param {any} a the socket's attachment @param {any} pose @param {number} now
 */
export function watchStep(room, ws, a, pose, now) {
  const env = room?.env;
  const mode = relayCfgValue(room?._relayCfg, env, 'moves');
  if (mode !== 'log' && mode !== 'on') return true;
  if (!seatRoomOk(a?.key) || typeof a.ci !== 'string' || !REALM_CHARACTER_RE.test(a.ci)) return true;
  if (!charHomesOn(env) || !env.CHARACTERS) return true;
  if (isCellRoom(a.key) && !inCover(a, cellRoomOfWire(pose.x, pose.z))) return true;
  const native = nativePoseRoom(a.key);
  let w = watched.get(ws);
  if (!w) watched.set(ws, (w = { state: null, f: 0, j: 0, d: 0, b: 0, o: 0, v: 0, at: -Infinity, top: STEP_MPS, asked: -Infinity, held: [], good: null, pin: null, pinSaid: -Infinity, tolds: [], ci: a.ci, cap: paceCapOf(a.key), pace: 1, mps: 0, rode: -Infinity, ridePace: 1 }));
  const heard = w;
  // a body put back: its poses are heard again once one stands where it was put, and the word is said again meanwhile
  if (w.pin) {
    if (stepApart(pose, w.pin, native) > STEP_PIN_M) {
      if (now - w.pinSaid >= STEP_REPIN_MS) {
        w.pinSaid = now;
        putBack(room, ws, w.pin);
      }
      return false;
    }
    Object.assign(w, { pin: null, state: null, held: [] });
  }
  const cell = isCellRoom(a.key);
  /**
   * The character's own ceilings asked of its home: the game's top speeds stand until it answers. The ask says where
   * the pose stands, which the home judges as a landing: `k` its kind, `far` the metres a declared jump ran. A cell
   * reads the map pixel off the pose; a place room is its own. The pace said is the one the room counts: the
   * body's own, or its carrier's for a while after it was carried. @param {string} [k] @param {number} [far]
   */
  const ask = (k = 'seen', far = undefined) => {
    heard.asked = now;
    const tv = Math.max(heard.pace, now - heard.rode < STEP_SAY_MS ? heard.ridePace : 1);
    const land = {
      room: a.key,
      k,
      ...(cell ? { at: mapPixelOfWire(pose.x, pose.z) } : {}),
      ...(far !== undefined ? { far } : {}),
      ...(tv > 1 ? { tv } : {}),
      ...(pose.dd === 1 ? { dd: 1 } : {}),
    };
    void askHome(env, a.ci, { t: 'pace', ...land }).then((p) => {
      if (p?.ok === true && paceOk(p)) heard.top = stepCeilings(p);
    });
  };
  const last = w.state;
  // a page may declare so many jumps a minute: one past that is judged as any other step
  w.tolds = w.tolds.filter((t) => now - t < STEP_TOLD_MS);
  const r = stepJudged(w.state, pose, now, native, w.top, w.tolds.length < STEP_TOLD_MOST, w.cap);
  w.state = r.state;
  // the pace this pose runs at, no more than its room allows, and how fast its step ran: what a body it carries is held to
  w.pace = Number.isInteger(pose.tv) ? Math.min(pose.tv, w.cap) : 1;
  w.mps = last && now > last.at ? stepApart(pose, last, native) / (Math.max(now - last.at, 50) / 1000) : 0;
  // a socket's first pose, a declared jump too long for a ladder or a door, and a death are told as they come;
  // a body that moves says where it stands each STEP_PACE_MS
  const far = r.v === 'told' && cell && last ? Math.round(stepApart(pose, last, native)) : 0;
  if (r.v === 'first') ask('first');
  else if (far > LEAP_LOCAL_M) ask('told', far);
  else if (pose.dd === 1 || (now - w.asked >= STEP_PACE_MS && (!last || pose.x !== last.x || pose.z !== last.z))) ask();
  if (r.v === 'told') {
    w.d += 1;
    w.tolds.push(now);
  } else if (r.step) {
    // past its allowance, and moving with a body that is within its own: carried by it, as a wagon's rider is
    const by = carrierOf(room, ws, w, pose, now, native, r.mps ?? 0);
    if (by) Object.assign(w, { rode: now, ridePace: by.pace });
    // else held, and the pace asked again, since what made the body faster may not have reached it
    else if (w.held.length < STEP_HELD_MAX) w.held.push({ at: now, step: r.step, mps: r.mps ?? 0 });
    if (!by && now - w.asked >= STEP_REASK_MS) ask();
  }
  // the last place it stood with no step held against it: where it is put back to
  if (!w.held.length) w.good = { x: pose.x, y: pose.y, z: pose.z };
  // a step held its while is judged again under the ceilings in force now, and counted where it is still over
  let over = false;
  while (w.held.length && now - w.held[0].at >= STEP_GRACE_MS) {
    const h = /** @type {(typeof w.held)[0]} */ (w.held.shift());
    const still = stepOver(h.step, w.top, w.cap).over;
    // a step of a body that was carried about then is its carrier's: the two say their poses at different moments
    if (still <= 0 || now - w.rode <= STEP_GRACE_MS + CARRY_FRESH_MS) continue;
    over = true;
    w[still > STEP_JUMP_M ? 'j' : 'f'] += 1;
    w.o += still;
    w.v = Math.max(w.v, h.mps);
  }
  // where the rule is held, its stats do not explain how fast it moved: it is put back, and this pose is not heard
  const back = over && mode === 'on' && w.good ? w.good : null;
  if (back) {
    Object.assign(w, { pin: back, pinSaid: now, held: [], b: w.b + 1 });
    putBack(room, ws, back);
  }
  if ((w.f || w.j || w.d || w.b) && now - w.at >= STEP_TELL_MS) {
    // with the ceilings in force, so the log says what the character was held to
    const said = { t: 'steps', room: a.key, f: w.f, j: w.j, d: w.d, b: w.b, o: Math.round(w.o), v: Math.round(w.v), lf: Math.round(w.top.foot), lr: Math.round(w.top.ride) };
    Object.assign(w, { f: 0, j: 0, d: 0, b: 0, o: 0, v: 0, at: now });
    void askHome(env, a.ci, said).catch(() => null);
  }
  return !back;
}

/** For the tests: what a socket's steps came to and have not been told. @param {object} ws */
export const _stepsWaiting = (ws) => watched.get(ws) ?? null;
