// The s..w acts' cases (crates/dfo-sysb/src/sw): servedSpell, silverFinds, stitchAct. A new marker's bundle id is
// written as "#id" (effects.js newBundleId counts across the process).
import * as served from '../../../src/systems/servedSpell.js';
import { silverFindAt, setSilverFinder, silverFinderSet, _resetSilverFindsForTests } from '../../../src/systems/silverFinds.js';
import { createStitchAct } from '../../../src/systems/stitchAct.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const ided = (t) => JSON.parse(JSON.stringify(t, (k, v) => (k === 'bundleId' ? '#id' : v)));

const targets = [
  {}, { activeEffects: [] }, { activeEffects: [{ key: 'own', roundsRemaining: 3 }] },
  { activeEffects: [{ kind: 'silenced', served: true, bundleId: '#id', roundsRemaining: 1 }, { key: 'b' }] },
  { activeEffects: [{ kind: 'paralyze', served: true, bundleId: '#id', roundsRemaining: 2 }, { kind: 'paralyze', served: 1 }] },
];
const lists = [[], [[1, 3]], [[2, 4], [2, 9]], [[1, 1], [2, 2], [3, 3]], [[9, 1], ['2', 1]], null, 'x', [[3]]];
const spells = [null, { name: 'Fire', index: 7, icon: 3 }, { index: 2.5 }, { name: null, icon: null, index: -4 }];
for (const t of targets)
  for (const l of lists)
    for (const sp of spells) {
      const tt = structuredClone(t);
      const r = served.setServedLingering(tt, l, sp);
      c.add('setServedLingering', [t, l, sp], [r, ided(tt)]);
    }
for (const t of targets) {
  const tt = structuredClone(t);
  c.add('clearServedLingering', [t], [served.clearServedLingering(tt), ided(tt)]);
}
const landings = [
  { dmg: 5 }, { dmg: 0, m: 4, f: 2, o: 4 }, { o: 63, fx: [[2, 3]] }, { dmg: 12.5, o: 1, fx: [[1, 2], [2, 2]] }, {},
  { dmg: -1, m: -1, f: 0, o: 32, fx: [] },
];
for (const t of targets.slice(0, 4))
  for (const ld of landings) {
    const tt = structuredClone(t);
    const sinks = { calls: [] };
    sinks.hurt = (n) => sinks.calls.push(['hurt', n]);
    sinks.drainMagicka = (n) => sinks.calls.push(['m', n]);
    sinks.drainFatigue = (n) => sinks.calls.push(['f', n]);
    sinks.say = (s) => sinks.calls.push(['say', s]);
    const r = served.landServed(ld, { name: 'Bolt', index: 1, icon: 2, element: 'fire' }, tt, sinks);
    c.add('landServed', [t, ld], [r, ided(tt), sinks.calls]);
  }
const rounds = [{ l: [] }, { l: [[3, 2]], dmg: 3, m: 1, f: 1 }, { l: [[1, 1]], dmg: 0 }];
for (const t of targets.slice(0, 4))
  for (const rd of rounds) {
    const tt = structuredClone(t);
    const sinks = { calls: [] };
    sinks.hurt = (n) => sinks.calls.push(['hurt', n]);
    sinks.drainMagicka = (n) => sinks.calls.push(['m', n]);
    sinks.drainFatigue = (n) => sinks.calls.push(['f', n]);
    c.add('roundServed', [t, rd], [served.roundServed(rd, tt, sinks), ided(tt), sinks.calls]);
  }

// silverFinds: a script; containers are keys (strings), objects (ids) or objects with noFind.
{
  const objs = { 1: {}, 2: {}, 3: { noFind: true } };
  const rolls = [0.01, 0.5, 0.11, 0.13, 0.04, 0.149, 0.2];
  let ri = 0;
  const roll = () => rolls[ri++ % rolls.length];
  _resetSilverFindsForTests();
  const steps = [
    ['find', 'corpse', 'k1'], ['finder', true], ['set'], ['find', 'corpse', 'k1'], ['find', 'corpse', 'k1'], ['find', 'pile', 'k2'],
    ['find', 'bogus', 'k3'], ['find', 'search', ''], ['find', 'search', { o: 1 }], ['find', 'search', { o: 1 }], ['find', 'pile', { o: 2 }],
    ['find', 'pile', { o: 3 }], ['find', 'search', 'k4'], ['find', 'corpse', 'k5'], ['find', 'search', 'k6'], ['finder', false],
    ['find', 'search', 'k7'], ['set'],
  ];
  const out = [];
  for (const [k, a, b] of steps) {
    if (k === 'finder') out.push(setSilverFinder(a ? () => {} : null) ?? null);
    else if (k === 'set') out.push(silverFinderSet());
    else out.push(silverFindAt(a, typeof b === 'object' ? objs[b.o] : b, roll));
  }
  c.add('silverFinds', [steps, rolls], out);
  // the kept keys roll over past 4096: the oldest key rolls again
  _resetSilverFindsForTests();
  setSilverFinder(() => {});
  const r = [];
  for (let i = 0; i <= 4097; i++) silverFindAt('pile', `k${i}`, () => 0.5);
  r.push(silverFindAt('pile', 'k0', () => 0), silverFindAt('pile', 'k1', () => 0), silverFindAt('pile', 'k4097', () => 0));
  c.add('silverFindsRollover', [], r);
}

// stitchAct: scripts of ticks and presses.
const scripts = [
  [['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0], ['t', 0.75], ['s', 0]],
  [['t', 0.1], ['s', 0], ['t', 0.1], ['s', 0], ['t', 0.3], ['s', 0.05], ['t', 0.37], ['s', 0.2], ['t', -1], ['t', NaN], ['s', NaN], ['t', 0.4], ['s', '0.02'], ['c'], ['s', 0]],
  [['t', 0.7], ['s', 0.04], ['t', 0.3], ['s', -1], ['t', 0.5], ['s', 0]],
];
for (const band of [1, 1.5, 0.5])
  for (const gentle of [false, true])
    for (const sc of scripts) {
      const act = createStitchAct({ band, gentle });
      const out = [];
      for (const [k, v] of sc) {
        if (k === 't') act.tick(v);
        else if (k === 's') out.push(act.stitch(v));
        else act.cancel();
        out.push([act.beat, act.onBeat]);
      }
      out.push(act.report());
      c.add('stitchAct', [band, gentle, sc], out);
    }

console.log(`sysb sw_acts: ${c.write('sw_acts.json')} cases`);
