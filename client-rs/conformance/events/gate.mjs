// The gate group's fixture part: every client-reached rule of Dagon's Breach, run over many inputs.
import { eventCases } from './cases.mjs';
import * as L from '../../../src/net/gate/gateLaw.js';
import * as M from '../../../src/net/gate/gateMods.js';
import * as B from '../../../src/net/gate/gateBrain.js';
import * as S from '../../../src/net/gate/gateStrike.js';
import * as R from '../../../src/net/gate/gateRite.js';
import * as C from '../../../src/net/gate/gateCrowd.js';
import * as CL from '../../../src/net/gate/gateClaims.js';
import * as CO from '../../../src/net/gate/gateCourts.js';
import * as LK from '../../../src/net/gate/gateLink.js';
import * as RC from '../../../src/net/gate/gateReceipt.js';
import * as TR from '../../../src/net/gate/titheReceipt.js';
import * as O from '../../../src/systems/gate/gateOmen.js';
import * as SI from '../../../src/systems/gate/gateSite.js';
import * as TS from '../../../src/systems/gate/theatreGateSite.js';
import * as SC from '../../../src/systems/gate/gateScore.js';
import * as SP from '../../../src/systems/gate/gateSpoils.js';
import * as AG from '../../../src/systems/activateGate.js';
import * as GG from '../../../src/systems/gainGate.js';
import { frontLanes, frontStands } from '../../../src/net/frontLaw.js';
import { spawnsDungeon, WORLD_SALT } from '../../../src/world/spawnedDungeons.js';
import { onGhostfence } from '../../../src/world/tamriel/ghostfence.js';
import { redMountainLavaIn } from '../../../src/world/tamriel/redMountain.js';
import { REGION_NAMES } from '../../../src/formats/mapsTables.js';
import { areaName, worldPixelKey } from '../../../src/world/worldWide/worldGrid.js';

const { add, write } = eventCases();

let seed = 0x9e3779b9;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];
const r2 = (lo, hi) => lo + rnd() * (hi - lo);

const EPOCH = Date.UTC(2026, 8, 14);
const H = 3600_000;
const DAYS = [0, 1, 2, 363, 364, 365, 400, 401, 500, 777, 1000, 1234, 4096];
const NUMS = [...DAYS, -1, 0.5, NaN, Infinity, 99_999_999, 100_000_000 + 400, 200_000_000 + 401, 300_000_000 + 500,
  400_000_000 + 402, 800_000_000 + 403, 900_000_000 + 404, 1_000_000_000 + 5];

// ── clock and law ──
for (let d = -1; d < 40; d++) add('frontLanes', [d], [...frontLanes(d)]);
for (let d = 0; d < 20; d++) for (let lane = 0; lane < 10; lane++) add('frontStands', [d, lane], frontStands(d, lane));
for (const n of NUMS) {
  add('number', [n], { dayOf: L.gateDayOf(n), laneOf: L.gateLaneOf(n), base: L.gateBaseMinute(n), front: L.gateFrontDay(n), isGate: L.isGateDay(n), index: L.gateIndex(n) });
}
for (let lane = 0; lane < 10; lane++) for (const d of [363, 400, 401, 402, 403, 404, 405, 406, 407, 999]) {
  const n = L.gateNumber(d, lane);
  add('gateNumber', [d, lane], n);
  add('isGateDay', [n], L.isGateDay(n));
  add('gateTimes', [n], { ...L.gateTimes(n) });
}
const NOWS = [];
for (let i = 0; i < 80; i++) NOWS.push(EPOCH + Math.floor(r2(0, 140 * 24) * H));
NOWS.push(EPOCH, EPOCH - 1, EPOCH + 66 * 24 * H);
for (const now of NOWS) for (const lane of [0, 1, 4, 8, 9]) {
  add('gameDayAt', [now, lane], L.gameDayAt(now, lane));
  add('gateAt', [now, lane], { ...L.gateAt(now, lane) });
}
const ordered = [];
for (let k = 0; k < 40; k++) {
  const a = Math.floor(Math.abs(pick(NUMS.filter(Number.isFinite)))), b = Math.floor(Math.abs(pick(NUMS.filter(Number.isFinite))));
  ordered.push([a, b]);
}
for (const [a, b] of ordered) add('gateOrderAns', [a, b], L.gateOrder(a, b));
for (const n of [400, 401, 100_000_401, 800_000_403]) {
  const t = L.gateTimes(n);
  const ats = [t.omenAt - 1, t.omenAt, t.omenAt + 5000, t.riseAt, t.riseAt + 19_999, t.riseAt + 20_000, t.openAt - 1, t.openAt, t.openAt + 60_000, t.sealAt - 1, t.sealAt, t.wrathAt - 1, t.wrathAt, t.wrathAt + 9_999, t.wrathAt + 10_000, NaN];
  for (const now of ats) for (const fell of [null, t.openAt + 30_000, t.openAt - 5, NaN, t.wrathAt + 50]) {
    const phase = L.gatePhase(t, now, fell);
    const cd = L.gateCountdown(t, now, phase);
    add('gatePhase', [n, now, fell], { phase, stands: L.gateStands(phase), marked: L.gateMarked(phase), cd, words: L.countdownWords(cd) });
  }
}
add('gatePhaseNull', [], L.gatePhase(null, EPOCH));
for (const ms of [0, 1, 999, 1000, 1001, 59_000, 59_999, 60_000, 247_000, 3_600_000, -5, NaN, Infinity, 1e9]) add('countdownText', [ms], L.countdownText(ms));
for (const [d, c] of [[0, 0], [400, 0], [400, 3], [123456789, 15], [100000400, 1]]) add('gateRoomKey', [d, c], L.gateRoomKey(d, c));
for (const k of ['gate:0', 'gate:400', 'gate:400.1', 'gate:400.15', 'gate:400.16', 'gate:400.0', 'gate:0400', 'gate:', 'gate:1234567890', 'gate:123456789', 'gate:5.05', 'x:400', 'gate:400.', 'gate:400.2.3', 'GATE:400', 'gate:12.10', ''])
  add('room', [k], { is: L.isGateRoom(k), day: L.gateDayOfRoom(k), court: L.gateCourtOfRoom(k) });
