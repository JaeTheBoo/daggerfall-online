// The raids, dragons and staff events fixture: every client rule of the raidstaff group run on the real JS, its answer
// recorded for crates/dfo-events/tests/raidstaff.rs. Deterministic: every draw comes from a seeded mulberry32.
import { eventCases } from './cases.mjs';
import * as law from '../../../src/net/raid/raidLaw.js';
import * as front from '../../../src/net/frontLaw.js';
import * as kinds from '../../../src/systems/raidKinds.js';
import * as spoils from '../../../src/systems/raidSpoils.js';
import * as receipt from '../../../src/net/raid/raidReceipt.js';
import * as claims from '../../../src/net/raid/raidClaims.js';
import * as parties from '../../../src/systems/raidingParties.js';
import * as sea from '../../../src/systems/seaRaiders.js';
import * as dlaw from '../../../src/net/dragon/dragonLaw.js';
import * as body from '../../../src/net/dragon/dragonBody.js';
import * as brain from '../../../src/net/dragon/dragonBrain.js';
import * as dreceipt from '../../../src/net/dragon/dragonReceipt.js';
import * as dclaims from '../../../src/net/dragon/dragonClaims.js';
import * as kwire from '../../../src/net/dragon/dragonKeepWire.js';
import * as link from '../../../src/net/dragon/dragonLink.js';
import * as keep from '../../../src/systems/dragon/dragonKeep.js';
import * as mount from '../../../src/systems/dragon/dragonMount.js';
import * as site from '../../../src/systems/dragon/dragonSite.js';
import * as dspoils from '../../../src/systems/dragon/dragonSpoils.js';
import * as words from '../../../src/systems/dragon/dragonWords.js';
import * as flight from '../../../src/systems/dragon/dragonFlight.js';
import * as journey from '../../../src/systems/dragon/dragonJourney.js';
import * as sdragon from '../../../src/systems/staffDragon.js';
import * as slaw from '../../../src/net/staffEvent/staffEventLaw.js';
import * as sreceipt from '../../../src/net/staffEvent/staffEventReceipt.js';
import * as sspoils from '../../../src/systems/staffEventSpoils.js';
import * as sevents from '../../../src/systems/staffEvents.js';
import { gateHash } from '../../../src/net/gate/gateLaw.js';
import { worldPixelKey } from '../../../src/world/worldWide/worldGrid.js';

const { add, write } = eventCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261120);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const b64 = (s) => Buffer.from(s).toString('base64url');
const rcpt = (v, c, sig = 'c2ln') => `${v}.${b64(JSON.stringify(c))}.${sig}`;
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));

// ── raidLaw ────────────────────────────────────────────────────────────────────────────────────────────────────────
const keys = ['0:0:0', '61:9999:9999999', '62:-1:5', '70:-99999999:0', '71:-1:0', '62:5:1', '5:-3:1', '00:1:1', '5:01:1',
  '5:1:01', '5:10000:1', '5:1:10000000', '1:2', '1:2:3:4', '', 'a:b:c', '63:-0:1', '12:345:20000', '6:12:3', '59:1:1',
  '60:1:1', '61:1:1', '69:-12345678:1', '69:-123456789:1', ' 1:2:3'];
for (let i = 0; i < 40; i++) keys.push(`${int(0, 70)}:${int(0, 1) ? int(0, 9999) : -int(1, 9999999)}:${int(0, 99999)}`);
for (const k of keys) {
  add('raidKeyOk', [k], law.RAID_KEY_RE.test(k));
  add('raidDayOfKey', [k], law.raidDayOfKey(k));
  add('raidLaneOfKey', [k], law.raidLaneOfKey(k));
  for (const [px, py] of [[10, 10], [999, 499], [1000, 10], [-5, 30], [8191, -8191], [8192, 0], [1.5, 2]])
    add('raidSideOk', [k, px, py], law.raidSideOk({ key: k, px, py }));
}
for (let i = 0; i < 60; i++) {
  const w = { key: pick(keys), st: int(0, 2e7), tg: int(15, 25), ty: int(0, 2), px: int(-2000, 2000), py: int(-2000, 2000) };
  add('raidSig', [w.st, w.tg, w.ty, w.px, w.py], law.raidSig(w));
  add('raidLedgerId', [w.key, w.st, w.tg, w.ty, w.px, w.py], law.raidLedgerId(w));
  add('raidKindOfTuple', [w.key, w.st, w.tg, w.ty], law.raidKindOfTuple(w.key, w.st, w.tg, w.ty));
}
for (const s of ['1.15.0.10.20', '12345678901.25.2.-999.-9999', '123456789012.1.1.1.1', '1.123.1.1.1', '1.1.12.1.1',
  '1.1.1.12345.1', '1.1.1.1', 'a.1.1.1.1', '1.1.1.-1.-1', '1.1.1.--1.1', ''])
  add('raidSigOk', [s], law.RAID_SIG_RE.test(s));
for (const ty of [0, 1, 2, 3, -1, 1.5]) for (const t of [145, 136, 138, 135, 139, 7, 12, 24, 0])
  add('raidPartyKind', [ty, t], law.raidPartyKind(ty, t));
for (const [day, lane] of [[0, 0], [1, 0], [20000, 0], [20000, 3], [5, 9], [123456, 1], [7, -1], [7, 2.5], [9999999, 8]]) {
  const r = law.raidDayRandom(day, lane);
  add('raidDayRandom', [day, lane], Array.from({ length: 8 }, r));
}
for (const n of [0, 1, 2, 3, 5, 62, 64, 65, 200, -3, 2.7, NaN]) {
  add('raidsPerDay', [n], law.raidsPerDay(n));
  add('raidLaneCount', [n], law.raidLaneCount(n));
}
for (const r of [-1, 0, 30, 61, 62, 63, 69, 70, 71, 1.5, NaN]) add('raidLaneOfRegion', [r], law.raidLaneOfRegion(r));
for (const l of [-1, 0, 1, 5, 8, 9, 10, 1.5]) {
  add('raidLaneOpen', [l], law.raidLaneOpen(l));
  add('raidLaneParties', [l], [...law.raidLaneParties(l)]);
}
add('raidLanesBeyond', [], [...law.RAID_LANES_BEYOND]);
for (let d = 0; d < 40; d++) {
  add('frontLanes', [d], [...front.frontLanes(d)]);
  for (const l of [0, 1, 4, 8, 9]) add('raidLaneStands', [d, l], law.raidLaneStands(d, l));
}
for (const d of [-1, 1.5, 1e6, 123457]) add('frontLanes', [d], [...front.frontLanes(d)]);

const town = (i) => ({ index: i, name: `Town${i}`, px: int(0, 999), py: int(0, 499) });
const groups = (n, area = false) =>
  Array.from({ length: n }, (_, g) => ({
    region: area ? 62 + (g % 9) : g * 2,
    ...(area ? { area: 100 + g } : {}),
    towns: Array.from({ length: int(1, 6) }, (_, i) => town(area ? -(g * 100 + i + 1) : i * 3)),
  }));
for (let i = 0; i < 25; i++) {
  const regions = groups(int(0, 30), i % 3 === 2);
  const day = int(0, 30000),
    lane = i % 3 === 2 ? int(1, 8) : 0,
    count = int(0, 40);
  add('rollRaidTowns', [day, regions, count, lane], law.rollRaidTowns(day, regions, count, law.raidDayRandom(day, lane), law.raidLaneParties(lane)));
  add('raidsForDay', [day, regions], parties.raidsForDay(day, regions));
  add('raidsForLane', [day, lane, regions, i % 2 === 0], parties.raidsForLane(day, lane, regions, i % 2 === 0));
  const canon = law.raidTownsCanon(regions);
  add('raidTownsCanon', [regions], canon);
  add('raidTownsHash', [canon], await law.raidTownsHash(canon));
}
for (const s of ['a'.repeat(64), '0123456789abcdef'.repeat(4), 'A'.repeat(64), 'a'.repeat(63), ''])
  add('raidTownsShaOk', [s], law.RAID_TOWNS_SHA_RE.test(s));

