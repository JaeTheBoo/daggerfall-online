// The sdsiege fixture: Super Dungeons (the Hollow's law, marks, Orrery, Remnant, fight, omens, site, score, spoils,
// receipts) and sieges (the referee's law, the health share, the field, the link, the herald, the receipts, claims).
import { eventCases } from './cases.mjs';
import * as law from '../../../src/net/superDungeon/sdLaw.js';
import * as marks from '../../../src/net/superDungeon/sdMarks.js';
import * as brain from '../../../src/net/superDungeon/sdBrain.js';
import * as front from '../../../src/net/frontLaw.js';
import * as rem from '../../../src/net/superDungeon/sdRemnant.js';
import * as link from '../../../src/net/superDungeon/sdFightLink.js';
import * as strike from '../../../src/net/superDungeon/sdStrike.js';
import * as omen from '../../../src/systems/superDungeon/sdOmen.js';
import * as site from '../../../src/systems/superDungeon/sdSite.js';
import * as score from '../../../src/systems/superDungeon/sdScore.js';
import * as spoils from '../../../src/systems/superDungeon/sdSpoils.js';
import { sdSlotsKept } from '../../../src/systems/superDungeon/sdSlots.js';
import * as sdr from '../../../src/net/superDungeon/sdReceipt.js';
import * as sdClaims from '../../../src/net/superDungeon/sdClaims.js';
import { timerText } from '../../../src/systems/eventTimers.js';
import { worldPixelOfKey } from '../../../src/world/worldWide/worldGrid.js';
import * as ref from '../../../src/net/siege/siegeRef.js';
import * as share from '../../../src/net/siege/refereeHealthShare.js';
import * as field from '../../../src/systems/siegeField.js';
import { noticeBoardIndex } from '../../../src/systems/bounty/bountyBoard.js';
import * as slink from '../../../src/net/siege/siegeLink.js';
import * as herald from '../../../src/net/siege/siegeHerald.js';
import * as sreceipt from '../../../src/net/siege/siegeReceipt.js';
import * as sclaims from '../../../src/net/siege/siegeClaims.js';
import * as session from '../../../src/net/siege/siegeSession.js';
import { marksText } from '../../../src/net/marksLaw.js';
import { sharedClassicMinutes, wallMsForClassicMinutes } from '../../../src/net/wire.js';

const { add, write } = eventCases();
const T = (name, fn, list) => {
  for (const args of list) add(name, args, fn(...args));
};
let seed = 0x5d5e9e;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const q2 = (v) => Math.round(v * 100) / 100 || 0;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const NOW = 1_800_000_000_000;
const NUMS = [0, -0, 1, -1, 2.5, -7.25, 11, 12, 13, 24, -13, 1e9, NaN, Infinity, -Infinity];

// ─── front law and the clock ───
T('sharedClassicMinutes', sharedClassicMinutes, [[0], [NOW], [NOW + 123456], [1_789_344_000_000], [NaN]].map((a) => a));
T('wallMsForClassicMinutes', wallMsForClassicMinutes, [[0], [523530], [600000.5], [1e9], [-5]]);
T('frontDayOfMinute', front.frontDayOfMinute, [[0], [1440], [1439.9], [523530], [9_999_999], [-1], [-1441]]);
for (let i = 0; i < 40; i++) {
  const day = Math.floor(rnd() * 4000) - 200,
    lane = Math.floor(rnd() * 10) - 1;
  add('frontNextDay', [day, lane], front.frontNextDay(day, lane));
}

// ─── sdLaw ───
T('sdLaneOf', law.sdLaneOf, [[0], [1], [9_999_999], [10_000_000], [30_000_005], [80_000_001], [-1], [NaN]]);
T('sdLaneOpen', law.sdLaneOpen, [-1, 0, 1, 4, 8, 9, 2.5, NaN].map((l) => [l]));
const PH = ['risen', 'found', 'fell', 'gone'];
const rec = (o = {}) => {
  const at = NOW - Math.floor(rnd() * 3e8);
  const r = {
    s: Math.floor(rnd() * 9) * 10_000_000 + 1 + Math.floor(rnd() * 500),
    ph: pick(PH),
    r: Math.floor(rnd() * 70),
    at,
    until: at + Math.floor(rnd() * 3e8),
    next: at + Math.floor(rnd() * 4e8),
  };
  if (rnd() < 0.4) r.foundAt = at + 1000;
  if (rnd() < 0.35) r.fellAt = NOW - Math.floor(rnd() * 400_000);
  if (rnd() < 0.3) r.top = 'Iona';
  if (rnd() < 0.3) r.n = Math.floor(rnd() * 5);
  return { ...r, ...o };
};
const recs = Array.from({ length: 60 }, () => rec());
recs.push(rec({ s: 0 }), rec({ ph: 'gone' }), rec({ fellAt: null }));
for (const r of recs) {
  for (const now of [NOW, r.until - 1, r.until, (r.fellAt ?? NOW) + 180_000, (r.fellAt ?? NOW) + 179_999])
    add('sdPhase', [r, now], law.sdPhase(r, now));
}
add('sdPhase', [null, NOW], law.sdPhase(null, NOW));
T('sdStands', law.sdStands, PH.concat(['', 'x']).map((p) => [p]));
T('sdMarked', law.sdMarked, PH.concat(['', 'x']).map((p) => [p]));
for (let i = 0; i < 60; i++) {
  const now = NOW + Math.floor(rnd() * 1e10) - 5e9,
    lane = Math.floor(rnd() * 10);
  add('sdFrontFrom', [now, lane], law.sdFrontFrom(now, lane));
}
for (let i = 0; i < 40; i++) {
  const r = recs[i],
    set = recs.slice(i, i + 1 + Math.floor(rnd() * 12));
  if (rnd() < 0.2) set.push(null);
  add('sdRiseNotBefore', [r, NOW, set], law.sdRiseNotBefore(r, NOW, set));
}
for (let s = 0; s < 40; s++) for (const k of [0, 1, 2, 3, 7]) add('sdRoll', [s * 37 + 1, k], law.sdRoll(s * 37 + 1, k));
T('sdRoll', law.sdRoll, [[-5, 2], [4294967296, 1], [2.75, 2], [NaN, 2], [1e15, 3], [90_000_001, 3]]);
for (let s = 1; s < 60; s++) add('sdNameOf', [s * 13, s % 3 ? 'Daggerfall' : ''], law.sdNameOf(s * 13, s % 3 ? 'Daggerfall' : ''));
add('sdNameOf', [7, '$& and $1'], law.sdNameOf(7, '$& and $1'));
T('sdPubOwner', law.sdPubOwner, [[0], [1], [63], [64], [-1], [2.5], [NaN]]);
T('isSdPubOwner', law.isSdPubOwner, ['p0', 'p1', 'p63', 'p64', 'p01', 'p', 'q1', '', 'p9'].map((o) => [o]));
const OWN = ['0123456789abcdef', 'p0', 'p63', 'p64', 'p01', '0123456789ABCDEF', '0123', ''];
for (const s of [1, 999_999_999, 1_000_000_000, 0, -1, 2.5]) for (const o of OWN) add('sdRoomKey', [s, o], law.sdRoomKey(s, o));
const ROOMS = ['sd:1.p0', 'sd:42.0123456789abcdef', 'sd:42.p64', 'sd:0.p0', 'sd:01.p0', 'sd:999999999.p9', 'sd:1234567890.p1', 'sd:5.p', 'x', '', 'sd:7.p63', 'sd:7.p12x'];
T('isSdRoom', law.isSdRoom, ROOMS.map((k) => [k]));
T('sdSlotOfRoom', law.sdSlotOfRoom, ROOMS.map((k) => [k]));
T('sdOwnerOfRoom', law.sdOwnerOfRoom, ROOMS.map((k) => [k]));
const WHERE = [['Sentinel', 'Alik\'r', 'Hammerfell'], ['', 'Alik\'r', ''], ['', '', 'Skyrim'], ['', '', ''], ['Wayrest', '', '']];
T('sdWhere', law.sdWhere, WHERE);
T('sdFoundLine', (o) => law.sdFoundLine(o), WHERE.map(([near, region, province]) => [{ who: 'Iona', near, region, province }]));
T('sdNameIn', law.sdNameIn, ['The Brass Hollow', 'the x', 'Theatre', '', 'The '].map((n) => [n]));
for (const n of [0, 1, 2, 3, 7]) for (const name of ['The Stopped Bell', 'Hollow']) add('sdFellLine', [{ top: 'Iona', n, name }], law.sdFellLine({ top: 'Iona', n, name }));
T('sdFadeLine', (o) => law.sdFadeLine(o), [[{ name: 'The Hour\'s Wound' }], [{ name: 'x' }]]);

