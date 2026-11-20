// The small sea rules' cases (crates/dfo-sysb/src/naval): the clock, the watch, contracts, the ram, the hand's
// clearance, the raiders, the charts, the stores, the log's worth, the shut holds and the waters' people.
import { sharedSea, seaSeconds } from '../../../src/systems/naval/seaClock.js';
import * as watch from '../../../src/systems/naval/shipWatch.js';
import { jobDueDay, taskInTerm, contractsOpen, contractsFull } from '../../../src/systems/naval/seaContracts.js';
import * as ram from '../../../src/systems/naval/navalRam.js';
import { ledHulls, hullAlong, createSeaHulls } from '../../../src/systems/naval/seaClearance.js';
import { raiderClassOf, raiderPlan } from '../../../src/systems/naval/navalRaiders.js';
import { chartAboard, chartSite, isChart } from '../../../src/systems/naval/treasureCharts.js';
import { compassWords, leaguesWords } from '../../../src/systems/naval/harbourBoard.js';
import { storesIn, spendStore } from '../../../src/systems/naval/navalStores.js';
import { navalLootWorth } from '../../../src/systems/naval/navalTransfer.js';
import { shutSeaHold, openSeaHold, seaHoldShut, seaHoldShutText } from '../../../src/systems/naval/seaHoldGuard.js';
import { shipNameBank } from '../../../src/systems/naval/shipNameBank.js';
import { setSeaWaters, seaWatersAt } from '../../../src/systems/naval/seaWaters.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const odd = [0, -0, 1, -1, 0.5, 3, 1e9, NaN, Infinity, -Infinity];

// seaClock
const peers = [{ feet: [10, 0, 10] }, { feet: [500, 0, -400] }, null, { feet: 'x' }];
for (const feet of [[0, 0, 0], [480, 9, -390], [1e5, 0, 1e5]])
  for (const r of [0, 14, 15, 50, NaN]) c.add('sharedSea', [peers, feet, r], sharedSea(peers, feet, r));
for (const dt of [...odd, '0.25', null]) for (const s of [0.5, 1, 30, NaN]) for (const sh of [true, false])
  c.add('seaSeconds', [dt, s, sh], seaSeconds(dt, s, sh));

// shipWatch
for (const h of [-1, 0, 4, 4.99, 5, 12, 21.9, 22, 23, NaN, Infinity]) c.add('asleepHour', [h], watch.asleepHour(h));
for (const f of [null, 'pirate', 'merchant', 'navy']) for (const m of [null, 'flee', 'fight']) for (const a of [true, false])
  c.add('runsDark', [f, m, a], watch.runsDark({ faction: f, mode: m, afloat: a }));
for (const d of [...odd, 44, 45, 67.5, 90, 100, 200]) {
  c.add('lampSize', [d], watch.lampSize(d));
  c.add('lampAlpha', [d], watch.lampAlpha(d));
}
for (let n = 0; n <= 19; n++) { const pts = [...Array(n).keys()]; c.add('lampPoints', [pts], watch.lampPoints(pts)); }

// seaContracts
const ids = ['100,200:523:1', '-5,7:600:2', '1200,-300:9000:0', '99999,1:1:1', 'x,1:1:1', '100,200', ':', '', '5,5::', '5,5:abc:1', '123456,1:3:4', '7,7: 12 :1'];
const tos = ['100,212', '1500,-300', '0,0', '1,1,1', '', '-0,-0', '100000,0'];
for (const a of ids) for (const b of tos) c.add('jobDueDay', [a, b], jobDueDay([a, b, 0, 0]));
const tasks = [];
for (const k of [0, 1, 2, 3, 4, -1, 1.5, null]) for (const at of [0, 1000, 523000, null]) tasks.push([`t${k}`, k, 0, 0, 0, 0, 0, at]);
for (const r of tasks) for (const now of [0, 1000, 5000, 7000, 523000, 527000, 528000, NaN]) c.add('taskInTerm', [r, now], taskInTerm(r, now));
const realNow = Date.now;
for (const ms of [1_789_344_000_000, 1_800_000_000_000, 1_900_000_000_000]) {
  Date.now = () => ms;
  const day = Math.floor(Math.floor(523530 + (ms - 1_789_344_000_000) * 12 / 60 / 1000) / 1440);
  const jobs = [[`100,200:${day}:1`, '100,212', 0, 0], [`100,200:${day - 10}:1`, '100,212', 0, 0], [`1100,600:${day}:2`, '1400,600', 0, 2], [`1100,600:${day}:3`, '1400,600', 0, 1], ['bad', '1,1', 0, 0]];
  const ts = [[`a`, 0, 0, 0, 0, 0, 0, day * 1440], [`b`, 3, 0, 0, 0, 2, 0, day * 1440], [`c`, 1, 0, 0, 0, 0, 0, day * 1440 - 10000], [`d`, 2, 0, 0, 0, 0, 0, day * 1440]];
  c.add('contractsOpen', [jobs, ts, ms], contractsOpen(jobs, ts));
  c.add('contractsOpen', [[], [], ms], contractsOpen([], []));
}
Date.now = realNow;
c.add('contractsFull', [], contractsFull().text);