// ── raidKinds ──────────────────────────────────────────────────────────────────────────────────────────────────────
for (let i = 0; i < 30; i++) {
  const raid = i % 7 === 0 ? { staff: { id: 'x' } } : {
    ...(i % 2 ? { key: pick(keys) } : { regionIndex: int(0, 70), locationIndex: int(-50, 900), startDay: int(0, 9000) }),
    startMinute: int(0, 1e7), attackAmount: int(15, 25), type: int(0, 2),
  };
  add('raidKindOf', [raid], kinds.raidKindOf(raid));
}
add('raidKindOf', [null], kinds.raidKindOf(null));
for (const tg of [-5, 0, 1, 2, 3, 4, 15, 20, 21, 25, 26, 100, 7.9, NaN]) {
  add('raidWavesFor', [tg], kinds.RAID_WAVES_FOR(tg));
  const plan = kinds.raidWavePlan(tg);
  add('raidWavePlan', [tg], plan);
  for (const k of [-1, 0, 1, 3, 5, 7, 13, 19, 20, 24, 25, 30, 2.5]) add('raidWaveAt', [tg, k], kinds.raidWaveAt(plan, k));
}
for (const ty of [0, 1, 2, 5, -1, 0.5]) {
  add('raidLeaderOf', [ty], kinds.raidLeaderOf(ty));
  add('raidLeaderName', [ty], kinds.raidLeaderName(ty));
}
for (const m of [145, 139, 24, 0, 7]) add('raidLeaderNameOf', [m], kinds.raidLeaderNameOf(m));
for (const k of ['defend', 'waves', 'escort', 'classic', null]) add('raidKillsX', [k], kinds.raidKillsX(k === null ? null : { kind: k }));
const pts = (n) => Array.from({ length: n }, () => [int(-50, 50), int(-5, 5), int(-50, 50)]);
for (let i = 0; i < 20; i++) {
  const p = i === 0 ? [] : i === 1 ? [[1, 2, 3]] : i === 2 ? [[1, 2, 3], [1, 9, 3], [4, 0, 7]] : pts(int(2, 6));
  add('wayLength', [p], kinds.wayLength(p));
  for (const s of [-3, 0, 1.25, 10, 37.5, 200, NaN]) add('alongWay', [p, s], kinds.alongWay(p, s));
}
for (const k of ['waves', 'defend', 'escort', 'classic', 'staff', '']) {
  add('raidKindName', [k], kinds.raidKindName(k));
  add('raidKindAsk', [k, 'Daggerfall'], kinds.raidKindAsk(k, 'Daggerfall'));
}
add('raidWaveLine', [2, 4, 'Sentinel'], kinds.raidWaveLine(2, 4, 'Sentinel'));
add('raidLeaderLine', ['Orc Warlord', 'Wayrest'], kinds.raidLeaderLine('Orc Warlord', 'Wayrest'));
add('raidBearerFellLine', ['Wayrest'], kinds.raidBearerFellLine('Wayrest'));
add('raidRefugeeSafeLine', [1, 3], kinds.raidRefugeeSafeLine(1, 3));
add('raidRefugeeLostLine', [], kinds.raidRefugeeLostLine());
add('raidHeldLine', ['Wayrest'], kinds.raidHeldLine('Wayrest'));
const objs = [null, { wave: 0, of: 3 }, { wave: 3, of: 3 }, { wave: 5, of: 4 }, { pct: 55.5 }, { pct: -3 }, { fallen: true, pct: 9 },
  {}, { pct: null }, { safe: 2, lost: 1, of: 3 }, { safe: 2.7, of: 3 }, { lost: 4 }];
for (const k of ['waves', 'defend', 'escort', 'classic']) for (const o of objs) {
  if (k === 'waves' && o && o.wave === undefined) continue; // a wave word always names its wave
  add('raidObjectiveDetail', [k, o], kinds.raidObjectiveDetail(k, o));
}

// ── raidSpoils, raidReceipt, raidClaims ───────────────────────────────────────────────────────────────────────────
for (let i = 0; i < 25; i++) {
  const seed = i < 3 ? [0, 4294967295, -1][i] : int(0, 4294967295),
    lv = pick([1, 5, 30, 0, -4, 2.9, NaN]),
    held = i % 2 === 1;
  add('raidSpoilsGold', [seed, lv, held], spoils.rollRaidSpoils(seed, lv, int(0, 2), held).gold);
  add('staffSpoilsGold', [seed, lv], sspoils.rollStaffSpoils(seed, lv, int(0, 10)).gold);
  add('dragonSpoilsGold', [seed, lv, held ? 'stood' : 'dealt'], dspoils.rollDragonSpoils(seed, lv, held ? 'stood' : 'dealt').gold);
}
add('raidSpoilsDay', ['1:2:3'], spoils.raidSpoilsDay('1:2:3'));
for (const n of ['Ana', '']) add('raidSpoilsKept', [n], spoils.RAID_SPOILS_TEXT.kept(n));

const goodRaid = { w: '12:34:5678', s: 'acct_01', c: 123456, y: 1, i: 1000, e: 1000 + 3600 };
const raidClaimsList = [goodRaid, { ...goodRaid, v: 1 }, { ...goodRaid, v: 2 }, { ...goodRaid, y: 3 }, { ...goodRaid, y: 1.5 },
  { ...goodRaid, w: 'bad' }, { ...goodRaid, s: 'a' }, { ...goodRaid, c: -1 }, { ...goodRaid, c: 4294967296 }, { ...goodRaid, c: 1.5 },
  { ...goodRaid, e: 1000 }, { ...goodRaid, e: 1000 + 7 * 24 * 3600 }, { ...goodRaid, e: 1001 + 7 * 24 * 3600 }, { ...goodRaid, n: 1 },
  { ...goodRaid, b: null }, { ...goodRaid, i: '1000' }, { ...goodRaid, w: '62:-5:3' }];
const receipts = [];
for (const c of raidClaimsList) {
  receipts.push(rcpt('w1', c), rcpt('w1', c, ''), rcpt('z1', c), rcpt('e1', c));
}
receipts.push('w1.', 'w1.a.b.c', 'w1.!!!.x', 'w1.a.', `w1.${b64('[1]')}.`, `w1.${b64('nope')}.`, 'w1.' + 'A'.repeat(600) + '.',
  `w1.${b64('﻿' + JSON.stringify(goodRaid))}.x`, `w1.${b64(JSON.stringify(goodRaid))}=.x`);
for (const r of receipts) add('readRaidReceipt', [r], plain(receipt.readRaidReceipt(r)));
add('readRaidReceipt', [5], receipt.readRaidReceipt(5));

const answers = [{ ok: true }, { ok: true, data: { why: 'guest' } }, { ok: true, data: { why: 'dayFull' } }, { ok: false, error: 'renown-character' },
  { ok: false, error: 'receipt', why: 'signature' }, { ok: false, error: 'receipt', why: 'expired' }, { ok: false, error: 'receipt' },
  { ok: false, error: 'network' }, {}, null, { ok: 1 }, { ok: 0, error: 'receipt', why: 'clock' }];
for (const a of answers) {
  add('raidClaimVerdict', [a], claims.raidClaimVerdict(a));
  add('dragonClaimVerdict', [a], dclaims.dragonClaimVerdict(a));
}
for (const rec of [null, {}, { defended: 0 }, { defended: 3 }, { defended: -1 }, { defended: 2.5 }, { defended: '3' }])
  add('raidRecordText', [rec], claims.raidRecordText(rec));
for (const rec of [null, {}, { slain: 0 }, { slain: 7 }, { slain: -1 }, { slain: 1.5 }])
  add('dragonRecordText', [rec], dclaims.dragonRecordText(rec));
for (const [n, xp] of [[1, 0], [3, 25], [10, -1]]) add('raidClaimRecorded', [n, xp], claims.RAID_CLAIM_TEXT.recorded(n, xp));
for (const s of ['0123456789abcdef', '0123456789ABCDEF', '0123456789abcde', 'g123456789abcdef'])
  add('cidOk', [s], claims.RAID_CID_RE.test(s));

// ── raidingParties ─────────────────────────────────────────────────────────────────────────────────────────────────
for (const ty of [0, 1, 2, 9, -1]) {
  add('raidClassicGapS', [ty], parties.raidClassicGapS(ty));
  add('raidTypeName', [ty], parties.raidTypeName(ty));
  add('raidTypeAdjective', [ty], parties.raidTypeAdjective(ty));
  add('attackLine', ['Daggerfall', 'Daggerfall Bay', ty], parties.attackLine('Daggerfall', 'Daggerfall Bay', ty));
  add('cleansedLine', ['Daggerfall', 'Daggerfall Bay', ty], parties.cleansedLine('Daggerfall', 'Daggerfall Bay', ty));
  for (const d of [0, 0.3, 0.5, 0.79, 0.8, 0.94, 0.95, 0.999]) add('chooseRaider', [ty, d], parties.chooseRaider(ty, () => d));
}
add('withdrawnLine', ['A', 'B'], parties.withdrawnLine('A', 'B'));
for (const at of [null, { min: 20 }, { min: 1, max: 2, los: false }]) add('raidSpawnRange', [at], parties.raidSpawnRange(at ?? undefined));
for (const [top, n] of [[[], 0], [['Ana'], 1], [['Ana'], 3], [['Ana', 'Bo'], 2], [['Ana', 'Bo', 'Cy'], 9], [['', 'Bo'], 2], [['Ana', 'Bo'], 3], [['Ana'], 2.9]])
  add('defendedLine', [top, n], parties.defendedLine(top, n));
