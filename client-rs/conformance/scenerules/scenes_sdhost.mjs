// The Hollow host's heard records and owed lines, the fade's readout and the last hour (sd_host.rs), driven through
// createSdHost with a world that offers no Hollow (or not yet: the scan warms).
import { createSdHost, sdFadeReadout } from '../../../src/scenes/superDungeon/sdHost.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const left of [0, 9_000, 61_000, 3_600_000, -5]) for (const hour of [false, true]) c.add('sdFadeReadout', [left, hour], sdFadeReadout(left, { hour }));

const H = 3_600_000;
const R = (s, ph, o = {}) => ({ s, ph, r: 17, at: 0, until: 10 * H, next: 0, ...o });
const scripts = [
  { name: 'welcome then found', readyAt: 0, ops: [['heard', R(5, 'risen'), 0], ['heard', R(5, 'found', { foundAt: 10, fb: 'Ana' }), 100], ['frame', 200]] },
  { name: 'found again is no news', readyAt: 0, ops: [['heard', R(5, 'found', { foundAt: 10 }), 0], ['heard', R(5, 'found', { foundAt: 10, fb: '' }), 50], ['frame', 60], ['heard', R(5, 'fell', { foundAt: 10, fellAt: 70, top: 'Bo', n: 3 }), 80], ['frame', 90], ['heard', R(5, 'fell', { fellAt: 70 }), 95], ['frame', 99]] },
  { name: 'waits for the scan', readyAt: 40_000, ops: [['heard', R(9, 'risen'), 0], ['heard', R(9, 'found', { foundAt: 1, fb: 'Cy', k: 'x' }), 1000], ['frame', 2000], ['frame', 30_999], ['frame', 31_000], ['heard', R(9, 'fell', { fellAt: 31_500, n: 2 }), 31_500], ['frame', 32_000], ['frame', 41_000]] },
  { name: 'fade of a found', readyAt: 0, ops: [['heard', R(3, 'found', { foundAt: 5 }), 0], ['heard', R(3, 'gone', { foundAt: 5 }), 10], ['frame', 20], ['heard', R(3, 'gone', { foundAt: 5 }), 30], ['frame', 40]] },
  { name: 'fade unfound', readyAt: 0, ops: [['heard', R(3, 'risen'), 0], ['heard', R(3, 'gone'), 10], ['frame', 20]] },
  { name: 'older slot', readyAt: 0, ops: [['heard', R(7, 'risen'), 0], ['heard', R(6, 'found', { foundAt: 1 }), 5], ['heard', R(8, 'found', { foundAt: 1, fb: 'Di' }), 6], ['heard', { s: 0, ph: 'found' }, 7], ['heard', { s: 2.5, ph: 'found' }, 7], ['heard', null, 7], ['frame', 8]] },
  { name: 'last hour', readyAt: 0, ops: [['heard', R(4, 'found', { foundAt: 1, until: 2 * H }), 0], ['frame', 0.5 * H], ['frame', H + 1], ['frame', H + 2], ['heard', R(11, 'found', { foundAt: 1, until: 3 * H }), H + 3], ['frame', 2.5 * H]] },
  { name: 'province', province: 'Skyrim', readyAt: 0, ops: [['heard', R(10_000_002, 'risen'), 0], ['heard', R(10_000_002, 'found', { foundAt: 1, fb: 'Eve', until: 0.5 * H }), 1], ['frame', 2]] },
];
for (const s of scripts) {
  let t = 0;
  const says = [];
  const host = createSdHost({
    now: () => t,
    scan: () => (t >= s.readyAt ? {} : null),
    cities: () => [],
    templates: () => [],
    where: () => ({}),
    stand() {}, unstand() {}, inside: () => false, door: () => null, feet: () => null, sendFound: () => false,
    say: (x) => says.push(x),
    regionName: (r) => (r === 17 ? 'Daggerfall' : ''),
    findSite: () => null,
    province: s.province ?? '',
  });
  const out = [];
  const warn = console.warn;
  console.warn = () => {};
  for (const [op, w, at] of s.ops) {
    t = op === 'heard' ? at : w;
    if (op === 'heard') host.heard(w);
    else host.frame();
    out.push({ says: says.splice(0), record: host.record() });
  }
  console.warn = warn;
  c.add('sdHost', [s], out);
}
console.log('scenes_sdhost', c.write('scenes_sdhost.json'));