for (const n of [400, 401, 100_000_401, 900_000_401, 1_000_000_401]) {
  const t = L.gateTimes(n);
  for (const now of [t.openAt - 1, t.openAt, t.sealAt - 1, t.sealAt, t.wrathAt + 9_999, t.wrathAt + 10_000])
    add('admits', [n, now], { admits: L.gateAdmits(n, now), holds: L.gateHolds(n, now) });
}
for (let k = 0; k < 40; k++) {
  const ns = Array.from({ length: 1 + Math.floor(rnd() * 4) }, () => pick([Math.floor(r2(-1e9, 1e10)), -1, 0, 2 ** 32 + 5, 1.5, NaN]));
  add('gateHash', [ns], L.gateHash(...ns));
}
const REGIONS = [[], [5], [5, 9], [1, 2, 3], [0, 4, 7, 9, 12, 17, 22, 30, 41, 55], Array.from({ length: 40 }, (_, i) => i * 2 + 1)];
for (let d = 0; d < 60; d++) for (const regions of REGIONS) add('pickGateRegion', [d * 7 + 300, regions], L.pickGateRegion(d * 7 + 300, regions));
for (const n of [400, 401, 100_000_401]) for (const regions of REGIONS) add('pickGateRegion', [n, regions], L.pickGateRegion(n, regions));
const PIX = [[], [123456], [1, 2, 3, 4, 5, 6, 7], Array.from({ length: 300 }, (_, i) => i * 1001)];
for (const n of [...DAYS, 100_000_401]) for (const px of PIX) add('pickGatePixel', [n, px], L.pickGatePixel(n, px));
for (const n of [...DAYS, 100_000_401, 500_000_777]) {
  add('rolls', [n], {
    spot: L.gateSpotLocal(n), yaw: L.gateYaw(n), ring: L.omenRing(n, 120, 300), ringFar: L.omenRing(n, -2400, -900, [10, 20]),
    boss: L.gateBossOf(n), mods: [...L.gateModsOf(n)], portents: L.gatePortentsOf(n) && [...L.gatePortentsOf(n)],
    tithe: L.gateTitheOf(n), captive: L.captiveIndexOf(n), captiveName: L.captiveNameOf(n), roll5: L.gateRoll(n, 5),
  });
}
for (let d = 0; d < 400; d++) {
  const n = d < 300 ? d + 300 : L.gateNumber(d + 300, 1 + (d % 8));
  add('marks', [n], { mods: [...L.gateModsOf(n)], pt: L.gatePortentsOf(n) && [...L.gatePortentsOf(n)], tithe: L.gateTitheOf(n), cap: L.captiveIndexOf(n) });
}
add('marksCycleLength', [], L.gateMarksCycleLength());
const PTS = [null, undefined, [], ['vanguard'], ['sunder'], ['captive'], ['vanguard', 'sunder'], ['sunder', 'vanguard'], ['vanguard', 'captive'], ['vanguard', 'vanguard'], ['x'], [1], 'vanguard', ['vanguard', 'sunder', 'captive']];
for (const pt of PTS) add('portents', [pt ?? null], {
  valid: M.validGatePortents(pt) === undefined ? 'undefined' : M.validGatePortents(pt), line: L.portentsLine(pt),
  words: M.gatePortentsWords(pt), bits: M.portentBits(pt), plan: { ...B.nightPlan(pt) }, carry: L.marksCarryPortent(pt),
});
const MDS = [null, [], ['rime'], ['rime', 'colossal', 'echoing'], ['storm', 'legion'], ['colossal'], ['venom', 'vengeful', 'scarring'], ['burning', 'grudge', 'soulhungry'], ['favoured', 'unyielding', 'storm'], ['rime', 'storm'], ['rime', 'colossal', 'echoing', 'legion'], ['nope'], ['colossal', 'colossal'], [3], 'rime'];
for (const md of MDS) add('mods', [md], {
  valid: M.validGateMods(md) === undefined ? 'undefined' : M.validGateMods(md), words: M.gateModsWords(md),
  line: L.marksLine({ boss: 'Valkynaz Ruhn', md }), carry: L.marksCarryPortent(md),
});
add('riseLine', ['Copperham', '4:07'], L.riseLine({ near: 'Copperham', left: '4:07' }));
add('wrathLine', ['Copperham', 'Valkynaz Ruhn'], L.wrathLine({ near: 'Copperham', boss: 'Valkynaz Ruhn' }));
add('tables', [], {
  aspects: M.GATE_ASPECTS, trials: M.GATE_TRIALS, portents: M.GATE_PORTENTS.map((p) => ({ ...p })), dire: M.GATE_DIRE,
  direLine: M.gateDireLine(), captives: M.CAPTIVE_NAMES.map((f) => f()), dames: M.CAPTIVE_DAMES, bosses: L.GATE_BOSSES,
  bag: L.PORTENT_BAG, phases: L.GATE_PHASES, lanesOpen: L.GATE_LANES_OPEN,
});