for (let i = 0; i < 12; i++) {
  const regionCount = int(0, 10);
  const regions = Array.from({ length: regionCount }, (_, r) =>
    r % 4 === 3 ? null : {
      mapTable: Array.from({ length: int(0, 8) }, () => (R() < 0.15 ? null : { locationType: int(0, 6), longitude: int(0, 128000), latitude: int(0, 64000) })),
      mapNames: Array.from({ length: 5 }, (_, k) => `N${r}.${k}`),
      ...(r % 3 === 1 ? { base: int(0, 9) } : {}),
    });
  const picker = i === 0 ? null : Array.from({ length: int(0, 12) }, () => int(120, 140));
  const maps = { regionCount, getRegion: (r) => regions[r], ...(i % 2 ? { baseLocationCount: (r) => regions[r]?.base ?? 99 } : {}) };
  add('raidRegions', [regionCount, regions, picker, i % 2 === 1], plain(parties.raidRegions(maps, picker)));
}
for (let i = 0; i < 8; i++) {
  const places = Array.from({ length: int(0, 20) }, (_, k) => ({
    type: pick([0, 1, 2, 3]), location: pick([-k - 1, k, 1.5, -k - 1]), region: int(60, 70), area: pick([int(1, 4), 2.5]),
    mapId: int(0, 99999), name: `P${k}`, px: int(-900, 2000), py: int(-900, 1000),
  }));
  const lane = int(0, 9);
  add('raidLaneGroups', [places, lane], plain(parties.raidLaneGroups({ inTheatre: () => places }, lane, (p) => p.mapId % 7 === 0)));
}
for (const [area, region] of [[5, 2], [null, 3], [2.5, 3]]) add('raidHome', [area, region], parties.raidHome({ area: area ?? undefined, regionIndex: region }));
add('raidKey', [{ key: 's.abcdef' }], parties.raidKey({ key: 's.abcdef' }));
add('raidKey', [{ regionIndex: 3, locationIndex: -7, startDay: 12 }], parties.raidKey({ regionIndex: 3, locationIndex: -7, startDay: 12 }));
for (const [c, now] of [[false, 100], [false, 99], [false, 220], [true, 150], [false, 219.5]])
  add('raidActive', [c, 100, 220, now], parties.raidActive({ cleansed: c, startMinute: 100, endMinute: 220 }, now));
for (let i = 0; i < 40; i++) {
  const feet = i === 0 ? null : [int(-50, 50), 0, int(-50, 50)],
    eye = i === 1 ? null : i === 2 ? feet : [int(-5, 5), 1.6, int(-5, 5)];
  const yaw = (R() - 0.5) * 8, fov = pick([60, 90, 120]), out = i % 9 !== 0;
  add('outOfSight', [feet, eye, yaw, fov, out], parties.outOfSight(feet, eye, yaw, fov, out));
}
let wall = 0;
parties.setRaidingPartiesHost({ wallNow: () => wall, regionName: (r) => `Region${r}` });
for (const [kind, raid, now] of [
  ['waves', { ld: 1, attackAmount: 20 }, 0], ['waves', { attackAmount: 20 }, 0], ['waves', { wv: 3, attackAmount: 20 }, 0],
  ['waves', { wv: 3, attackAmount: 21 }, 0], ['waves', { attackAmount: 20, obj: { leaderFell: 5 } }, 0],
  ['defend', { stAt: 1000 }, 1000 + 60000], ['defend', { stAt: 1000 }, 1001 + 60000], ['defend', { sacked: true, stAt: 1000 }, 1000],
  ['defend', {}, 0], ['escort', { safe: 2 }, 0], ['escort', { safe: 1.9 }, 0], ['escort', {}, 0], ['classic', {}, 0],
]) {
  wall = now;
  const r = { kind, ...raid, ...(raid.obj ? { obj: { ...raid.obj } } : {}) };
  if (raid.obj) Object.assign(r.obj, { wave: -1 });
  add('raidHeld', [kind, raid, now], parties.raidHeld(r));
}
for (const [st, tg, loc] of [[100, 20, 5], [7, 15, -3], [0, 0, 0]]) add('raidSideOf', [st, tg, loc], (st + tg + loc) % 4);
for (const [p, s] of [[10, 1], [10, 5], [0, 3], [7.5, 4]]) {
  add('staffPackGapS', [p, s], parties.staffPackGapS(p, s));
  add('staffPackWaitS', [p, s], Math.max(parties.STAFF_PACK_STEP_S, parties.staffPackGapS(p, s) - parties.STAFF_PACK_STEP_S * (s - 1)));
}
for (const d of [0, 0.5, 0.999]) add('staffPackPaceS', [d], parties.staffPackPaceS(() => d));
for (const n of [0, 1, 2, 4, 5, 10, 1.9, NaN, Infinity]) add('staffPackScale', [n], parties.staffPackScale(n));
for (let i = 0; i < 20; i++) {
  const players = Array.from({ length: int(0, 7) }, (_, k) => [`p${int(0, 9)}`, R() < 0.1 ? null : [int(-40, 40), 0, int(-40, 40)], pick([1, 5, 9, NaN])]);
  const best = parties.staffBossSpot(players);
  add('staffBossSpot', [players], best ? players.indexOf(best) : null);
}
for (const r of [
  { locationIndex: -1, regionIndex: 4, locationName: 'Glen', staff: { ct: 0, b: 7 } },
  { locationIndex: -1, regionIndex: 4, locationName: '', staff: { ct: 1, b: 7 } },
  { locationIndex: 12, regionIndex: 4, locationName: 'Wayrest', staff: { ct: 1, b: 24 } },
  { locationIndex: 12, regionIndex: 4, locationName: '', staff: { ct: 0, b: 9999 } },
]) for (const bossDown of [0, 1]) {
  const rr = { ...r, bossDown };
  const kind = (await import('../../../src/characters/enemy/enemyBasics.js')).enemyDisplayName(r.staff.b) ?? 'monster';
  const a = [r.locationIndex, r.staff.ct, r.locationName, `Region${r.regionIndex}`, kind, bossDown];
  add('staffAttackLine', a, parties.staffAttackLine(rr));
  add('staffBossLine', a, parties.staffBossLine(rr));
  add('staffEndLine', a, parties.staffEndLine(rr));
}
for (const top of [[], [['Ana', 23, 0]], [['Ana', 23, 1], ['', 19, 0], ['Bo', 2.5, 0]]]) add('staffBoardLine', [top], parties.staffBoardLine(top));

// ── seaRaiders ─────────────────────────────────────────────────────────────────────────────────────────────────────
const open = (px, py) => (((px * 7 + py * 13) % 5) + 5) % 5 !== 0;
const seaOk = (x, z) => (Math.floor(x / 9000) + Math.floor(z / 7000)) % 4 !== 0;
const raw = (r) => r && { ...r, born: { ...r.born } };
for (let i = 0; i < 40; i++) {
  const cx = int(-200, 200), cy = int(-100, 100), life = int(0, 3000);
  const r = sea.raiderOf({ cx, cy, life, open, sea: i % 4 ? seaOk : null });
  add('raiderOf', [cx, cy, life, i % 4 !== 0], raw(r));
  if (r) for (const dt of [-5, 0, 1000, 125000, 600000, 1300000]) add('raiderAt', [cx, cy, life, r.bornMs + dt], sea.raiderAt(r, r.bornMs + dt, seaOk));
}
for (let i = 0; i < 8; i++) {
  const at = { x: int(-100, 1000), y: int(-100, 500) }, ms = int(0, 1e10), reach = pick([12, 3, 0]);
  add('raidersNear', [at.x, at.y, ms, reach], sea.raidersNear({ at, ms, open, sea: seaOk, reach }).map(raw));
}
for (let i = 0; i < 40; i++) {
  const pos = { x: int(0, 3e7), z: int(0, 1.6e7) };
  const q = i % 5 === 0 ? { ...pos } : { x: pos.x + int(-2e5, 2e5), z: pos.z + int(-2e5, 2e5) };
  const a = { pos, quarry: q, dt: pick([0.016, 1, 5]), scale: pick([0, 1, 12]), contact: pick([60, 120]), now: int(0, 1e6), best: pick([Infinity, int(0, 5000)]), bestAt: int(0, 1e6) };
  add('chaseStep', [a], sea.chaseStep({ ...a, sea: seaOk }));
}
for (const id of ['r1.2.3', 'r-1234.-5.123456789', 'r12345.1.1', 'r1.1.1234567890', 'b1.2.3', 'r1.2', 'r1..3', 'r1.2.-3']) {
  add('raiderIdOk', [id], sea.RAIDER_ID_RE.test(id));
  add('raiderLifeOf', [id], sea.raiderLifeOf(id));
  for (const [x, y, life] of [[6, 12, 3], [100, 100, 3], [6, 12, 4], [6, 12, 2]]) add('raiderNearMe', [id, x, y, life], sea.raiderNearMe(id, { x, y }, life));
}
add('raiderWordOf', [[['r1.2.3', { x: 1.5, z: 2.5 }], ['r4.5.6', { x: -3.5, z: 9 }]], ['r7.8.9']],
  sea.raiderWordOf(new Map([['r1.2.3', { pos: { x: 1.5, z: 2.5 } }], ['r4.5.6', { pos: { x: -3.5, z: 9 } }]]), ['r7.8.9']));
