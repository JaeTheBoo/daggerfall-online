// Whether the game client takes a relay frame: the real OnlineSession reads it (`_receive`, so `_poses`, `_batch` and
// `_frame` too) in a few rooms and states, and anything the frame changed or handed on counts as taken.
//
// Taken = in some setup the frame reached one of the session's ears (an `on*` handler, the peers' book, the host, the
// live event, a room move), set one of the session's own fields, or wrote one of its maps. Dropped = in every setup
// it did none of that. The rate gates' buckets, the "said once" flags and the counters are not a take.
import * as W from '../../src/net/wire.js';
import { OnlineSession } from '../../src/net/online.js';
import { ARENA_HALL } from '../../src/net/arena/arenaLaw.js';
import { KT_OWNER_HEX } from '../../src/net/ketch/ketchLaw.js';
import { fakeSocketClass } from '../../test/fakeSocket.mjs';
import { onYardWords } from '../../src/net/yardPush.js';
import { setRestartHeard } from '../../src/net/restartSoon.js';
import { attachMaulHearer } from '../../src/net/maulProof.js';
import { readFileSync } from 'node:fs';

export const ME = 'peer-a0001';
const PEER = 'peer-b0001';
const POSE = { x: 1, y: 0, z: 2, yaw: 0, pitch: 0 };
const LOOK = { race: 'Breton', gender: 'male', faceIndex: 0, items: [] };

/** Every kind of room the client reads frames in. */
export const ROOMS = [
  W.SOCIAL_ROOM, W.chatRegionRoom(0), 'chat:region.7.1', 'world:12,34', 'dungeon:m123', 'interior:m1.1', 'gate:5', 'siege:5:3', 'royal:5:3',
  'eg:0123456789abcdef', 'sd:5.0123456789abcdef', ARENA_HALL, 'kt:0123abcd.' + 'a'.repeat(KT_OWNER_HEX), 'caravan:' + 'a'.repeat(24),
];

/** Not a take: the rate gates' buckets, the once-said flags, the counters, the line's liveness. */
const NOISE = /^(stats|threw|_threwKinds|_in[A-Z]\w*|\w*Said|_heard\w*|_lastHeard\w*|_seen\w*|_frames\w*)$/;
/** The session's own doors a take goes through. */
const DOORS = new Set(['_setHost', '_member', '_unmember', '_arrive', '_fell', '_setEvent', 'join', 'leave', '_confirm']);

/** A fresh session in `room`, welcomed, with `peer` known and `host` the room's host; every relay feature on. */
async function session(room, peer, host) {
  const { FakeWS, sockets } = fakeSocketClass();
  let t = 1_795_132_022_159;
  const warn = console.warn, log = console.log;
  console.warn = console.log = () => {};
  const s = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: ME, secret: 'secret-of-a', WebSocketImpl: FakeWS, now: () => t, acct: 'acct-a0001', asecret: 'asecret-of-a', wire2: true });
  s.join(room, POSE);
  sockets[0].open();
  await new Promise((r) => setTimeout(r, 1));
  sockets[0].receive({ t: 'welcome', id: ME, peers: [{ id: peer, name: 'Bran', look: LOOK, pose: POSE, sub: 'acct-b0001', gt: 'OLD', lv: 1 }], host, world: null, now: t, v: W.RELAY_VERSION });
  for (const k of Object.keys(s)) if (/Ok$/.test(k) && s[k] === false) s[k] = true;
  t += 60_000;
  console.warn = warn; console.log = log;
  return s;
}

/** Every handler the session calls (`this.onX`): the game's ears. */
const EARS = [...new Set(readFileSync(new URL('../../src/net/online.js', import.meta.url), 'utf8').match(/this\.on[A-Z]\w*/g))].map((x) => x.slice(5));

