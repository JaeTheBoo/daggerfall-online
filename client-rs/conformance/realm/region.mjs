// The regions: the condition store, every region's hub, the market's hubs (the provinces' past the Bay too), the
// regions' clock and prosperity, and the factions' power and conditions walk - seeded, over all of Tamriel's regions
// (0..70), the provinces past the Bay (62..70) among them.
import { rng } from './common.mjs';
import * as RC from '../../../src/systems/region/regionConditions.js';
import * as RH from '../../../src/systems/region/regionHubs.js';
import * as MH from '../../../src/systems/region/marketHubs.js';
import * as RP from '../../../src/systems/region/regionPower.js';
import * as FR from '../../../src/systems/faction/factionRelations.js';
import * as CK from '../../../src/net/regionClockLaw.js';
import { srand } from '../../../src/formats/dfRandom.js';
import { REGION_TEMPLES, REGION_NAMES } from '../../../src/formats/mapsFile.js';

const pick = (r, xs) => xs[Math.floor(r() * xs.length)];
const PROVINCES = [62, 63, 64, 65, 66, 67, 68, 69, 70];

function conditions(rec) {
  rec.note('tables', [], {
    flags: RC.REGION_FLAGS,
    groups: RC.FLAGS_TO_FLAGS2,
    min: RC.CONDITION_VALUE_MIN,
    max: RC.CONDITION_VALUE_MAX,
    count: RC.REGION_COUNT,
    temples: REGION_TEMPLES,
    names: REGION_NAMES,
  });
  for (const seed of [1, 2, 3]) {
    const r = rng(seed);
    const store = RC.createRegionConditions();
    const ops = [];
    const trace = [];
    for (let i = 0; i < 300; i++) {
      const region = pick(r, [0, 5, 17, 61, ...PROVINCES, 71, -1, 2.5]);
      const flag = Math.floor(r() * 30);
      const roll = r();
      const op = pick(r, ['on', 'on', 'off', 'reset']);
      ops.push([op, region, flag, roll, pick(r, [7, 2])]);
      if (op === 'on') RC.turnOnConditionFlag(store, region, flag, () => roll);
      else if (op === 'off') RC.turnOffConditionFlag(store, region, flag);
      else RC.resetWarDataForRegion(store, { region, type: ops[i][4] }, 7);
      trace.push([RC.conditionFlag(store, region, flag), RC.conditionValue(store, region, flag), RC.conditionGroupFlag(store, region, RC.FLAGS_TO_FLAGS2[flag])]);
    }
    store[3].banishedUntil = 1234.5;
    store[64].banishedUntil = 99;
    trace.push(RC.snapshotRegionConditions(store));
    rec.note('conditions', [ops], trace);
  }
  const good = RC.snapshotRegionConditions(RC.createRegionConditions(5));
  for (const snap of [
    good,
    null,
    'x',
    [null, 5, { v: [1, 300, -1, 2.7, '9', null], f: '1011', g: '11111111111111111', p: 3, s: null, t: 'x', b: 7 }],
    [{ v: '12', f: ['1', '0', 1], g: 7, b: Infinity }],
    Array.from({ length: 80 }, (_, i) => ({ v: [i], f: '1'.repeat(40), g: '01', b: i % 3 ? i : undefined })),
  ])
    for (const n of [71, 3])
      rec.call('restoreRegionConditions', (s, k) => RC.snapshotRegionConditions(RC.restoreRegionConditions(s, k)), snap, n);
}