const many = Array.from({ length: 10 }, (_, i) => [`r${i}.0.1`, { x: i, z: i }]);
add('raiderWordOf', [many, ['r9.9.9']], sea.raiderWordOf(new Map(many.map(([id, p]) => [id, { pos: p }])), ['r9.9.9']));
for (const w of [null, 5, [], [['r1.2.3', 32768, 32768, 1]], [['r1.2.3', 1.5, 2, 1], ['r1.2.3', 0, 0, 2], ['r2.2.3', 9, 9, 2], ['x', 0, 0, 2]],
  [['r1.2.3', 8192 * 32768, 0, 1], ['r1.2.4', -8191 * 32768, 0, 1], ['r1.2.5', 0, 0, 3], ['r1.2.6', 0, 0], ['r1.2.7', 5, 5, 2]],
  Array.from({ length: 12 }, (_, i) => [`r${i}.0.1`, 0, 0, 2])])
  add('validRaiderWord', [w], sea.validRaiderWord(w));
for (const [px, py] of [[0, 0], [5, 499], [-3, 600]]) add('nativeOfPixel', [px, py], sea.nativeOfPixel(px, py));
for (const [x, z] of [[0, 0], [32767, 32768], [-1, -1], [1e8, 3e7]]) add('pixelOfNative', [x, z], sea.pixelOfNative(x, z));
add('raiderSight', [true], sea.raiderSight(true));
add('raiderSight', [false], sea.raiderSight(false));

// ── dragonLaw, dragonBody ──────────────────────────────────────────────────────────────────────────────────────────
for (let i = 0; i < 20; i++) {
  const ns = Array.from({ length: int(0, 4) }, () => pick([int(0, 4294967295), -int(1, 99), 1.5, 2 ** 33 + 7]));
  add('gateHash', [ns], gateHash(...ns));
}
const omens = [{ w: 0, s: 0 }, { w: 490000, s: 4294967295 }];
for (let i = 0; i < 60; i++) omens.push({ w: int(400000, 500000), s: int(0, 4294967295) });
for (const o of [null, { w: -1, s: 1 }, { w: 1.5, s: 1 }, { w: 1, s: 4294967296 }, { w: 1, s: -1 }, { w: 1 }])
  add('isDragonOmen', [o], dlaw.isDragonOmen(o));
for (const o of omens) {
  add('isDragonOmen', [o], dlaw.isDragonOmen(o));
  for (const k of [0, 1, 3, 5, 7]) add('dragonRoll', [o, k], dlaw.dragonRoll(o, k));
  add('dragonLookOf', [o], dlaw.dragonLookOf(o));
  add('dragonTimes', [o], dlaw.dragonTimes(o));
  const cell = dlaw.dragonCellOf(o);
  add('dragonCellOf', [o], cell);
  add('dragonSitePick', [o], dlaw.dragonSitePick(o));
  for (const [dx, dy] of [[0, 0], [-6, -6], [-7, 0], [21, 21], [22, 3], [5.5, 0]]) {
    const px = cell.cx * 16 + dx, py = cell.cy * 16 + dy;
    add('dragonToldAt', [o, px, py], dlaw.dragonToldAt(o, px, py));
    const c = dlaw.pixelCentreNative(px, py);
    add('dragonSiteOk', [o, c.sx, c.sz], dlaw.dragonSiteOk(o, c.sx, c.sz));
    add('dragonSiteOk', [o, c.sx + 1, c.sz], dlaw.dragonSiteOk(o, c.sx + 1, c.sz));
    add('dragonPlaceOf', [c.sx, c.sz], dlaw.dragonPlaceOf(c.sx, c.sz));
  }
  add('roostLeg', [o], body.roostLeg(o));
}
for (const w of [0, 1, 490001]) {
  add('dragonQuietAt', [w], dlaw.dragonQuietAt(w));
  add('dragonAskEnd', [w], dlaw.dragonAskEnd(w));
}
for (const t of [0, 3599999, 3600000, 1.76e12]) {
  add('dragonWatchAt', [t], dlaw.dragonWatchAt(t));
  add('dragonWatchesAbout', [t], dlaw.dragonWatchesAbout(t));
}
for (const [sx, sz] of [[0.4, -0.5], [-0.5, 2.5], [1234.5, -99.49], [1e9, 1e9]]) add('dragonSiteKey', [sx, sz], dlaw.dragonSiteKey(sx, sz));
add('dragonPlaceOf', [-1e12, 0], dlaw.dragonPlaceOf(-1e12, 0));
const P = () => [R() * 300 - 150, R() * 300 - 150, R() * 100];
const legs = [];
for (let i = 0; i < 30; i++) {
  const at = int(0, 1e6), ms = pick([0, int(1, 9000), -5]), from = P(), to = i % 4 ? P() : [from[0] + 0.2, from[1], 0];
  const yw = (R() - 0.5) * 20, e = i % 2;
  const l = body.lineLeg(at, ms, from, to, yw, e);
  add('lineLeg', [at, ms, from, to, yw, e], l);
  const o = body.orbitLeg(at, R() * 100, R() * 100, pick([2, 60, 140]), (R() - 0.5) * 20, pick([-1, 1, 0]), R() * 80, R() * 80, pick([0, 2000]));
  add('orbitLeg', [o.at, o.cx, o.cz, o.r, o.a0, o.sd, o.a, o.ta, o.ams], body.orbitLeg(o.at, o.cx, o.cz, o.r, o.a0, o.sd, o.a, o.ta, o.ams));
  for (const leg of [l, o]) for (const dt of [-100, 0, 500, 4000, 20000]) add('dragonLegAt', [leg, leg.at + dt], body.dragonLegAt(leg, leg.at + dt));
  legs.push(l, o);
}
legs.sort((a, b) => a.at - b.at);
for (const n of [0, 1, 3, 8]) {
  const ls = legs.slice(0, n);
  for (const t of [-1, legs[0].at, legs[2].at + 5, 2e6]) {
    add('planAt', [ls, t], body.planAt(ls, t));
    const lo = body.legOf(ls, t);
    add('legOf', [ls, t], lo ? ls.indexOf(lo) : null);
  }
  add('planEnd', [ls], body.planEnd(ls));
}
for (let i = 0; i < 15; i++) {
  const p = i === 0 ? { x: 0, z: 0, a: 30, yw: 1 } : i === 1 ? { x: 30, z: 0, a: -5, yw: 0 } : { x: R() * 300 - 150, z: R() * 300 - 150, a: R() * 90, yw: R() * 6 - 3 };
  const at = int(0, 1e6);
  const sd = pick([1, -1]);
  add('orbitFrom', [p, at, 60, sd, 99, 1500], body.orbitFrom(p, at, 60, sd, 99, 1500));
  add('fallLeg', [p, at], body.fallLeg(p, at));
  add('climbLeg', [p, at, 15000], body.climbLeg(p, at, 15000));
}
add('dragonBlows', [], brain.DRAGON_BLOWS);
add('dragonBrainNumbers', [], [brain.DRAGON_STATE_SEND_MS, brain.DRAGON_ENGAGE_R, brain.DRAGON_ADMIT_R, brain.DRAGON_FAN_R,
  brain.DRAGON_BLOWS_KEPT, brain.BLOW_KEEP_MS, brain.DRAGON_MODE.air, brain.DRAGON_MODE.ground, body.DRAGON_BODY_R, body.DRAGON_BODY_H,
  dlaw.DRAGON_LAND_SPAN_MS, dlaw.DRAGON_CLIMB_MS, dlaw.DRAGON_REMAINS_MS, dlaw.DRAGON_NATIVE_PER_M, dlaw.DRAGON_BRAIN_V, dlaw.DRAGON_CELL_PX, dlaw.DRAGON_PLACES]);