// ── brain ──
const ATK_KEYS = Object.keys(B.ATTACKS);
add('attacks', [], B.ATTACK_BY_ID.map((a) => ({ ...a, name: a.name })));
for (let k = 0; k < 60; k++) {
  const x = r2(-120, 120), z = r2(-140, 160), c = Math.floor(rnd() * 7), pad = pick([0, 1.5, 3]);
  add('court', [x, z, c, pad], { near: B.nearestCourt(x, z), inCourt: B.inCourt(x, z, c, pad) });
}
for (let k = 0; k < 7; k++) add('walkwayOf', [k], B.walkwayOf(k));
const XAS = [[], [1000], [1000, 2000], [1000, null, 3000], [1000, 2000, 3000, 4000, 5000, 6000], [null, null, null, 4000, 5000], [NaN, 2000]];
for (const xa of XAS) for (const now of [0, 1500, 3000, 5000, 6000, 9000, 20000]) for (let k = 0; k < 6; k++) add('walkFormed', [xa, k, now], B.walkFormed(xa, k, now));
for (const pt of PTS.slice(0, 9)) for (const xa of XAS) for (const now of [0, 6000, 20000]) {
  const plan = B.nightPlan(pt);
  add('liveFloors', [pt ?? null, xa, now], B.liveFloors(plan, xa, now));
  for (let k = 0; k < 3; k++) {
    const x = r2(-120, 120), z = r2(-140, 160), pad = pick([0, 2]), inset = pick([0, 1.8]);
    add('floor', [pt ?? null, xa, now, x, z, pad, inset], { on: B.onFloor(x, z, xa, now, pad, plan), clamp: B.clampToFloor(x, z, xa, now, inset, plan) });
  }
}
for (const lv of [-5, 0, 1, 1.9, 30, 60, 61, 999, NaN, Infinity]) add('lv', [lv], { clamp: B.clampLv(lv), dps: B.dpsRef(lv), heal: B.healRef(lv) });
for (const n of [-3, 0, 1, 2, 3, 5, 8, 13, 17, 100, Infinity]) add('counts', [n], {
  crystal: B.crystalCountFor(n), harrier: B.harrierCountFor(n), sapper: B.sapperCountFor(n), bearer: B.bearerCountFor(n),
  vanguard: B.vanguardCountFor(n), brand: B.brandCountFor(n),
});
const LVS = [[], [1], [10, 20, 30], [60, 60, 60, 60, 1], [5.5, 0, 99]];
for (const lvs of LVS) for (const n of [0, 1, 3, 7]) add('hp', [lvs, n], {
  crystal: B.crystalHpFor(lvs, n), harrier: B.harrierHpFor(lvs), team: B.hostTeamHpFor(B.SAPPER_TEAM_S, lvs, n), tithe: B.titheHpFor(lvs),
});
const prof = (P) => ({
  md: P.md, el: P.el, size: P.size, bossR: P.bossR, bossH: P.bossH, hpX: P.hpX, shieldMs: P.shieldMs, hitX: P.hitX, dmgX: P.dmgX,
  threatPick: P.threatPick, threatDecay: P.threatDecay, feed: P.feed, feedsMax: P.feedsMax, echo: P.echo, legion: P.legion,
  trialsLine: P.trialsLine, half: P.half ?? null,
  atk: Object.fromEntries(Object.entries(P.atk).map(([k, l]) => [k, { r: l.r ?? null, phase: l.phase, el: l.el, name: l.name, pool: l.pool, pct: l.pct, base: l.base }])),
});
for (const [mi, md] of MDS.entries()) {
  add('profile', [md], prof(B.fightProfile(md)));
  for (const [half, sd] of mi < 8 ? [[undefined, false], [1, false], [0, true], [1, true]] : []) {
    add('profileOf', [md, half ?? null, sd], { of: prof(B.profileOf({ md, half, sd: sd ? {} : undefined })), flame: prof(B.flameProfileOf({ md, half, sd: sd ? {} : undefined })) });
  }
}
for (const A of B.ATTACK_BY_ID) for (const ph of [1, 2, 3, 4]) add('windupOf', [A.id, ph], B.windupOf(A, ph));
for (const a of [-10, -Math.PI, 0, 3, Math.PI, 7, 100, -0.0001]) add('wrapYaw', [a], B.wrapYaw(a));
for (const [x, z, c] of [[0, 0, 0], [30, 0, 0], [-68, 10, 1], [-200, -200, 2], [5, 5, 5]]) add('keepInCourt', [x, z, 16, c], B.keepInCourt(x, z, 16, B.COURTS[c]));
for (const pt of PTS.slice(0, 9)) add('finalCourt', [pt ?? null], { final: B.finalCourt({ pt }), sunders: B.sunders({ pt }) });
for (const ph of [-1, 0, 1, 2, 3, 4, 2.7, NaN]) add('courtOfPhase', [ph], B.courtOfPhase(ph));
for (const [hp, max, idle] of [[50, 100, null], [0, 0, 0.4], [0, 0, null], [0, 0, NaN], [10, -1, 0.2]]) add('standsAt', [hp, max, idle], B.standsAt({ hp, max, idle }));
for (const [d, s, st] of [[0, 100, 0], [2, 100, 0], [1.99, 100, 29999], [0, 0, 30000]]) add('hasPart', [d, s, st], B.hasPart({ dealt: d, share: s, stoodMs: st }));
for (const xa of [...XAS, [1, 2, 3, 4, 5, 6, 7, 8], [null, null]]) add('xaWire', [xa], B.xaWire(xa));
for (const md of [null, ['rime', 'vengeful'], ['storm']]) for (let k = -1; k < 9; k++) add('hostBlowUnder', [k, md], B.hostBlowUnder(k, B.fightProfile(md)) ?? null);
for (let k = 0; k < 30; k++) {
  const mv = rnd() < 0.2 ? null : { x: r2(-20, 20), z: r2(-20, 20), tx: r2(-20, 20), tz: r2(-20, 20), v: pick([0, 1.6, 5, -1]), at: 1000 };
  const now = pick([0, 900, 1000, 2000, 5000, 60000]);
  add('hostAt', [3, 4, mv, now], { host: B.hostAt({ x: 3, z: 4, mv }, now), boss: LK.bossAt({ x: 3, z: 4, move: mv }, now) });
}
for (const cp of [null, { at: 0, n: 0, f: 0, w: 0, s: 0 }, { at: 0, n: 2, f: 0, w: 3, s: 0 }, { at: 0, n: 2, f: 1, w: 3, s: 5 }])
  for (const atk of [null, { i: 3, a: 10, at: 5000 }, { i: 4, a: 10, at: 5000 }, { i: 3, a: 5, at: 5000 }])
    for (const now of [4000, 5000]) add('ward', [cp, atk, now], { takes: B.wardTakes(cp, atk), spent: B.captiveSpent(cp, atk, now), open: atk ? B.reckonOpen({ atk }, now) : false });
for (const atk of [{ a: 6, at: 2000, x: 0, z: 0, tg: [[10, 5]] }, { a: 9, at: 5000, x: -5, z: 3, tg: [[-68, -22]] }, { a: 0, at: 2000, x: 0, z: 0, tg: [[1, 1]] }, { a: 6, at: 2000, x: 0, z: 0, tg: [] }])
  for (const now of [0, 1349, 1350, 1700, 2000, 3000, 2999]) add('leapAt', [atk, now], B.leapAt(atk, now));
add('vgStages', [], B.VG_STAGES);
add('hostKinds', [], { kinds: B.HOST_KINDS, rise: B.HOST_RISE_MS, standing: B.HOST_STANDING_MAX, team: B.VG_TEAM_S, share: B.VG_SHARE_X, names: [...B.PHASE_NAMES] });