function hubs(rec) {
  const r = rng(41);
  const locs = [];
  for (let i = 0; i < 500; i++) {
    const regionIndex = pick(r, [...Array(71).keys(), 71, 2.5, null]);
    const name = pick(r, [REGION_NAMES[regionIndex] ?? 'Nowhere', ` ${(REGION_NAMES[regionIndex] ?? 'x').toUpperCase()} `, 'Daggerfall', 'Wayrest', `Town ${i}`, 7]);
    locs.push({
      regionIndex,
      locationIndex: pick(r, [i, i, i, 'x', 1.5]),
      name,
      mapTableData: { locationType: pick(r, [0, 1, 2, 3, 6, '1']), longitude: 128 * Math.floor(r() * 2000) + 5, latitude: 128 * Math.floor(r() * 1000) + 3, mapId: pick(r, [i * 977, -i - 1, i * 977]) },
      exterior: pick(r, [{ exteriorData: { width: Math.floor(r() * 8), height: Math.floor(r() * 8) }, buildingCount: Math.floor(r() * 60) }, undefined, { exteriorData: { width: '3', height: 2.9 } }]),
      base: r() < 0.9,
    });
  }
  locs.push(null, { regionIndex: 5 });
  for (const l of locs.slice(0, 120)) rec.call('hubClaim', RH.hubClaim, l, REGION_NAMES[l?.regionIndex] ?? '');
  for (const [a, b] of [[[1, 2], [1, 1]], [[1, 1], [1, 2]], [[3, 0, 5], [3, 0, 5]], [[2], [3]], [[2, 1], [2, NaN]]]) rec.call('outranks', RH.outranks, a, b);
  for (const t of [0, 1, 2, 3, '0', null, undefined]) rec.call('settlementRank', RH.settlementRank, t);
  const pickHubs = (ls, named) => {
    const h = RH.pickRegionHubs(ls, { isBase: (l) => l.base !== false, ...(named ? { regionNameOf: (x) => `R${x}` } : {}) });
    return { byRegion: [...h.byRegion], byMapId: [...h.byMapId] };
  };
  rec.call('pickRegionHubs', pickHubs, locs, false);
  rec.call('pickRegionHubs', pickHubs, locs.slice(0, 200), true);
  rec.call('pickRegionHubs', pickHubs, [], false);
  const h = RH.pickRegionHubs(locs, { isBase: (l) => l.base !== false });
  for (const hub of [...h.byRegion.values()].slice(0, 40)) {
    rec.call('hubTitle', RH.hubTitle, hub);
    rec.call('hubMapWord', RH.hubMapWord, hub);
    rec.call('hubArrivalLine', RH.hubArrivalLine, hub);
  }
  const ids = [...[...h.byMapId.keys()].slice(0, 20), -1, null, undefined, 'x', '977', 2 ** 32 + 977, Infinity];
  const regs = [0, 5, 62, 70, 71];
  rec.note('hubLookups', [locs, ids, regs], [ids.map((m) => RH.hubAtMapId(h, m)), regs.map((x) => RH.hubOfRegion(h, x))]);
  // ── the market's hubs, past the Bay ──
  rec.note('provinceHubRegions', [], MH.PROVINCE_HUB_REGIONS);
  const rows = [];
  for (let i = 0; i < 300; i++)
    rows.push({ mapId: pick(r, [i * 31, -i]), px: Math.floor(r() * 3000) - 600, py: Math.floor(r() * 2000) - 500, type: pick(r, [0, 1, 2, 4]), region: pick(r, [...PROVINCES, 3, 61]), blocks: pick(r, [Math.floor(r() * 30), 5, undefined]) });
  const seats = (k) => ({
    powers: PROVINCES.filter((_, i) => (i + k) % 3 !== 0).map((p, i) => [p, 9000 + i]),
    byMapId: PROVINCES.map((p, i) => [9000 + i, { tier: pick(r, ['crown', 'crown', 'seat']), region: (i + k) % 4 ? p : 5, pixel: [1000 + i, -300 + i] }]),
  });
  const ph = (region, s, rs) => MH.provinceHubOf(region, { seats: s ? { powers: new Map(s.powers), byMapId: new Map(s.byMapId) } : null, places: rs ? { all: () => rs } : null });
  const asks = [];
  for (const k of [0, 1, 2])
    for (const region of [...PROVINCES, 61, 0, 71]) {
      asks.push([region, seats(k), 300]);
      asks.push([region, null, 60 + k * 70]);
    }
  rec.note('provinceHubs', [rows, asks], asks.map(([region, s, n]) => ph(region, s, rows.slice(0, n))));
  rec.call('provinceHubOf', ph, 64, null, null);
  const mh = (ls, s, rs) => {
    const hh = RH.pickRegionHubs(ls, { isBase: (l) => l.base !== false });
    return MH.marketHubsOf({ regionHubs: hh, seats: s ? { powers: new Map(s.powers), byMapId: new Map(s.byMapId) } : null, places: rs ? { all: () => rs } : null });
  };
  rec.call('marketHubsOf', mh, locs, seats(1), rows);
  rec.call('marketHubsOf', mh, locs.slice(0, 50), null, rows.slice(0, 40));
  rec.call('marketHubsOf', mh, [], null, null);
}