// ── dragon receipt, keep wire, link ────────────────────────────────────────────────────────────────────────────────
const goodDragon = { q: 490000, p: 1234, b: 0, s: 'acct_01', c: 99, x: 'dealt', l: 30, i: 5000, e: 9000 };
const dragonClaimsList = [goodDragon, { ...goodDragon, p: undefined }, { ...goodDragon, p: -1 }, { ...goodDragon, p: 376 * 235 },
  { ...goodDragon, b: 2 }, { ...goodDragon, x: 'stole' }, { ...goodDragon, l: 0 }, { ...goodDragon, l: 1000 }, { ...goodDragon, q: -1 },
  { ...goodDragon, m: [1, 2, 3, 4, 1, 6] }, { ...goodDragon, m: [1, 2, 3, 4, 2, 6] }, { ...goodDragon, m: [1, 2, 3] }, { ...goodDragon, r: 1 },
  { ...goodDragon, e: 5000 }, { ...goodDragon, x: 'stood', b: 1 }];
for (const c of dragonClaimsList) for (const r of [rcpt('z1', c), rcpt('z1', c, ''), rcpt('w1', c)])
  add('readDragonReceipt', [r], plain(dreceipt.readDragonReceipt(r)));
for (const n of [null, 7, '', '  Smaug  ', 'a'.repeat(40), 'Ember\u0001Wing', 'élan', 'Big   Red', 'shit', '\t\t', 'Hi~ there!'])
  add('dragonNameOnWire', [n], kwire.dragonNameOnWire(n));
const shownList = [null, { spot: [1.234, 2.345, 3.456], yaw: 1.23456 }, { spot: [1, 2], yaw: 0 }, { spot: [1, 2, NaN], yaw: 0 },
  { spot: [1, 2, 3], yaw: Infinity }, { spot: [1, 2, 3], yaw: 0.5, kind: 'in', age: 120.6, look: 1, name: ' Red ' },
  { spot: [1, 2, 3], yaw: 0.5, kind: 'out', age: -3, look: 0, name: '' }, { spot: [1, 2, 3], yaw: 0.5, kind: 'sideways', age: 3 }];
for (const s of shownList) {
  const rec = kwire.dragonKeepWireRecord(s, (p) => [p[0] + 100, p[1], p[2] - 100]);
  add('dragonKeepWireRecord', [s], rec);
  add('dragonKeepRecordKey', [rec], kwire.dragonKeepRecordKey(rec));
}
for (const r of [null, [], {}, { p: [1, 2, 3], yw: 1 }, { p: [1, 2, 3], yw: 9 }, { p: [3e8, 2, 3], yw: 1 }, { p: [1, 2e5, 3], yw: 1 },
  { p: [1, 2, 3], yw: 1, fl: [1, 99999] }, { p: [1, 2, 3], yw: 1, fl: [2, 50] }, { p: [1, 2, 3], yw: 1, fl: [3, 50] }, { p: [1, 2, 3], yw: 1, fl: [1, -1] },
  { p: [1, 2, 3], yw: 1, fl: [1, 1.5] }, { p: [1, 2, 3], yw: 1, lk: 1, n: 'Red' }, { p: [1, 2, 3], yw: 1, n: 'x'.repeat(125) }, { p: [1, 2, 3], yw: 1, n: 5 },
  { p: [1, 2, 3], yw: 1, n: null }, { p: [1, '2', 3], yw: 1 }])
  add('validDragonKeepRecord', [r], kwire.validDragonKeepRecord(r));

const mine = { w: 7, sx: 1000.4, sz: -50 };
const wordsList = [
  { k: 'mv', w: 7, sx: 1000, sz: -50, legs: [{ k: 0 }] },
  { k: 'st', w: 7, b: 1, sx: 1000, sz: -50, ph: 1, h: 900, m: 1000, md: 0, ma: 5, mu: 0, sh: 0, legs: [{ k: 1 }], blows: [{ i: 1, at: 100 }, { i: 2, at: 5000, sp: 400 }], n: 3, lv: 20, op: 0, fell: null, gone: null, bb: 1 },
  { k: 'atk', w: 7, sx: 1000, sz: -50, i: 3, a: 2, at: 6000, wu: 1800, s: 9 },
  { k: 'atk', w: 7, sx: 1000, sz: -50, i: 3, a: 2, at: 6000, wu: 1800, s: 9 },
  { k: 'atk', w: 7, sx: 1000, sz: -50, i: 4, a: 0, at: 6100, wu: 1600, s: 2, sp: 300 },
  { k: 'hp', w: 7, sx: 1000, sz: -50, h: 500, m: 1000 },
  { k: 'hp', w: 7, sx: 1000, sz: -50, h: 400, m: 1000, n: 5 },
  { k: 'ph', w: 7, sx: 1000, sz: -50, n: 2, until: 9000 },
  { k: 'md', w: 7, sx: 1000, sz: -50, m: 1, at: 7000, until: 19000 },
  { k: 'st', w: 7, b: 1, sx: 1000, sz: -50, ph: 2, h: 400, m: 1000, md: 1, mu: 0, sh: 0, legs: [], blows: [], n: 3, lv: 20, op: 1, fell: null, gone: null },
  { k: 'st', w: 7, b: 1, sx: 1000, sz: -50, ph: 2, h: 400, m: 1000, md: 0, mu: 0, sh: 0, legs: [], blows: [], n: 3, lv: 20, op: 1, fell: null, gone: null },
  { k: 'hp', w: 8, sx: 1000, sz: -50, h: 1, m: 1 },
  { k: 'hp', w: 7, sx: 2000, sz: -50, h: 1, m: 1 },
  { k: 'fell', w: 7, sx: 1000, sz: -50, at: 10000, top: ['Ana'], n: 4 },
  { k: 'fell', w: 7, sx: 1000, sz: -50, at: 10001, top: [], n: 4, dm: [1, 2] },
  { k: 'fell', w: 7, sx: 1000, sz: -50, at: 10002, top: [], n: 4, dm: [3] },
  { k: 'gone', w: 7, sx: 1000, sz: -50, at: 12000 },
  { k: 'zz', w: 7, sx: 1000, sz: -50 },
  { k: 'no', m: 'far' }, { k: 'no', m: 'far' }, { k: 'no', m: 'full' },
  { k: 'rcpt', r: rcpt('z1', goodDragon) }, { k: 'rcpt', r: rcpt('z1', goodDragon) }, { k: 'rcpt', r: rcpt('z1', { ...goodDragon, p: undefined }) }, { k: 'rcpt', r: 'junk' },
  null,
];
{
  let s = link.DRAGON_STATE_EMPTY;
  const out = [];
  for (const [i, w] of wordsList.entries()) {
    if (!w || w.k === 'no' || w.k === 'rcpt') continue;
    s = link.foldDragon(s, w, 5000 + i * 700);
    out.push(plain(s));
  }
  add('foldDragonSeq', [[...wordsList.entries()].filter(([, w]) => w && w.k !== 'no' && w.k !== 'rcpt'), 5000, 700], out);
  const said = [], got = [];
  const ln = link.createDragonLink({ now: () => 4242, say: (m) => said.push(m), onReceipt: (r) => got.push(r), site: () => mine });
  const steps = [];
  for (const w of wordsList) {
    said.length = 0;
    got.length = 0;
    ln.word(w);
    steps.push([plain(ln.state()), ln.served(), [...said], [...got]]);
  }
  steps.push([ln.receipt(490000, 1234), ln.receipt(490000), ln.receipt(1)]);
  ln.leave();
  ln.word({ k: 'no', m: 'far' });
  steps.push([plain(ln.state()), ln.served(), said.length]);
  add('dragonLinkSeq', [wordsList, mine, 4242], steps);
}
for (const [a, b] of [[mine, { sx: 1000, sz: -50 }], [mine, { sx: 1001, sz: -50 }], [null, { sx: 0, sz: 0 }], [mine, {}], [mine, { sx: 1000.6, sz: -49.5 }]])
  add('sameDragonSite', [a, b], link.sameDragonSite(a, b));

// ── dragonKeep, dragonMount, dragonSite ────────────────────────────────────────────────────────────────────────────
for (const n of [null, 5, '', '  Old Brass  ', 'a\u0007b\u007fc', 'x'.repeat(40), ' '.repeat(5) + 'y'.repeat(30) + ' z', ' Ann﻿'])
  add('normalizeDragonName', [n], keep.normalizeDragonName(n));