// ── strike ──
const ATK = (a) => {
  const A = B.ATTACK_BY_ID[a];
  const tg = A?.aim === 'players' || A?.shape === 'brand' || A?.shape === 'torment' ? Array.from({ length: 1 + Math.floor(rnd() * 3) }, () => [r2(-15, 15), r2(-15, 15)]) : [[r2(-20, 20), r2(-20, 20)]];
  const o = { i: Math.floor(r2(-5, 50)), a, at: pick([10000, 10000, NaN]), x: r2(-8, 8), z: r2(-8, 8), yw: r2(-Math.PI, Math.PI), tg };
  if (rnd() < 0.5) o.pk = tg.map((_, k) => pick(['me', 'p1', 'p2', '', `q${k}`]));
  return o;
};
const PLACES = { p1: [3, 4], p2: [-6, 2] };
const placeOf = (id) => PLACES[id] ?? null;
const PROFS = [null, ['rime', 'colossal', 'vengeful'], ['storm', 'scarring', 'echoing'], ['venom', 'favoured']];
for (let k = 0; k < 480; k++) {
  const a = k < 20 ? k % 20 : Math.floor(rnd() * 20) - (rnd() < 0.03 ? 5 : 0);
  const atk = ATK(a);
  const md = pick(PROFS), P = B.fightProfile(md);
  const px = r2(-25, 25), pz = r2(-25, 25);
  const now = pick([9000, 10000, 10050, 10150, 10300, 10500, 11000, 13000, 16000, 17000]);
  const prev = pick([-Infinity, now - 16, now - 400, 9000]);
  const me = pick(['me', 'p1', null]);
  const others = [[r2(-15, 15), r2(-15, 15)], null, [r2(-15, 15), r2(-15, 15)]];
  add('strike', [atk, md, px, pz, now, prev, me, others], {
    inAttack: S.inAttack(atk, px, pz, P), verdict: S.strikeVerdict(atk, px, pz, now, prev, P), pools: S.landingPools(atk, P),
    head: S.chargeHead(atk, now), charge: S.chargeStrikes(atk, px, pz, now, prev, P), wheel: S.wheelStrikes(atk, px, pz, now, prev, P),
    spokes: S.spokeLanes(atk), blades: S.wheelBlades(atk, now), angle: S.wheelAngle(atk, now), spin: S.wheelSpin(atk),
    wedges: S.inWedges(atk, px, pz), blow: S.blowOf(atk, P), tele: S.telegraphAt(atk, pick([1, 3]), now) && S.telegraphAt(atk, 3, now),
    marked: S.markedVerdict(atk, now), markedMe: S.markedMe(atk, me), at0: S.markedAt(atk, 0, me, [px, pz], placeOf), at1: S.markedAt(atk, 1, me, null, placeOf),
    chain: S.chainHolds(atk, px, pz), pull: S.chainPull(atk, px, pz, 18), brand: S.brandOn(atk, me, px, pz, placeOf, P),
    torment: S.tormentShare(atk, me, px, pz, placeOf, others, P), isMarked: S.isMarkedBlow(B.ATTACK_BY_ID[a]),
  });
}
for (let k = 0; k < 120; k++) {
  const atk = rnd() < 0.1 ? null : { at: pick([5000, NaN]), x: r2(-5, 5), z: r2(-5, 5) };
  const kind = Math.floor(r2(-1, 9)), px = r2(-6, 6), pz = r2(-6, 6), now = pick([3000, 4999, 5000, 5100, 5300, 5700, 9000]);
  add('host', [atk, kind, px, pz, now], { verdict: S.hostVerdict(atk, kind, px, pz, now), tele: S.hostTelegraphAt(atk, kind, now) });
}
for (let k = 0; k < 60; k++) {
  const bx = r2(-30, 30), bz = r2(-30, 30), px = r2(-30, 30), pz = r2(-30, 30), yaw = pick([r2(-4, 4), NaN, 0]);
  add('gaze', [bx, bz, px, pz, yaw], S.gazeHolds(bx, bz, px, pz, yaw));
}
for (const [d, l, h] of [[1, 16, 1.75], [10, 16, 1.75], [16.5, 16, 1.75], [17.7, 16, 1.75], [0.5, 16, 1.75]]) add('wheelSlack', [d, l, h], S.wheelSlack(d, l, h));
for (const [pct, mh, base] of [[0.45, 100, 12], [9.99, 50, 0], [0, 0, 0], [0.1, -5, -3], [0.333, 77, 1.5]]) add('strikeDamage', [pct, mh, base], S.strikeDamage(pct, mh, base));
for (const [dmg, sv] of [[50, 30], [50, 130], [50, -1], [33, 33.3]]) add('savedShare', [dmg, sv], S.savedShare(dmg, sv));
for (let k = 0; k < 20; k++) {
  const pools = [{ x: 0, z: 0, r: 3, from: 100, until: 6100 }, { x: 5, z: 5, r: 5, from: 200, until: 9200 }];
  const px = r2(-5, 10), pz = r2(-5, 10), now = pick([50, 150, 300, 6100, 9000, 9300]);
  add('poolUnder', [pools, px, pz, now], S.poolUnder(pools, px, pz, now));
}
for (let k = 0; k < 40; k++) {
  const p = [r2(-5, 5), r2(-5, 5), r2(-5, 5), r2(-5, 5), r2(-5, 5), r2(-5, 5)];
  if (k === 0) p.splice(2, 4, 1, 1, 1, 1);
  add('segmentDistance', p, S.segmentDistance(...p));
}

// ── rite ──
for (const n of [...DAYS, 100_000_401, 300_000_402]) add('rite', [n], {
  offset: R.riteOffset(n), local: R.riteLocalOf(n), native: R.riteNativeOf(n, 120, 300), window: R.riteWindow(n),
  faithful: R.riteFaithfulOf(n), tag: R.riteKillTag(n, 120, 300),
});
for (const n of [400, 401, 100_000_401]) {
  const t = L.gateTimes(n);
  for (const now of [t.omenAt - 1, t.omenAt, t.openAt - 1, t.openAt, t.openAt + 1999, t.openAt + 2000, t.wrathAt - 1, t.wrathAt, t.wrathAt + 9999, t.wrathAt + 10000])
    for (const fell of [null, t.openAt + 100]) add('riteTime', [n, now, fell], { holds: R.riteHolds(n, now), heard: R.riteHeard(n, now), stands: R.riteStands(n, now, fell), cage: R.cageStands(n, now) });
}
for (const n of [400, 401, 777]) {
  const want = {};
  for (const m of R.riteFaithfulOf(n)) if (!m.summoner) want[m.career] = (want[m.career] ?? 0) + 1;
  const less = { ...want }; const k0 = Object.keys(less)[0]; less[k0] -= 1;
  const frac = { ...want }; frac[k0] += 0.5;
  for (const [slain, fell] of [[want, true], [want, false], [less, true], [{}, true], [null, true], [frac, true]]) add('riteRosterFell', [n, slain, fell], R.riteRosterFell(n, slain, fell));
}

// ── omen ──
add('omenLines', [], {
  omen: O.omenTimeLine({ place: 'Copperham, Daggerfall', at: '20:00' }), open: O.openTimeLine({ near: 'Copperham', at: '22:00' }),
  seal: O.sealTimeLine({ near: 'Copperham', at: '00:00' }), rite: O.riteOmenLine(), full: O.GATE_SKY_FULL_M, storm: O.GATE_STORM_RING,
});
for (let k = 0; k < 30; k++) {
  const mark = rnd() < 0.1 ? null : { cx: r2(0, 10), cy: r2(0, 10), r: 2 };
  const px = Math.floor(r2(0, 10)), py = Math.floor(r2(0, 10)), slack = pick([1, 0, 2.5]);
  add('insideGateRing', [mark, px, py, slack], O.insideGateRing(mark, px, py, slack));
}
add('gateSceneXZ', [[100, 200], [819.2, 5, -1638.4]], O.gateSceneXZ({ spot: [100, 200] }, [819.2, 5, -1638.4]));
for (const n of [400, 100_000_401]) {
  const t = L.gateTimes(n);
  for (const now of [t.omenAt - 1, t.omenAt + 1000, t.omenAt + 40000, t.riseAt - 1, t.riseAt + 60000, t.openAt + 1, t.openAt + 20000, t.openAt + 40000, t.sealAt, t.wrathAt + 2000, t.wrathAt + 20000, NaN])
    for (const fell of [null, t.openAt + 30000, t.openAt - 1])
      for (const dist of [0, 4096, 5000, 8000, 11999, 12000, NaN]) add('sky', [n, now, fell, dist], { phase: O.gateSkyPhaseWeight(t, now, fell), near: O.gateSkyNear(dist), w: O.gateSkyWeight(t, now, fell, dist) });
}
add('skyNull', [], O.gateSkyPhaseWeight(null, 0));
for (const [near, top] of [['Copperham', ['Ann']], ['Copperham', ['Ann', 'Bo']], ['Copperham', ['Ann', 'Bo', 'Cy']], [null, ['Ann', 'Bo']], ['', []], ['Copperham', null], [undefined, undefined]])
  for (const c of [0, 2]) add('fellLines', [near ?? null, top ?? null, c], { fell: O.fellLine({ near, boss: 'Valkynaz Ruhn', top }), court: O.courtFellLine({ near, boss: 'Valkynaz Ruhn', top, c }) });
