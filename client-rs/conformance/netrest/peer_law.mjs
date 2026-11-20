// The peer gathering act, the body's pure law, and the blow/hurt/kill sender and receiver, held to the JS:
// client-rs/crates/dfo-netrest/tests/peer_law.rs reads fixtures/netrest/peer_law.json.
// Run: node client-rs/conformance/netrest/peer_law.mjs
import { netCases } from './cases.mjs';
import * as GA from '../../../src/net/peer/peerGather.js';
import * as BO from '../../../src/net/peer/peerBodies.js';
import * as FX from '../../../src/net/peer/peerFx.js';
import { fieldOfView } from '../../../src/ui/viewSettings.js';
import * as RI from '../../../src/net/peer/peerRiders.js';
import { effectWorn } from '../../../src/net/effectLaw.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { setPlayerDoor } from '../../../src/systems/playerDoor.js';

const { add, write } = netCases();
let s0 = 0x9e3779b;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));
const odd = [0, -0, 1, -1, 0.3, 0.29, 2.2, 2.2000001, 1e9, NaN, Infinity, -Infinity];

// ── peerGather ──
add('gather.consts', [], [GA.GATHER_POSE_ACTS, GA.GATHER_POSE_BEATS, GA.PEER_GATHER_CUE_MS, GA.PEER_ACT_REACH_M, GA.PEER_ACT_HIGH_M,
  GA.PEER_BLOW_DELAY_S, GA.GATHER_POSE_TOOLS, GA.GATHER_POSE_STRIKES]);
const states = [null, {}, { kind: 'chop' }, { kind: 'chop', cancelled: true }, { kind: 'fish', phase: 'wind' }, { kind: 'fish', phase: 'cast' },
  { kind: 'fish' }, { kind: 'haul' }, { kind: 'odd' }, { kind: 3 }, 'chop', { kind: 'fish', phase: 'tug', cancelled: 0 }];
for (const st of states) add('gather.code', [st], GA.gatherActCode(st));
for (const ga of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, -1, '4', 2.7, null]) {
  const shown = { ga };
  add('gather.of', [shown], [GA.gatherActOf(shown), GA.peerKneeling(shown), GA.peerGatherTool(shown)]);
}
add('gather.of', [null], [GA.gatherActOf(null), GA.peerKneeling(null), GA.peerGatherTool(null)]);
for (const gb of [0, -1, 1, 16, 17, 27, 28, 31, 4095, 4096 + 11, 255 * 16 + 15, '33']) add('gather.beat', [gb], GA.gatherBeatOf(gb));
for (let run = 0; run < 20; run++) {
  const seen = {};
  const steps = [];
  for (let k = 0; k < 12; k++) {
    const shown = rnd() < 0.1 ? null : { ga: ri(0, 11), gb: rnd() < 0.3 ? 0 : ri(1, 40) * 16 + ri(0, 13) };
    if (rnd() < 0.4 && steps.length && steps[steps.length - 1][0]) Object.assign(shown ?? {}, { gb: steps[steps.length - 1][0].gb });
    steps.push([shown, GA.peerGatherSwing(seen, shown)]);
  }
  add('gather.swing', [steps.map((s) => s[0])], steps.map((s) => s[1]));
}
for (let i = 0; i < 30; i++) {
  const feet = [rr(-50, 50), rr(-5, 5), rr(-50, 50)], yaw = i % 9 === 0 ? odd[i % odd.length] : rr(-7, 7);
  const reach = i % 3 ? GA.PEER_ACT_REACH_M : rr(0, 3), high = i % 4 ? GA.PEER_ACT_HIGH_M : rr(0, 2);
  add('gather.at', [feet, yaw, reach, high], GA.peerActAt(feet, yaw, reach, high));
}