const keepWithFlight = (k) => ({ flight: null, ...k });
for (const r of [null, 7, {}, { where: 'waiting', nx: 1, nz: 2, yaw: 3, name: ' A ', bags: [{ a: 1 }, null, 5, { b: 2 }], last: true },
  { where: 'waiting', nx: 1 }, { where: 'flying', nx: 'x', nz: 2, yaw: NaN, last: 1 }, { where: 'ridden', nx: 5, nz: 6, bags: 'no' }]) {
  const k = keep.dragonKeepRestored(r, (it) => ({ ...it, fixed: 1 }));
  add('dragonKeepRestored', [r], keepWithFlight(k));
  add('dragonKeepSaved', [r], keep.dragonKeepSaved(k));
}
{
  const base = keep.dragonKeepRestored({ where: 'waiting', nx: 1, nz: 2, yaw: 3, name: 'Red', bags: [{ a: 1 }], last: false });
  const ops = [['ridden'], ['left', 5, 6, 7], ['called', 8, 9, 1, 1000], ['sentAway', 2000], ['notLast'], ['ridden'], ['notLast']];
  const out = [];
  let k = base;
  for (const op of ops) {
    k = op[0] === 'ridden' ? keep.keepRidden(k) : op[0] === 'left' ? keep.keepLeft(k, op[1], op[2], op[3])
      : op[0] === 'called' ? keep.keepCalled(k, { nx: op[1], nz: op[2], yaw: op[3], at: op[4] }) : op[0] === 'sentAway' ? keep.keepSentAway(k, op[1]) : keep.keepNotLast(k);
    out.push(keepWithFlight(k));
  }
  add('keepOps', [ops], out);
}
for (const kind of ['in', 'out', 'x']) for (const age of [-10, 0, 1000, 3500, 5999, 6000, 6999, 7000, NaN])
  add('keepFlightAt', [kind, age], keep.keepFlightAt(kind, age));
const keepsShown = [null, { where: 'ridden' }, { where: 'waiting' }, { where: 'waiting', flight: { kind: 'in', at: 100 } },
  { where: 'waiting', flight: { kind: 'out', at: 100 } }, { where: 'away' }, { where: 'away', flight: { kind: 'out', at: 100 } },
  { where: 'away', flight: { kind: 'in', at: 100 } }];
for (const k of keepsShown) for (const at of [50, 100, 3000, 6099, 7099, 8000]) {
  add('keepShownAt', [k, at], keep.keepShownAt(k, at));
  add('keepComing', [k, at], keep.keepComing(k, at));
}
for (const n of [null, '', ' Ember ', 'x'.repeat(33)]) add('dragonKeepName', [n], keep.dragonKeepName(n === null ? null : { name: n }));
for (const key of Object.keys(Object.getOwnPropertyDescriptors(keep.DRAGON_KEEP_TEXT))) {
  const v = keep.DRAGON_KEEP_TEXT[key];
  add('dragonKeepText', [key, 'Ember'], typeof v === 'function' ? v('Ember') : v);
}
for (const key of Object.keys(Object.getOwnPropertyDescriptors(keep.DRAGON_CARE_TEXT))) for (const n of [0, 1, 2, -1, 1.5]) {
  const v = keep.DRAGON_CARE_TEXT[key];
  add('dragonCareText', [key, n], typeof v === 'function' ? v(n) : v);
}
for (const key of Object.keys(Object.getOwnPropertyDescriptors(keep.DRAGON_KEEP_ROWS))) add('dragonKeepRow', [key], keep.DRAGON_KEEP_ROWS[key]);
for (const key of Object.keys(Object.getOwnPropertyDescriptors(keep.DRAGON_KEEP_CARD))) for (const [far, b] of [[null, 0], [12, 1]]) {
  const v = keep.DRAGON_KEEP_CARD[key];
  add('dragonKeepCard', [key, far, b], typeof v === 'function' ? v(key === 'look' ? b : far) : v);
}
for (const m of [null, { where: 'ridden' }, { where: 'waiting', coming: true }, { where: 'waiting', far: 40 }, { where: 'waiting' }, { where: 'away' }])
  add('dragonCardWords', [m], keep.dragonCardWords(m));
for (const s of [{ outdoors: false, aboard: true }, { outdoors: true, aboard: true }, { outdoors: true, riding: true }, { outdoors: true, near: true }, { outdoors: true }])
  for (const name of [null, 'Ember']) add('dragonCallRefusal', [name, s], keep.dragonCallRefusal(name === null ? null : { name }, { aboard: false, riding: false, near: false, ...s }));

const items = [null, {}, { templateIndex: 1820 }, { templateIndex: 1820, dragonId: 'dg0123456789abcdef' }, { templateIndex: 1820, dragonId: 'dg0123456789abc000', dragonLook: 1 },
  { templateIndex: 1820, dragonId: 'dg0123456789abcdeF' }, { templateIndex: 1820, dragonId: 'dg0123456789abcdef', dragonLook: 0 }, { templateIndex: 1819, dragonId: 'dg0123456789abcdef' },
  { templateIndex: 1820, dragonId: 'dg0123456789abc0001' }];
for (const it of items) {
  add('isDragonMount', [it], mount.isDragonMount(it));
  add('dragonSeedOf', [it], mount.dragonSeedOf(it));
  add('dragonLookOfItem', [it], mount.dragonLookOfItem(it));
  add('dragonMountWellFormed', [it], mount.dragonMountWellFormed(it));
}
for (const list of [[], [items[1], items[3], items[4]], [items[7]]]) {
  const m = mount.dragonMountOf(list);
  add('dragonMountOf', [list], m ? list.indexOf(m) : null);
  add('hasDragon', [list], mount.hasDragon(list));
}
add('newDragonMount', ['dg0123456789abcdef', 0], mount.newDragonMount({ id: 'dg0123456789abcdef' }));
add('newDragonMount', ['dg0123456789abcdef', 1], mount.newDragonMount({ id: 'dg0123456789abcdef', look: 1 }));
add('dragonMountRow', [], mount.DRAGON_MOUNT_ROW);
for (const id of ['dg0123456789abcdef', 'dg0123456789abcde', 'dx0123456789abcdef']) add('dragonIdOk', [id], mount.DRAGON_ID_RE.test(id));

for (const [i, o] of omens.slice(0, 30).entries()) {
  const c = dlaw.dragonCellOf(o);
  const x0 = c.cx * 16, y0 = c.cy * 16;
  const bay = i % 5 === 0 ? null : Array.from({ length: int(0, 6) }, () => [(y0 + int(-4, 20)) * 1000 + (x0 + int(-4, 20)), `Bay${int(0, 9)}`]);
  const th = i % 7 === 0 ? null : Array.from({ length: int(0, 5) }, () => [worldPixelKey(x0 + int(0, 15), y0 + int(0, 15)), `Far${int(0, 9)}`]);
  // a pixel's id listed twice names the later town in both JS lookups: keep each id once
  const dedupe = (l) => l && l.filter(([id], j) => l.findIndex(([x]) => x === id) === j);
  const bay2 = dedupe(bay), th2 = dedupe(th);
  const scans2 = {
    bayScan: () => bay2 && { byRegion: new Map([[0, bay2.map(([id]) => id)]]), towns: bay2.map(([, n]) => ({ name: n })), townAt: Object.fromEntries(bay2.map(([id], k) => [id, k])) },
    theatres: () => th2 && { groundIn: () => ({ byArea: new Map([[0, th2.map(([k]) => k)]]), towns: th2.map(([, n]) => ({ name: n })), townOf: new Map(th2.map(([k], j) => [k, j])) }) },
  };
  add('dragonSiteOf', [o, bay2, th2], site.dragonSiteOf(o, scans2));
}
// a cell on the Bay's own map: its omen picked till one stands there
for (let s = 0, n = 0; n < 6 && s < 5000; s++) {
  const o = { w: 1, s };
  const c = dlaw.dragonCellOf(o);
  if (!(c.cx >= 0 && c.cy >= 0 && c.cx * 16 + 15 < 1000 && c.cy * 16 + 15 < 500)) continue;
  n++;
  const x0 = c.cx * 16, y0 = c.cy * 16;
  const bay = [[(y0 + 3) * 1000 + x0 + 4, 'Inside'], [(y0 + 30) * 1000 + x0, 'Outside'], [(y0 + 9) * 1000 + x0 + 1, 'Second']];
  const scans = {
    bayScan: () => ({ byRegion: new Map([[0, bay.map(([id]) => id)]]), towns: bay.map(([, nm]) => ({ name: nm })), townAt: Object.fromEntries(bay.map(([id], k) => [id, k])) }),
    theatres: () => null,
  };
  add('dragonSiteOf', [o, n % 3 === 0 ? [] : bay, null], site.dragonSiteOf(o, n % 3 === 0 ? { ...scans, bayScan: () => ({ byRegion: new Map(), towns: [], townAt: {} }) } : scans));
}
for (const [w, p] of [[5, undefined], [5, 0], [490000, 1234]]) add('dragonSpoilsDay', [w, p ?? null], dspoils.dragonSpoilsDay(w, p));