for (const n of [400, 401, 402, 403, 777, 100_000_401]) {
  const t = L.gateTimes(n);
  for (const now of [t.omenAt + 1000, t.riseAt + 30000, t.openAt + 1000, t.sealAt + 1000, t.wrathAt + 1000]) for (const fell of [null, t.openAt + 500]) {
    const phase = L.gatePhase(t, now, fell);
    const cd = L.gateCountdown(t, now, phase);
    add('gateTip', ['Copperham, Daggerfall', phase, n, cd, fell], O.gateTip({ site: { place: 'Copperham, Daggerfall' }, phase, t }, cd, fell));
  }
}
// The omen machine, a gate's life frame by frame.
const SITE = (day) => ({ day, region: 17, regionName: 'Daggerfall', px: 120, py: 300, town: null, spot: L.gateSpotLocal(day), ring: L.omenRing(day, 120, 300), near: 'Copperham', place: 'Copperham, Daggerfall' });
const siteOut = (s) => (s ? { px: s.px, py: s.py, near: s.near, place: s.place, ring: s.ring, spot: s.spot } : null);
for (const [lane, fellOff, readyFrom, settle, noSite, broken] of [[0, null, 0, 0, false, false], [0, 30000, 0, 1500, false, true], [1, null, 0, 0, false, false], [4, 60000, 0, 1500, false, false], [0, null, 0, 0, true, false], [0, null, 3, 1500, false, false], [8, -100, 0, 0, false, false]]) {
  const base = L.gateAt(EPOCH + 66 * 24 * H, lane);
  const steps = [base.omenAt - 5000, base.omenAt, base.omenAt + 10, base.omenAt + 1600, base.riseAt + 5, base.riseAt + 25000, base.openAt + 1, base.openAt + 2, base.sealAt + 1000, base.sealAt + 7000, base.sealAt + 8000, base.wrathAt + 100, base.wrathAt + 5000, base.wrathAt + 11000];
  let i = 0, now = steps[0];
  const fellAt = fellOff == null ? null : base.openAt + fellOff;
  const said = [];
  const omen = O.createGateOmen({
    now: () => now, site: (d) => (noSite ? null : SITE(d)), say: (text, day) => said.push([text, day]),
    localTime: (m) => `${Math.floor((m % 1440) / 60)}:${String(m % 60).padStart(2, '0')}`,
    fellAt: (d) => (d === base.day && fellAt != null && now >= fellAt ? fellAt : null),
    ready: () => i >= readyFrom, settleMs: settle, riteBroken: () => broken, lane,
  });
  const frames = [];
  for (i = 0; i < steps.length; i++) {
    now = steps[i];
    const before = said.length;
    const c = omen.frame();
    const mm = omen.mapMark();
    const st = omen.standing();
    const sky = omen.sky([100, 0, -50], (px, py) => [px * 10, 0, py * -10]);
    frames.push({ now, c: c && { day: c.t.day, phase: c.phase, site: siteOut(c.site) }, said: said.slice(before), mark: mm, standing: st && { ...st, t: { ...st.t } }, sky, cage: omen.cageSite() && { ...omen.cageSite() } });
  }
  add('omenRun', [lane, fellOff, readyFrom, settle, noSite, broken, steps], frames);
}

// ── site ──
const W = 1000;
const bayMaps = {
  regionCount: 4,
  getRegion: (r) => (r === 2 ? null : { mapTable: BAY_ROWS[r], mapNames: BAY_ROWS[r].map((_, i) => (i === 1 ? '' : `Town${r}-${i}`)) }),
  getClimateIndex: (x, y) => ((x * 7 + y * 3) % 23 === 0 ? 223 : 230),
  getPoliticIndex: (x, y) => ((x + y) % 41 === 0 ? 64 : 128 + Math.floor(x / 100)),
  getRegionIndexAt: (x, y) => Math.floor(x / 100) + (y >= 250 ? 30 : 0),
  baseLocationCount: (r) => (r === 3 ? 2 : 99),
};
const BAY_ROWS = [
  [{ mapId: 300 * W + 120, locationType: 0 }, { mapId: 302 * W + 130, locationType: 1 }, { mapId: 305 * W + 126, locationType: 7 }, { mapId: (1 << 20) + 310 * W + 140, locationType: 2 }],
  [{ mapId: 100 * W + 520, locationType: 2 }, { mapId: 104 * W + 528, locationType: 0 }, { mapId: 499 * W + 999, locationType: 0 }],
  [],
  [{ mapId: 260 * W + 905, locationType: 1 }, { mapId: 262 * W + 910, locationType: 0 }, { mapId: 266 * W + 915, locationType: 0 }],
];
const heightAt = (x, y) => (x * 31 + y * 17) % 256;
const spawnTrue = [];
for (const rows of BAY_ROWS) for (const row of rows) {
  const id = (row.mapId >>> 0) & 0xfffff, px = id % 1000, py = Math.floor(id / 1000);
  for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) if (spawnsDungeon(WORLD_SALT, px + dx, py + dy)) spawnTrue.push((py + dy) * W + px + dx);
}
const bayIn = { rows: BAY_ROWS, spawn: [...new Set(spawnTrue)].sort((a, b) => a - b) };
for (const heights of [false, true]) {
  const scan = SI.scanGatePixels(bayMaps, { heightAt: heights ? heightAt : null });
  const byRegion = Object.fromEntries([...scan.byRegion].map(([r, l]) => [r, [...l]]));
  const townAt = []; for (let p = 0; p < scan.townAt.length; p++) if (scan.townAt[p] >= 0) townAt.push([p, scan.townAt[p]]);
  add('bayScan', [bayIn, heights], { byRegion, towns: scan.towns, townAt, regions: SI.gateRegions(scan) });
  const sc = { byRegion: scan.byRegion, towns: scan.towns, townAt: scan.townAt };
  for (const d of [...DAYS.slice(0, 8), 100_000_401]) add('findGateSite', [bayIn, heights, d, REGION_NAMES], SI.findGateSite(d, sc));
}
// A scan in slices is the scan at once.
{
  const s = SI.gateScanner(bayMaps, { heightAt });
  let steps = 0, out = null, n = 0;
  while (!(out = s.step(() => ++n % 37 !== 0))) steps++;
  add('bayScanSlices', [bayIn], { steps, regions: SI.gateRegions(out), progress: s.progress() });
}
for (const [pol, cl, by] of [[128, 230, 10], [189, 230, 10], [190, 230, 10], [233, 230, 10], [64, 230, 10], [130, 223, 200], [130, 230, 3], [130, 230, 4], [130, 230, 3.4]])
  add('bayLaws', [pol, cl, by], { claimed: SI.politicClaimed(pol), sea: SI.gateSeaPixel(cl, by) });
