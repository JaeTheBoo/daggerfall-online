// @ts-check
// The relay's watch on how fast a realm character moves (src/net/realm/stepLaw.js). Each pose a place room or a world
// cell takes is judged against the last from that socket, under the character's own ceilings. A step past its
// allowance is held for STEP_GRACE_MS and judged again under the ceilings in force then, so a buff or a piece put on
// reaches the pace first. What is still over, a jump nobody declared and a jump the page declared are counted, and
// the counts are told to the character's home at most once each STEP_TELL_MS. The relay setting `moves` says what
// else is done: `log`, nothing; `on`, a body still over is put back where it last stood within its pace, and its
// poses are heard no more until it stands there. Each ask of the pace says where the pose stands (leapLaw.js).
import { askHome, charHomesOn } from './characterHome.js';
import { inCover } from './cellNodes.js';
import { seatRoomOk } from './homeSeats.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { relayCfgValue } from '../../src/net/relayCfg.js';
import {
  stepJudged, stepOver, stepCeilings, stepApart, paceOk, STEP_MPS, STEP_PACE_MS, STEP_GRACE_MS, STEP_REASK_MS, STEP_JUMP_M,
  STEP_TOLD_MOST, STEP_TOLD_MS, STEP_PIN_M, STEP_REPIN_MS,
} from '../../src/net/realm/stepLaw.js';
import { LEAP_LOCAL_M } from '../../src/net/realm/leapLaw.js';
import { cellRoomOfWire, isCellRoom, mapPixelOfWire, nativePoseRoom } from '../../src/net/wire.js';

/** The fewest milliseconds between two tells of one socket's counts, and the most steps a socket holds to judge again. */
export const STEP_TELL_MS = 10_000;
export const STEP_HELD_MAX = 64;

/** @typedef {{ x: number, y: number, z: number }} Place */
/**
 * @typedef {{ state: any, f: number, j: number, d: number, b: number, o: number, v: number, at: number, top: { foot: number, ride: number, wing: number, up?: number }, asked: number, held: { at: number, step: import('../../src/net/realm/stepLaw.js').Step, mps: number }[], good: Place | null, pin: Place | null, pinSaid: number, tolds: number[] }} Watched
 *   what a socket's steps came to since its last tell (`f` too fast, `j` jumps nobody declared, `d` jumps declared,
 *   `b` put back, `o` metres over, `v` the top speed), its ceilings, the steps held, the last place it stood within
 *   its pace (`good`), the place it is pinned to, and when it declared its last jumps
 * @type {WeakMap<object, Watched>}
 */
const watched = new WeakMap();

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
  if (!w) watched.set(ws, (w = { state: null, f: 0, j: 0, d: 0, b: 0, o: 0, v: 0, at: -Infinity, top: STEP_MPS, asked: -Infinity, held: [], good: null, pin: null, pinSaid: -Infinity, tolds: [] }));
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
   * reads the map pixel off the pose; a place room is its own. @param {string} [k] @param {number} [far]
   */
  const ask = (k = 'seen', far = undefined) => {
    heard.asked = now;
    const land = {
      room: a.key,
      k,
      ...(cell ? { at: mapPixelOfWire(pose.x, pose.z) } : {}),
      ...(far !== undefined ? { far } : {}),
      ...(Number.isInteger(pose.tv) ? { tv: pose.tv } : {}),
      ...(pose.dd === 1 ? { dd: 1 } : {}),
    };
    void askHome(env, a.ci, { t: 'pace', ...land }).then((p) => {
      if (p?.ok === true && paceOk(p)) heard.top = stepCeilings(p);
    });
  };
  const last = w.state;
  // a page may declare so many jumps a minute: one past that is judged as any other step
  w.tolds = w.tolds.filter((t) => now - t < STEP_TOLD_MS);
  const r = stepJudged(w.state, pose, now, native, w.top, w.tolds.length < STEP_TOLD_MOST);
  w.state = r.state;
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
    // past its allowance: held, and the pace asked again, since what made the body faster may not have reached it
    if (w.held.length < STEP_HELD_MAX) w.held.push({ at: now, step: r.step, mps: r.mps ?? 0 });
    if (now - w.asked >= STEP_REASK_MS) ask();
  }
  // the last place it stood with no step held against it: where it is put back to
  if (!w.held.length) w.good = { x: pose.x, y: pose.y, z: pose.z };
  // a step held its while is judged again under the ceilings in force now, and counted where it is still over
  let over = false;
  while (w.held.length && now - w.held[0].at >= STEP_GRACE_MS) {
    const h = /** @type {(typeof w.held)[0]} */ (w.held.shift());
    const still = stepOver(h.step, w.top).over;
    if (still <= 0) continue;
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