// ── dragonWords, flight, journey, staff dragon ─────────────────────────────────────────────────────────────────────
for (const b of [0, 1]) {
  add('dragonName', [b], words.dragonName(b));
  add('dragonSpoilsGranted', [b], words.DRAGON_SPOILS_TEXT.granted(b));
  for (const d of ['north', 'north-east', 'east', 'south-east', 'south', 'south-west', 'west', 'north-west', 'up'])
    add('dragonCircles', [d, b], words.DRAGON_WORDS.circles(d, b));
}
add('dragonTitle', [], words.dragonTitle());
for (const k of ['grounded', 'aloft', 'phase2', 'phase3', 'gone']) add('dragonWords', [k, ''], words.DRAGON_WORDS[k]);
add('dragonWords', ['fell', 'The Dwarven Dragon'], words.DRAGON_WORDS.fell('The Dwarven Dragon'));
for (const b of brain.DRAGON_BLOWS) add('dragonBlowName', [b.key], words.DRAGON_BLOW_NAMES[b.key]);
add('dragonBarAloft', [], words.DRAGON_BAR_WORDS.aloft);
add('dragonBarGrounded', ['7'], words.DRAGON_BAR_WORDS.grounded('7'));
add('dragonBarClimbs', ['2:30'], words.DRAGON_BAR_WORDS.climbs('2:30'));
for (const n of [0, 1, 2, 17]) add('dragonBarFighters', [n], words.DRAGON_BAR_WORDS.fighters(n));
for (const c of ['gone', 'far', 'full', 'slain', 'reload']) add('dragonNoText', [c], words.DRAGON_NO_TEXT[c]);
add('dragonSpoilsRecovered', [], words.DRAGON_SPOILS_TEXT.recovered());
for (const w of ['', 'Ana']) add('dragonSpoilsKept', [w], words.DRAGON_SPOILS_TEXT.kept(w));
add('dragonClaimRecorded', [4], words.DRAGON_CLAIM_TEXT.recorded(4));
add('dragonClaimGuest', [], words.DRAGON_CLAIM_TEXT.guest());
add('dragonClaimTamed', [], words.DRAGON_CLAIM_TEXT.tamed());
add('dragonClaimBound', [], words.DRAGON_CLAIM_TEXT.bound());
{
  const f = flight.createDragonFlight();
  const steps = [];
  for (let i = 0; i < 80; i++) {
    if (i === 40) steps.push(['lift', null]);
    else if (i === 41) steps.push(['lift', null]);
    else if (i === 60) steps.push(['land', null]);
    else steps.push(['step', { dt: pick([0.1, 0.25, 0.5]), mounted: R() < 0.9, outdoors: pick([true, false, undefined, true, true]), jump: R() < 0.7, grounded: R() < 0.3, winded: R() < 0.2 }]);
  }
  const out = steps.map(([op, s]) => {
    const r = op === 'lift' ? f.lift() : op === 'land' ? f.land() : f.step(s.dt, s);
    return [r, f.aloft(), f.flyMult(), f.sink()];
  });
  add('dragonFlightSeq', [steps], out);
}
for (const [a, b] of [[null, { x: 1, y: 1 }], [{ x: 1, y: 2 }, { x: 1, y: 2 }], [{ x: 1, y: 2 }, { x: -40, y: 9 }], [{ x: 100, y: 2 }, { x: 1, y: 2.5 }]])
  add('dragonFlightPlan', [a, b], journey.dragonFlightPlan(a, b));
for (const k of [null, 'air', 'road']) add('flownLeg', [k], journey.flownLeg(k === null ? null : { kind: k }));
for (const h of [0, 45, 60, 75, 100, -3, NaN, Infinity]) add('cruiseHold', [h], journey.cruiseHold(h));

for (const g of [null, [], ['dev'], ['x', 'shadowfang'], 'dev', [5]]) add('mayRideDragon', [g], sdragon.mayRideDragon(g));
for (const v of ['world288', 'world287', 'world1000', 'world', 'xworld300', 'world300x', 5]) {
  add('relaySupportsDragonRide', [v], (await import('../../../src/net/wire.js')).relaySupportsDragonRide(v));
  add('relaySupportsStaffEvents', [v], slaw.relaySupportsStaffEvents(v));
}
{
  sdragon._resetDragonRide();
  const ops = [['pose', null], ['note', 'world300'], ['pose', 'Dragon'], ['pose', null], ['mount', true, 1], ['pose', null], ['fire', 1000], ['fire', 1200],
    ['fire', 1350], ['firing', 1400], ['firing', 1600], ['cast', 70000, 1, 0], ['look', 0], ['setLook', 5], ['look', 0], ['setLook', 1], ['look', 0],
    ['fly', 0], ['land', 0], ['land', 0], ['fly', 0], ['cast', 3, 1, 0], ['fire', 5000], ['note', 'world1'], ['mount', false, 0], ['pose', null], ['land', 0]];
  const out = ops.map((o) => {
    switch (o[0]) {
      case 'pose': return sdragon.dragonPoseRide(o[1]);
      case 'note': return sdragon.noteDragonRelay(o[1]) ?? null;
      case 'mount': return sdragon.mountDragon(o[1], o[2]) ?? null;
      case 'fire': return sdragon.dragonFire(o[1]);
      case 'firing': return sdragon.dragonFiring(o[1]);
      case 'cast': { const c = sdragon.dragonWireCast({ n: o[1], rangeType: o[2], element: o[3] }); return [c.n, c.rangeType, c.element]; }
      case 'look': return sdragon.dragonRideLook();
      case 'setLook': return sdragon.setDragonRideLook(o[1]) ?? null;
      case 'fly': return sdragon.dragonFlyMult();
      case 'land': return sdragon.landDragon();
    }
    return null;
  });
  add('dragonRideSeq', [ops], [out, sdragon.ridingDragon()]);
}
add('dragonBolt', [], sdragon.dragonBolt());
for (let i = 0; i < 20; i++) {
  const eye = [R() * 10, R() * 10, R() * 10], dir = i === 0 ? [0, 0, 0] : [R() - 0.5, R() - 0.5, R() - 0.5];
  const bodies = Array.from({ length: int(0, 6) }, () => (R() < 0.1 ? null : { feet: R() < 0.1 ? [1, 2] : [eye[0] + dir[0] * int(1, 400) + R(), eye[1] + dir[1] * int(1, 400), eye[2] + dir[2] * int(1, 400) + R()], ...(R() < 0.5 ? { height: R() * 4 } : {}) }));
  add('dragonAimDistance', [eye, dir, bodies], sdragon.dragonAimDistance(eye, dir, bodies));
  const meet = pick([300, 12.5]);
  add('dragonVolley', [eye, dir, meet], sdragon.dragonVolley(eye, dir, meet));
}
add('dragonVolley', [[0, 0, 0], [0, 1, 0], 300], sdragon.dragonVolley([0, 0, 0], [0, 1, 0]));
for (const t of ['/dragon', '/DRAGON on', ' /dragon   off ', '/dragon blue', '/dragon Aether', '/dragon brass', '/dragon on now', '/dragon fly', '/dragons',
  'dragon', '/dragon\ton', '/dragon blue', '', null, '/dragon aetherbright'])
  add('parseDragonCommand', [t], sdragon.parseDragonCommand(t));

// ── staffEventLaw, receipt, spoils, book ───────────────────────────────────────────────────────────────────────────
const ev = { id: 'abc123', rg: 17, loc: 5, px: 300, py: 200, nm: '  Day<b>ger\u0001fall  ', ct: 1, mt: [7, 7, 12], n: 50, m: 20, b: 24, bs: 200, bh: 10, hp: 0, at: 1000, ue: 0, eb: 1, fb: 0, by: 'Mac' };
const evs = [ev, { ...ev, loc: -1, ct: 1 }, { ...ev, loc: -5, rg: 64, px: 1200, py: -40 }, { ...ev, loc: -5, rg: 60, px: 1200 }, { ...ev, loc: -5, rg: 64 },
  { ...ev, id: 'AB' }, { ...ev, rg: 256 }, { ...ev, loc: 10000 }, { ...ev, px: 8192 }, { ...ev, loc: 5, px: 1200 }, { ...ev, mt: [] }, { ...ev, mt: [39] },
  { ...ev, mt: Array(13).fill(1) }, { ...ev, n: 0 }, { ...ev, m: 51 }, { ...ev, b: 146 }, { ...ev, bs: 149 }, { ...ev, bh: 101 }, { ...ev, bh: undefined },
  { ...ev, bh: null, hp: null }, { ...ev, hp: 1000001 }, { ...ev, at: 0 }, { ...ev, ue: 1000 }, { ...ev, ue: 1001 }, { ...ev, ue: 1000 + 86400001 },
  { ...ev, fb: 100 }, { ...ev, fb: undefined }, { ...ev, nm: 5, by: 'x'.repeat(40) }, { ...ev, id: 'zzz999', nm: 'n'.repeat(60) }, null, [], 'x',
  { ...ev, ct: 2, eb: 0 }, { ...ev, loc: -99999999, rg: 70, px: -8191, py: 8191 }, { ...ev, loc: -100000000, rg: 70, px: -8191 }];