// ── peerBodies ──
add('bodies.consts', [], [BO.BODIES_MAX, BO.BODY_GATE_STALL_MS, BO.BODY_RETRY_MS, BO.BODY_LINGER_MS, BO.BODY_RANGE, BO.JUMP_UNITS, BO.SWAP_MARGIN,
  BO.BODY_REBUILD_MS, BO.PENDING_FRAMES, BO.PEER_BLOW_MIN_S, BO.PEER_BLOW_MAX_S, BO.YAW_EASE, BO.POSE_CADENCE, BO.SKIN_BUDGET, BO.SWAP_DWELL_MS,
  BO.SWAP_EVERY_MS, BO.SPARE_MS, BO.SPARE_MAX, BO.BODY_SPHERE_SHARE, BO.CULL_MARGIN_M, BO.TURN_LEAD_FRAMES, BO.TURN_LEAD_MAX, BO.EFFECTS_BANK_MAX_S]);
for (const pace of [null, 0.2, 0.5, 1, 3]) for (const gap of odd.concat([0.45, 1.7])) {
  const p = BO.peerBlowPace(pace, gap);
  add('bodies.blow', [pace, gap], [p, BO.peerBlow(p)]);
}
for (const d of [0, 5, -3, 100, NaN, Infinity]) for (const t of [0, -0.1, 0.01, 0.3, 0.4, 2, NaN]) add('bodies.lead', [d, t], BO.turnLeadMargin(d, t));
for (const d2 of [0, 99, 100, 100.0001, 625, 626, 1e12, NaN, Infinity, -5]) add('bodies.cadence', [d2], BO.poseCadenceFor(d2));
for (let i = 0; i < 20; i++) {
  const at = [rr(-90, 90), rr(-9, 9), rr(-90, 90)], eye = [rr(-90, 90), rr(-9, 9), rr(-90, 90)], lens = [1, 2, 8, 0.5, 0][i % 5];
  add('bodies.d2', [at, eye, lens], BO.cadenceD2(at, eye, lens));
}
for (const w of [0, 1, 2, '1', null, 1.5, -1]) add('bodies.wolf', [{ wb: w }], BO.peerIsWolf({ wb: w }));
const shownSet = [{ mv: 1 }, { mv: 2 }, { mv: 2, cl: 1 }, { mv: 1, st: 'chair' }, { ga: 3 }, { ga: 1, mv: 2 }, {}, { mv: '2' }];
for (const s of shownSet) for (const travel of [null, 3.5]) {
  const feet = [rr(-9, 9), rr(-9, 9), rr(-9, 9)], speed = rr(0, 6), yaw = rr(-3, 3);
  add('bodies.camera', [s, feet, speed, yaw, travel], BO.peerCamera(s, feet, speed, null, yaw, travel));
}
const persp = (fovY, aspect, near, far) => {
  const f = 1 / Math.tan(fovY / 2);
  return [f / aspect, 0, 0, 0, 0, f, 0, 0, 0, 0, (far + near) / (near - far), -1, 0, 0, (2 * far * near) / (near - far), 0];
};
const lookAt = (yaw, eye) => {
  const c = Math.cos(yaw), s = Math.sin(yaw);
  return [c, 0, s, 0, 0, 1, 0, 0, -s, 0, c, 0, -(c * eye[0] - s * eye[2]), -eye[1], -(s * eye[0] + c * eye[2]), 1];
};
for (let i = 0; i < 24; i++) {
  const proj = i === 3 ? persp(1, 1, 0, 0).map(() => 0) : persp(rr(0.4, 1.6), rr(0.5, 2.5), rr(0.05, 1), rr(100, 5000));
  const view = lookAt(rr(-3.2, 3.2), [rr(-50, 50), rr(0, 9), rr(-50, 50)]);
  const planes = BO.viewPlanes(proj, view);
  const spheres = Array.from({ length: 12 }, () => [rr(-120, 120), rr(-10, 10), rr(-120, 120), rr(0, 5)]);
  add('bodies.view', [proj, view, spheres], [planes ? [...planes] : null, spheres.map((s) => BO.sphereInView(planes, ...s))]);
  add('bodies.lens', [proj[5], fieldOfView()], BO.lensOf(proj));
}
add('bodies.view', [[1, 2], [1], []], [BO.viewPlanes([1, 2], [1]), []]);
add('bodies.view', [new Array(16).fill(0), new Array(16).fill(0), [[0, 0, 0, 1]]], [[...BO.viewPlanes(new Array(16).fill(0), new Array(16).fill(0))], [true]]);
for (const p5 of [0, 1, 1.732, 4, NaN, -3]) add('bodies.lens', [p5, fieldOfView()], BO.lensOf([0, 0, 0, 0, 0, p5]));
add('bodies.lens', [null, fieldOfView()], BO.lensOf(null));

