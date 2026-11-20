// The small s..w rules' cases (crates/dfo-sysb/src/sw): sheetServed, soulHome, soulTraps, skillUses, shotTally,
// startDungeon, stockOrigin. A stateful module's case is a script of steps, each step's answer recorded.
import { setSheetsServed, sheetsServed } from '../../../src/systems/sheetServed.js';
import { setSoulHome, homeLaysServed, soulLeftToHome, soulTold } from '../../../src/systems/soulHome.js';
import { fillEmptyTrap } from '../../../src/systems/soulTraps.js';
import { backstabCounts, tongueUses, paceJump } from '../../../src/systems/skillUses.js';
import * as tally from '../../../src/systems/shotTally.js';
import { isStartDungeon, isPrivateersHold, risesInStartDungeon } from '../../../src/systems/startDungeon.js';
import * as origin from '../../../src/systems/stockOrigin.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const vals = [true, false, 1, 0, '', 'x', null, undefined, NaN, {}, []];

for (const v of vals) {
  setSheetsServed(v);
  c.add('sheetsServed', [v ?? null], sheetsServed());
}
for (const v of vals)
  for (const s of vals) {
    setSoulHome(v);
    c.add('soulHome', [v ?? null, s ?? null], [homeLaysServed(), soulLeftToHome(s)]);
  }
const words = [
  { w: 'soul', a: 'trapSuccess' }, { w: 'soul', a: 'trapFail' }, { w: 'soul', a: 'nope' }, { w: 'soul', a: 'toString' },
  { w: 'soul' }, { w: 'gem', a: 'trapSuccess' }, null, 5, { w: 'soul', a: 3 }, { w: 'soul', a: 'trapNoneEmpty' },
];
// soulTold's HUD call needs no DOM: notify.js queues the line.
for (const f of words) c.add('soulTold', [f], soulTold(f) ? 1 : 0);

const star = (s) => ({ enchantments: [{ type: 26, param: 9 }], trappedSoulType: s });
const trap = (s) => ({ group: 'MiscItems', templateIndex: 274, trappedSoulType: s });
const packs = [
  [], [trap(null)], [trap(3), trap(null)], [star(null), trap(null)], [trap(null), star(4)], [star(2), star(null)],
  [{ group: 'MiscItems', templateIndex: 273 }, trap(undefined)], [{ enchantments: [{ type: 26, param: 8 }] }],
  [{ enchantments: 'x' }, trap(0)], [null, 4, trap(null)],
];
for (const p of packs)
  for (const soul of [1, 512, 0, 7])
    for (const only of [false, true]) {
      const items = structuredClone(p);
      const got = fillEmptyTrap(items, soul, { azurasStarOnly: only });
      c.add('fillEmptyTrap', [p, soul, only], [got ? items.indexOf(got) : null, items]);
    }

const foes = [null, {}, { entity: { revenant: { edge: { watchful: true } } } }, { entity: { revenant: { edge: { watchful: 1 } } } }];
for (const fa of [true, false]) for (const f of foes) c.add('backstabCounts', [fa, f], backstabCounts(fa, f));
for (const p of [true, false]) for (const l of [0, 1, 2, 3, 4, 12, 35, NaN]) c.add('tongueUses', [p, l], tongueUses(p, l));
for (const start of [0, 0.5, 1, 2, 3, -1, NaN])
  for (const s of [0, 0.1, 0.45, 0.9, 5, -3, NaN, 0.44999])
    for (const j of [true, false]) {
      const bank = { n: start };
      const r = paceJump(bank, s, j);
      c.add('paceJump', [start, s, j], [r, bank.n]);
    }

// shotTally: a script over two packs (ids 1 and 2).
{
  const packsById = { 1: [], 2: [] };
  const steps = [
    ['open'], ['shot', 1, 10], ['start', 1], ['open'], ['shot', 1, 10], ['shot', 1, 10], ['shot', 2, 10], ['shot', 1, 11],
    ['rec', 10], ['rec', 12], ['rec', 12], ['stop'], ['stop'], ['start', null], ['open'], ['shot', 1, 10], ['stop'],
    ['start', 2], ['rec', 5], ['shot', 2, 5], ['stop'],
  ];
  const out = [];
  for (const [k, a, b] of steps) {
    if (k === 'open') out.push(tally.shotTallyOpen());
    else if (k === 'shot') out.push(tally.noteShot(packsById[a], b) ?? null);
    else if (k === 'start') out.push(tally.startShotTally(a == null ? null : packsById[a]) ?? null);
    else if (k === 'rec') out.push(tally.noteShotRecoverable(a) ?? null);
    else if (k === 'stop') {
      const m = tally.stopShotTally();
      out.push(m ? [...m.entries()].sort((x, y) => x[0] - y[0]) : null);
    }
  }
  c.add('shotTally', [steps], out);
}

// startDungeon, with the shipped start cell (109, 158); pixels past the Bay too (x past 1000, y past 500).
const locs = [
  null, {}, { mapTableData: {} }, { mapTableData: { longitude: 109 * 128, latitude: (499 - 158) * 128 } },
  { mapTableData: { longitude: 109 * 128 + 127, latitude: (499 - 158) * 128 + 5, mapId: 187853213 } },
  { mapTableData: { longitude: 1400 * 128, latitude: -700 * 128 } }, { mapTableData: { longitude: 2100.5 * 128, latitude: 3 } },
  { mapTableData: { mapId: 187853213 + 2 ** 32 } }, { mapTableData: { mapId: '187853213' } }, { mapTableData: { mapId: -1 } },
  { mapTableData: { longitude: NaN, latitude: 0, mapId: null } }, { mapTableData: { longitude: '5', latitude: 0 } },
];
for (const l of locs) c.add('startDungeon', [l], [isStartDungeon(l), isPrivateersHold(l), risesInStartDungeon(l, true), risesInStartDungeon(l, false)]);

// stockOrigin: a script over pieces 1..3.
{
  const pieces = { 1: {}, 2: {}, 3: {} };
  const steps = [
    ['of', 1], ['set', 1, 'house:3'], ['of', 1], ['coin', 1], ['coin', 2], ['set', 2, 'shelf:1'], ['set', 1, 'x'], ['of', 1],
    ['yard'], ['ys', 0, 5], ['yard'], ['ys', 1, 4294967295], ['yard'], ['ys', 2, 5], ['yard'], ['ys', 1, -1], ['yard'],
    ['ys', 0, 1.5], ['yard'], ['ys', '0', 5], ['yard'], ['ys', 1, 4294967296], ['yard'], ['ys', 0, -0], ['yard'], ['ys', 0, NaN], ['yard'],
  ];
  const out = [];
  for (const [k, a, b] of steps) {
    if (k === 'of') out.push(origin.stockOriginOf(pieces[a]));
    else if (k === 'set') out.push(origin.stockOriginSet(pieces[a], b) ?? null);
    else if (k === 'coin') out.push(origin.stockCoinOf(pieces[a]));
    else if (k === 'yard') out.push(origin.yardCounterNow());
    else if (k === 'ys') out.push(origin.yardCounterSet(a, b) ?? null);
  }
  c.add('stockOrigin', [steps], out);
}

console.log(`sysb sw_small: ${c.write('sw_small.json')} cases`);