// ─── sdMarks ───
T('disjointRing', (n) => { try { return marks.disjointRing(n); } catch { return null; } }, [[4], [5], [6], [7]]);
add('sdMarksCycle', [], marks.sdMarksCycle());
T('sdMarksOf', marks.sdMarksOf, [0, 1, 2, 36, 215, 216, 217, -1, -216, 2.9, 1e9, NaN, 90_000_017].map((s) => [s]));
const MK = [marks.sdMarksOf(1), marks.sdMarksOf(77), marks.sdMarksOf(200), ['nope', 'x', 'y'], [], [marks.sdMarksOf(3)[0]]];
const m5 = marks.sdMarksOf(5);
MK.push([m5[0], m5[1], m5[1]], [m5[0], m5[1], 'zzz'], [m5[0], m5[1], m5[2], m5[2]]);
for (let s = 1; s <= 216; s += 7) MK.push(marks.sdMarksOf(s));
T('sdEndingOf', marks.sdEndingOf, MK.map((m) => [m]));
T('sdOmensOf', marks.sdOmensOf, MK.map((m) => [m]));
T('validSdMarks', marks.validSdMarks, MK.map((m) => [m]));
T('sdMarksLaw', marks.sdMarksLaw, MK.map((m) => [m]));

// ─── sdBrain ───
T('realmToDungeon', brain.realmToDungeon, [[0, 0, 0], [1.5, -2, 3], [NaN, 1, 2]]);
T('dungeonToRealm', brain.dungeonToRealm, [[0, 0, 0], [25.6, 1, 25.6], [-1e6, 2, 7]]);
add('sdStoneBearings', [], brain.SD_STONE_BEARINGS);
add('sdStonePos', [], brain.SD_STONE_POS);
T('sdHour', brain.sdHour, NUMS.map((n) => [n]));
T('sdHourShown', brain.sdHourShown, NUMS.map((n) => [n]));
T('sdTurnsFor', brain.sdTurnsFor, NUMS.map((n) => [n]));
for (const s of [1, 2, 3, 77, 1e6, 90_000_001]) for (const salt of [0, 1, 0x5d0e, 0xffffffff]) add('sdSeed', [s, salt], brain.sdSeed(s, salt));
for (const sd of [0, 1, 12345, 0xffffffff]) {
  const r = brain.sdRng(sd);
  add('sdRng', [sd], Array.from({ length: 8 }, () => r()));
}
T('sdHourWord', brain.sdHourWord, [0, 1, 2.4, 2.5, 11, 12, -1, 25].map((n) => [n]));
const ORR = [];
for (let s = 1; s <= 40; s++) ORR.push([s * 7 - 3, null]);
ORR.push([0, null], [-3, null], [2.5, null], [90_000_123, null], [11, { turnsMin: 20, turnsMax: 40, fray: 30 }], [12, { turnsMin: 6, turnsMax: 8 }]);
T('orreryOf', brain.orreryOf, ORR);
for (const [s, opts] of ORR.slice(0, 30)) {
  const o = brain.orreryOf(s, opts);
  for (const c of o.riddles) {
    add('sdRiddleText', [c], brain.sdRiddleText(c));
    add('sdRiddleHolds', [c, o.truth], brain.sdRiddleHolds(c, o.truth));
    add('sdRiddleHolds', [c, o.start], brain.sdRiddleHolds(c, o.start));
  }
  const st = o.start.map((h) => (rnd() < 0.5 ? h : Math.floor(rnd() * 30) - 9));
  const i = Math.floor(rnd() * 6),
    a = pick([1, -1, 2, 0, 3]);
  add('orreryTurn', [s, st, i, a], brain.orreryTurn(o, st, i, a));
  add('orreryLit', [s, st], brain.orreryLit(o, st));
  add('orreryLit', [s, o.truth], brain.orreryLit(o, o.truth));
  add('orreryConcord', [s, st], brain.orreryConcord(o, st));
  add('orreryConcord', [s, o.truth], brain.orreryConcord(o, o.truth));
  add('orrerySolve', [s, st], brain.orrerySolve(o, st));
  add('orreryShortest', [s, st], brain.orreryShortest(o, st));
  add('orreryFresh', [s], brain.orreryFresh(o));
  let state = brain.orreryFresh(o);
  for (let k = 0; k < 12; k++) {
    const j = Math.floor(rnd() * 6),
      b = pick([1, -1, 1, 2]);
    const st0 = { st: [...state.st], f: state.f, ok: state.ok };
    const out = brain.orreryStep(o, st0, j, b);
    add('orreryStep', [s, st0, j, b], out);
    if (out) state = { st: out.st, f: out.f, ok: out.ok };
  }
}
for (let i = 0; i < 6; i++)
  for (const [x, z] of [[0, 42], [9.5, 47.5], [11, 42], [30, 30], [brain.SD_STONE_POS[i][0], brain.SD_STONE_POS[i][1]], [brain.SD_STONE_POS[i][0] + 3.2, brain.SD_STONE_POS[i][1]]])
    for (const slack of [0, 1]) add('stoneInReach', [i, x, z, slack], brain.stoneInReach(i, x, z, slack));
T('inOrreryHall', brain.inOrreryHall, [[0, 42], [0, 60], [0, 60.1], [18, 42], [12.8, 54.8], [NaN, 0]]);

// ─── sdRemnant ───
const BLOWV = (A) =>
  A && {
    id: A.id, key: A.key, windup: A.windup, active: A.active, recover: A.recover, shape: A.shape,
    r: A.r ?? null, r1: A.r1 ?? null, wave: A.wave ?? null, arc: A.arc ?? null, el: A.el ?? null,
    pool: A.pool ? { r: A.pool.r, ms: A.pool.ms } : null,
  };
T('heartCountFor', rem.heartCountFor, [0, 1, 2, 3, 5, 9, 10, 11, 40, -4, 2.5].map((n) => [n]));
T('heartRingFor', rem.heartRingFor, [0, 1, 2, 3, 8, 9, -1].map((n) => [n]));
for (const lvs of [[], [1], [2], [1, 1], [10, 20, 30], [60, 60, 60, 60, 60, 60, 60, 60], [5.5, -2]])
  for (const n of [0, 1, 3, 8]) add('heartHpFor', [lvs, n], rem.heartHpFor(lvs, n));