// ── peerFx: the sender ──
add('fx.consts', [], [FX.HIT_CLIP_FIRST, FX.HIT_CLIP_LAST, FX.FX_MIN_GAP_S, FX.PEER_POSE_EASE_M, FX.KILL_FX_SAY_M, FX.KILL_FX_PEER_M, FX.BLOW_PEER_M, FX.KILL_FX_RIDE_S]);
for (const clip of [107, 108, 110, 112, 113]) for (const vol of [1, 0.5]) add('fx.hurtClip', [clip, vol, 1], FX.isHurtClip(clip, vol, 1));
const toWire = (mode) => (q) => (mode === 0 ? [q[0] - 1, q[1], q[2] + 3] : mode === 1 ? null : [NaN, 0, 0]);
for (let run = 0; run < 16; run++) {
  FX._resetPeerFxForTests();
  const ops = [];
  let now = run * 10;
  for (let k = 0; k < 14; k++) {
    now += rr(0, 0.8);
    const r = rnd();
    if (r < 0.3) {
      const pos = [rr(-40, 40), rr(0, 3), rr(-40, 40)], mode = ri(0, 2), blood = [0, 3, 70, -2, 2.9][ri(0, 4)];
      const hit = [null, { damage: 5, maxHealth: 20 }, { damage: 30, maxHealth: 20 }, { damage: 1, maxHealth: 0 }][ri(0, 3)];
      FX.noteMyBlow(pos, blood, hit, toWire(mode));
      ops.push(['b', toWire(mode)(pos), blood, hit ? [hit.damage, hit.maxHealth] : null]);
    } else if (r < 0.45) {
      const share = [null, 0.1, 1.5, -1, NaN, 0.333][ri(0, 5)];
      FX.noteMyHurt(share);
      ops.push(['h', share]);
    } else if (r < 0.65) {
      const at = rnd() < 0.1 ? [NaN, 0, 0] : [rr(-60, 60), rr(0, 3), rr(-60, 60)], from = rnd() < 0.1 ? null : [0, 0, 0];
      const h = [1.8, 0, 30, NaN, 0.04][ri(0, 4)];
      ops.push(['k', at, h, from, now, FX.noteMyKill(at, h, from, now)]);
    } else {
      const mode = ri(0, 2);
      const tw = rnd() < 0.2 ? null : toWire(mode);
      ops.push(['p', now, tw ? mode : -1, FX.poseFx(tw, now)]);
    }
  }
  add('fx.sender', [ops.map((o) => (o[0] === 'k' ? o.slice(0, 5) : o[0] === 'p' ? o.slice(0, 3) : o))],
    ops.filter((o) => o[0] === 'k' || o[0] === 'p').map((o) => (o[0] === 'k' ? o[5] : o[3])));
}

