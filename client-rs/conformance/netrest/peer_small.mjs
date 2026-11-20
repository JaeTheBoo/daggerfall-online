// The peer pace, indoor floor, arrival door, range, effects choice and climb, held to the JS:
// client-rs/crates/dfo-netrest/tests/peer_small.rs reads fixtures/netrest/peer_small.json.
// Run: node client-rs/conformance/netrest/peer_small.mjs
import { netCases } from './cases.mjs';
import * as PA from '../../../src/net/peer/peerPace.js';
import * as IF from '../../../src/net/peer/indoorFloor.js';
import * as AR from '../../../src/net/peer/peerArrival.js';
import * as RG from '../../../src/net/peer/peerRange.js';
import * as EF from '../../../src/net/peer/peerEffects.js';
import * as CL from '../../../src/net/peer/peerClimb.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';

const { add, write } = netCases();
const plain = (v) => v ?? null; // the writer tags -0, NaN and the infinities; a JSON round trip here would lose -0
let s0 = 0x51a7e;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));
const odd = [0, -0, 1, -1, 0.5, 2.5, 5, 5.0000001, 1e9, NaN, Infinity, -Infinity];

// ── peerPace ──
add('pace.consts', [], [PA.JUMP_UNITS]);
for (let i = 0; i < 120; i++) {
  const from = i % 9 === 0 ? null : [rr(-10, 10), rr(-5, 5), rr(-10, 10)];
  const to = from && i % 3 ? [from[0] + rr(-4, 4), 0, from[2] + rr(-4, 4)] : [rr(-10, 10), 0, rr(-10, 10)];
  const speed = i % 11 === 0 ? odd[i % odd.length] : rr(0, 8);
  const dt = i % 7 === 0 ? odd[(i / 7) % odd.length | 0] : rr(0.001, 0.1);
  add('pace.step', [speed, from, to, dt], PA.stepPeerPace(speed, from, to, dt));
}
add('pace.step', [1, [0, 0, 0], [NaN, 0, 0], 0.1], PA.stepPeerPace(1, [0, 0, 0], [NaN, 0, 0], 0.1));

// ── indoorFloor ── (ctx is given as the parent origin's y: null for no room / no point)
const ctxs = [null, { parentPt: () => null }, { parentPt: () => [1, 12.345, 2] }, { parentPt: () => [1, NaN, 2] }, {},
  { parentPt: () => [0, -0, 0] }, { parentPt: () => [0, 1e6 + 0.005, 0] }, { parentPt: () => [0, -3.335, 0] }];
const parentY = (c) => { const o = c ? c.parentPt?.(0, 0, 0) : null; return o ? o[1] : null; };
const poses = [{ y: 3, fy: 1.5 }, { y: 3 }, { y: 3, fy: 'x' }, { y: -2.25, fy: -0 }, null, { y: null, fy: 0 }, { fy: 2 }, { y: 7.5, fy: 1e9 }];
for (const c of ctxs) for (const comp of [0, 10.5, -3, -0, NaN]) {
  const py = parentY(c);
  add('indoor.of', [py, comp], IF.indoorFloorOf(c, comp));
  add('indoor.with', [py, comp], IF.withIndoorFloor({}, c, comp).fy ?? null);
  for (const p of poses) if (p) add('indoor.sceneY', [p, py, comp], IF.indoorSceneY(p, c, comp));
}
for (const p of poses) for (const o of [{ a: 1 }, { fy: 9, b: [1] }, null]) add('indoor.keep', [o, p], plain(IF.keepIndoorFloor(o, p)));

// ── peerArrival / peerRange: scripted frames ──
const place = (n, spread) => Array.from({ length: n }, (_, i) => ({ id: `p${i}`, at: i % 13 === 5 ? null : [rr(-spread, spread), rr(0, 3), rr(-spread, spread)] }));
for (let run = 0; run < 12; run++) {
  const door = AR.createPeerArrival();
  const frames = [];
  let crowd = place(ri(0, 30), 400);
  for (let fr = 0; fr < 8; fr++) {
    if (fr && rnd() < 0.4) crowd = crowd.filter(() => rnd() > 0.2);
    if (rnd() < 0.3) crowd = crowd.concat(place(ri(0, 12), 400).map((p) => ({ ...p, id: `${p.id}r${run}f${fr}` })));
    const me = run % 4 === 3 ? null : [rr(-50, 50), 0, rr(-50, 50)];
    if (run === 5 && fr === 4) AR.PEER_ARRIVAL.aFrame = 3;
    if (run === 6 && fr === 2) AR.PEER_ARRIVAL.on = false;
    const gone = new Set();
    const out = door.admit(crowd, me, (p) => p.at, gone).map((p) => p.id);
    frames.push([crowd, me, AR.PEER_ARRIVAL.on, AR.PEER_ARRIVAL.aFrame, [out, [...gone].sort(), door.size]]);
    AR.PEER_ARRIVAL.on = true;
    AR.PEER_ARRIVAL.aFrame = AR.ARRIVALS_A_FRAME;
  }
  add('arrival.run', [frames.map((f) => f.slice(0, 4))], frames.map((f) => f[4]));
}
add('range.consts', [], [RG.PEER_RANGE_TIERS, RG.PEER_RANGE_DEFAULT, RG.PEER_RANGE_HOLD, AR.ARRIVALS_A_FRAME]);
for (const v of [150, 300, 600, 0, -0, 100, '300', null, NaN, 1e9]) add('range.of', [v], RG.peerRangeOf(v));
for (let run = 0; run < 14; run++) {
  const r = RG.createPeerRange();
  const range = [150, 300, 600, 0, 40][run % 5];
  const mates = new Set([`p${run % 7}`, 'p3']);
  let crowd = place(ri(2, 40), run % 3 ? 500 : 120);
  const frames = [];
  for (let fr = 0; fr < 7; fr++) {
    if (fr) crowd = crowd.map((p) => (p.at && rnd() < 0.5 ? { ...p, at: [p.at[0] + rr(-60, 60), p.at[1], p.at[2] + rr(-60, 60)] } : p));
    if (rnd() < 0.3) crowd = crowd.concat(place(ri(0, 10), 300).map((p) => ({ ...p, id: `${p.id}r${run}f${fr}` })));
    const on = !(run === 4 && fr === 3);
    const me = run === 8 && fr === 2 ? null : [rr(-30, 30), 0, rr(-30, 30)];
    const out = r.cut(crowd, { on, me, at: (p) => p.at, range, mate: (id) => mates.has(id) }).map((p) => p.id);
    frames.push([[crowd, on, me, range, [...mates]], [out, crowd.map((p) => r.shows(p.id)), [...r.held()].sort(), r.live]]);
  }
  add('range.run', [frames.map((f) => f[0])], frames.map((f) => f[1]));
}
for (let i = 0; i < 30; i++) {
  const crowd = place(ri(0, 15), 400);
  const me = i % 6 === 0 ? null : [rr(-50, 50), 0, rr(-50, 50)];
  const range = [150, 300, 0, -5, NaN, 600][i % 6];
  const was = new Set(crowd.filter(() => rnd() < 0.5).map((p) => p.id));
  const hold = i % 4 === 0 ? 2 : RG.PEER_RANGE_HOLD;
  add('range.drawn', [crowd, me, range, ['p1', 'p4'], [...was], hold],
    [...RG.rangeDrawn(crowd, me, { at: (p) => p.at, range, mate: (id) => id === 'p1' || id === 'p4', was, hold })].sort());
}