// A theatre past the Bay (Skyrim's, theatre 3), its ground made up of formulas both sides can run.
const TOWNS = [
  { name: 'Riverwood', px: 1400, py: -300, area: 0, type: 0 }, { name: 'Ivarstead', px: 1406, py: -296, area: 0, type: 2 },
  { name: '', px: 1500, py: -340, area: 0, type: 1 }, { name: 'Camp', px: 1450, py: -320, area: 0, type: 9 },
  { name: 'Edge', px: 8190, py: 8190, area: 0, type: 0 }, { name: 'Bayside', px: 600, py: 200, area: 0, type: 0 },
];
for (const t of TOWNS) t.area = t.px < 1000 ? 17 : 62 + 2 + 16 * (Math.floor((t.py + 8192) / 96) * Math.ceil(16384 / 96) + Math.floor((t.px + 8192) / 96));
const tw = {
  placeAt: (x, y) => (x * 13 + y * 7) % 29 === 0 || TOWNS.some((t) => t.px === x && t.py === y),
  inTheatre: (x, y) => x > -50,
  areaAt: (x, y) => (x < 1000 ? 17 : (x + y) % 53 === 0 ? -1 : 62 + 2 + 16 * (Math.floor((y + 8192) / 96) * Math.ceil(16384 / 96) + Math.floor((x + 8192) / 96))),
  wet: (x, y) => (x * 5 + y * 11) % 19 === 0,
};
const blocked = [];
for (const t of TOWNS) for (let dy = -4; dy <= 4; dy++) for (let dx = -4; dx <= 4; dx++) {
  const x = t.px + dx, y = t.py + dy;
  if (onGhostfence(x, y) || redMountainLavaIn(x, y) || spawnsDungeon(WORLD_SALT, x, y)) blocked.push(worldPixelKey(x, y));
}
const tIn = { towns: TOWNS, blocked: [...new Set(blocked)] };
for (const theatre of [3, 9]) {
  const scan = TS.scanTheatreGate({ towns: TOWNS, ...tw, theatre });
  const byArea = Object.fromEntries([...scan.byArea].map(([a, l]) => [a, [...l]]));
  const areas = TS.theatreGateAreas(scan);
  const names = {};
  for (const a of [...scan.byArea.keys(), ...TOWNS.map((t) => t.area)]) names[a] = areaName(a);
  add('theatreScan', [tIn, theatre], { byArea, towns: scan.towns, townOf: [...scan.townOf].sort((a, b) => a[0] - b[0]), areas });
  for (const n of [L.gateNumber(400, theatre), L.gateNumber(401, theatre), L.gateNumber(777, theatre), L.gateNumber(1234, theatre)])
    add('findTheatreGateSite', [tIn, theatre, n, names], TS.findTheatreGateSite(n, scan));
  const s = TS.theatreGateScanner({ towns: TOWNS, ...tw, theatre });
  let k = 0, steps = 0;
  while (!s.step(() => ++k % 5 !== 0)) steps++;
  add('theatreSlices', [tIn, theatre], { steps, progress: s.progress() });
}

// ── score ──
for (const nm of ['C4', 'D4', 'A0', 'C#4', 'Db4', 'Bb1', 'G#4', 'B-1', 'C-1', 'E#4', 'Cb4', 'H4', 'C10', 'c4', '', 'Bb', 'F#3'])
  add('midiNote', [nm], (() => { try { return SC.midiNote(nm); } catch { return null; } })());
const ev = (e) => [e.tick, e.type === 'noteOn' ? 0 : e.type === 'programChange' ? 1 : 2, e.channel, e.note ?? e.program ?? e.controller, e.velocity ?? e.value ?? 0, e.duration ?? 0];
const songs = SC.gateScoreSongs();
for (const k of ['war1', 'war2', 'war3', 'fell']) {
  const s = songs[k];
  add('song', [k], { name: s.name, press: s.press, bpm: s.beatsPerMinute, spt: s.secondsPerTick, dur: s.durationTicks, seamless: s.seamless, level: s.level, events: s.events.map(ev) });
}
const SS = [null, { day: null }, { day: 400, phase: 1, wrathAt: 1e6 }, { day: 400, phase: 2, wrathAt: 1e6 }, { day: 400, phase: 3, wrathAt: 1e6 }, { day: 400, phase: 1, wrathAt: 100000 },
  { day: 400, phase: 2, wrath: 5000, wrathAt: 1e6 }, { day: 400, phase: 2, fell: { at: 50000 }, wrathAt: 1e6 }, { day: 401, phase: 2, fell: { at: 50000 }, wrathAt: NaN }, { day: 400, phase: 1, wrathAt: null }];
for (const s of SS) for (const now of [0, 40000, 50000, 60000, 62499, 62500, 70000]) add('courtScoreFor', [s, now], SC.courtScoreFor(s, now));
{
  const cs = SC.createCourtScore();
  const seq = [[SS[2], 1000], [SS[7], 51000], [SS[7], 60000], [SS[7], 63000], [SS[7], 64000], [SS[7], 66000], [SS[8], 66000], [null, 70000], [SS[7], 70000], [SS[3], 71000]];
  add('courtScoreRun', [seq], seq.map(([s, now]) => cs.want(s, now)));
}