// navalRam
const yawBox = (yaw, c0, h) => ({ c: c0, ax: [Math.cos(yaw), 0, -Math.sin(yaw)], ay: [0, 1, 0], az: [Math.sin(yaw), 0, Math.cos(yaw)], h });
const boxes = [yawBox(0, [0, 0, 0], [3, 4, 12]), yawBox(0.7, [10, 1, -5], [5, 6, 20]), yawBox(Math.PI, [-30, 0, 40], [2, 2, 6]), { c: [0, 0, 0], ax: [0, 1, 0], ay: [1, 0, 0], az: [0, 0, 1], h: [1, 1, 1] }];
const stems = [[0, 0, 0], [3.5, 0, 0], [4.5, 0, 0], [0, 0, 13], [0, 0, -13.1], [3.9, 1, 12.9], [-4.1, 0, 2], [15, 0, 0], [16, 0, 8], [-31, 0, 47]];
for (const b of boxes) for (const p of stems) for (const r of [0, 1.2, 5]) c.add('ramContact', [b, p, r], ram.ramContact(b, p, r));
const ways = [[[1, 0, 2], [3, 0, -1]], [[0, 0, 0]], [], [[NaN, 0, 1]]];
for (const w of ways) for (const her of [[0, 0, 0], [1, 0, 1]]) for (const n of [[1, 0, 0], [0, 0, -1], [0.6, 0, 0.8]])
  c.add('ramClosing', [w, her, n], ram.ramClosing(w, her, n));
for (const cl of [0, 1.5, 1.6, 4, 8, 12, NaN]) for (const side of [true, false]) for (const [mine, hers] of [[600, 300], [100, 900], [NaN, 400], [-50, 30], ['200', 700]]) for (const g of [false, true])
  c.add('ramBlow', [cl, side, mine, hers, g], ram.ramBlow({ closing: cl, side, mine, hers, galley: g }));
for (const [hull, maxHull] of [[600, 600], [151, 600], [150, 600], [100, 600], [0, 0], [NaN, 600], [700.5, 900]]) {
  c.add('ramRoom', [hull, maxHull], ram.ramRoom({ hull, maxHull }));
  c.add('recoilRoom', [hull, maxHull], ram.recoilRoom({ hull, maxHull }));
  c.add('ramLine', [maxHull], ram.ramLine({ maxHull }));
}
for (const g of [false, true]) c.add('recoilShare', [g], ram.recoilShare(g));
for (const [b, r, k] of [[90, 100, 0.6], [90, 10, 0.6], [5, 0, 0.1], [40, 3, 0], [40, 3, -1], [NaN, 10, 1]]) c.add('ramPaid', [b, r, k], ram.ramPaid(b, r, k));
for (const d of [0, 19, 20, 60, 61, 400, -50, NaN]) {
  c.add('ramMenSaid', [d], ram.ramMenSaid(d));
  for (const roll of [0, 0.5, 0.99999999]) for (const tough of [1, 1.3]) c.add('ramMen', [d, roll, tough], ram.ramMen(d, roll, tough));
}