/** A shallow picture of a value: what a frame could have changed in it. */
function shot(v) {
  if (v instanceof Map) return ['map', v, [...v].map(([k, x]) => [k, x, x && typeof x === 'object' && !Array.isArray(x) ? { ...x } : x])];
  if (v instanceof Set) return ['set', v, [...v]];
  if (Array.isArray(v)) return ['arr', v, [...v]];
  if (v && typeof v === 'object' && Object.getPrototypeOf(v) === Object.prototype) return ['obj', v, { ...v }];
  return ['val', v, v];
}
const sameFlat = (a, b) => {
  if (a === b || Object.is(a, b)) return true;
  if (!a || !b || typeof a !== 'object' || typeof b !== 'object' || Array.isArray(a) !== Array.isArray(b)) return false;
  const ka = Object.keys(a), kb = Object.keys(b);
  return ka.length === kb.length && ka.every((k) => Object.is(a[k], b[k]));
};
function same(a, b) {
  if (a[0] !== b[0] || !Object.is(a[1], b[1])) return false;   // the same kind, the very same value (a new Map is a take)
  const [x, y] = [a[2], b[2]];
  if (a[0] === 'val') return true;
  if (a[0] === 'obj') return sameFlat(x, y);
  if (x.length !== y.length) return false;
  if (a[0] === 'map') return x.every((e, i) => Object.is(e[0], y[i][0]) && Object.is(e[1], y[i][1]) && sameFlat(e[2], y[i][2]));
  return x.every((v, i) => Object.is(v, y[i]));
}

/** Did reading `text` in session `s` take it? */
function heard(s, text, room) {
  let took = null;
  const hit = (why) => { took ??= why; };
  for (const k of EARS) { const f = s[k]; s[k] = (...a) => { hit(k); return typeof f === 'function' ? f.apply(s, a) : undefined; }; }
  for (const k of DOORS) { const f = s[k]; if (typeof f === 'function') s[k] = (...a) => { hit(k); return f.apply(s, a); }; }
  const keys = Object.keys(s).filter((k) => !NOISE.test(k) && !EARS.includes(k) && !DOORS.has(k));
  for (const k of keys) {
    const v = s[k];
    if (v instanceof WeakMap || v instanceof WeakSet) for (const op of ['set', 'add', 'delete']) if (typeof v[op] === 'function') { const f = v[op]; v[op] = (...a) => { hit(`${k}.${op}`); return f.apply(v, a); }; }
  }
  const before = new Map(keys.map((k) => [k, shot(s[k])]));
  const ear = (w) => hit(`yard words ${w.length}`);
  const off = onYardWords(ear);
  setRestartHeard(() => hit('restart heard'));
  const offMaul = attachMaulHearer(() => hit('maul heard'));
  const warn = console.warn, error = console.error, log = console.log;
  console.warn = console.error = console.log = () => {};
  try {
    OnlineSession.prototype._receive.call(s, text, room);
  } catch (e) {
    return { took: false, threw: String(e?.message ?? e) };
  } finally {
    console.warn = warn; console.error = error; console.log = log;
    off(); offMaul(); setRestartHeard(null);
  }
  for (const k of Object.keys(s)) if (!NOISE.test(k) && !EARS.includes(k) && !DOORS.has(k) && (!before.has(k) || !same(before.get(k), shot(s[k])))) hit(`set ${k}`);
  return { took: took != null, why: took };
}

/** Whether the client takes `text` in any setup, and the first door it went through. */
export async function judge(text) {
  let m = null;
  try { m = JSON.parse(text); } catch { /* the reader drops it: every setup says so */ }
  // the reader hands these on without a law of its own: a pong is heard by the line's stall watch (`onmessage` hears any
  // frame), a batch with entries is read entry by entry (each entry judged as its own frame), and `back` goes to stepSay.js's
  // stepBack, which needs a live body to place: judged here by its own first test
  if (m?.t === 'pong') return { takes: true, why: 'the stall watch (onmessage)' };
  if (m && typeof m === 'object' && (m.t === 'poses' || m.t === 'fb')) return { takes: Array.isArray(m.t === 'poses' ? m.l : m.f), why: 'a batch' };
  if (m?.t === 'back') return { takes: [m.p?.x, m.p?.y, m.p?.z].every(Number.isFinite), why: 'stepBack' };
  const peer = typeof m?.id === 'string' && m.id !== ME ? m.id : PEER;
  let threw = null;
  for (const room of ROOMS) {
    for (const host of [peer, ME]) {
      const r = heard(await session(room, peer, host), text, room);
      if (r.took) return { takes: true, room, why: r.why };
      threw ??= r.threw ?? null;
    }
  }
  return { takes: false, ...(threw ? { threw } : {}) };
}