T('pulsePct', rem.pulsePct, [0, 1, 5, 30, 31, 32, 100, -3, 2.7, NaN].map((n) => [n]));
add('sdPillars', [], rem.SD_PILLARS);
add('sdBlowById', [], rem.SD_BLOW_BY_ID.map(BLOWV));
const BODIES = [0, 1, 2, 3];
for (const A of rem.SD_BLOW_BY_ID) for (const ph of [1, 2, 3]) for (const b of BODIES) add('windupFor', [A.id, ph, b], rem.windupFor(A, ph, b));
const SH = () => {
  const o = {};
  for (const [k, v] of [['r', 7], ['r1', 18], ['wave', 9], ['arc', 2.2], ['active', 1800], ['pr', 4], ['pm', 9000], ['w', 1500], ['ps', 0.04], ['el', 'fire']])
    if (rnd() < 0.3) o[k] = v;
  return o;
};
const atkGen = (o = {}) => {
  const a = {
    b: Math.floor(rnd() * 4), i: Math.floor(rnd() * 50), a: Math.floor(rnd() * 7), at: NOW + Math.floor(rnd() * 4000),
    x: q2(rnd() * 40 - 20), z: q2(rnd() * 40 - 20), yw: q2(rnd() * 7 - 3.5),
    tg: Array.from({ length: Math.floor(rnd() * 4) }, () => [q2(rnd() * 40 - 20), q2(rnd() * 40 - 20)]),
  };
  if (rnd() < 0.5) a.sw = pick([1, -1]);
  if (rnd() < 0.5) a.n = Math.floor(rnd() * 40);
  if (rnd() < 0.5) a.sh = SH();
  return { ...a, ...o };
};
const ATKS = Array.from({ length: 220 }, () => atkGen());
for (const k of [0, 1, 2]) for (let i = 0; i < 25; i++) ATKS.push(atkGen({ a: k }));
for (const atk of ATKS.slice(0, 120)) {
  add('blowShape', [atk], BLOWV(rem.blowShape(atk)));
  const A = rem.SD_BLOW_BY_ID[atk.a] ?? rem.SD_BLOW_BY_ID[0];
  add('atkWindup', [atk, A.id, 2, atk.b], rem.atkWindup(atk, A, 2, atk.b));
  add('pulsePctOf', [atk], rem.pulsePctOf(atk));
}
add('pulsePctOf', [null], rem.pulsePctOf(null));
const MKS = [null, [], marks.sdMarksOf(1), marks.sdMarksOf(2), ['bad', 'x', 'y']];
for (let s = 3; s <= 216; s += 5) MKS.push(marks.sdMarksOf(s));
T('sdFightProfile', rem.sdFightProfile, MKS.map((m) => [m]));
T('arenaOf', rem.arenaOf, [[0, 246], [3, 250], [NaN, 0]]);
for (const [x, z] of [[0, 0], [26, 0], [26.1, 0], [18.4, 18.4], [NaN, 0], [0, Infinity], [-27, 1]]) for (const pad of [0, 1.5]) add('inArena', [x, z, pad], rem.inArena(x, z, pad));
for (const [x, z] of [[0, 0], [30, 0], [-12, 16], [3, 4], [100, -100]]) for (const r of [0, 5, 19]) add('keepInArena', [x, z, r], rem.keepInArena(x, z, r));
for (const atk of ATKS.filter((a) => a.a === 0).slice(0, 8))
  for (const dt of [-10, 0, 300, 900, 1500, 3000]) {
    add('stompRingAt', [atk, atk.at + dt], rem.stompRingAt(atk, atk.at + dt));
    add('stompFrontAt', [atk, atk.at + dt], rem.stompFrontAt(atk, atk.at + dt));
    for (const d of [3, 11]) {
      add('ringPassed', [atk, d, atk.at + dt, atk.at + dt + 120, null], rem.ringPassed(atk, d, atk.at + dt, atk.at + dt + 120));
      add('ringPassed', [atk, d, atk.at + dt, atk.at + dt + 120, true], rem.ringPassed(atk, d, atk.at + dt, atk.at + dt + 120, true));
    }
  }
for (const atk of ATKS.filter((a) => a.a === 1).slice(0, 10))
  for (const dt of [-10, 0, 300, 900, 2000, 5000]) {
    add('handAngleAt', [atk, atk.at + dt], rem.handAngleAt(atk, atk.at + dt));
    for (let q = 0; q < 2; q++) {
      const x = q2(rnd() * 50 - 25),
        z = q2(rnd() * 50 - 25);
      add('handSwept', [atk, x, z, atk.at + dt, atk.at + dt + 200], rem.handSwept(atk, x, z, atk.at + dt, atk.at + dt + 200));
    }
  }
for (let i = 0; i < 80; i++) {
  const a = [q2(rnd() * 50 - 25), q2(rnd() * 50 - 25), q2(rnd() * 50 - 25), q2(rnd() * 50 - 25)];
  add('behindPillar', a, rem.behindPillar(...a));
}
T('behindPillar', rem.behindPillar, [[0, 0, 20, 20], [0, 0, 0, 0], [11.3, 11.3, 11.3, 11.3], [-20, -20, 20, 20]]);

// ─── sdFightLink ───
add('sdFightEmpty', [], link.SD_FIGHT_EMPTY);
const body = () => {
  const B = { x: q2(rnd() * 30 - 15), z: q2(rnd() * 30 - 15), yw: q2(rnd() * 6 - 3), mv: null, atk: null };
  if (rnd() < 0.5) B.mv = { x: B.x, z: B.z, tx: q2(rnd() * 40 - 20), tz: q2(rnd() * 40 - 20), v: pick([0, 2.6, 4, -1]), at: NOW - Math.floor(rnd() * 5000) };
  if (rnd() < 0.3) B.atk = atkGen();
  return B;
};
for (let i = 0; i < 60; i++) {
  const B = body(),
    t = NOW + Math.floor(rnd() * 20000) - 5000;
  add('sdBodyAt', [B, t], link.sdBodyAt(B, t));
}
add('sdBodyAt', [null, NOW], link.sdBodyAt(null, NOW));
add('sdBodyAt', [{ x: 1, z: 2, yw: 0, mv: { x: 1, z: 2, tx: 1, tz: 2, v: 3, at: NOW }, atk: null }, NOW], link.sdBodyAt({ x: 1, z: 2, yw: 0, mv: { x: 1, z: 2, tx: 1, tz: 2, v: 3, at: NOW }, atk: null }, NOW));
T('sdTextDragonBreak', link.SD_FIGHT_TEXT.dragonBreak, [[0], [1499], [1500], [10000], [-2500]]);
T('sdTextEchoFell', link.SD_FIGHT_TEXT.echoFell, [['Iona', 0], ['Iona', 1]]);
T('sdTextEchoRose', link.SD_FIGHT_TEXT.echoRose, [[0], [1]]);
T('sdTextHeartBroken', link.SD_FIGHT_TEXT.heartBroken, [['Iona', 0], ['', 1], ['Iona', 2], ['x', -1]]);
const fightSt = () => ({
  k: 'st', fi: 1 + Math.floor(rnd() * 3), s: 5, ph: pick([1, 2, 3]), h: 9000, m: 10000, op: NOW - 1000, ou: 0, rem: body(),
  ec: rnd() < 0.5 ? [0, 1].map(() => ({ ...body(), h: 500, m: 1000, up: NOW, dn: 0 })) : null,
  clk: rnd() < 0.3 ? atkGen({ b: 3, a: 3 }) : null, pu: 3, pa: NOW, ends: NOW + pick([0, 50000, -10]), ended: 0,
  cx: rnd() < 0.4 ? { i: 7, m: 40, c: [[1, 2, 40], [3, 4, 40], [5, 6, 0]] } : null,
  su: pick([0, NOW + 4000]), rk: NOW + 50000, n: 2, fell: null, lost: 0, mk: rnd() < 0.5 ? marks.sdMarksOf(9) : null,
});
const word = () => {
  const at = NOW + Math.floor(rnd() * 6000);
  switch (pick(['mv', 'atk', 'atk', 'hp', 'ph', 'ec', 'cx', 'cxh', 'cxb', 'stun', 'fell', 'lost', 'st', 'zz'])) {
    case 'mv': return { k: 'mv', b: pick([0, 1, 2]), x: q2(rnd() * 20), z: q2(rnd() * 20), tx: q2(rnd() * 20), tz: q2(rnd() * 20), v: pick([0, 3]), at };
    case 'atk': return { k: 'atk', ...atkGen({ b: pick([0, 1, 2, 3]), a: pick([0, 1, 2, 3, 4, 5]) }) };
    case 'hp': return { k: 'hp', h: Math.floor(rnd() * 9000), m: 10000 };
    case 'ph': return { k: 'ph', n: pick([2, 3]), at, up: at + 2000 };
    case 'ec': return { k: 'ec', e: [[300, 1000, at, 0], [0, 1000, at, at]], r: pick([-1, 0, 1]), d: pick([-1, 0, 1]), at };
    case 'cx': return { k: 'cx', i: pick([7, 8]), m: 40, c: [[1, 2], [3, 4], [5, 6]] };
    case 'cxh': return { k: 'cxh', i: pick([7, 8]), h: [10, null, 0] };
    case 'cxb': return { k: 'cxb', i: pick([7, 8]), c: pick([0, 1, 2, 5]) };
    case 'stun': return { k: 'stun', until: at + 8000, at };
    case 'fell': return { k: 'fell', at, top: 'Iona', n: 3, ...(rnd() < 0.5 ? { dm: [1, 2, 3] } : {}) };
    case 'lost': return { k: 'lost', at };
    case 'st': return fightSt();
    default: return { k: 'zz' };
  }
};
for (let i = 0; i < 30; i++) {
  const words = [];
  if (i % 7) words.push(fightSt());
  for (let k = 0; k < 8; k++) words.push(word());
  let s = link.SD_FIGHT_EMPTY;
  for (const w of words) s = link.foldSdFight(s, w, NOW + 50);
  add('foldSdFight', [words, NOW + 50], s);
  add('sdHourOver', [s, NOW + 30000], link.sdHourOver(s, NOW + 30000));
  add('sdHeartsOf', [s, NOW + 500], link.sdHeartsOf(s, NOW + 500));
  const atk = s.rem.atk ?? s.clk;
  add('sdEndAgain', [atk, s], link.sdEndAgain(atk, s));
  add('sdBlowDone', [atk, NOW + 3000], link.sdBlowDone(atk, NOW + 3000));
}
add('foldSdFight', [[null], NOW], link.foldSdFight(link.SD_FIGHT_EMPTY, null, NOW));