function clock(rec) {
  const r = rng(51);
  for (const x of [0, 70, 71, -1, 2.5, '3', null, 2 ** 53, 62, 66]) rec.call('regionClockOk', CK.regionClockOk, x);
  for (let i = 0; i < 80; i++) {
    const resident = Array.from({ length: Math.floor(r() * 8) }, () => pick(r, [Math.floor(r() * 75), 62, 70, -2, 1.5, 'x']));
    const cursor = pick(r, [Math.floor(r() * 200) - 50, 69, 70, 71, -71, 1.5]);
    rec.call('regionClockDue', (res, c) => { const o = CK.regionClockDue(res, c); return [o.due, o.cursor]; }, resident, cursor);
  }
  for (let i = 0; i < 200; i++) {
    const v = pick(r, [Math.floor(r() * 40000) - 20000, -1, 1, 0, 2 ** 31, -(2 ** 31), 3.7, NaN]);
    const n = pick(r, [0, 1, 2, 5, 31, 32, 40, -3, 1.5, NaN]);
    rec.call('halvedToward0', CK.halvedToward0, v, n);
  }
  for (const a of [0, 1, 5.9, -3, 2000, 2001, 1e9, '12', null, undefined, 'x', NaN]) rec.call('regionImpulse', CK.regionImpulse, a);
  for (let i = 0; i < 100; i++) {
    const from = Math.floor(r() * 40) - 5;
    const to = from + Math.floor(r() * 30) - 5;
    const v = pick(r, [Math.floor(r() * 20000), -50, 0, 16000, 3.5]);
    rec.call('regionHalvings', CK.regionHalvings, from, to);
    rec.call('regionProsperityAt', CK.regionProsperityAt, v, from, to);
    rec.call('regionProsperityStep', CK.regionProsperityStep, v, to, pick(r, [0, 100, 5000, -4, 'x']));
    const table = Array.from({ length: 7 }, () => Math.floor(r() * 3000) - 200);
    rec.call('regionProsperityStepTo', (vv, f, t, tb) => CK.regionProsperityStepTo(vv, f, t, tb ? (k) => tb[((k % 7) + 7) % 7] : null), v, from, to, i % 4 ? table : null);
  }
  for (const v of [0, 1, 600, 16000, 1e9, -5, NaN, Infinity, '600', null]) rec.call('regionTermOf', CK.regionTermOf, v);
}

/** A synthetic faction dictionary over Tamriel: provinces in the Bay and past it, temples, guilds, covens, groups. */
function factions(seed) {
  const r = rng(seed);
  const list = [];
  const add = (f) => list.push({ name: `F${f.id}`, rep: 0, power: 10 + Math.floor(r() * 80), flags: r() < 0.15 ? 0x10 : 0, parent: 0, region: -1, ally1: 0, ally2: 0, ally3: 0, enemy1: 0, enemy2: 0, enemy3: 0, rulerPowerBonus: 20 + Math.floor(r() * 50), rulerNameSeed: 0, ...f });
  const bay = [0, 1, 2, 5, 9, 11, 15, 16, 17, 18, 19, 20, 21, 22, 23, 26, 32, 33, 35, 38, 40, 43, 45, 49, 52, 55, 57, 61];
  for (const reg of [...bay, ...PROVINCES]) add({ id: 200 + reg, type: 7, region: reg });
  for (const t of [...new Set(REGION_TEMPLES.filter(Boolean))]) add({ id: t, type: 9 });
  add({ id: 42, type: 2 });
  add({ id: 108, type: 2 });
  add({ id: 510, type: 2 });
  for (const reg of [5, 17, 63, 66]) add({ id: 600 + reg, type: 8, region: reg });
  add({ id: 699, type: 8, region: -1 });
  for (const id of [17, 844, 240]) add({ id, type: 2 });
  add({ id: 150, type: 6, region: 62 });
  for (let i = 0; i < 30; i++) add({ id: 300 + i, type: pick(r, [2, 3, 3, 4]), parent: i > 3 && r() < 0.6 ? 300 + Math.floor(r() * i) : pick(r, [0, 0, 999]) });
  const ids = list.map((f) => f.id);
  for (const f of list) {
    for (const k of ['ally1', 'ally2', 'ally3', 'enemy1', 'enemy2', 'enemy3']) if (r() < 0.35) f[k] = pick(r, ids);
    if (f.type === 7 && r() < 0.6) {
      const n = FR.BORDER_REGIONS.slice(11 * f.region, 11 * f.region + 11).filter(Boolean);
      const pb = FR.PROVINCE_BORDERS.filter((p) => p.includes(f.region)).map((p) => (p[0] === f.region ? p[1] : p[0]));
      const near = [...(f.region < 62 ? n : []), ...pb].map((x) => 200 + x).filter((x) => ids.includes(x));
      if (near.length) f.enemy1 = pick(r, near);
    }
  }
  for (const f of list) {
    const kids = list.filter((g) => g.parent === f.id).map((g) => g.id);
    if (kids.length || r() < 0.1) f.children = kids;
  }
  return list;
}