for (const e of evs) {
  add('staffEventFault', [e], slaw.staffEventFault(e));
  add('validStaffEvent', [e], slaw.validStaffEvent(e));
}
for (const id of ['abc123', 'abcdef123456', 'abcdefg1234567', 'abc', 'ABC123', 'abc-12']) {
  add('staffEventIdOk', [id], slaw.STAFF_EVENT_ID_RE.test(id));
  add('staffEventKeyOk', [`s.${id}`], slaw.STAFF_EVENT_KEY_RE.test(`s.${id}`));
  add('staffEventIdOf', [`s.${id}`], slaw.staffEventIdOf(`s.${id}`));
  add('staffEventKey', [id], slaw.staffEventKey(id));
}
add('staffEventIdOf', ['1:2:3'], slaw.staffEventIdOf('1:2:3'));
for (const t of [0, 39, 146, 4095, 4096, -1, 1.5, '7']) add('staffEventKindOk', [t], slaw.staffEventKindOk(t));
for (const [ue, now] of [[0, 5], [10, 9], [10, 10]]) add('staffEventLapsed', [ue, now], slaw.staffEventLapsed({ ue }, now));
for (const [px, py, loc, rg] of [[5, 5, 0, 0], [1000, 5, 0, 0], [1000, 5, -3, 62], [5, 5, -3, 62], [1000, 5, -3, 61], [-8191, 0, -2, 70]])
  add('staffTownPixelOk', [px, py, loc, rg], slaw.staffTownPixelOk(px, py, loc, rg));
const win = { k: 'w', id: 'abc123', px: 300, py: 200, n: 4 };
for (const m of [win, { ...win, s: 1, bu: 0, bk: 1, fb: 3, h: 9 }, { ...win, k: 'x' }, { ...win, id: 'no' }, { ...win, n: 10000 }, { ...win, s: 2 },
  { ...win, fb: 100 }, { ...win, h: -1 }, { ...win, px: 9000 }, { ...win, s: null }, { ...win, fb: null }, null])
  add('validStaffEventIn', [m], slaw.validStaffEventIn(m));
for (const top of [null, [], [['Ana', 3, 1], ['B<o>', 2, 0]], [['x'.repeat(40), 9999, 2]], [['Ana', 10000, 0]], [['Ana', 3]], [[5, 3, 0]], Array(11).fill(['a', 1, 0])])
  add('validStaffBoard', [top], slaw.validStaffBoard(top));
for (const m of [null, { k: 'zz' }, { k: 'ev' }, { k: 'ev', l: [ev, ev, { ...ev, id: 'other1' }, null, { ...ev, id: 'other2' }, { ...ev, id: 'other3' }, { ...ev, id: 'other4' }] },
  { k: 'end', id: 'abc123', why: 'boss' }, { k: 'end', id: 'abc123', why: 'nope' }, { k: 'end', id: 'X' }, { k: 'bd', id: 'abc123', top: [['A', 1, 1]] },
  { k: 'bd', id: 'abc123', top: 5 }, { k: 'rc', id: 'abc123', r: 'e1.x.y' }, { k: 'rc', id: 'abc123', r: 'x'.repeat(513) }, { k: 'rc', id: 'abc123' },
  { k: 'st', id: 'abc123', n: 5, bd: 1, bu: 1, bk: 0, fc: 2 }, { k: 'st', id: 'abc123', n: 501 }, { k: 'st', id: 'abc123', n: 5, fc: 100 }, { k: 'st', id: 'abc123', n: 0, fc: null }])
  add('validStaffEventOut', [m], slaw.validStaffEventOut(m));
const goodStaff = { v: 'abc123', s: 'acct_01', c: 5, r: 0, i: 100, e: 200 };
for (const c of [goodStaff, { ...goodStaff, r: 10 }, { ...goodStaff, r: 11 }, { ...goodStaff, r: 1.5 }, { ...goodStaff, v: 'A' }, { ...goodStaff, w: '1:1:1' },
  { ...goodStaff, e: 100 + 7 * 86400 + 1 }]) for (const r of [rcpt('e1', c), rcpt('e1', c, ''), rcpt('w1', c)])
  add('readStaffReceipt', [r], plain(sreceipt.readStaffReceipt(r)));
add('staffSpoilsDay', ['abc123'], sspoils.staffSpoilsDay('abc123'));
for (const c of [null, { v: 'abc' }, { v: 1 }, {}]) add('staffClaims', [c], sspoils.staffClaims(c));
add('staffSpoilsGranted', [], sspoils.STAFF_SPOILS_TEXT.granted());
{
  sevents._resetStaffEvents();
  const e2 = { ...ev, id: 'second', loc: -1, px: 40, py: 41 };
  const e3 = { ...ev, id: 'third1', loc: -7, rg: 66, px: 1500, py: 30, hp: 5000, bh: 3 };
  const ops = [
    ['book', [ev, e2, null, { ...ev, id: 'bad' }]], ['raids'], ['ledger', { id: 'abc123', n: 3, bd: 1, bu: 0, bk: 0, fc: 1 }], ['ledger', { id: 'nobody', n: 1, bd: 0, bu: 0, bk: 0, fc: 0 }],
    ['wanted', 'abc123'], ['room', 'abc123', 10, 25], ['room', 'abc123', 47, 50], ['room', 'abc123', 25, 25], ['bound', 's.abc123', 300], ['bound', 's.nobody', 300],
    ['here', { regionIndex: 17, locationIndex: 5 }, null, true], ['here', { regionIndex: 18, locationIndex: 5 }, { x: 40, y: 41 }, false], ['here', null, { x: 40, y: 41 }, true],
    ['byHand', 'abc123'], ['book', [{ ...ev, fb: 2, n: 60 }, e2, e3]], ['byHand', 'abc123'], ['raids'], ['bound', 's.third1', 300], ['bound', 's.abc123', 0.5],
    ['here', { regionIndex: 99, locationIndex: -7 }, null, true],
    ['ledger', { id: 'abc123', n: 3, bd: 1, bu: 1, bk: 0, fc: 1 }], ['say', 'abc123'], ['say', 'abc123'], ['lost', 'abc123', false, 1000], ['lost', 'abc123', false, 8999],
    ['lost', 'abc123', false, 9000], ['lost', 'abc123', true, 9500], ['lost', 'abc123', false, 10000], ['lost', 'abc123', false, 18000],
    ['ofKey', 's.second'], ['ofKey', 's.gone99'], ['end', 'second'], ['raids'], ['ended'], ['book', [ev, e2]], ['raids'], ['book', []], ['raids'], ['ended'],
    ['raider', 'abc123', 0], ['raider', 'abc123', 0.6], ['raider', 'abc123', 0.9999], ['ledgerOf', 'abc123'], ['ledgerOf', 'none'],
  ];
  const find = (id) => [...sevents.staffRaids(), ...sevents.staffRaidsEnded()].find((r) => r.staff.id === id) ?? sevents.staffRaidOfKey(`s.${id}`);
  const out = ops.map((o) => {
    switch (o[0]) {
      case 'book': return sevents.staffEventBook(o[1]);
      case 'raids': return sevents.staffRaids().map((r) => [r.key, r.attackAmount, r.cleansed, r.staff.fb]);
      case 'ended': return sevents.staffRaidsEnded().map((r) => r.key);
      case 'ledger': return sevents.staffEventLedger(o[1]);
      case 'ledgerOf': return sevents.staffLedgerOf(o[1]);
      case 'wanted': return sevents.staffBossWanted(find(o[1]));
      case 'room': return sevents.staffRaidRoom(find(o[1]), o[2], o[3]);
      case 'bound': return sevents.staffBossBound(o[1], o[2]);
      case 'here': return sevents.staffRaidHere(o[1], o[2], o[3])?.key ?? null;
      case 'byHand': return sevents.staffBossByHand(find(o[1]));
      case 'say': return sevents.staffBossToSay(find(o[1]));
      case 'lost': return sevents.staffBossLost(find(o[1]), o[2], o[3]);
      case 'ofKey': return sevents.staffRaidOfKey(o[1])?.key ?? null;
      case 'end': return sevents.staffEventEnd(o[1]);
      case 'raider': return sevents.staffRaider(find(o[1]), () => o[2]);
    }
    return null;
  });
  add('staffBookSeq', [ops], out);
}

console.log(`raidstaff: ${write('raidstaff.json')} cases`);