// ─── sdStrike ───
for (const atk of ATKS.slice(0, 20).concat(ATKS.slice(220, 250))) {
  let seen = {};
  const px = q2(rnd() * 40 - 20),
    pz = q2(rnd() * 40 - 20);
  for (let t = atk.at - 300; t < atk.at + 3500; t += pick([100, 250, 700])) {
    const grounded = rnd() < 0.7,
      over = rnd() < 0.1;
    const v = strike.sdBlowVerdict(atk, px, pz, t, t + 120, grounded, seen, over);
    add('sdBlowVerdict', [atk, px, pz, t, t + 120, grounded, seen, over], v);
    seen = v.seen;
    if (v.done) break;
  }
}
add('sdBlowVerdict', [null, 0, 0, 0, 1, true, {}, false], strike.sdBlowVerdict(null, 0, 0, 0, 1, true));
for (const atk of ATKS.filter((a) => a.a === 2).slice(0, 12)) {
  const pools = strike.sdVolleyPools(atk);
  add('sdVolleyPools', [atk], pools);
  for (const q of [...atk.tg, [0, 0]])
    for (const dt of [-1, 0, 5000, 20000]) add('sdPoolUnder', [atk, q[0] + 0.5, q[1], atk.at + dt], strike.sdPoolUnder(pools, q[0] + 0.5, q[1], atk.at + dt));
}
add('sdVolleyPools', [null], strike.sdVolleyPools(null));

// ─── sdOmen ───
T('timerText', timerText, [0, 1, 999, 1000, 59_000, 61_000, 3_600_000, 3_661_000, 86_399_000, 86_400_000, 90_061_000, 1e9, -5, NaN].map((n) => [n]));
const bayLoc = (o = {}) => ({
  name: pick(['Daggerfall', 'Wayrest', 'Sentinel', 'Kingsmouth', 'Ykalon', 'Alik\'r', 'Anticlere']),
  regionIndex: Math.floor(rnd() * 6) + 16, locationIndex: Math.floor(rnd() * 900),
  mapTableData: { mapId: Math.floor(rnd() * 400_000) + (rnd() < 0.2 ? 0x300000 : 0), locationType: pick([0, 0, 1, 2, 3, 8]) },
  exterior: { exteriorData: { width: 1 + Math.floor(rnd() * 8), height: 1 + Math.floor(rnd() * 8) }, buildingCount: Math.floor(rnd() * 300) },
  ...o,
});
const regLoc = (o = {}) => ({
  name: pick(['Solitude', 'Windhelm', 'Skyrim', 'Riften', 'Dune', 'Rimmen']), px: Math.floor(rnd() * 4000) - 1500, py: Math.floor(rnd() * 3000) - 1500,
  region: 61 + Math.floor(rnd() * 8), mapId: 0x300000 + Math.floor(rnd() * 5000), type: pick([0, 0, 1, 2, 5]), w: 1 + Math.floor(rnd() * 6), h: 1 + Math.floor(rnd() * 6),
  theatre: pick([1, 2, 3]), ...o,
});
const { cityPixelOf } = site;
const hollowOf = (r, city) => ({
  s: rnd() < 0.85 ? r.s : r.s + 1,
  site: rnd() < 0.9 ? { px: cityPixelOf(city).px, py: cityPixelOf(city).py, cityName: rnd() < 0.8 ? city.name : '', city } : null,
  loc: rnd() < 0.7 ? { name: law.sdNameOf(r.s, city.name) } : null,
});
for (const r of recs.slice(0, 30)) {
  const city = rnd() < 0.5 ? bayLoc() : regLoc();
  const h = hollowOf(r, city);
  for (const now of [NOW, r.at + 5000, r.until - 7000, (r.fellAt ?? NOW) + 170_000]) {
    add('sdOmenLight', [r, now], omen.sdOmenLight(r, now));
    add('sdStateWords', [r, now], omen.sdStateWords(r, now));
    add('sdBannerText', [h.loc?.name ?? '', r, now], omen.sdBannerText(h.loc?.name ?? '', r, now));
    const mark = omen.sdMapMark(r, h, now);
    add('sdMapMark', [r, h, now], mark);
    add('sdNoticeCard', [mark, h.site?.cityName ?? ''], omen.sdNoticeCard(mark, h.site?.cityName ?? ''));
    const here = rnd() < 0.7 && h.site ? cityPixelOf(city) : { px: 3, py: 4 };
    const talk = { numAnswersGivenTellMeAboutOrRumors: pick([0, 0, 1, 3, 2.5]), isSpyMaster: rnd() < 0.2 };
    const roll = rnd();
    const t0 = { ...talk };
    const out = omen.sdRumor(r, h, now, here, talk, { rolls: () => roll });
    add('sdRumor', [r, h, now, here, t0, roll], { out, talk });
  }
}
add('sdOmenLight', [null, NOW], omen.sdOmenLight(null, NOW));
add('sdMapMark', [recs[0], null, NOW], omen.sdMapMark(recs[0], null, NOW));
add('sdNoticeCard', [null, 'x'], omen.sdNoticeCard(null, 'x'));
for (const site of [{ px: 100, py: 200 }, { px: -700, py: 1400 }, null])
  for (const [x, y] of [[100, 200], [112, 188], [113, 200], [-688, 1412], [-687, 1400]]) add('sdOmenSeen', [site, x, y], omen.sdOmenSeen(site, x, y));
T('sdAirNear', omen.sdAirNear, [0, 999, 1000, 4500, 7999, 8000, 9000, -5, NaN, Infinity].map((n) => [n]));
T('sdAirDusk', omen.sdAirDusk, [0, 1020, 1100, 1170, 1250, 1319, 1320, 1440, 2610, -270, 1170.5, NaN].map((n) => [n]));
for (let i = 0; i < 30; i++) {
  const a = [rnd() * 1.4 - 0.2, q2(rnd() * 9000), q2(rnd() * 1440)];
  add('sdAirWeight', a, omen.sdAirWeight(...a));
}
for (const w of [0, 0.3, 1, 1.5, -1, NaN]) add('sdBrassLight', [[0.5, 0.7, 0.9], w], Array.from(omen.sdBrassLight([0.5, 0.7, 0.9], w)));
for (let s = 1; s < 220; s += 9) add('sdMarksLine', [{ name: s % 2 ? 'The Stopped Bell' : '', s }], omen.sdMarksLine({ name: s % 2 ? 'The Stopped Bell' : '', s }));
T('sdHourLine', (o) => omen.sdHourLine(o), WHERE.map(([near, region, province]) => [{ name: 'The Brass Hollow', near, region, province }]).concat([[{ name: '', near: 'x', region: '' }]]));
for (const e of ['daggerfall', 'sentinel', 'wayrest', 'orsinium', 'underking', 'blades', 'nope', null]) add('sdRumorLine', ['Wayrest', e], omen.sdRumorLine('Wayrest', e));