// ── peerFx: the receiver ──
setPref('killFxOthers', 'all');
for (let run = 0; run < 24; run++) {
  const log = [];
  let now = 100 + run;
  setPlayerDoor({ killFx: (kill, at, o) => log.push(['kill', kill, at, o.h]), eye: () => [0, 0, 0] });
  const player = FX.createPeerFxPlayer({
    play: { blow: (q) => log.push(['blow', q.at, q.bloodIndex, q.share]), hurt: (q) => log.push(['hurt', q.at, q.share]), flinch: (id) => log.push(['flinch', id]) },
    toScene: (p) => [p.x + 1, p.y + (Number.isFinite(p.fy) ? p.fy : 0), p.z - 2],
    now: () => now,
  });
  const ops = [];
  const ids = ['a', 'b', 'c'];
  const count = { a: [1, 1, 1], b: [5, 5, 5], c: [0, 0, 0] };
  for (let k = 0; k < 40; k++) {
    now += [0.05, 0.1, 0.2, 0.3, 0.6][ri(0, 4)];
    const r = rnd();
    if (r < 0.55) {
      const id = ids[ri(0, 2)];
      const c = count[id];
      for (let j = 0; j < 3; j++) if (rnd() < 0.4) c[j] = (c[j] + 1) % 5;
      const feet = rnd() < 0.08 ? null : [rr(-5, 5), rr(0, 2), rr(-5, 5)];
      const far = rnd() < 0.15 ? 600 : rnd() < 0.15 ? 50 : 0;
      const pose = { hk: c[0], hu: c[1], xk: c[2], hp: rnd() < 0.1 ? [1, 'x', 2] : [rr(-3, 3) + far, rr(0, 2), rr(-3, 3)], hb: ri(0, 70), hq: [10, 150, -4, 55][ri(0, 3)],
        xp: rnd() < 0.1 ? null : [rr(-3, 3) + far, rr(0, 2), rr(-3, 3)], xh: [18, 0, 400][ri(0, 2)], fy: rnd() < 0.3 ? rr(0, 4) : undefined, uq: [undefined, 30, 140, null][ri(0, 3)] };
      const kit = rnd() < 0.7 ? 'a00' : null;
      const height = [0, 1.9][ri(0, 1)];
      player.update(id, pose, feet, height, kit, false);
      ops.push(['u', id, pose, feet, height, effectWorn(kit, 'kill'), now]);
    } else if (r < 0.65) {
      const pos = [rr(-3, 3) + 1, rr(0, 3), rr(-3, 3) - 2];
      player.splashed(pos);
      ops.push(['s', pos, now]);
    } else if (r < 0.68) {
      const id = ids[ri(0, 2)];
      player.forget(id);
      ops.push(['x', id]);
    } else {
      player.frame();
      ops.push(['f', now]);
    }
    ops[ops.length - 1].push(log.splice(0));
  }
  add('fx.receiver', [ops.map((o) => o.slice(0, -1))], ops.map((o) => o[o.length - 1]));
}

// ── peerRiders ──
add('riders.consts', [], [RI.CLAW_TABLE, RI.RIDER_RETRY_MS, RI.RIDER_LOOKS_KEPT, RI.RIDER_LOOK_IDLE_MS, RI.RIDER_PIXELS_KEPT, RI.PEER_SWING_SPEED,
  RI.WALK_GATHER_STROKES, RI.WARM_QUEUE_MAX]);
for (const mv of [0, 1, 2, '2', null, 3, -0]) add('riders.ride', [mv], RI.rideTable(mv));
for (const p of [{}, { mv: 1 }, { mv: 1, wd: 1 }, { wd: 1 }, { mv: 1, cl: 1, wd: 0 }, { mv: 2, st: 1, wd: 2 }, { rd: 1 }, null])
  add('riders.beast', [p], RI.beastTable(p));
for (const s of [null, {}, { horse: 'bay:3' }, { horse: 0, key: 'LA:m:2:rec:abc' }, { key: 'LA:m:2:rec:abc!12' }, { key: 'LA:m:2:rec:abc!123' },
  { key: 'LA:m:2:rec:abc!1:z' }, { key: 'LA:m:2' }, { key: 'XX:m:2:rec:abc' }, { key: 5 }, { key: 'LA:f:9:7:k!k' }, { horse: { dye: 1 } }])
  add('riders.look', [s], RI.spriteLookOf(s));
for (const p of [{}, { wd: 1 }, { wd: 2, sr: 1 }, { sr: 'x' }, { ga: 1 }, { ga: 3, wd: 2 }, { ga: 6 }, { ga: 12, wd: 1 }, { wd: '2' }])
  add('riders.hands', [p], RI.walkerHands(p));

console.log('peer_law:', write('peer_law.json'));
