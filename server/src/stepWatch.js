// @ts-check
// The relay's watch on how fast a realm character moves (src/net/realm/stepLaw.js). Each pose a place room or a world
// cell takes is judged against the last from that socket. A step past its allowance, a jump nobody declared and a jump
// the page declared are counted, and the counts are told to the character's home at most once each STEP_TELL_MS.
// Nothing is refused or pulled back. It runs where the relay setting `moves` is `log`, and costs nothing elsewhere.
import { askHome, charHomesOn } from './characterHome.js';
import { inCover } from './cellNodes.js';
import { seatRoomOk } from './homeSeats.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { relayCfgValue } from '../../src/net/relayCfg.js';
import { stepJudged, stepCeilings, paceOk, STEP_MPS, STEP_PACE_MS } from '../../src/net/realm/stepLaw.js';
import { cellRoomOfWire, isCellRoom, nativePoseRoom } from '../../src/net/wire.js';

/** The fewest milliseconds between two tells of one socket's counts. */
export const STEP_TELL_MS = 10_000;

/**
 * What each socket's steps came to since its last tell: the law's state, the steps too fast (`f`), the jumps nobody
 * declared (`j`), the jumps declared (`d`), the metres past the allowance (`o`), the top speed (`v`) and the tell's
 * time; and the ceilings its character is held to (`top`) with the time they were last asked for.
 * @type {WeakMap<object, { state: any, f: number, j: number, d: number, o: number, v: number, at: number, top: { foot: number, ride: number, wing: number, up?: number }, asked: number }>}
 */
const watched = new WeakMap();

/**
 * A pose a room took, judged and counted. A halo's socket is not watched: the cell whose cover holds the pose is.
 * @param {any} room the relay's Room @param {any} ws @param {any} a the socket's attachment @param {any} pose @param {number} now
 */
export function watchStep(room, ws, a, pose, now) {
  const env = room?.env;
  if (relayCfgValue(room?._relayCfg, env, 'moves') !== 'log') return;
  if (!seatRoomOk(a?.key) || typeof a.ci !== 'string' || !REALM_CHARACTER_RE.test(a.ci)) return;
  if (!charHomesOn(env) || !env.CHARACTERS) return;
  if (isCellRoom(a.key) && !inCover(a, cellRoomOfWire(pose.x, pose.z))) return;
  let w = watched.get(ws);
  if (!w) watched.set(ws, (w = { state: null, f: 0, j: 0, d: 0, o: 0, v: 0, at: -Infinity, top: STEP_MPS, asked: -Infinity }));
  // the character's own ceilings, asked of its home when it moves and the last ask is old: the game's top speeds till then
  if (now - w.asked >= STEP_PACE_MS && (!w.state || pose.x !== w.state.x || pose.z !== w.state.z)) {
    const heard = w;
    heard.asked = now;
    void askHome(env, a.ci, { t: 'pace' }).then((p) => {
      if (p?.ok === true && paceOk(p)) heard.top = stepCeilings(p);
    });
  }
  const r = stepJudged(w.state, pose, now, nativePoseRoom(a.key), w.top);
  w.state = r.state;
  if (r.v === 'told') w.d += 1;
  else if (r.v === 'fast' || r.v === 'jump') {
    w[r.v === 'fast' ? 'f' : 'j'] += 1;
    w.o += r.over ?? 0;
    w.v = Math.max(w.v, r.mps ?? 0);
  }
  if (!(w.f || w.j || w.d) || now - w.at < STEP_TELL_MS) return;
  // with the ceilings in force, so the log says what the character was held to
  const said = { t: 'steps', room: a.key, f: w.f, j: w.j, d: w.d, o: Math.round(w.o), v: Math.round(w.v), lf: Math.round(w.top.foot), lr: Math.round(w.top.ride) };
  Object.assign(w, { f: 0, j: 0, d: 0, o: 0, v: 0, at: now });
  void askHome(env, a.ci, said).catch(() => null);
}

/** For the tests: what a socket's steps came to and have not been told. @param {object} ws */
export const _stepsWaiting = (ws) => watched.get(ws) ?? null;