// seaClearance
for (const b of boxes) for (const v of [null, [0, 0, 0], [0.3, 0, 0.3], [0.5, 0, 0], [3, 0, -4], [NaN, 0, 1]]) c.add('ledHulls', [b, v], ledHulls(b, v));
const looks = [[[-60, 0, 0], 1, 0, 200], [[0, 0, -60], 0, 1, 100], [[0, 0, 0], 1, 0, 50], [[2, 0, 0], -1, 0, 50], [[2, 0, 0], 1, 0, 50], [[-40, 0, 50], 0.6, -0.8, 300], [[500, 0, 500], 1, 0, 10]];
for (const [p, dx, dz, far] of looks) for (const clear of [0, 6]) c.add('hullAlong', [p, dx, dz, far, boxes, clear], hullAlong(p, dx, dz, far, boxes, clear));
const hullsList = boxes.map((b, i) => [b, i === 0 ? null : i === 1 ? [2, 0, 1] : [0.1, 0, 0]]);
const seaHost = {
  enabled: () => true,
  sea: new Map(hullsList.filter(([, v]) => v).map(([b, v], i) => [i, { boat: b, ship: { damage: { state: 'afloat' }, v } }])),
  hullBox: (b) => b, velocity: (s) => s.v, peerBoats: () => [], myBoats: () => hullsList.filter(([, v]) => !v).map(([b]) => b), myBoat: () => null,
};
const sh = createSeaHulls(seaHost);
for (const [p, dx, dz, far] of looks) {
  c.add('seaAlong', [hullsList, p, dx, dz, far], sh.along(p, dx, dz, far));
  const a = sh.ahead(p, dx, dz, far);
  c.add('seaAhead', [hullsList, p, dx, dz, far], [a.d, a.way]);
}

// navalRaiders
for (const s of [0, 1, 7, 12345, 0x5ea1c1a5, 2 ** 32 - 1, -1, 1.5, NaN]) for (const l of [0, 1, 3, 4, 6, 7, 9, 30, NaN, -2])
  c.add('raiderClassOf', [s, l], raiderClassOf(s, l).id);
const raiders = [
  { id: 'r1', seed: 11, pos: [100, 0, 100] }, { id: 'r2', seed: 22, pos: [1100, 0, 0] }, { id: 'r3', seed: 33, pos: [0, 0, 1300] },
  { id: 'r4', seed: 44, pos: [-50, 0, 20] }, { id: 'r5', seed: 55, pos: [900, 0, 900] },
];
const plans = [
  [[], [], [], []], [[['r1', { pos: [100, 0, 100], engaged: false }]], [], [], []],
  [[['r9', { pos: [2000, 0, 0], engaged: false }]], [], [], []], [[['r9', { pos: [2000, 0, 0], engaged: true }]], [], [], []],
  [[], [44], ['r4'], []], [[['r1', { pos: [0, 0, 0], engaged: true }]], [], [], [['r1', 'a']]],
  [[['r1', { pos: [0, 0, 0], engaged: true, boarding: true }]], [], [], [['r1', 'a']]], [[['r1', { pos: [0, 0, 0], engaged: true }]], [], [], [['r1', 'z']]],
  [[], [11], [], [['r4', 'q']]],
];
for (const [st, pe, sp, he] of plans) for (const myId of ['m', 'b'])
  c.add('raiderPlan', [[0, 0, 0], myId, st, pe, sp, he], raiderPlan({ raiders, me: [0, 0, 0], myId, stood: new Map(st), peers: new Map(pe.map((s) => [s, 'x'])), spent: new Set(sp), held: new Map(he) }));

// treasureCharts
for (const cls of [{ faction: 'pirate' }, { faction: 'pirate', flagship: true }, { faction: 'navy' }, {}, null]) for (let s = 0; s < 60; s++) for (const deep of [false, true])
  c.add('chartAboard', [cls?.faction ?? null, !!cls?.flagship, s * 7919 - 3, deep], chartAboard(cls, s * 7919 - 3, { deep }));