// ─── sdSite ───
T('sdSalt', site.sdSalt, [0, 1, 2, 2047, 2048, 2049, 4095, -3, 2.9, 1e10, NaN].map((n) => [n]));
for (let i = 0; i < 15; i++) {
  const loc = bayLoc();
  add('cityPixelOf', [loc], site.cityPixelOf(loc));
  const reg = regLoc();
  add('cityPixelOf', [reg], site.cityPixelOf(reg));
}
add('cityPixelOf', [{ px: 2.5, py: 3, mapTableData: { mapId: 123456 } }], site.cityPixelOf({ px: 2.5, py: 3, mapTableData: { mapId: 123456 } }));
const projSite = (x, list) => x && { s: x.s, px: x.px, py: x.py, city: list.indexOf(x.city), cityName: x.cityName, cityRegion: x.cityRegion, region: x.region, lane: x.lane ?? null };
// One case a world: its locations, scans and places once, every question asked of them answered together.
for (let t = 0; t < 10; t++) {
  const locs = Array.from({ length: 24 }, () => bayLoc());
  locs.push(bayLoc({ name: 'Daggerfall', regionIndex: 17, mapTableData: { mapId: 1, locationType: 0 } }), bayLoc({ regionIndex: 2.5 }));
  const names = (i) => ['', 'Alik\'r', 'Daggerfall', 'Wayrest'][i % 4];
  const out = { cities: {}, sites: [], theatre: {}, theatreSites: [] };
  for (const r of [-1, 16, 17, 18, 21])
    out.cities[r] = site.sdCities(locs, r, { isBase: (l) => l.locationIndex % 11 !== 0, regionNameOf: names }).map((l) => locs.indexOf(l));
  // a scan: suitable pixels about the towns, each its nearest town's
  const cities = site.sdCities(locs, -1, { isBase: () => true, regionNameOf: names });
  const towns = locs.map((l) => site.cityPixelOf(l));
  const byRegion = new Map(),
    townAt = {};
  for (let k = 0; k < 60; k++) {
    const ti = Math.floor(rnd() * towns.length),
      id = towns[ti].py * 1000 + towns[ti].px + Math.floor(rnd() * 5);
    townAt[id] = rnd() < 0.9 ? ti : -1;
    const reg = Math.floor(rnd() * 3);
    if (!byRegion.has(reg)) byRegion.set(reg, []);
    byRegion.get(reg).push(id);
  }
  const scan = { byRegion, towns, townAt };
  const dry = (px, py) => (px + py) % 3 !== 0;
  for (const [s, r] of [[1 + t * 31, -1], [5 + t, 17], [900 + t, -1]])
    out.sites.push(projSite(site.findSdSite({ s, r }, scan, cities), locs), projSite(site.findSdSite({ s, r }, scan, cities, dry), locs));
  // a theatre
  const places = Array.from({ length: 20 }, () => regLoc());
  const pn = pick(['Skyrim', '', 'Solitude']);
  for (const [th, r] of [[1, -1], [2, 62], [3, -1]])
    out.theatre[`${th}:${r}`] = site.sdTheatreCities({ inTheatre: () => places }, th, r, { provinceName: pn }).map((p) => places.indexOf(p));
  const tc = site.sdTheatreCities({ inTheatre: () => places }, 1, -1, {});
  const ttowns = places.map((p) => ({ px: p.px, py: p.py }));
  const townOf = [];
  for (let k = 0; k < 50; k++) {
    const ti = Math.floor(rnd() * ttowns.length);
    townOf.push([(ttowns[ti].py + 8192 + Math.floor(rnd() * 3)) * 16384 + ttowns[ti].px + 8192 + Math.floor(rnd() * 3), ti]);
  }
  const tdry = (px, py) => (px * 7 + py) % 4 !== 0;
  for (const [s, r] of [[10_000_001 + t, -1], [30_000_009 + t, 62]]) {
    const ts = { towns: ttowns, townOf };
    out.theatreSites.push(projSite(site.findSdTheatreSite({ s, r }, ts, tc), places), projSite(site.findSdTheatreSite({ s, r }, ts, tc, tdry), places));
  }
  add('sdSiteWorld', [t, locs, [...byRegion.values()], townAt, places, townOf, pn], out);
}
for (let s = 1; s < 40; s++) add('pickSdTemplate', [s * 17, s % 6], site.pickSdTemplate(s * 17, Array.from({ length: s % 6 }, (_, i) => i)));
T('sdWorldMapId', site.sdWorldMapId, [1, 2, 32767, 32768, 10_000_001, 80_032_770, 89_999_999, 0].map((n) => [n]));
T('worldPixelOfKey', worldPixelOfKey, [0, 8192 * 16384 + 8192, 134225920 + 5, 16383, 268435455].map((n) => [n]));

// ─── sdScore ───
for (const [x, z] of [[0, 246], [0, 200], [0, 199.9], [0, 196], [30, 220], [0, 69], [0, 68.9], [0, 66], [0, 10], [NaN, 0], [5, Infinity]])
  for (const was of [null, 'arena', 'steps', 'hall']) add('sdScorePlace', [x, z, was], score.sdScorePlace(x, z, was));
const scoreStates = [];
for (let i = 0; i < 12; i++) {
  const st = { ...link.SD_FIGHT_EMPTY, fi: pick([0, 1, 2]), ph: pick([1, 2, 3]), ends: pick([0, NOW + 30_000, NOW + 90_000, NOW - 1, NOW + 1e9]), ended: pick([0, 0, NOW - 5]), lost: pick([0, 0, NOW]) };
  if (rnd() < 0.3) st.fell = { at: NOW - pick([0, 2000, 20000, 60000]), top: 'Iona', n: 2 };
  scoreStates.push(st);
}
for (const st of scoreStates)
  for (const place of [null, 'hollow', 'arena', 'steps', 'hall'])
    for (const col of [false, true]) add('hourScoreFor', [place, st, NOW, col], score.hourScoreFor(place, st, NOW, col));
for (let i = 0; i < 12; i++) {
  const H = score.createHourScore();
  const steps = [];
  for (let k = 0; k < 10; k++) {
    const st = pick(scoreStates),
      place = pick(['arena', 'hall', null]),
      now = NOW + k * pick([500, 4000, 20000]),
      col = rnd() < 0.2;
    steps.push([place, st, now, col, H.want(place, st, now, col)]);
  }
  add('hourScore', [steps.map((x) => x.slice(0, 4))], steps.map((x) => x[4]));
}

// ─── sdSpoils ───
T('sdSpoilsDay', spoils.sdSpoilsDay, [[1], ['x'], [999999999]]);
T('sdSpoilsSlot', spoils.sdSpoilsSlot, ['sd:1', 'sd:0', 'sd:999999999', 'sd:1234567890', 'sd:', 'sd:01', 'x', 7, null, 'sd:5 '].map((d) => [d]));
for (const seed of [0, 1, 0xffffffff, 12345, -7, 2 ** 33 + 5])
  for (const lv of [1, 0, -3, 12, 60.7, NaN, 'x']) add('sdSpoilsGold', [seed, lv], spoils.rollSdSpoils(seed, lv).gold);

// ─── sdSlots ───
for (let i = 0; i < 25; i++) {
  const store = new Map();
  if (rnd() < 0.4) store.set('sd.k', pick(['[1,2,3]', '[', '{"a":1}', '[1.5,"x",4]', 'null']));
  const raw0 = store.get('sd.k') ?? null;
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => void store.set(k, v) };
  let me = null,
    t = NOW;
  const K = sdSlotsKept('sd.k', () => me, () => storage, () => t);
  const ops = [],
    outs = [];
  for (let k = 0; k < 14; k++) {
    const op = pick(['has', 'add', 'add', 'mayRise', 'rise', 'me', 'tick', 'poke']);
    const s = pick([1, 2, 3, 4, 9, 10, 11, 12, 13, 14, ...(op === 'mayRise' || op === 'rise' ? [null] : [])]);
    if (op === 'me') me = pick([null, 'acc1', 'acc2']);
    if (op === 'tick') t += pick([1000, 59_000, 61_000]);
    if (op === 'poke') store.set(me ? `sd.k:${me}` : 'sd.k', '[42]');
    ops.push([op, s, me, t]);
    outs.push(op === 'has' ? K.has(s) : op === 'mayRise' ? K.mayRise(s) : op === 'add' ? (K.add(s), null) : op === 'rise' ? (K.rise(s), null) : null);
  }
  add('sdSlots', [raw0, ops], { outs, store: Object.fromEntries(store) });
}