// ── crowd ──
for (const v of [0, 12, 24, 6, null, '12', -1]) add('gateCrowdMax', [v], C.gateCrowdMax(v));
for (let k = 0; k < 40; k++) {
  const n = Math.floor(r2(0, 30));
  const peers = Array.from({ length: n }, (_, i) => ({ id: `p${Math.floor(r2(0, 40))}`, at: [r2(-50, 50), 0, r2(-50, 50)] }));
  const max = pick([0, 5, 12, 24]);
  const mates = new Set(peers.filter(() => rnd() < 0.15).map((p) => p.id));
  const was = new Set(peers.filter(() => rnd() < 0.3).map((p) => p.id));
  const me = [r2(-5, 5), 0, r2(-5, 5)];
  add('crowdDrawn', [peers, me, max, [...mates], [...was]], [...C.crowdDrawn(peers, me, { at: (p) => p.at, max, mate: (id) => mates.has(id), was })]);
}
{
  const crowd = C.createGateCrowd();
  const runs = [];
  for (let f = 0; f < 12; f++) {
    const peers = Array.from({ length: 20 }, (_, i) => ({ id: `p${i}`, at: [Math.sin(f + i) * 30, 0, Math.cos(f * 0.5 + i) * 30] }));
    const on = f !== 5;
    const got = crowd.cut(peers, { on, me: [0, 0, 0], at: (p) => p.at, max: 8, mate: (id) => id === 'p3' });
    runs.push({ ids: got.map((p) => p.id), shows: peers.map((p) => crowd.shows(p.id)), cuts: peers.map((p) => C.crowdCutsPeer(p.id)) });
  }
  add('crowdRun', [], runs);
}

// ── claims, receipts, link, courts ──
for (const [ans, claims] of [[{ ok: true, data: {} }, null], [{ ok: true, data: { why: 'guest' } }, null], [{ ok: true, data: {} }, { r: 1 }], [{ ok: true, data: { stones: 2 } }, { r: 1 }],
  [{ ok: false, error: 'receipt', why: 'claims' }, { x: 'rite' }], [{ ok: false, error: 'receipt', why: 'claims' }, null], [{ ok: false, error: 'receipt', why: 'signature' }, null],
  [{ ok: false, error: 'offline' }, null], [{}, null], [{ ok: 1, data: { stones: 1.5 } }, { r: 1 }]]) add('claimVerdict', [ans, claims], CL.gateClaimVerdict(ans, claims));
for (const rec of [null, {}, { closed: 0 }, { closed: 3 }, { closed: -1 }, { closed: 2.5 }, [1], 'x']) add('recordText', [rec], CL.gateRecordText(rec));
add('claimTexts', [], { rec: CL.GATE_CLAIM_TEXT.recorded(7), rite: CL.GATE_CLAIM_TEXT.rite, guest: CL.GATE_CLAIM_TEXT.guest, guestRite: CL.GATE_CLAIM_TEXT.guestRite });
const b64 = (s) => Buffer.from(s, 'utf8').toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const good = { d: 400, b: 'ruhn', s: 'acct_1234', c: 12345, x: 'dealt', i: 1_790_000_000, e: 1_790_000_000 + 604800 };
const CLAIMS = [good, { ...good, l: 30 }, { ...good, l: 0 }, { ...good, l: 1000 }, { ...good, x: 'rite', r: 1 }, { ...good, r: 1 }, { ...good, r: 2 }, { ...good, p: 3 }, { ...good, p: 8 }, { ...good, x: 'rite', p: 1 },
  { ...good, m: [1, 2, 3, 4, 1, 6] }, { ...good, m: [1, 2, 3, 4, 2, 6] }, { ...good, m: [1, 2] }, { ...good, n: 'x' }, { ...good, d: -1 }, { ...good, d: 1.5 }, { ...good, b: 'Ruhn' }, { ...good, s: 'ab' },
  { ...good, c: 2 ** 32 }, { ...good, x: 'stole' }, { ...good, e: good.i }, { ...good, e: good.i + 604801 }, { ...good, signed: 'yes' }, [], null, { ...good, m: null }];
for (const c of CLAIMS) add('receiptValid', [c], RC.receiptValid(c));
const RECEIPTS = [...CLAIMS.map((c) => `r1.${b64(JSON.stringify(c))}.`), `r1.${b64(JSON.stringify(good))}.sig`, `r2.${b64(JSON.stringify(good))}.`, `r1.${b64(JSON.stringify(good))}`, 'r1.!!!.', 'r1..', 'r1.A.', 'r1.AB.', `r1.${b64('{bad json')}.`,
  `r1.${b64(JSON.stringify({ ...good, pad: 'x'.repeat(400) }))}.`, `r1.${b64(JSON.stringify({ e: 1_790_000_000 + 604800, ...good, s: 'zz_zz' }))}.x`];
for (const r of RECEIPTS) add('readReceipt', [r], RC.readReceipt(r));
const tg = { td: 400, s: 'acct_1234', c: 77, l: 12, i: 1_790_000_000, e: 1_790_000_100 };
for (const c of [tg, { ...tg, x: 1 }, { ...tg, l: 0 }, { ...tg, td: -1 }, { ...tg, e: tg.i }, { ...tg, c: -1 }, null, [tg]]) add('titheValid', [c], TR.titheReceiptValid(c));
for (const w of ['the gate is closed', 'the gate is sealed', 'the gate is closing', 'the court is full', 'something else']) add('refusal', [w], LK.gateRefusalText(w));
add('courtWatch', [], LK.courtWatchText());
for (const c of [null, [1, 2, 3, 4, 5], [1, 2, 3], 'x']) add('captiveOfState', [c], LK.captiveOfState(c));
for (let k = 0; k < 60; k++) {
  const pt = pick(PTS.slice(0, 9));
  const xa = pick([[], [1000], [1000, 2000], [null, null, 500], [NaN]]);
  const court = pick([0, 1, 2, 3, 4, 5]);
  const from = B.COURTS[pick([0, 1, 2, 3])], to = B.COURTS[court];
  const g = { a: pick([9, 9, 9, 6]), at: 30000, x: from[0] + r2(-3, 3), z: from[1] + r2(-3, 3), tg: rnd() < 0.1 ? [] : [[to[0] + r2(-3, 3), to[1] + r2(-3, 3)]] };
  const out = LK.crossLaid({ pt, xa }, g);
  add('crossLaid', [pt ?? null, xa, g], out.xa ? Array.from({ length: out.xa.length }, (_, i) => (Number.isFinite(out.xa[i]) ? out.xa[i] : null)) : null);
}
for (const [s, now] of [[[0, 0, 0], 0], [[1, 1000, 0], 70000], [[1, 1000, 0], 30000], [[2, 0, 1], 1e9]]) add('seatLive', [s, now], CO.seatLive(s, now));
for (const c of [0, 15, 16, -1, 1.5, NaN]) add('courtOk', [c], CO.courtOk(c));

