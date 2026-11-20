// The Elite Breach's and the elite foes' rules, held to the JS: client-rs/crates/dfo-events/tests/elite.rs reads
// fixtures/events/elite.json. Run: node client-rs/conformance/events/elite.mjs
import { eventCases } from './cases.mjs';
import * as L from '../../../src/net/eliteGates/egLaw.js';
import * as SH from '../../../src/net/eliteGates/egShape.js';
import * as CK from '../../../src/net/eliteGates/egClock.js';
import * as FR from '../../../src/net/eliteGates/egFragLaw.js';
import * as SP from '../../../src/net/eliteGates/egSpanLaw.js';
import * as WG from '../../../src/net/eliteGates/egWalkGraph.js';
import * as FA from '../../../src/net/eliteGates/egFair.js';
import * as PY from '../../../src/net/eliteGates/egPay.js';
import * as SL from '../../../src/net/eliteGates/egStartLaw.js';
import * as MG from '../../../src/net/eliteGates/egMight.js';
import * as VS from '../../../src/net/eliteGates/egVestige.js';
import * as LO from '../../../src/net/eliteGates/egLords.js';
import * as LG from '../../../src/net/eliteGates/egLegion.js';
import * as BO from '../../../src/net/eliteGates/egBodies.js';
import * as RU from '../../../src/net/eliteGates/egRun.js';
import * as BR from '../../../src/net/eliteGates/egBrain.js';
import * as DU from '../../../src/net/eliteGates/egDurable.js';
import * as LK from '../../../src/net/eliteGates/egLink.js';
import * as AN from '../../../src/net/eliteGates/egAnnals.js';
import * as EF from '../../../src/systems/eliteFoes.js';
import * as SPL from '../../../src/systems/eliteGates/egSpoils.js';
import * as SO from '../../../src/systems/eliteGates/spireOrrery.js';
import * as SV from '../../../src/systems/eliteGates/spireVestiges.js';
import * as WK from '../../../src/systems/eliteGates/weirKey.js';
import * as WR from '../../../src/systems/eliteGates/weirKeyRow.js';
import * as FD from '../../../src/systems/eliteGates/egFind.js';
import * as MX from '../../../src/systems/eliteGates/egMix.js';
import * as SCO from '../../../src/systems/eliteGates/egScore.js';
import { ENEMY_BASICS, isClassEnemyId } from '../../../src/characters/enemy/enemyBasics.js';
import { dungeonTier } from '../../../src/systems/dungeon/dungeonTier.js';
import { egOrreryTurns } from '../../../src/net/eliteGates/egBrain.js';