// ─── sdReceipt and sdClaims ───
const b64 = (o) => Buffer.from(typeof o === 'string' ? o : JSON.stringify(o)).toString('base64url');
const sdClaimsBase = () => ({ d: 1 + Math.floor(rnd() * 1000), b: 'remnant', s: 'acct' + Math.floor(rnd() * 1e6), c: Math.floor(rnd() * 4294967296), x: pick(['dealt', 'stood']), l: 1 + Math.floor(rnd() * 60), i: 1_800_000_000, e: 1_800_000_000 + pick([1, 604800, 604801, 0, -5]) });
const SD_BAD = [{}, { n: 1 }, { d: 0 }, { d: 1e9 }, { b: 'x' }, { s: 'a' }, { s: 'a'.repeat(41) }, { s: 'ok-id_1' }, { c: -1 }, { c: 4294967296 }, { x: 'x' }, { l: 0 }, { l: 1000 }, { m: [1, 2, 3, 4, 1, 6] }, { m: [1, 2, 3, 4, 2, 6] }, { m: [1, 2, 3] }, { m: null }, { i: 1.5 }, { r: 1 }, { h: 0 }, { m: [0, 0, 0, 0, 0, 999999] }, { m: [0, 0, 0, 0, 0, 1e6] }];
for (const bad of SD_BAD) {
  const c = { ...sdClaimsBase(), ...bad };
  add('sdReceiptValid', [c], sdr.sdReceiptValid(c));
  for (const sig of ['', 'c2ln']) {
    const r = `h1.${b64(c)}.${sig}`;
    add('readSdReceipt', [r], sdr.readSdReceipt(r));
  }
}
T('sdReceiptValid', sdr.sdReceiptValid, [[null], [[]], ['x'], [1]]);
T('readSdReceipt', sdr.readSdReceipt, [['h1..'], ['x'], ['h2.' + b64(sdClaimsBase()) + '.'], ['h1.' + b64('not json') + '.'], ['h1.' + b64('[1]') + '.'], ['h1.' + b64(sdClaimsBase()) + '.x.y'], ['h1.' + b64({ ...sdClaimsBase(), s: 'x'.repeat(40), pad: 'y'.repeat(300) }) + '.'], ['h1.' + b64(sdClaimsBase()).slice(0, -1) + '!.'], [7]]);
const ANS = [{ ok: true }, { ok: true, data: { why: 'guest' } }, { ok: 1 }, { ok: 0, error: 'receipt' }, { ok: false, error: 'receipt', why: 'signature' }, { ok: false, error: 'receipt', why: 'claims' }, { ok: false, error: 'offline' }, {}, { ok: '' }, { error: 'honours-twice' }, { error: 'battle-none' }, { error: 'battle-void' }, { error: 'royal-none' }, { error: 'royal-over' }, { error: 'not-yours' }, { error: 'receipt', why: 'clock' }, { error: 'receipt', why: 'future' }, { ok: [] }];
T('sdClaimVerdict', sdClaims.sdClaimVerdict, ANS.map((a) => [a]));
T('sdRecordText', sdClaims.sdRecordText, [{ broken: 0 }, { broken: 3 }, { broken: -1 }, { broken: 2.5 }, {}, { broken: '3' }, { broken: 9007199254740993 }].map((r) => [r]).concat([[null]]));
T('sdClaimRecorded', sdClaims.SD_CLAIM_TEXT.recorded, [[1], [12], [0]]);

// ─── siegeRef ───
const KEYS = ['siege:0:0', 'siege:4294967295:12', 'siege:12345678901:1', 'siege:01:2', 'siege:5:1234567', 'siege:5:-1', 'royal:7:3', 'royal:0:0', 'royal:x:1', 'siege:5:3 ', '', 'x'];
T('isSiegeRoom', ref.isSiegeRoom, KEYS.map((k) => [k]));
T('siegeOfRoom', ref.siegeOfRoom, KEYS.map((k) => [k]));
T('isRoyalRoom', ref.isRoyalRoom, KEYS.map((k) => [k]));
T('isBattleRoom', ref.isBattleRoom, KEYS.map((k) => [k]));
T('battleOfRoom', ref.battleOfRoom, KEYS.map((k) => [k]));
T('siegeRoomKey', ref.siegeRoomKey, [[5, 3], [0, 0], [2.5, 1]]);
T('royalRoomKey', ref.royalRoomKey, [[5, 3], [4294967295, 99]]);
T('siegeVitality', ref.siegeVitality, [0, 1, 2, 49.9, 50, 51, 200, -5, NaN, 'x'].map((n) => [n]));
T('pvpHitMax', (m) => ref.pvpHitMax({ max: m }), [0, 1, 2, 3, 300, 400, 3000, -10, NaN].map((n) => [n]));
const WS = [-1, 112, 113, 115, 119, 124, 126, 127, 129, 130, 131, 560, 562, 2.5];
T('pvpBlowKind', ref.pvpBlowKind, WS.map((w) => [w]));
T('siegeIsBow', ref.siegeIsBow, WS.map((w) => [w]));
for (const w of WS) for (const m of [0, 3, 9, 10, -1, 1.5]) add('armsTop', [w, m], ref.armsTop(w, m));
const WA = [null, [10, 0], [10, 1], [0, 0], [35, 0], [36, 0], [10, 2], [1.5, 0], [10], 'x'];
T('armsOk', ref.armsOk, WA.map((w) => [w]));
for (const w of [null, -1, 113, 123, 560, 999]) for (const m of [0, 9]) for (const wa of WA.slice(0, 6)) add('siegeBlowMax', [w, m, wa], ref.siegeBlowMax(w, m, wa));
const item = () => ({ group: pick(['Weapons', 'Weapons', 'Armor']), templateIndex: pick(WS), ...(rnd() < 0.8 ? { material: pick([0, 3, 9, null]) } : {}), equipSlot: pick([19, 21, 20]) });
for (let i = 0; i < 30; i++) {
  const items = Array.from({ length: Math.floor(rnd() * 5) }, item);
  if (rnd() < 0.2) items.push(null, 7);
  add('armsOf', [items], ref.armsOf(items, (it) => it.material !== 9));
  const w = pick([null, -1, ...items.filter((x) => x && x.templateIndex).map((x) => x.templateIndex), 120]),
    m = pick([0, 3, 9]);
  add('siegeHeld', [{ items }, w, m], ref.siegeHeld({ items }, w, m));
}
add('armsOf', ['x'], ref.armsOf('x', () => true));
add('siegeHeld', [null, 113, 0], ref.siegeHeld(null, 113, 0));
for (const now of [0, 19999, 20000, NOW, NOW + 12345]) for (const wv of [20000, 30000, 5000]) add('siegeNextWave', [now, wv], ref.siegeNextWave(now, wv));
T('siegeThrone', (t) => ref.SIEGE_THRONE[t] ?? ref.SIEGE_THRONE.palace, [['palace'], ['crown'], ['x']]);
T('siegeLengthMs', (k) => ref.SIEGE_LENGTH_MS[k] ?? null, [['palace'], ['crown'], ['tourney'], ['revolt'], ['x']]);
T('siegeBannerCount', ref.siegeBannerCount, [['palace'], ['crown'], ['']]);
const pt = () => [Math.round(rnd() * 2e6) - 1e6, Math.round(rnd() * 2e6) - 1e6];
const SF = [null, [], [pt()], [pt(), [1, NaN]], [pt(), pt(), pt(), pt(), pt(), pt()], [pt(), pt(), pt(), pt(), pt(), pt(), pt()], [pt(), pt(), pt(), pt(), pt(), [1, 2e9]], [pt(), pt(), pt(), pt(), pt(), [1]], [[1, 2], [3, 4], [5, 6], [7, 8], [9, 10], [11, 12]]];
for (const sf of SF) for (const [tier, kind] of [['palace', 'siege'], ['crown', 'siege'], ['palace', 'royal'], ['crown', 'tourney']]) add('fieldOf', [sf, tier, kind], ref.fieldOf(sf, tier, kind));
const SX = [null, [0, -1, 0, 0, 0], [3, 3, 999, 1, 3], [4, 0, 0, 0, 0], [0, -1, 1, 0, 0], [0, 0, 1000, 0, 0], [0, 0, 1, 2, 0], [0, -2, 0, 0, 0], [0, 0, 0, 0], [1.5, 0, 0, 0, 0], [0, 1, 5, 1, 2], 'x'];
for (const sx of SX) for (const [tier, kind] of [['palace', 'siege'], ['crown', 'siege'], ['palace', 'royal']]) add('worksOf', [sx, tier, kind], ref.worksOf(sx, tier, kind));
T('siegeGateVitality', ref.siegeGateVitality, [0, 1, 2, 3, 4, -1, NaN, 1.5].map((n) => [n]));
T('siegeRamVitality', ref.siegeRamVitality, [[0], [1], [true], [false]]);
for (const tier of ['palace', 'crown', 'x']) for (const walls of [0, 1, 3, 5, -1, NaN]) for (const side of ['attack', 'defend']) add('siegeWaveMs', [tier, walls, side], ref.siegeWaveMs({ tier, works: { walls } }, side));
T('isSiegeNpcId', ref.isSiegeNpcId, ['n0', 'n12', 'n13', 'n01', 'n', 'x1', 'n9', 7].map((x) => [x]));
for (let i = 0; i < 30; i++) {
  const n = { kind: pick(['guard', 'rebel', 'captain', 'x']), x: Math.round(rnd() * 4000), z: Math.round(rnd() * 4000), tx: Math.round(rnd() * 4000), tz: Math.round(rnd() * 4000), at: pick([0, NOW - 2000, NOW + 500]) };
  if (i % 6 === 0) n.tx = n.x, n.tz = n.z;
  add('siegeNpcAt', [n, NOW], ref.siegeNpcAt(n, NOW));
}
for (const [stood, felled] of [[0, 0], [0, 1], [899, 0], [900, 0], [1800, 0]]) for (const kind of ['siege', 'revolt', 'tourney']) for (const at of [NOW, NOW + 1_800_000, NOW - 5]) add('honoured', [stood, felled, kind, at, NOW], ref.honoured({ stood, felled }, { kind, at, startMs: NOW }));