// ── activate, spoils, constants ──
{
  const gate = AG.createActivateGate();
  const seq = [];
  const inputs = [
    { down: true, now: 1 }, { down: false, now: 1.1 }, { down: true, hasReadySpell: true, now: 2 }, { down: false, hasReadySpell: true, now: 2.1 },
    { down: true, hasReadySpell: true, touchSpell: true, now: 3 }, { down: false, hasReadySpell: true, touchSpell: true, now: 3.1 },
    { paused: true, now: 4 }, { down: true, now: 4.1 }, { down: false, now: 4.2 }, { down: true, now: 4.4 }, { down: false, now: 4.5 },
    { down: true, hudBlocked: true, now: 5 }, { down: false, hudBlocked: true, now: 5.1 }, { down: true, now: 6 }, { down: false, now: 6.1 },
  ];
  for (const i of inputs) seq.push({ out: AG.activateFrame(gate, i), gate: { ...gate } });
  AG.setClickDelay(gate, 5, 10);
  seq.push({ gate: { ...gate } });
  AG.setClickDelay(gate, -1, 11);
  seq.push({ gate: { ...gate } });
  add('activateRun', [inputs], seq);
}
for (const it of [{ templateIndex: 570 }, { templateIndex: 571 }, { templateIndex: 572 }, { templateIndex: 577, group: 'UselessItems2' }, { templateIndex: 577, group: 'Gems' }, null, {}])
  add('spoilsIs', [it], { sigil: SP.isSigilStone(it), shard: SP.isWelkyndShard(it), stone: SP.isPortalStone(it), book: SP.isPortalBook(it) });
for (const n of [1, 3, 0, -2, 2.7, NaN]) add('stacks', [n], { shards: SP.welkyndShards(n).stackCount, stones: SP.portalStones(n).stackCount });
add('templates', [], [...SP.SIGIL_STONE_TEMPLATES, ...SP.WELKYND_SHARD_TEMPLATES, ...SP.PORTAL_STONE_TEMPLATES, ...SP.PORTAL_BOOK_TEMPLATES]);
for (const [mark, gift] of [[undefined, 1], [0, 1], [1, 1], [2, 1], [0.5, 1], ['1', 1]]) {
  const e = { items: [], portalGift: mark, portalBookGift: mark };
  add('gift', [mark ?? null, gift], { stones: SP.givePortalGift({ ...e }) > 0, book: SP.givePortalBookGift({ ...e }) > 0 });
}
add('consts', [], {
  GATE_DAY_MINUTES: L.GATE_DAY_MINUTES, GATE_OMEN_MINUTE: L.GATE_OMEN_MINUTE, GATE_RISE_MINUTE: L.GATE_RISE_MINUTE, GATE_OPEN_MINUTE: L.GATE_OPEN_MINUTE,
  GATE_SEAL_MINUTE: L.GATE_SEAL_MINUTE, GATE_WRATH_MINUTE: L.GATE_WRATH_MINUTE, GATE_RISE_MS: L.GATE_RISE_MS, GATE_COLLAPSE_MS: L.GATE_COLLAPSE_MS,
  GATE_SALT: L.GATE_SALT, GATE_LANES: L.GATE_LANES, GATE_LANE_SPAN: L.GATE_LANE_SPAN, GATE_LANE_STAGGER: L.GATE_LANE_STAGGER, PIXEL_M: L.PIXEL_M,
  TITHE_AFTER_MS: L.TITHE_AFTER_MS, GATE_FEEDS_MAX: M.GATE_FEEDS_MAX, COURT_R: B.COURT_R, BOSS_R: B.BOSS_R, BOSS_H: B.BOSS_H, COURT_CENTRE: B.COURT_CENTRE,
  COURTS: B.COURTS, WALK_ENDS: B.WALK_ENDS, OPENING_MS: B.OPENING_MS, SHIELD_MS: B.SHIELD_MS, PHASE_AT: B.PHASE_AT, POOLS: B.POOLS, GAZE_BLIND_MS: B.GAZE_BLIND_MS,
  SUNDER_PAIR_MS: B.SUNDER_PAIR_MS, SUNDER_SIZE: B.SUNDER_SIZE, SUNDER_KITS: B.SUNDER_KITS, CRYSTAL_R: B.CRYSTAL_R, CRYSTAL_H: B.CRYSTAL_H, RECKON_RING: B.RECKON_RING,
  RECKON_CLOSE_MS: B.RECKON_CLOSE_MS, COURT_WATCH_ASK_MS: B.COURT_WATCH_ASK_MS, POOL_TICK_MS: B.POOL_TICK_MS, VG_KIND_W: B.VG_KIND_W, CAPTIVE_RING_R: B.CAPTIVE_RING_R,
  STRIKE_LATE_MS: S.STRIKE_LATE_MS, RITE_REACH_M: R.RITE_REACH_M, RITE_FAITHFUL_MAX: R.RITE_FAITHFUL_MAX, RITE_CAREERS: R.RITE_CAREERS, RITE_SUMMONER_CAREER: R.RITE_SUMMONER_CAREER,
  RITE_SUMMONER_HEALTH: R.RITE_SUMMONER_HEALTH, RITE_WORD_MS: R.RITE_WORD_MS, RITE_GRACE_MS: R.RITE_GRACE_MS, GATE_CROWD_TIERS: C.GATE_CROWD_TIERS, GATE_CROWD_HOLD_M: C.GATE_CROWD_HOLD_M,
  GATE_CLAIMS_MAX: CL.GATE_CLAIMS_MAX, GATE_CLAIM_RETRY_MS: CL.GATE_CLAIM_RETRY_MS, GATE_COURT_FIGHTERS: CO.GATE_COURT_FIGHTERS, GATE_COURTS_MAX: CO.GATE_COURTS_MAX,
  RECEIPT_MAX: RC.RECEIPT_MAX, RECEIPT_TTL_S: RC.RECEIPT_TTL_S, TITHE_RECEIPT_MAX: TR.TITHE_RECEIPT_MAX, GATE_TOWN_MAX_PX: SI.GATE_TOWN_MAX_PX, GATE_REGION_MIN_PIXELS: SI.GATE_REGION_MIN_PIXELS,
  SCORE_STING_MS: SC.SCORE_STING_MS, SCORE_STING_LEAD_MS: SC.SCORE_STING_LEAD_MS, SCORE_TPQ: SC.SCORE_TPQ, SCORE_PROGRAMS: SC.SCORE_PROGRAMS, SCORE_CHANNELS: SC.SCORE_CHANNELS,
  SPOILS_GOLD_PER_LEVEL: SP.SPOILS_GOLD_PER_LEVEL, PORTAL_STONE_SHARDS: SP.PORTAL_STONE_SHARDS, PORTAL_GIFT_STONES: SP.PORTAL_GIFT_STONES, SIGIL_TIER: SP.SIGIL_TIER, TITHE_GOLD_PER_LEVEL: SP.TITHE_GOLD_PER_LEVEL,
  SPOILS_PORTENT_BITS: SP.SPOILS_PORTENT_BITS, GAIN_RETRY_MS: GG.GAIN_RETRY_MS, PILE_WAIT_TRIES: GG.PILE_WAIT_TRIES, TOLD: GG.TOLD.kind, OMEN_SETTLE_MS: O.OMEN_SETTLE_MS, SEAL_SAY_HOLD_MS: O.SEAL_SAY_HOLD_MS,
});

console.log(`gate: ${write('gate.json')} cases`);