const { add, write } = eventCases();
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));
const odd = [0, -0, 1, -1, 2.5, -2.5, 1e9, -1e9, NaN, Infinity, -Infinity, 0.1, 7, 12, 25, 26, 50, 51, 75, 76, 99, 100];
// a small seeded die for the inputs (never Math.random)
let s0 = 0x2f6e2b1;
const rnd = () => ((s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296);
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const ri = (lo, hi) => Math.floor(rr(lo, hi + 1));

// ── egLaw: tables ──
add('law.tables', [], plain({
  bands: L.EG_BANDS, bandNames: L.EG_BAND_NAMES, kinds: L.EG_HALL_KINDS, variants: L.EG_VARIANTS, hallNames: L.EG_HALL_NAMES,
  objectives: L.EG_OBJECTIVES, weights: L.EG_KIND_WEIGHTS, twists: L.EG_TWISTS, twistOn: L.EG_TWIST_ON, twistNames: L.EG_TWIST_NAMES,
  twistLines: L.EG_TWIST_LINES, lords: L.EG_LORDS, bandLords: L.EG_BAND_LORDS, valk: L.EG_VALKYNAZ, champions: L.EG_CHAMPIONS,
  decrees: L.EG_DECREES, families: L.EG_DECREE_FAMILIES, proclamations: L.EG_PROCLAMATIONS, xKeys: L.EG_LAW_X_KEYS,
  step: L.EG_STEP, bandPieces: L.EG_BAND_PIECES, brink: L.EG_BRINK_HALLS, openEnds: L.EG_OPEN_ENDS, tollKinds: L.EG_TOLL_KINDS,
  fragKits: L.EG_FRAG_KITS,
}));
add('law.consts', [], plain({
  EG_SPEC: L.EG_SPEC, EG_ASCENT_LAW: L.EG_ASCENT_LAW, EG_WAYS_LAW: L.EG_WAYS_LAW, EG_HERO_LAW: L.EG_HERO_LAW, EG_DECREE_LAW: L.EG_DECREE_LAW,
  EG_PARTY_MAX: L.EG_PARTY_MAX, EG_GAME_MIN_MS: L.EG_GAME_MIN_MS, EG_RISE_MS: L.EG_RISE_MS, EG_SEALED_MS: L.EG_SEALED_MS,
  EG_ADMIT_MAX_MS: L.EG_ADMIT_MAX_MS, EG_COUNT_START_MS: L.EG_COUNT_START_MS, EG_REDOUBT_HOLD_MS: L.EG_REDOUBT_HOLD_MS,
  EG_COUNT_CAP_MS: L.EG_COUNT_CAP_MS, EG_LAST_WORD_MIN: L.EG_LAST_WORD_MIN, EG_LAST_WORD_MS: L.EG_LAST_WORD_MS, EG_REST_MS: L.EG_REST_MS,
  EG_CLOSING_COUNT_MS: L.EG_CLOSING_COUNT_MS, EG_ARRIVE_MAX_MS: L.EG_ARRIVE_MAX_MS, EG_GATHER_MS: L.EG_GATHER_MS,
  EG_CLOSING_FIGHT_MS: L.EG_CLOSING_FIGHT_MS, EG_CLOSING_SPAN_MS: L.EG_CLOSING_SPAN_MS, EG_DOOR_REACH_M: L.EG_DOOR_REACH_M,
  EG_LATE_HALLS: L.EG_LATE_HALLS, EG_LATE_ARRIVE_MS: L.EG_LATE_ARRIVE_MS, EG_TOLL_STEP: L.EG_TOLL_STEP, EG_TOLL_QUARTERS: L.EG_TOLL_QUARTERS,
  EG_TOLL_WAIVE_MS: L.EG_TOLL_WAIVE_MS, EG_WAKE_RING_MS: L.EG_WAKE_RING_MS, EG_CAST_BACK_LOSS: L.EG_CAST_BACK_LOSS,
  EG_CAST_BACK_FLOOR: L.EG_CAST_BACK_FLOOR, EG_VOID_Y: L.EG_VOID_Y, EG_ABSENT_TRIAL_MS: L.EG_ABSENT_TRIAL_MS, EG_HALL_PITCH: L.EG_HALL_PITCH,
  EG_HALL_LEN_MAX: L.EG_HALL_LEN_MAX, EG_PILLAR_UP_CM: L.EG_PILLAR_UP_CM, EG_PERCH_UP_CM: L.EG_PERCH_UP_CM, EG_SINK_LOW_CM: L.EG_SINK_LOW_CM,
  EG_WAYSTONE_EVERY_M: L.EG_WAYSTONE_EVERY_M, EG_WALL_FALL_AFTER_MS: L.EG_WALL_FALL_AFTER_MS, EG_WALL_FALL_MPS: L.EG_WALL_FALL_MPS,
  EG_BELT_MPS: L.EG_BELT_MPS, EG_VENT_WARN_MS: L.EG_VENT_WARN_MS, EG_VENT_FIRE_MS: L.EG_VENT_FIRE_MS, EG_VENT_PCT: L.EG_VENT_PCT,
  EG_LAW_UNIT: L.EG_LAW_UNIT, EG_DECREES_MAX: L.EG_DECREES_MAX, EG_OPEN: L.EG_OPEN, EG_FORK_FROM_C: L.EG_FORK_FROM_C, EG_ROAD: L.EG_ROAD,
}));
for (const k of ['eg:0123456789abcdef', 'eg:0123456789ABCDEF', 'eg:0123', 'x:0123456789abcdef', 'eg:0123456789abcdeff', ''])
  add('law.room', [k], [L.isEgRoom(k), L.egBreachOfRoom(k), L.egRoomKey(k)]);
const recs = [
  { openedAt: 1000 }, { openedAt: 1000, wokeAt: 400000 }, { openedAt: 1000, endAt: 5000, why: 'tear' }, { openedAt: 1000, endAt: 5000, why: 'home' },
  { openedAt: NaN }, { openedAt: 0, endAt: 0 },
];
for (const rec of recs) for (const now of [0, 1000, 20999, 21001, 300999, 301001, 600999, 601001, 5000, 10801000, NaN])
  add('law.phase', [rec, now], [L.egPhase(rec, now), L.egAdmits(rec, now), L.egTimes(rec)]);
const counts = [{ left: 1000, at: 0 }, { left: 1000, at: 500 }, { left: 1800000, at: 10 }, L.egCountNew()];
for (const c of counts) for (const now of [0, 400, 1000, 1500, 999999]) {
  add('law.count', [c, now], [L.egCountLeft(c, now), L.egCountRun(c, now), L.egCountHold(c, now), L.egCountOver(c, now, 1e6),
    L.egCountRedoubt(c, now, 5e5), L.egCountRedoubt(c, now, 9e9, L.egRedoubtHold(1))]);
}
for (const p of [0, 1, 2, 3, NaN, -1]) add('law.redoubtHold', [p], L.egRedoubtHold(p));
for (const ms of [0, 1, 999, 1000, 1001, 59999, 60000, 61500, 3599999, -5, NaN, 1e7]) add('law.countText', [ms], L.egCountText(ms));
for (const h of [...odd, 3, 5, 10, 11]) add('law.hall', [h], [L.egCircleOfHall(h), L.egSlotOfHall(h), L.egIsCourt(h), L.egFirstHallOf(h), L.egStartHall(h),
  L.egBandOfHall(h), L.egBandOfCircle(h), L.egDecreeCount(h), L.egDecreeRanksUp(h), L.egProclamationOf(h) ?? null, L.egSlotAt(h * 100)]);
for (const x of [-250, -251, 0, 249, 250, 251, 1000, 2000, 2250, 2251, 1234.5, NaN]) add('law.slotAt', [x], L.egSlotAt(x));
for (const [k, b] of [['yard', 0], ['yard', 1], ['yard', 3], ['rampart', 2], ['span', 0], ['nope', 3]]) add('law.variants', [k, b], L.egVariantsOf(k, b));
for (const [k, v] of [['yard', 'muster'], ['rampart', null], [null, 'winch'], ['court', 'nope'], ['nope', null], [null, null]])
  add('law.objective', [k, v], L.egObjectiveOf({ kind: k ?? undefined, variant: v ?? undefined }));
for (const dc of [[], [[10, 1]], [[10, 2], [11, 1]], [[11, 2], [10, 1], [3, 1]], [[1, 1], [1, 2]], [[19, 3]], [[20, 1]], [[1.5, 1]], [[0, 1, 2]],
  'x', null, [[15, 1], [16, 2], [17, 1], [18, 2]], [[15, 2], [17, 2], [9, 1]], Array.from({ length: 10 }, (_, i) => [i, 1])]) {
  const P = L.egFightProfile(dc);
  add('law.decrees', [dc], [L.validEgDecrees(dc), Array.isArray(dc) && dc.every((p) => Array.isArray(p)) ? L.egGeoOf(dc) : null, plain(P)]);
}
for (const seed of [1, 7, 123456789, 4294967295, 0xdeadbeef, -5, 2.5]) {
  for (const c of [0, 1, 2, 3, 4, 5, 6, 7, 10, 11, 12, 16, 17, 20, 21, 30, 45, -5]) {
    add('law.plan', [seed, c], plain([L.egCirclePlan(seed, c), L.egCirclePlan(seed, c, 7), L.egCircleOf(seed, c), L.egBossOf(seed, c)]));
  }
  add('law.tube', [seed], L.egTubeCircle(seed));
  for (const salt of [0, 1, 945180, -1, 2 ** 32 + 3]) add('law.seed', [seed, salt], L.egSeed(seed, salt));
}
for (const k of ['hound', 'twins', 'garoth', 'nope', '']) add('law.lordCard', [k], L.egLordCard(k));
for (const d of [0, 5, 45, 90, 135, 180, 225, 270, 315, 360, -45, 725, 3, 92.5, 1e10]) {
  let s, c; try { s = L.lawSin(d); } catch { s = 'throw'; } try { c = L.lawCos(d); } catch { c = 'throw'; }
  add('law.sin', [d], [s, c]);
}
for (const n of [0, 1, 2, 3, 4, 15, 16, 17, 99, 100, 101, 1e6, 123456789, 2.9, -4, NaN]) add('law.isqrt', [n], L.lawIsqrt(n));
const vents = [{ x: 1, z: 2, d: 4, halfW: 3, cycle: 6000, phase: 1500 }, { x: 0, z: 0, d: 2, halfW: 2, cycle: 3000, phase: 0 }];
for (const v of vents) for (const [w, n] of [[0, 5], [1000, 500], [1000, 1000], [1000, 4500], [1000, 5200], [1000, 5900], [1000, 7400], [1000, 99999], [NaN, 5]])
  add('law.vent', [v, w, n], L.egVentAt(v, w, n));
for (const v of vents) for (const [x, z] of [[1, 2], [4, 4], [4.01, 2], [-2, 0], [0, 1]]) add('law.inVent', [v, x, z], L.egInVent(v, x, z));
for (const [spec, w, n] of [[{ variant: 'fallingwall', walk: { z0: 5 } }, 1000, 30000], [{ variant: 'fallingwall', walk: { z0: 5 } }, 1000, 2000],
  [{ variant: 'fallingwall', walk: { z0: 5 } }, 0, 30000], [{ variant: 'siege', walk: { z0: 5 } }, 1000, 30000], [{ variant: 'fallingwall' }, 1000, 30000]])
  add('law.wall', [spec, w, n], L.egWallFallenZ(spec, w, n));
// ── EG_TEXT ──
const T = L.EG_TEXT, txt = {};
for (const [k, v] of Object.entries(T)) txt[k] = typeof v === 'function' ? v('A', 'B') : v;
txt.wagerNone = T.wager('');
add('law.text', [], plain(txt));

// ── hall floors ──
const tri = [[0, 0], [10, 0], [0, 10]];
const sq = [[-5, -5], [5, -5], [5, 5], [-5, 5]];
const concave = [[0, 0], [10, 0], [10, 10], [5, 3], [0, 10]];
const specs = [
  { law: 9, kind: 'span', fl: [{ t: 'p', poly: sq, y: 0 }, { t: 'd', x: 20, z: 0, r: 4, y: 5 }, { t: 'l', ax: 0, az: 20, bx: 10, bz: 30, hw: 1.5 }],
    arrive: { x: 0, z: -20, r: 3 }, end: { x: 0, z: 40, r: 3, y: 2 }, islands: [{ x: 30, z: 30, r: 2, y: 1 }], discs: [{ x: -20, z: 0, r: 2, role: 'pillar' }, { x: -30, z: 0, r: 2 }],
    steps: [{ i: 0, kind: 'drift', x: 0, y: 0, z: 50, w: 3, d: 2.4, amp: 2, period: 4, phase: 0.5 }, { i: 1, kind: 'rail', x: 3, y: 1, z: 60, w: 3, d: 3, amp: 1.5, period: 3, phase: 0 },
      { i: 2, kind: 'drum', x: 0, y: 2, z: 70, w: 3, d: 3, amp: 1, period: 5, phase: 1 }, { i: 7, kind: 'drift', x: 0, y: 0, z: 80, w: 3, d: 3, amp: 1, period: 2, phase: 0 }],
    alcoves: [{ x: 5, z: 1, y: 0 }], x0: 1500, variant: 'fallingwall', walk: { z0: 3 } },
  { v: 6, kind: 'yard', fl: [{ t: 'p', poly: concave }, { t: 'd', x: 0, z: 0, r: 6 }], arrive: { x: 0, z: 0, r: 2 }, x0: 0 },
  { law: 10, kind: 'court', fl: [{ t: 'd', x: 0, z: 0, r: 12, y: 0 }, { t: 'd', x: 0, z: 0, r: 5, y: 6 }],
    discs: [{ x: 0, z: 0, r: 12, y: 0 }], alcoves: [{ x: 0, y: 0, z: 12 }, { x: 11.7, y: 0, z: 2.6 }, { x: 3, y: 5, z: 11 }],
    frags: [{ cls: 'chamber', x: 0, z0: -20, z1: 20 }], end: { x: 0, z: 10, r: 2 } },
  { law: 10, kind: 'court', fl: [], discs: [{ x: 0, z: 0, r: 12, y: 0 }], alcoves: [{ x: 11.7, y: 0, z: 2.6 }] },
];
const pts = [[0, 0], [4.9, 4.9], [5.5, 0], [6, 6], [20, 3.9], [20, 4.5], [5, 25], [5, 27], [-20, 0], [30, 30], [3, 9], [5, 5], [5, 8], [0, 40], [2, 38], [0, -20], [11, 2]];
for (const [i, spec] of specs.entries()) {
  for (const [x, z] of pts) for (const y of [NaN, 0, 4, 5.4, 6]) {
    const fv = WG.egFightView(spec);
    const pi = L.egFightPieceAt(spec, x, z, 0, y);
    add('floor.at', [i, x, z, y], [L.egOnFight(spec, x, z, 0, y), L.egOnFight(spec, x, z, 1, y), L.egOnFight(spec, x, z, -1, y), pi ? spec.fl.indexOf(pi) : null,
      L.egKeepOnFight(spec, x, z, 0.5, y), L.egKeepOnFight(spec, x, z, 0, y), L.egAtDoor(spec, x, z, y), L.egAtDoor(spec, x, z, y, 1), L.egOnArrive(spec, x, z, 1, y),
      WG.egFeetY(spec, y), WG.egStoreyY(fv, x, y, z), ((g) => (g ? fv.fl.indexOf(g) : null))(WG.egGroundAt(fv, x, y, z, 0.3)),
      ((g) => (g ? fv.fl.indexOf(g) : null))(FA.egFightFloorAt(fv, x, Number.isFinite(y) ? y : 0, z)),
      L.egStampFloors(spec, ['d', x, z, 3], y), L.egStampFloors(spec, ['l', x, z, 9, 9, 2], y, 0), L.egStampFloors(spec, ['a'], y), L.egStampFloors(spec, null, y),
      FA.egBlowLandsOn(spec, { y: 0, s: [['d', x, z, 3]] }, x, y, z), FA.egBlowLandsOn(spec, { y: 6, s: [['d', 0, 0, 3]] }, x, y, z),
      FA.egBlowLandsOn(spec, { y: 6, on: ['a'], s: [] }, x, y, z), BO.egStruckOff(fv, { role: 2, x: 30, y: NaN, z: 30, r: 1 }, x, y, z), BO.egStruckOff(fv, null, x, y, z)]);
  }
  add('floor.view', [i], plain(WG.egFightView(spec).fl));
  for (const k of [0, 1, 3, 7, 8, 15, 16, 24, 31]) for (const d of [{ x: 0, z: 0, r: 12, y: 0 }, { x: 0, z: 0, r: 5, y: 6 }])
    add('floor.ringWalls', [i, d, k], WG.egRingSideWalls(spec, d, k));
  for (const t of [0, 0.3, 1, 2.2, 7.5]) for (const [x, y, z] of [[0, 0, 50], [1.5, 0.2, 50], [3, 1, 60], [0, 2.5, 70], [10, 0, 50], [0, 0, 80]]) {
    const pl = FA.egRideOf(spec, x, y, z, t);
    add('floor.ride', [i, x, y, z, t], [pl, pl ? FA.egRideAt(spec, pl, t) : null, FA.egRideAt(spec, [7, 0, 0, 0], t), FA.egRideAt(spec, [3, 0, 0, 0], t)]);
  }
}
for (const [x, z] of [[1, 1], [10, 10], [5, 5], [5, 4], [5, 2], [-1, 5], [11, 5], [5, 10.5]]) for (const poly of [tri, sq, concave]) {
  add('shape.poly', [poly, x, z], [SH.egPolyIn(poly, x, z), SH.egPolyIn(poly, x, z, 0.6), SH.egPolyEdgeDist(poly, x, z), SH.egPolyDist(poly, x, z),
    SH.egPolyKeep(poly, x, z), SH.egPolyKeep(poly, x, z, 1)]);
}
const zones = [{ from: 0, until: 1000, s: ['r', 0, 0, 5, 10], kind: 'void' }, { from: 0, until: 1000, s: ['l', 0, 0, 0, 20, 2], kind: 'haven' },
  { from: 500, until: 2000, s: ['d', 20, 0, 4], kind: 'void', y: 5 }];
for (const [x, z] of [[6, 0], [0, 7], [0, 12], [20, 0], [0, 3]]) for (const t of [-1, 0, 600, 1000, 1999]) for (const y of [NaN, 5, 0])
  add('floor.rim', [zones, x, z, t, y], L.egRimCastsBack(zones, x, z, t, y));
const trail = [[100, 1, 0, 1, 3], [200, 2, 0, 2, 3], [400, 3, 0, 3, 4, 1]];
for (const t of [0, 100, 150, 200, 399, 400, 1000, 700, 99, -300]) add('floor.trail', [trail, t], [FA.egTrailAt(trail, t), FA.egTrailAfter(trail, t), FA.egTrailNear(trail, t),
  FA.egTrailReady(trail, t, t + 500), FA.egTrailReady(trail, t, t + 900), FA.egTrailAt([], t), FA.egTrailReady([], t, t + 1)]);
add('floor.consts', [], plain({ EG_RING_DOOR: WG.EG_RING_DOOR, EG_HOLD: FA.EG_HOLD, EG_POSE_WAIT_MS: FA.EG_POSE_WAIT_MS, EG_POSE_NEAR_MS: FA.EG_POSE_NEAR_MS,
  EG_TS_LAG_MAX_MS: FA.EG_TS_LAG_MAX_MS, EG_TRAIL_MS: FA.EG_TRAIL_MS, EG_RIDE_DOWN_M: FA.EG_RIDE_DOWN_M, EG_RIDE_UP_M: FA.EG_RIDE_UP_M }));

// ── egShape ──
const shapes = [['d', 0, 0, 3], ['l', 0, 0, 10, 0, 4], ['c', 0, 0, 0.5, 6, 90], ['c', 1, 1, -3, 8, 200], ['r', 0, 0, 2, 5], ['a'], ['h', 0, 0, 2, 5, 5, 1], ['q', 1, 2], null,
  ['d', 500, 0, 3], ['d', 0, 0, 90], ['r', 0, 0, 5, 2], ['h', 0, 0], ['c', 0, 0, 5, 6, 90], ['l', 0, 0, 1, 1, 0.05], ['d', 0, 0, NaN]];
for (const s of shapes) {
  add('shape.one', [s], [SH.egStampOk(s), SH.egStampOk(s, 1000), SH.egEscapeM(s), SH.egWidthOf(s), SH.egWidthOk(s), SH.egWindupFloorMs(s)]);
  for (const [x, z] of [[0, 0], [1, 1], [2.9, 0], [0, 3.1], [5, 1.9], [3, 3], [0.3, 0.1], [-2, -2], [4, 0], [NaN, 0], [5, 5.5]]) add('shape.in', [s, x, z], SH.egInShape(s, x, z));
}
for (const [r, a] of [[6, 90], [6, 180], [10, 30], [10, 359], [4, 0]]) add('shape.cone', [r, a], SH.coneInscribed(r, a));
for (const m of [0, 1, 12.5, 100]) add('shape.errand', [m], SH.egErrandMs(m));
for (const a of [[1.234, 5.678, 2.005], [-1.005, 2.675, 0.125]]) add('shape.make', a, [SH.shDisc(...a), SH.shLane(...a, 4.444, 1.115), SH.shLaneAt(a[0], a[1], a[2], 10, 3),
  SH.shCone(a[0], a[1], a[2] * 4, 6.006, 89.5), SH.shCone(a[0], a[1], -7, 6, 90.5), SH.shRing(...a, 9.999), SH.shAll(), SH.shOut([a, [1, 2, 3.333]])]);
const blowsIn = [
  { i: 1, s: [['d', 0, 0, 3]], at: 2000, wu: 100, p: 0.2 }, { i: 2, o: 9, s: [['l', 0, 0, 10, 0, 4], ['r', 5, 5, 2, 6]], at: 3000, wu: 2000, p: 0.1, ch: 1, nm: 'X', el: 'fire', sp: 500 },
  { i: 3, s: [['a']], at: 1000, wu: 500, p: 0.3, on: ['a', 'b'], ol: 1234.5 }, { i: 4, s: [['c', 5, 5, 0, 8, 60]], at: 1500, wu: 0, p: 0.1, on: [], ol: 99999, pu: 2 },
  { i: 5, s: [['h', 0, 0, 2]], at: 900, wu: 300, p: 0.1, b: 2 }, { i: 0, o: 4, s: [['d', 30, 30, 2]], at: 1500, wu: 50, p: 0.1 },
];
const blows = blowsIn.map((b) => SH.egBlowOf(b));
add('shape.blowOf', [blowsIn], plain([blows, blows.map((b) => [SH.egBlowFrom(b), SH.egBlowOutlineFrom(b)]), SH.egChainGapMs(100, [['d', 0, 0, 3]]),
  SH.egChainGapMs(5000, null), SH.egFloorWindup(10, [['d', 0, 0, 3], ['l', 0, 0, 1, 1, 6]]), SH.egFloorWindup(10, [['d', 0, 0, 3]], true)]));
for (const b of blows) for (const [x, z] of [[0, 0], [5, 5], [20, 20]]) for (const now of [0, 1000, 1500, 2000, 2400, 2401, 3000, 3600, 3901]) for (const sub of [null, 'a', 'c'])
  add('shape.verdict', [b, x, z, now, sub], SH.egBlowVerdict(b, x, z, now, 400, sub));
add('shape.verdictNone', [], [SH.egBlowVerdict(null, 0, 0, 0), SH.egBlowVerdict({ at: NaN }, 0, 0, 0)]);
for (const me of [null, [0, 0], [5, 5], [29, 29]]) for (const now of [0, 1200, 2500]) for (const max of [24, 3])
  add('shape.order', [blows, me, now, [4], max, [2]], SH.egShapeOrder(blows, me, now, { lords: new Set([4]), max, aimedAt: (b) => [2].includes(b.i) }).map((b) => b.i));
add('shape.consts', [], [SH.EG_ESCAPE_MPS, SH.EG_REACT_S, SH.EG_WIDTH_MIN, SH.EG_SHAPES_DRAWN_MAX, SH.EG_STAMPS_MAX, SH.EG_BLOWS_MAX, SH.EG_CHAIN_PAD_MS, SH.EG_CHAIN_MIN_MS, SH.EG_OUTLINE_MAX_MS]);

// ── egClock: a scripted session ──
{
  const C = CK.egClockNew(), log = [];
  const walls = [0, 10, 250, 260, 500, 760, 1000, 1001, 31000, 31250, 40000];
  for (const w of walls) {
    const c = CK.egClockDue(C, w);
    log.push(['due', w, c]);
    if (c != null && c % 3 !== 0) log.push(['heard', c, CK.egClockHeard(C, c, 5e9 + w * 1.5, w + (c % 5) * 37)]);
    log.push(['heard-stale', CK.egClockHeard(C, 999, 5, w)], ['offset', CK.egClockOffset(C)], ['half', CK.egClockHalfRtt(C)]);
  }
  for (const c of [3, 6, 9]) log.push(['late', c, CK.egClockHeard(C, c, 5e9, 46000)]);
  log.push(['nan', CK.egClockHeard(C, 11, NaN, 40001)], ['neg', CK.egClockHeard(C, 11, 1, 30000)]);
  add('clock.session', [walls], log);
}

// ── egFragLaw ──
add('frag.tables', [], plain({ hazards: FR.EG_HAZARDS, engines: FR.EG_ENGINES, frags: FR.EG_FRAGS, reach: FR.EG_ENGINE_REACH_M, ring: FR.EG_ECLIPSE_RING_M, slag: FR.EG_SLAG_STEP }));
const hazards = [
  { kind: 'fall', i: 1, sh: [0, 0, 10, 0], w: 3, y: 0 }, { kind: 'fall', i: 2, spots: [[1, 2], [3, 4], [5, 6]], r: 2, phase: 0.7, y: 1 },
  { kind: 'surge', i: 3, sh: [0, 0, 0, 10], w: 4, period: 4 }, { kind: 'basalt', i: 4 }, { kind: 'cascade', i: 5, lanes: [[0, 0, 5, 0], [0, 2, 5, 2], [0, 4, 5, 4]], w: 2 },
  { kind: 'wisp', i: 6, path: [0, 0, 5, 3], period: 12, phase: 1 }, { kind: 'wisp', path: [1, 1, 2, 2] }, { kind: 'mist', i: 8, phase: 2 },
  { kind: 'hammer', i: 9, spots: [[0, 0]], r: 3 }, { kind: 'slag', i: 10, sh: [0, 0, 8, 0], w: 2, y: 0 }, { kind: 'tide', i: 11, x: 3, z: 4, r: 9 },
  { kind: 'eclipse', i: 12, x: 0, z: 0 }, { kind: 'eclipse', i: 13, x: 5, z: 5, ring: 6, phase: 3 }, { kind: 'hammerline', i: 14, sh: [0, 0, 0, 6], w: 2 }, { kind: 'nope', i: 15 },
];
for (const hz of hazards) for (const t of [0, 0.5, 3.2, 4.1, 4.5, 6.9, 7.3, 11.9, 13.5, 21.2, 39.9, 44.5, 57, 59.5, 61, 80.2, 1234.567, -3.3]) {
  let parts;
  try { parts = FR.egHazardParts(hz, t); } catch { continue; } // a spot before the clock's start: the JS throws
  const bites = parts.map((p) => [[0, 0, 0], [1, 0, 2], [3, 0.5, 0], [5, 3, 5], [9, 0, 0]].map(([x, y, z]) => FR.egHazardBites(hz, p, x, y, z)));
  add('frag.parts', [hz, t], plain([parts, bites, hz.path ? FR.egWispAt(hz, t) : null, FR.egMistAt(hz, t), hz.kind === 'eclipse' ? FR.egEclipseShafts(hz, t) : null]));
}

// ── egSpanLaw pieces ──
const steps = [
  { i: 0, kind: 'drift', x: 1, y: 0, z: 10, w: 3, d: 2.4, amp: 2, period: 4, phase: 0.5 }, { i: 1, kind: 'rail', x: 0, y: 0, z: 10, w: 3, d: 3, amp: 1.5, period: 3, phase: 0 },
  { i: 2, kind: 'beat', x: 0, y: 0, z: 10, w: 3, d: 2.6, beat: 1.2 }, { i: 3, kind: 'drum', x: 0, y: 0, z: 10, w: 3, d: 3, amp: 1, period: 5, phase: 1 },
  { i: 4, kind: 'moon', x: 0, y: 0, z: 10, w: 2.8, d: 2.2, beat: 3, period: 0, phase: 0.5 }, { i: 5, kind: 'moon', x: 0, y: 0, z: 30, w: 2.8, d: 2.2, beat: -2, period: 6, phase: 0 },
  { i: 6, kind: 'slag', x: 2, y: 0, z: 10, w: 4, d: 3, amp: 2.05, period: 20, phase: 3 }, { i: 7, kind: 'slag', x: 2, y: 0, z: 10, w: 4, d: 3, amp: 2.05, period: 0 },
  { i: 8, kind: 'pend', x: 0, y: 1, z: 10, w: 3, d: 2.6, period: 3, phase: 0.2, gap: 1.2 }, { i: 9, kind: 'vent', x: 0, y: 0, z: 10, w: 4.2, d: 4.2, period: 5, phase: 0.5 },
  { i: 10, kind: 'still', x: 0, y: 0, z: 10, w: 3, d: 2.6 }, { i: 11, kind: 'drift', x: 0, y: 0, z: 10, w: 3, d: 2.4, amp: 2, period: 0, phase: 0 },
  { i: 12, kind: 'pend', x: 0, y: 1, z: 10, w: 3, d: 2.6, period: 0 }, { i: 13, kind: 'vent', x: 0, y: 0, z: 10, w: 4, d: 4, period: 0 },
];
for (const s of steps) for (const t of [0, 0.4, 1.3, 2.39, 2.41, 3.59, 3.61, 4.4, 5.05, 7.9, 9.2, 13.3, 17.2, 19.9, 100.25, -1.7]) {
  add('span.piece', [s, t], [SP.egPieceAt(s, t), SP.egBeatAt(s, t), SP.egSlagState(s, 0, t), SP.egSlagState(s, 1, t), SP.egSlagX(s, 0), SP.egSlagX(s, 1),
    SP.egVentState(s, t), SP.egPendAt(s, t), [[0, 1, 10], [2, 1, 8.7], [-2.5, 1.5, 8.7], [0, 3, 8.7], [0, -1, 8.7]].map(([x, y, z]) => SP.egPendHits(s, t, x, y, z)),
    SP.egInVentDisc(s, 1, 10.5), SP.egInVentDisc(s, 2, 11.2), SP.egTriAt(s.amp ?? 0, s.period ?? 0, s.phase ?? 0, t), SP.egMoonBeamZ(s, t), SP.egDriftDx(s, t)]);
}
add('span.consts', [], [SP.EG_PEND_REACH, SP.EG_PEND_HALF, SP.EG_BODY_R, SP.EG_SINK_GONE_M, SP.EG_SLAG_CRUST_S, SP.EG_SLAG_SPOUTS, SP.EG_SINK_MPS, SP.EG_CRUMBLE_KINDS,
  SP.EG_VENT_R, SP.EG_VENT_TELL_S, SP.EG_PEND_CLEAR_MIN, SP.EG_SLAG_WARN_S, SP.EG_DROP_WALL_H, SP.EG_BEAT_CYCLE_S, SP.EG_BEAT_SOLID_S, SP.EG_BEAT_BLINK_S, SP.EG_CRUMBLE_DELAY_S,
  SP.EG_SPAN_RUN_MPS]);

// ── egPay, egStartLaw, egMight ──
for (const w of [...odd, 5, 10, 15, 20, 3, 4]) add('pay.w', [w], [PY.egValkRedoubt(w), PY.egSpoilsPasses(w), PY.egPanoplyIn(w), PY.egLegendaryShare(w), PY.egEmbersOf(w, true), PY.egEmbersOf(w, false)]);
for (const seed of [0, 1, 12345, 4294967295, -7, 0xdeadbeef, 2.5]) for (const pass of [0, 1, 2, -1, 3.7, NaN]) {
  add('pay.seed', [seed, pass], [PY.egPassSeed(seed, pass), PY.egPanoplyDraw(seed, pass), PY.egPanoplyHit(seed, 5, pass), PY.egPanoplyHit(seed, 7, pass)]);
}
for (const [c, n] of [[0, null], [1, '0123456789abcdef'], [4294967295, 'ffffffffffffffff'], [12, 'XYZ'], [-3, '0123456789ABCDEF'], [7, '00000000000000001']])
  add('pay.spoilsSeed', [c, n], PY.egSpoilsSeed(c, n));
add('pay.consts', [], [PY.EG_PAY_MARKS, PY.EG_PANOPLY_PITY, PY.EG_PANOPLY_VALK_IN, PY.EG_VALK_KEY_ODDS, PY.EG_SINK_EMBERS, PY.EG_LORD_ARM_IN, PY.EG_PANOPLY_KEYS, PY.EG_PANOPLY_IDS,
  SL.EG_WAGER_MAX, SL.EG_START_DEEPEST, SL.EG_WAGER_FAMILY_OF]);
for (const [season, best] of [[[], 0], [[], 10], [[], 3], [[3, 1, 3, 7], 50], [[0, -1, 2.5, 1000, 999], 0], [null, 2001], [[], NaN], [[4], 'x']])
  add('start.from', [season, best], SL.egStartsFrom(season, best));
for (const [starts, ew] of [[[3, 0], 0], [[3, 0], 3], [[3, 0], 4], [null, 3], [null, 0], [[2.5], 2.5]]) add('start.may', [starts, ew], SL.egMayStart(starts, ew));
for (const ids of [null, [], [0], [0, 4], [0, 1], [3, 9, 13], [3, 9, 13, 15], [19, 9], [20], [-1], [1.5], [18, 2, 5]])
  add('start.wager', [ids], [SL.egWagerOf(ids), SL.egWagerTakes(ids ?? [], 15), SL.egWagerTakes(ids ?? [], 0)]);
for (const mg of [100, 150, 1000, 1001, 99, 150.5, NaN, null]) add('might.purse', [mg], MG.egPurseX(mg));

// ── egVestige ──
add('vestige.tables', [], plain({ v: VS.EG_VESTIGES.map((v) => ({ ...v, line: [v.line(v.v[0]), v.line(v.v[1]), v.line(v.v[2])] })), m: VS.EG_MASTERIES, cap: VS.EG_CAPSTONES,
  fam: VS.EG_V_FAMILY_NAMES, acc: VS.EG_ACCORDS, k: [VS.EG_HYMN_MS, VS.EG_WALL_X, VS.EG_ECHO_Q, VS.EG_SPIREBRIDGE_ID, VS.EG_BLOODIED_UNDER, VS.EG_BUCKET_X_MAX] }));
const vss = [[], [[0, 1]], [[11, 2], [3, 1], [20, 3]], [[5, 3], [6, 1], [8, 2], [16, 3], [19, 1]], [[0, 1], [1, 2], [2, 3], [4, 1]], [[21, 1], [12, 2]], [[99, 1], [5, 4]], [[13, 1], [9, 2], [23, 1], [22, 3]]];
const vkeys = ['stoneskin', 'bastion', 'oath', 'featherstep', 'rally', 'searing', 'nope', 'standard'];
for (const vs of vss) {
  add('vestige.of', [vs], [vkeys.map((k) => [VS.egRankOf(vs, k), VS.egVOf(vs, k)]), VS.egResonance(vs), VS.egDeclaredX(vs), BR.egCastBackCost(vs),
    [0, 3, 4, 5, 11, 26, 27, 100, 104, 105, -1].map((c) => VS.egCardText(c, vs)), vss.map((o) => VS.egAccordsOf(vs, o).map((a) => a.key))]);
  for (const card of [3, 4, 13, 20, 21, 12, 0, 100, 30])
    add('vestige.cardAccords', [card, vs], VS.egCardAccords(card, vs, [['Ana', [[20, 1]]], ['Bo', [[13, 2], [21, 1]]], ['Cy', [[4, 1], [3, 1]]]]));
}
const mates = [{ sub: 'a', vs: [[3, 1]], x: 0, z: 0 }, { sub: 'b', vs: [[20, 1], [21, 1]], x: 5, z: 5 }, { sub: 'c', vs: [[3, 2], [12, 1]], x: 30, z: 0 },
  { sub: 'd', vs: [[20, 2]], x: 31, z: 9 }, { sub: 'e', vs: [[12, 1], [4, 1]], x: 2, z: 2 }];
add('vestige.hymn', [mates], VS.egHymnOf(mates));
for (const me of ['a', 'b', 'c', 'e', 'z']) for (const key of ['hymn', 'ambush', 'hammer', 'nope']) for (const as of ['a', 'b'])
  add('vestige.mates', [mates, me, key, as], VS.egAccordMates(mates, me, key, as));

// ── egLords, egLegion, egBodies ──
for (const k of [...LO.EG_BOSS_KEYS, 'nope']) for (const pt of [0, 1])
  add('lords.look', [k, pt], [LO.egBossLook(k, pt), LO.egBossName(k, pt), [2, 3, 4, 1, 2.5].map((ph) => [0, 5, 10, 14, 15].map((c) => LO.egLordPhase(k, ph, c)))]);
for (const c of [0, 1, 2, 10, 20, 21, 50, NaN]) add('lords.ttk', [c], LO.egTtkRef(c));
for (const t of [0, 1000, 12345, -500]) add('lords.moon', [t], [LO.moonShafts({ x: 1, z: 2 }, t), LO.moonShafts({ x: -3, z: 4, r: 7 }, t)]);
for (const D of [{}, { colossal: 1 }, { colossal: 1, unyielding: 2, vengeful: 1 }, { colossal: 1, unyielding: 2, vengeful: 1, grudge: 1 }]) for (const h of [0, 1, 2, 3, 6, 2.5])
  add('lords.markynaz', [D, h], LO.egMarkynazDecree(D, h));
add('lords.tables', [], plain({ obj: LO.EG_OBJ, keys: LO.EG_BOSS_KEYS, k: [LO.EG_MARK_FIRE, LO.EG_MARK_FROST, LO.EG_TOUCH_X, LO.EG_DUEL_OPEN, LO.EG_ECLIPSE_NM],
  kind: LG.EG_KIND, kinds: LG.EG_LEGION_KINDS.map((k) => ({ id: k.id, key: k.key, name: k.name, plural: k.plural, r: k.r, h: k.h, speed: k.speed, hpS: k.hpS, mob: k.mob, scale: k.scale, hover: k.hover })),
  role: BO.EG_ROLE, fl: BO.EG_FL, feint: BO.EG_FEINT_AT }));
for (const k of [0, 5, 11, 15, 16, -1]) for (const b of [0, 1, 3, 7, -2]) add('lords.kindLook', [k, b], LG.egKindLook(k, b));

// ── egRun, egBrain, egDurable, egAnnals ──
add('run.tables', [], plain({ cantrips: RU.EG_CANTRIPS, tides: RU.EG_TIDE_NAMES, annals: AN.EG_ANNALS, found: AN.EG_ANNALS_FOUND,
  k: [BR.EG_DOWN_MS, BR.EG_LIFELINE_UNDER, BR.EG_LIFELINE_LOOK_MS, BR.EG_PING_MS, BR.EG_HEAL_WORD_MS, BR.EG_LIFELINE_MS, BR.EG_TOUCH_M, BR.EG_RESPITE_STEP_MS, BR.EG_SILENCE_MS,
    DU.EG_VOID_MAX_S, DU.EG_BEAT_TRIAL_MS] }));
for (const lv of [0, 1, 10, 60, 61, 12.7, NaN, -3]) add('run.lifeline', [lv], BR.egLifelineMin(lv));
for (const tw of ['bargain', 'vault', null]) for (const dc of [[], [[0, 1], [4, 1], [9, 1], [13, 1], [15, 1]], [[0, 1], [4, 1], [9, 1], [13, 1]], [[0, 1], [4, 1], [19, 1], [13, 1], [18, 2]]])
  add('run.twist', [tw, dc], RU.egTwistShown(tw ? { twist: tw } : {}, dc));
for (const st of [[], ['oldmasters'], ['twincourt'], ['twincourt', 'oldmasters']]) for (const k of ['spellmaster', 'hound', 'dusk', 'colossus', 'nope']) for (const c of [0, 1, 2, 3, 5, -1, NaN])
  add('run.strata', [st, k, c], BR.egStrataSecond(st, k, c));
for (const c of [{ b: 'ab', q: 'w', w: 5 }, { b: 'ab', q: 'x' }, { b: 'cd', q: 'v', w: 2.5 }]) add('run.rcId', [c], DU.egRcId(c));

// ── eliteFoes ──
const foeKeys = ['level', 'mobileType', 'team', 'mobileTeam', 'maxHealth', 'health', 'healthMult', 'damageScale', 'eliteFoe', 'raidLeader', 'colossus', 'staffBoss',
  'eventFoe', 'minMetalToHit', 'armorValues', 'armor'];
const foeOut = (e) => Object.fromEntries(foeKeys.filter((k) => e[k] !== undefined).map((k) => [k, k === 'raidLeader' ? e[k].name : k === 'staffBoss' ? e[k].size : e[k]]));
const foes = [{ level: 5, maxHealth: 100 }, { level: 2, maxHealth: 100 }, { level: 9, maxHealth: 0, damageScale: 2 }, { level: 9, mobileType: 146, maxHealth: 50 },
  { level: 9, team: 'PlayerAlly', maxHealth: 50 }, { level: 9, maxHealth: 33, healthMult: 2, damageScale: -1 }, { level: 9, maxHealth: 40, eliteFoe: true },
  { level: 4, maxHealth: 77, armorValues: [5, 50, 100], armor: 3, minMetalToHit: 4 }];
for (const [i, base] of foes.entries()) {
  for (const o of [{}, { own: false }, { eliteDungeon: true }, { superDungeon: true, checkLevel: false }, { own: false, superDungeon: true }]) {
    const e = { ...base };
    add('foes.promote', [i, o], [EF.promoteEliteFoe(e, o), foeOut(e), EF.eliteSize(e), EF.eliteEligible(base), EF.eliteEligible(base, { checkLevel: false })]);
  }
  for (const own of [true, false]) {
    const r = { ...base }; EF.promoteRaidLeader(r, { own, name: 'Vex', loot: false });
    const c = { ...base }; EF.promoteColossus(c, { own, name: 'Big', loot: false });
    add('foes.leader', [i, own], [foeOut(r), foeOut(c), EF.eliteSize(r), EF.eliteSize(c), EF.eliteCorpseSize({ w: 2, h: 3 }, c), EF.eliteCorpseSize({ w: 2, h: 3 }, base)]);
    for (const o of [{}, { sizePct: 120 }, { sizePct: 400, healthX: 50 }, { hp: 5000 }, { hp: 5e7, healthX: 3 }, { healthX: 0.5 }, { healthX: 500 }]) {
      const b = { ...base }; EF.promoteStaffBoss(b, { own, loot: false, ...o });
      add('foes.staff', [i, own, o], [foeOut(b), EF.eliteSize(b)]);
    }
  }
}
for (const parts of [[], ['a'], ['elite-dungeon', 'k1'], ['elite-trait', 'room:3', 7], ['ü', '日本']]) add('foes.hash', [parts.map(String)], EF.eliteHash(...parts));
for (const seed of [0, 1, 99, 4294967295]) { const r = EF.eliteRng(seed); add('foes.rng', [seed], [r(), r(), r(), r()]); }
const dfoes = [{}, { allied: true }, { reaction: 'passive' }, { champion: 0 }, {}, {}, {}, {}, {}, {}, {}, { mobileType: 1 }];
for (const key of ['d1', 'd2', 'abc', 'xyz:9', 'r']) for (const o of [{}, { elite: false }, { count: 2 }, { count: 99 }, { count: -1 }, { elite: false, count: 1.5 }]) {
  const es = dfoes.map((e, i) => ({ ...e, mobileType: i === 11 ? 128 : i }));
  const levels = es.map((e) => (isClassEnemyId(e.mobileType) ? 5 : ENEMY_BASICS[e.mobileType]?.level ?? 0));
  const picked = EF.pickDungeonElites(es, key, { ...o, classLevel: 5 });
  add('foes.pick', [key, o, dfoes, levels], [picked, es.map((e, i) => (e.eliteFoe ? [i, e.eliteSeed] : null)).filter(Boolean)]);
}
for (const [d, on, ren] of [[0.01, false, 0], [0.01, true, 4], [0.01, true, 5], [0.06, false, 0]]) add('foes.overworld', [d, on, ren], EF.rollOverworldElite(() => d) && EF.eliteRenownOpen({ online: on, renown: ren }));
for (const [on, ren] of [[false, 0], [true, 4], [true, 5], [true, 5.5], [true, NaN]]) add('foes.renown', [on, ren], EF.eliteRenownOpen({ online: on, renown: ren }));
for (const t of [0, 1.3, 100.7]) for (const ph of [0, 2]) for (const [el, sb] of [[true, false], [true, true], [false, false]]) {
  const e = { eliteFoe: el, ...(sb ? { staffBoss: { size: 2 } } : {}) };
  const b = {}; EF.setBatchEliteGlow(b, EF.eliteGlow(e, t, ph), t * 99);
  const c = {}; EF.markEliteCorpseBatch(c, ph / 3, sb);
  add('foes.glow', [el, sb, t, ph], [EF.eliteGlow(e, t, ph), { glow: b.eliteGlow ?? 0, pad: b.elitePad, time: b.eliteTime ?? null }, { glow: c.eliteGlow, pad: c.elitePad }]);
}
for (const [d, m, n] of [[50, 10000, 1], [500, 10000, 1], [500, 10000, 3], [0, 100, 1], [-5, 100, 1], [500, 0, 0], [99, 1e6, 200]])
  add('foes.staffHit', [d, m, n], [EF.staffBossHit(d, m, n), EF.staffBossTaken(d, m, n), EF.staffBossTaken(d, m, n, true)]);
add('foes.consts', [], [EF.ELITE_FOE_HEALTH_MULT, EF.ELITE_FOE_DAMAGE_MULT, EF.ELITE_FOE_SIZE, EF.ELITE_FOE_OVERWORLD_CHANCE, EF.ELITE_FOE_PREFIX, EF.ELITE_FOE_MIN_LEVEL,
  EF.ELITE_FOE_MIN_RENOWN, EF.ELITE_FOE_PAD, EF.ELITE_CORPSE_GLOW, EF.ELITE_CORPSE_PAD, EF.RAID_LEADER_SIZE, EF.COLOSSUS_HEALTH, EF.STAFF_BOSS_GLOW, EF.STAFF_BOSS_SPELL_TAKEN,
  EF.STAFF_BOSS_FIGHTERS_MAX, EF.STAFF_BOSS_MIN_METAL, EF.STAFF_BOSS_ARMOR]);
add('foes.allowed', [], [EF.elitesAllowed({ onlinePage: true }), EF.elitesAllowed({ inRoom: true }), EF.isEliteFoe({ eliteFoe: 1 }), EF.isStaffBoss({})]);

// ── the Spire's systems ──
for (const day of ['eg:0123456789abcdef:5', 'eg:0123456789abcdef:123456', 'eg:0123456789ABCDEF:5', 'eg:0123456789abcdef:', 'x', 'eg:0123456789abcdef:00042', 'eg:0123456789abcdef:rl'])
  add('spire.spoilsOf', [day], SPL.egSpoilsOf(day));
for (const lv of [1, 0, 10, 60, NaN]) for (const w of [1, 5, 21, 40, 0, -3]) add('spire.gold', [lv, w], SPL.egSpoilsGold(lv, w));
for (const [c, d] of [[{ c: 5 }, {}], [{ c: 5 }, { seed: 9 }], [{ c: 5 }, { seed: -1 }], [{}, null], [{ c: -3 }, { seed: 2.5 }]])
  add('spire.seedOf', [c.c ?? null, d?.seed ?? null], SPL.egSpoilsSeedOf(c, d));
for (const seed of [0, 7, 4294967295]) for (const i of [0, 1, 5, 65535]) for (const w of [1, 5, 9])
  add('spire.reliquary', [seed, i, w], [SPL.egReliquarySeed(seed, i), SPL.egReliquaryPanoply(seed, w, i)]);
for (const [c, d] of [[{ q: 'x', c: 5, b: 'ab' }, { rl: [1, 2, 2.5, 0, 3] }], [{ q: 'x', c: 5, b: 'ab' }, { rl: [] }], [{ q: 'w', c: 5, b: 'ab' }, { rl: [1] }],
  [{ q: 'x', c: 5.5, b: 'ab' }, { rl: [1] }], [{ q: 'x', c: 5, b: 'ab' }, { rl: [4], seed: 11 }], [{ q: 'x', c: 5, b: 'ab' }, { rl: Array.from({ length: 70 }, (_, i) => i + 1) }]]) {
  const g = SPL.egReliquaryGrant(c, d, 10);
  add('spire.grant', [c, d], g ? { day: g.day, text: g.text, n: g.n } : null);
}
add('spire.text', [], [SPL.EG_SPOILS_TEXT.spilled, SPL.EG_SPOILS_TEXT.gathered, SPL.EG_SPOILS_TEXT.granted('A'), SPL.EG_SPOILS_TEXT.goldOnly('A'), SPL.EG_SPOILS_TEXT.opened(1),
  SPL.EG_SPOILS_TEXT.opened(3), SPL.EG_SPOILS_TEXT.guest, SPL.EG_SPOILS_TEXT.recovered, SPL.egSpoilsDay('ab', 5), SPL.EG_SPOILS_KEYS, SPL.EG_EMBERS_MAX, SPL.EG_RELIQUARY_PANOPLY_X,
  SO.EG_ORRERY_SALT, SO.EG_STONE_REACH_M, WR.WEIR_KEY_TEMPLATE, WR.WEIR_KEY_LAW_ROW, FD.EG_FIND_TEXT.found, MX.EG_MIX, MX.EG_CRITICAL, SCO.SPIRE_END_MS, SCO.SPIRE_COUNT_WARN_MS,
  SCO.SPIRE_WAKE_MS, SCO.EG_SCORE_BAND_MOTIFS, SV.EG_LONG_STEP_S]);
for (const seed of [1, 99, 4294967295]) for (const sp of [{ kind: 'athenaeum', h: 3, c: 1 }, { kind: 'athenaeum', h: 13, c: 3 }, { kind: 'athenaeum', h: 88, c: 18 }, { kind: 'yard', h: 3, c: 1 }, { kind: 'athenaeum', h: 2.5, c: 1 }]) {
  const o = SO.spireOrreryOf(seed, sp);
  add('spire.orrery', [seed, sp.kind, sp.h, sp.c], o ? [o.s, egOrreryTurns(sp.c).turnsMin, egOrreryTurns(sp.c).turnsMax] : null);
}
for (const j of [0, 4, 5, 6, -1]) for (const h of [0, 3, 12, 13, -1]) add('spire.stone', [j, h], [SO.spireStoneName(j), SO.spireStoneWords(j, h)]);
for (const vs of vss) for (const [d, r, st, low] of [[10, 0, 0, false], [10, 0, 3, true], [10, 2, 9, false], [10, 1, 1, true]])
  add('spire.holderBlow', [vs, d, r, st, low], SV.egHolderBlow(vs, d, r, { stacks: st, low }));
{
  const ent = { maxHealth: 100 };
  for (const [i, vs] of vss.entries()) for (const ls of [false, true]) {
    SV._resetSpireVestigesForTests();
    SV.spireHolderStep(ent, { vs, b: 'ab', h: 3, ls });
    add('spire.holder', [vs, ls], [SV.spireCrumbleWait(), SV.spireWeaveReady(), SV.spireRallyingCry(), SV.spireVestigeNews()]);
  }
  SV._resetSpireVestigesForTests();
}
const kit = (t, g, n) => ({ templateIndex: t, group: g, ...(n === undefined ? {} : { stackCount: n }) });
const packs = [[], [kit(575, 'UselessItems2', 3)], [kit(575, 'UselessItems2')], [kit(575, 'UselessItems2', 2), kit(1, 'x'), kit(575, 'UselessItems2', 1)], [kit(575, 'Other', 4), kit(9, 'UselessItems2')]];
for (const [pi, pack] of packs.entries()) {
  add('spire.keysHeld', [pi], WK.weirKeysHeld(pack));
  for (const n of [0, 1, 3, 5, -1, 2.5]) {
    const items = pack.map((x) => ({ ...x }));
    const changed = WK.restackWeirKeys(items, n);
    add('spire.restack', [pi, n], [changed, items.map((x) => [x.templateIndex, x.group, x.stackCount ?? null])]);
  }
  const lists = [pack.map((x) => ({ ...x })), [kit(575, 'UselessItems2', 7)]];
  add('spire.fold', [pi], [WK.foldStrayWeirKeys(lists), lists.map((l) => l.length)]);
}
for (const [el, tier, on] of [[true, 'elite', true], [true, 'nope', true], [false, 'regular', true], [true, 'super', false], [true, null, true]])
  add('spire.findAsks', [el, tier, on], FD.egFindAsks({ eliteFoe: el }, tier, on));
for (const loc of [null, { hasDungeon: false }, { hasDungeon: true }, { hasDungeon: true, elite: true }, { hasDungeon: true, superTier: true, elite: true }])
  add('spire.tier', [loc], dungeonTier(loc));
for (const db of [0, -6, 6, -4, 20]) add('spire.db', [db], MX.egDbGain(db));
for (const [k, now, last] of [['lord', 0, 0], ['check', 0, 0], ['add', 1000, 0], ['add', 1500, 0], ['add', 5, -Infinity], ['wave', 9e9, 0]])
  add('spire.sting', [k, now, last], MX.egStingWanted(k, now, last));

// ── egLink: the state's readers ──
add('link.consts', [], [LK.EG_FALLS_KEPT, LK.EG_SAYS_KEPT, LK.EG_GONE_KEPT]);
{
  const bit = () => (rnd() < 0.6 ? 1 : 0);
  const subs = ['a', 'b', 'c', 'd'];
  for (let i = 0; i < 40; i++) {
    const co = subs.slice(0, ri(0, 4)).map((sub, k) => {
      const row = [sub, 'Name' + k, k + 1, bit(), 1 - bit(), bit(), bit(), bit(), ri(0, 3), bit(), bit()];
      return rnd() < 0.2 ? row.slice(0, 8) : row;
    });
    const ms = co.filter(() => rnd() < 0.7).map((c) => [c[0], ri(0, 5), ri(0, 99), ri(0, 9), ri(0, 3), ['x'], [ri(0, 4)], ri(-1, 2), rnd() < 0.5 ? [1, 2] : 0]);
    const s = { ...LK.EG_STATE_EMPTY, b: rnd() < 0.8 ? { id: 'r' + i } : null, co, ms, end: rnd() < 0.2 ? { why: 'x' } : null,
      ca: [0, -5, 1000, 5000, NaN][ri(0, 4)], cl: [0, 60000, 120000, 3000][ri(0, 3)], wk: ri(0, 2) };
    const sub = subs[ri(0, 4)] ?? 'z';
    const now = [0, 1000, 4000, 9e9, NaN][ri(0, 4)];
    const [gh, gn] = [LK.egGatherOf(s).here, LK.egGatherOf(s).n];
    add('link.read', [s, sub, now], ({ held: LK.egLiveHeld(s), count: LK.egCountAt(s, now), member: LK.egMemberOf(s, sub),
      run: LK.egRunOfMember(s, sub), living: LK.egLivingCount(s), gather: { here: gh, n: gn } }));
  }
}

console.log('elite cases:', write('elite.json'));