// ─── refereeHealthShare ───
T('pvpHealShare', share.pvpHealShare, [0, 100, 119, 120, 160, 300, 1000, -50, NaN, Infinity].map((n) => [n]));
const SHARES = [null, {}, { guard: [50, 80, 120] }, { guard: [10] }, { ward: [15, 30, 50, 70, 90] }, { ward: [20] }, { shield: 10 }, { shield: 25 }, { shield: 40 }, { shield: NaN }, { dodge: 200, evade: 5 }, { dodge: 1000, evade: 30 }, { dodge: -5, evade: NaN }];
for (const s of SHARES) {
  const fighter = s && { share: s };
  for (const kind of ['edged', 'blunt', 'unarmed', 'x']) for (const want of [0, 1, 37, -3]) add('guardedBlow', [s, kind, want], share.guardedBlow(fighter, kind, want));
  for (const el of [0, 3, 4, 5, null, 1.5]) for (const want of [0, 40]) add('wardedCast', [s, el, want], share.wardedCast(fighter, el, want));
  for (const shaft of [false, true]) for (const want of [0, 1, 50]) add('shieldedBlow', [s, shaft, want], share.shieldedBlow(fighter, shaft, want));
  for (const [by, to] of [[null, null], [10, 20], [20, 10], [1, 50], [2.5, 30]]) add('pvpEvadeChance', [s, by, to], share.pvpEvadeChance(fighter, by, to));
}

// ─── siegeField ───
const fr = () => {
  const ax = q2(rnd() * 60 - 30), az = q2(rnd() * 60 - 30), y = q2(rnd() * 10);
  const f = { door: { a: [ax, y, az], b: [q2(ax + rnd() * 4 - 2), y, q2(az + rnd() * 4 - 2)] }, box: [ax - 8, 0, az - 6, ax + 5, 9, az + 7].map(q2) };
  if (rnd() < 0.5) f.normal = pick([[1, 0, 0], [0, 0, -1], [0.3, 0, 0.3]]);
  if (rnd() < 0.1) f.door.b = [...f.door.a];
  if (rnd() < 0.05) f.box = [1, 2];
  return f;
};
for (let i = 0; i < 30; i++) {
  const f = fr();
  add('doorFace', [f], field.doorFace(f));
}
add('doorFace', [null], field.doorFace(null));
for (let i = 0; i < 12; i++) {
  const doors = Array.from({ length: 1 + Math.floor(rnd() * 4) }, () => ({ ...fr(), ...(rnd() < 0.2 ? { arena: true } : {}) }));
  add('castleEntranceOf', [doors], field.castleEntranceOf(doors));
}
for (let i = 0; i < 40; i++) {
  const frames = new Map(), fj = {};
  const keys = Array.from({ length: 8 }, (_, k) => `k${k}`);
  for (const k of keys) if (rnd() < 0.85) frames.set(k, (fj[k] = fr()));
  const bk = (n) => Array.from({ length: n }, () => pick(keys.concat(['none'])));
  const town = {
    palaceKeys: bk(Math.floor(rnd() * 3)), templeKeys: bk(Math.floor(rnd() * 2)), hallKeys: bk(Math.floor(rnd() * 3)),
    gates: Array.from({ length: Math.floor(rnd() * 3) }, () => (rnd() < 0.9 ? { box: fr().box } : null)),
    boards: Array.from({ length: Math.floor(rnd() * 4) }, () => (rnd() < 0.9 ? { box: fr().box } : null)),
    bounty: [0, 2].filter(() => rnd() < 0.5), centre: [q2(rnd() * 10), q2(rnd() * 10)], tier: pick(['palace', 'crown']),
    castle: rnd() < 0.6 ? fr() : null,
  };
  const f = field.siegeFieldOf({ ...town, frames, bounty: new Set(town.bounty) });
  const px = pick([100, 950, -1200, 3000]), py = pick([20, 480, -800, 2500]);
  add('siegeFieldOf', [{ ...town, frames: fj }, px, py], { f, wire: field.siegeFieldWire(px, py, f), ring: field.royalRingWire(px, py, f) });
}
for (let i = 0; i < 10; i++) {
  const boards = Array.from({ length: 1 + Math.floor(rnd() * 5) }, () => (rnd() < 0.85 ? { box: fr().box } : null));
  const bounty = [0, 1, 3].filter(() => rnd() < 0.4), centre = rnd() < 0.8 ? [q2(rnd() * 20 - 10), q2(rnd() * 20 - 10)] : null;
  add('noticeBoardIndex', [boards, bounty, centre], noticeBoardIndex(boards, new Set(bounty), centre));
}
const blocks = Array.from({ length: 5 }, (_, i) => ({ x: i, y: i * 2, dfBlock: { rmbBlock: { fldHeader: { buildingDataList: Array.from({ length: 4 }, () => ({ buildingType: pick([0, 2, 0x1b, 14]) })) }, ...(i % 2 ? { subRecords: [1, 2] } : {}) } } }));
for (const ty of [0, 2, 0x1b, 14, 99]) add('buildingKeysOfType', [blocks, ty], field.buildingKeysOfType(blocks, (x, y, i) => `${x}:${y}:${i}`, ty));