function power(rec) {
  for (const seed of [61, 62, 63, 64, 65, 66]) {
    const list = factions(seed);
    const dict = new Map(list.map((f) => [f.id, { ...f, ...(f.children ? { children: [...f.children] } : {}) }]));
    const r = rng(seed + 100);
    const store = RC.createRegionConditions();
    const pre = [];
    for (let i = 0; i < 40; i++) {
      const reg = pick(r, [0, 5, 17, 61, ...PROVINCES, 16, 32]);
      const fl = pick(r, [0, 1, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 19, 20]);
      const roll = r();
      pre.push([reg, fl, roll]);
      RC.turnOnConditionFlag(store, reg, fl, () => roll);
    }
    const dfSeed = seed * 12345;
    srand(dfSeed);
    const rumors = [];
    let refreshes = 0;
    const mill = { refreshRumorMill: () => refreshes++, addNonQuestRumor: (...a) => rumors.push(a) };
    const rolls = rng(seed + 200);
    const steps = [];
    const trace = [];
    const snap = () => [[...dict.values()].map((f) => structuredClone(f)), RC.snapshotRegionConditions(store), rumors.splice(0), refreshes];
    const plan = seed === 61 ? ['boot'] : ['false', 'true', 'true', 'false', 'true', 'nostore', 'nomill', 'true'];
    for (const op of plan) {
      steps.push(op);
      const st = { dict };
      let out = null;
      if (op === 'boot') RP.bootstrapRegionPower(st, { rumorMill: mill, regionConditions: store, rolls });
      else if (op === 'false') out = RP.regionPowerUpdate(st, { rumorMill: mill, rolls });
      else if (op === 'true') out = RP.regionPowerUpdate(st, { rumorMill: mill, rolls, updateConditions: true, regionConditions: store });
      else if (op === 'nostore') out = RP.regionPowerUpdate(st, { rumorMill: mill, rolls, updateConditions: true });
      else out = RP.regionPowerUpdate(st, { rolls, updateConditions: true, regionConditions: store });
      trace.push([out, ...snap()]);
    }
    rec.note('power', [list, pre, dfSeed, seed + 200, steps], trace);
  }
  // the relations, asked of one dictionary
  const list = factions(70);
  const dict = new Map(list.map((f) => [f.id, structuredClone(f)]));
  const ids = [...list.map((f) => f.id).slice(0, 40), 0, 999];
  const r = rng(71);
  const m = new Map(list.map((f) => [f.id, f]));
  const pairs = Array.from({ length: 300 }, () => [pick(r, ids), pick(r, ids)]);
  rec.note('relations', [list, pairs], pairs.map(([a, b]) => [
    FR.getFaction2RelationToFaction1(m, a, b),
    FR.isFaction2RelatedToFaction1(m, a, b),
    FR.getNumberOfCommonAlliesAndEnemies(m, a, b),
    FR.isFaction2APotentialWarEnemyOfFaction1(m, a, b),
    FR.isFaction2AnAllyOfFaction1(m, a, b),
    FR.isFaction2AnEnemyOfFaction1(m, a, b),
  ]));
  for (const [a, b] of [[62, 63], [63, 62], [62, 66], [16, 62], [0, 63], [0, 1], [5, 0], [44, 0], [61, 61], [70, 69]])
    for (const [ta, tb] of [[7, 7], [7, 6]])
      rec.call('permanentWar', FR.isEnemyStatePermanentUntilWarOver, { region: a, type: ta }, { region: b, type: tb });
  const muts = [];
  for (let i = 0; i < 60; i++) {
    const op = pick(r, ['sa', 'ea', 'se', 'ee']);
    const a = pick(r, ids);
    const b = r() < 0.1 ? a : pick(r, ids);
    const at = pick(r, [0, 1, 2, 3]);
    const fn = { sa: FR.startFactionAllies, ea: FR.endFactionAllies, se: FR.startFactionEnemies, ee: FR.endFactionEnemies }[op];
    const ok = op[0] === 's' ? fn(dict, a, at, b) : fn(dict, a, b);
    muts.push([op, a, at, b, ok]);
  }
  rec.note('mutations', [list, muts.map((m) => m.slice(0, 4))], [muts.map((m) => m[4]), [...dict.values()]]);
}

export default async (rec) => {
  conditions(rec);
  hubs(rec);
  clock(rec);
  power(rec);
};