// ── peerEffects ──
add('effects.consts', [], [EF.KILL_FX_NEAR_M]);
for (const v of ['near', 'none', 'all', 'NEAR', null, 3, undefined]) add('effects.of', [v ?? null], EF.killFxOthersOf(v));
for (const pref of ['near', 'none', 'all', 'odd']) for (const eye of [null, [0, 1.6, 0], [100, 0, 100]]) for (const at of [null, [3, 1, 4], [19.9, 1.6, 0], [20, 1.6, 0.1], [0, 21.7, 0]]) {
  setPref('killFxOthers', pref);
  setPlayerDoor(eye ? { eye: () => eye } : null);
  add('effects.shown', [pref, at, eye], EF.othersEffectShown(at));
}

// ── peerClimb ──
add('climb.consts', [], [CL.PEER_CLIMB, CL.PEER_CUE_MS, CL.PEER_RHYTHM_MS, CL.PEER_MOVE_DUR]);
const shownSet = [null, {}, { cl: 1, cw: 1.2, yaw: 0.4 }, { cl: 2, yaw: 0.4 }, { cl: '3', cw: 'x', yaw: 'y' }, { cl: 0, cw: 1, yaw: -0 },
  { mv: 1 }, { mv: 1, st: 1 }, { mv: 2, cl: 1 }, { mv: 'run' }, { mv: 0 }, { cl: -1, mv: 1, yaw: 3 }, { cl: 1.9, cw: -0 }, 'str', [1]];
for (const s of shownSet) add('climb.pose', [s], [CL.peerClimbing(s), CL.peerBodyYaw(s) ?? null, CL.peerMoving(s)]);
for (const was of [0, 1, 2, 3, 4]) for (const now of [0, 1, 2, 3, 4]) add('climb.cues', [was, now], CL.peerClimbCues(was, now));
for (const kind of ['catch', 'reach', 'mantle', 'vault', 'lower', 'corner', 'leap', 'wallrun', 'odd'])
  for (const rise of [null, 0.5, -1.2, NaN]) for (const dur of [0.9, 0.01, NaN]) {
    const yaw = rr(-3.2, 3.2);
    const fwd = [Math.sin(yaw), 0, Math.cos(yaw)];
    const from = [rr(-9, 9), rr(-2, 6), rr(-9, 9)];
    add('climb.move', [kind, from, fwd, rise, dur], plain(CL.peerMove(kind, from, fwd, rise, dur)));
  }
for (let run = 0; run < 16; run++) {
  const tr = new CL.PeerClimbTrack();
  const steps = [];
  let now = 1000 * run;
  for (let k = 0; k < 10; k++) {
    now += ri(0, 400);
    const cl = [0, 1, 2, 3, 3, 3, '3'][ri(0, 6)];
    const shown = { cl, cw: rnd() < 0.2 ? 'x' : rr(-3, 3), ck: ri(0, 9), cy: rnd() < 0.3 ? undefined : ri(-50, 250), cd: [undefined, 0, 45, 90, '120'][ri(0, 4)] };
    if (rnd() < 0.5 && steps.length) Object.assign(shown, steps[steps.length - 1][0]);
    const feet = rnd() < 0.1 ? null : [rr(-9, 9), rr(0, 5), rr(-9, 9)];
    const yaw = rr(-3, 3);
    const gap = rnd() < 0.5 ? Infinity : rr(0, 2);
    const snap = tr.input(shown, feet, yaw, now, gap === Infinity ? null : { surfaceHit: () => ({ dist: gap + 0.05 }) });
    steps.push([plain(shown), feet, yaw, now, gap === Infinity ? Infinity : Math.max(0, gap + 0.05 - 0.05), structuredClone(snap)]); // the move is shared and moves on
  }
  add('climb.track', [steps.map((s) => s.slice(0, 5))], steps.map((s) => s[5]));
}

console.log('peer_small:', write('peer_small.json'));