// ─── siegeLink ───
add('siegeStateEmpty', [], slink.SIEGE_STATE_EMPTY);
T('siegeClockText', slink.siegeClockText, [0, 1, 999, 1000, 59_001, 3_599_000, 3_600_000, 3_661_500, -5, 86_400_000].map((n) => [n]));
const IDS = ['a1', 'a2', 'b1', 'b2', 'n0', 'n1', 'n2', 'n13'];
const sWord = () => {
  switch (pick(['st', 'hp', 'hp', 'fell', 'up', 'f', 'f', 'end', 'no', 'zz'])) {
    case 'st': return { k: 'st', f: IDS.slice(0, 4).filter(() => rnd() < 0.8).map((id) => { const m = pick([300, 400]); return [id, Math.floor(rnd() * m), m, pick([0, 1]), pick([0, 1, 2, undefined])]; }) };
    case 'hp': { const m = 400; return { k: 'hp', id: pick(IDS), h: pick([0, 120, 400]), m }; }
    case 'fell': return { k: 'fell', id: pick(IDS) };
    case 'up': return { k: 'up', id: pick(IDS) };
    case 'f': return {
      k: 'f', b: Array.from({ length: pick([3, 4]) }, () => [pick([0, 1, 2]), Math.floor(rnd() * 20), pick([0, 1, 2])]), th: pick([0, 50, 120, 400]),
      s: NOW - pick([0, 60_000, -90_000]), e: NOW + pick([1_000_000, 4_000_000]), n: [3, 2, Math.floor(rnd() * 9)],
      ...(rnd() < 0.6 ? { g: pick([[3000, 4500], [0, 4500]]) } : {}), ...(rnd() < 0.5 ? { r: pick([[2000, 3000, 4, 2], [0, 0, 0, 1], [1500, 4500, 9, 0]]) } : {}),
      ...(rnd() < 0.5 ? { w: pick([0, 1, 3]) } : {}),
      ...(rnd() < 0.6 ? { np: ['n0', 'n1', 'n2'].filter(() => rnd() < 0.8).map((id, i) => [id, pick([1, 2, 3, 0, 7]), 200, 400, 1000 + i, 2000, 1400, 2300, pick([0, 1]), pick([0, NOW + 500])]) } : {}),
      ...(rnd() < 0.3 ? { v: 1 } : {}),
    };
    case 'end': return { k: 'end', r: pick(['attack', 'defend', 'tie', 'forfeit', 'absent']), a: pick([0, 1]), ...(rnd() < 0.5 ? { rc: 's1.x.y' } : {}) };
    case 'no': return { k: 'no', m: 'the battle is full' };
    default: return { k: 'zz' };
  }
};
const guild = () => (rnd() < 0.15 ? null : { name: pick(['The Silver Hand', 'Ebon Oath', '']), ...(rnd() < 0.7 ? { tag: pick(['SH', 'EO', '']) } : {}) });
const HON = [[false, null], [true, null], [true, 'Claimed by hand.'], [true, { spent: true }], [true, { marks: 1500, xp: 12000 }], [true, { marks: 0, xp: 3 }]];
for (let i = 0; i < 70; i++) {
  const words = Array.from({ length: 4 + Math.floor(rnd() * 10) }, sWord);
  let st = slink.SIEGE_STATE_EMPTY;
  const now = NOW + 30_000;
  for (const w of words) st = slink.foldSiege(st, w, now);
  const battle = { seat: pick(['Anticlere', 'daggerfall', '']), kind: pick(['siege', 'siege', 'tourney', 'revolt']), tier: pick(['palace', 'crown']), attacker: guild(), defender: guild() };
  const me = pick(['a1', 'b1', 'zz']), watching = rnd() < 0.15, [hasH, hon] = pick(HON), claimable = rnd() < 0.5;
  const out = { state: st };
  try {
    out.hud = slink.siegeHudModel(st, battle, me, now, { watching, ...(hasH ? { honours: hon } : {}), claimable });
    delete out.hud.arms;
  } catch {
    continue; // a vitality past its whole, which the JS cannot draw
  }
  out.rising = slink.siegeRisingLine(st);
  out.guards = slink.siegeGuardsText(st);
  out.results = ['attack', 'defend', 'tie', 'forfeit', 'absent'].map((r) => slink.siegeResultTitle({ r }, battle));
  out.npcs = st.npcs.map((n) => slink.siegeNpcShown(n, now + 1500));
  add('siegeLink', [words, now, battle, me, watching, hasH, hon, claimable], out);
}
add('foldSiege', [[null]], slink.foldSiege(slink.SIEGE_STATE_EMPTY, null, NOW));
for (const b of [[0, 0, 0], [1, 0, 0], [2, 5, 1], [0, 5, 1], [1, 5, 1], [1, 0, 2], [2, 7, 2]]) for (const [att, def] of [[{ tag: 'SH' }, { name: 'Ebon' }], [null, null]]) add('bannerMark', [b, att, def], slink.bannerMark(b, att, def));
T('siegeClaimRefusal', slink.siegeClaimRefusal, [{ error: 'honours-twice' }, { error: 'battle-none' }, { error: 'receipt' }, { error: 'x' }, {}].map((a) => [a]).concat([[null]]));
for (const [hasH, hon] of HON) add('siegeHonourLine', [hasH, hon], slink.siegeHonourLine(hasH ? hon : undefined));
T('marksText', marksText, [0, 1, 1500, 1234567.5, -3].map((n) => [n]));

// ─── siegeHerald ───
for (const week of [0, 1, 52, -1]) {
  const start = herald.heraldMarks(week, 0)[0][1] + 3 * 86_400_000 + 20 * 3_600_000;
  add('heraldMarks', [week, start], herald.heraldMarks(week, start));
  for (const dt of [-8 * 86_400_000, -86_400_001, -86_400_000, -3_600_000, -300_001, -300_000, -1, 0, 5]) add('heraldDue', [week, start, start + dt], herald.heraldDue(week, start, start + dt));
}
add('heraldDue', [3, NaN, 0], herald.heraldDue(3, NaN, 0));

// ─── siegeReceipt ───
const sBase = () => ({ s: 'acct' + Math.floor(rnd() * 1e6), sk: Math.floor(rnd() * 4294967296), sw: Math.floor(rnd() * 300), sd: pick(['attack', 'defend']), r: pick(['attack', 'defend', 'tie', 'forfeit', 'absent']), a: pick([0, 1]), h: pick([0, 1]), i: 1_800_000_000, e: 1_800_000_000 + pick([1, 604800]) });
const S_BAD = [{}, { th: 1 }, { th: 0 }, { th: 2 }, { th: null }, { n: 1 }, { l: 'x' }, { sk: -1 }, { sk: 4294967296 }, { sw: -1 }, { sw: 1.5 }, { sd: 'x' }, { r: 'x' }, { a: 2 }, { h: true }, { e: 1_800_000_000 }, { e: 1_800_604_801 }, { s: 'bad id' }];
for (const bad of S_BAD) {
  const c = { ...sBase(), ...bad };
  add('siegeReceiptValid', [c], sreceipt.siegeReceiptValid(c));
  for (const sig of ['', 'c2ln']) add('readSiegeReceipt', [`s1.${b64(c)}.${sig}`], sreceipt.readSiegeReceipt(`s1.${b64(c)}.${sig}`));
}
const rBase = () => ({ s: 'winner1', l: 'loser22', sk: 9, sw: 4, n: 1 + Math.floor(rnd() * 100), i: 1_800_000_000, e: 1_800_000_100 });
const R_BAD = [{}, { l: 'winner1' }, { n: 0 }, { n: 1e9 }, { n: 1e9 + 1 }, { th: 0 }, { sd: 'attack' }, { l: 'x' }, { sk: 1.5 }, { extra: 1 }];
for (const bad of R_BAD) {
  const c = { ...rBase(), ...bad };
  add('royalReceiptValid', [c], sreceipt.royalReceiptValid(c));
  for (const sig of ['', 'c2ln']) add('readRoyalReceipt', [`t1.${b64(c)}.${sig}`], sreceipt.readRoyalReceipt(`t1.${b64(c)}.${sig}`));
}
for (const r of ['x', 's1..', 't1..', `s1.${b64(sBase())}`, `t1.${b64(sBase())}.`, `s1.${b64(rBase())}.`, 's1.' + 'A'.repeat(400) + '.']) {
  add('readSiegeReceipt', [r], sreceipt.readSiegeReceipt(r));
  add('readRoyalReceipt', [r], sreceipt.readRoyalReceipt(r));
}

// ─── siegeClaims and siegeSession ───
T('siegeClaimSettles', sclaims.siegeClaimSettles, ANS.map((a) => [a]).concat([[null]]));
T('royalClaimSettles', sclaims.royalClaimSettles, ANS.map((a) => [a]).concat([[null]]));
T('duelClaimSettles', sclaims.duelClaimSettles, ANS.map((a) => [a]).concat([[null]]));
for (const n of [0, 1, 2, 3, 4, 5, 6, 10, 2000, -1, NaN]) for (const first of [undefined, 1000]) add('passRetryMs', [n, first ?? null], session.passRetryMs(n, first));
T('isBattleLeaveCommand', session.isBattleLeaveCommand, ['/leave', '/LEAVE', '  /leave  ', '/leave now', 'leave', '', '﻿/leave', '/leave\n'].map((t) => [t]).concat([[null]]));
const ST = session.SIEGE_SESSION_TEXT;
add('sessionText', [], {
  notHere: ST.notHere('Anticlere'), old: ST.old, entered: ['watch', 'attack', 'defend'].map(ST.entered), left: ST.left, refused: ST.refused('it is full'),
  away: ST.away('Wayrest'), closed: ST.closed, breach: ST.breach('Sentinel'), ramDown: ST.ramDown, captainDown: ST.captainDown, struckBy: ['guard', 'captain', 'rebel', 'x'].map(ST.struckBy), none: session.BATTLE_NONE_TEXT,
});

console.log(`sdsiege: ${write('sdsiege.json')} cases`);