for (const [dx, dy] of [[1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1], [0, 1], [1, 1], [0, 0], [-0, -0], [3, -0.2], [NaN, 1], [-1, -0]]) c.add('compassWords', [dx, dy], compassWords(dx, dy));
for (const px of [0, 1, 3, 5.89, 6, 14, 100, -3, NaN]) c.add('leaguesWords', [px], leaguesWords(px));
const seaA = (x, y) => (((x * 31 + y * 17) % 11) + 11) % 11 > 1;
const seaB = (x, y) => x > 1205 || y < -3;
const ports = [{ key: 'a', name: 'Daggerfall', px: 207, py: 213 }, { key: 'b', name: 'Windhelm', px: 1200, py: -10 }, { key: 'c', name: 'Vivec', px: 1600, py: 700 }];
for (const [name, sea] of [['A', seaA], ['B', seaB], ['none', () => false]]) for (let s = 0; s < 40; s++) {
  const seed = s * 104729 + 1;
  c.add('chartSite', [seed, ports, name], chartSite(seed, ports, sea));
}
c.add('chartSite', [5, [], 'A'], chartSite(5, [], seaA));
for (const t of [1342, 1330, '1342', null]) c.add('isChart', [t], isChart({ templateIndex: t }));

// navalStores
const st = (n) => ({ group: 'UselessItems2', templateIndex: 1330, stackCount: n });
const lists = [[], [st(3)], [st(1), { templateIndex: 5 }, st(2)], [{ templateIndex: 5 }, st(0)], [st('4'), st(-2)], [st(undefined)], [st(1.9), st(2.5)]];
for (const l of lists) {
  c.add('storesIn', [l], storesIn(l));
  const copy = JSON.parse(JSON.stringify(l));
  const had = spendStore(copy);
  c.add('spendStore', [l], [had, copy]);
}
c.add('storesIn', [null], storesIn(null));

// navalTransfer
const gold = (n) => ({ group: 'Currency', templateIndex: 276, stackCount: n });
const thing = (v, n) => ({ group: 'Weapons', templateIndex: 3, value: v, stackCount: n });
for (const l of [[], [gold(50)], [gold(50), thing(12.4, 3), null], [thing(-5, 2), thing(7.7, undefined), thing(2, '3')], [gold(0), gold(-4), thing(1.5, 1), thing(1.5, 1)]])
  c.add('navalLootWorth', [l], navalLootWorth(l));

// seaHoldGuard
const ops = [['shut', 7, 1000], ['is', 7, 1000], ['is', 7, 240999], ['is', 7, 241000], ['is', 7, 241001], ['shut', 0, 0], ['shut', -3, 0], ['shut', 2.5, 0],
  ['shut', 9, 5000], ['shut', 3, 100], ['open', 9], ['is', 9, 5001], ['is', 3, 200], ['shut', 2 ** 53, 0], ['open', 'x'], ['is', '3', 200]];
const out = [];
for (const [op, uid, now] of ops) {
  if (op === 'shut') out.push(shutSeaHold(uid, now) ?? null);
  else if (op === 'open') out.push(openSeaHold(uid) ?? null);
  else out.push(seaHoldShut(uid, now));
}
c.add('seaHolds', [ops], out);
c.add('seaHoldShutText', [], seaHoldShutText());

// shipNameBank
for (const r of [-1, 0, 1, 17, 22, 60, 61, 62, 70, 71, 2.5, NaN, 999]) for (const a of [-1, 0, 61, 1.5, NaN])
  c.add('shipNameBank', [r, a], shipNameBank(r, a));
// seaWaters
const pix = [[100, 100], [130, 100], [131, 100], [112, 112], [50, 50], [0, 0], [-1, 0], [999, 499], [1000, 200], [1500, 300], [3000, -3000], [500, -4000], [8000, -3000], [7000, -3000], [100, -7000], [NaN, 1], [1, Infinity]];
const waterA = (x, y) => (x * 3 + y * 5) % 7 !== 0 && x > 20;
for (const [x, y] of pix) c.add('seaWatersAt', [x, y, false], seaWatersAt(x, y));
setSeaWaters({ ports: [{ x: 100, y: 100 }, { x: 400, y: 50 }], water: waterA });
for (const [x, y] of pix) c.add('seaWatersAt', [x, y, true], seaWatersAt(x, y));
for (let x = 0; x < 140; x += 3) for (const y of [88, 100, 113]) c.add('seaWatersAt', [x, y, true], seaWatersAt(x, y));
setSeaWaters(null);
console.log(`sysb naval_rules: ${c.write('naval_rules.json')} cases`);
