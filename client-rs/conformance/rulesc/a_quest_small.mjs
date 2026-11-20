// quest/onlineGuard.js and quest/castMarkers.js against crates/dfo-rulesc/src/systems/quest/{online_guard,cast_markers}.rs:
// fixtures/rulesc/a_quest_small.json.
import { ONLINE_GUARD_WINDOWS, guardWindowStep } from '../../../src/systems/quest/onlineGuard.js';
import { layCastMarkers } from '../../../src/systems/quest/castMarkers.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const snap = (v) => JSON.parse(JSON.stringify(v ?? null));

add('guardWindows', [], ONLINE_GUARD_WINDOWS);
const win = ONLINE_GUARD_WINDOWS.N0B10Y03;
for (let seed = 1; seed <= 12; seed++) {
  const rng = mulberry32(seed);
  const s = {};
  let now = 1000;
  const steps = [];
  for (let i = 0; i < 40; i++) {
    now += Math.floor((rng() - 0.15) * 1500);
    const here = rng() < 0.7;
    const open = guardWindowStep(s, here, now, win);
    steps.push([here, now, open, s.guardAnchor ?? null, !!s.guardAway]);
  }
  add('guardSteps', [seed], steps);
}

const flat = (rec, x, y, z, arch = 199) => ({ textureArchive: arch, textureRecord: rec, xPos: x, yPos: y, zPos: z });
const pos = (x, y, z) => ({ x, y, z });
const interiors = [
  { blockFlatObjectRecords: [flat(11, 40, -80, 120), flat(18, 400, 8, 12), flat(11, 4, 4, 4), flat(12, 1, 1, 1), flat(11, 9, 9, 9, 200)] },
  { blockFlatObjectRecords: [flat('11', 40, -80, 120), flat(18, 400, 8, 12)] },
  { made: true },
  null,
];
const sites = [
  { questSpawnMarkers: [{ flatPosition: pos(1, 2, 3) }, { flatPosition: pos(0.1, 0.1, 0.1) }], questItemMarkers: [{ flatPosition: pos(10, -0.2, 0.3), curatedFrom: pos(7, 7, 7) }],
    selectedMarker: { flatPosition: pos(0.1, 0.1, 0.1), id: 2 } },
  { questSpawnMarkers: [{ flatPosition: pos(1, 2.0000001, 3) }, null], questItemMarkers: [{}], selectedMarker: { flatPosition: pos(10, -0.2, 0.3) } },
  { questSpawnMarkers: [{ flatPosition: pos(1, 2, 3) }], questItemMarkers: [{ flatPosition: pos(1, 2, 3) }] },
  { questSpawnMarkers: [{ flatPosition: pos(1, 2, 3) }, { flatPosition: pos(1, 2, 3) }], questItemMarkers: [{ flatPosition: pos(10, 0.2, 0.3) }],
    selectedMarker: { flatPosition: pos(9, 9, 9) } },
  { questSpawnMarkers: [{ flatPosition: pos(1, 2, 3) }, { flatPosition: pos(1, 2, 3) }], questItemMarkers: [{ flatPosition: pos(10, 0.2, 0.3) }],
    selectedMarker: {} },
  {},
];
for (const [i, inter] of interiors.entries()) {
  for (const [j, site] of sites.entries()) {
    const s = snap(site);
    const moved = layCastMarkers(s, inter);
    add('layCastMarkers', [i, j, site, inter], [moved, s]);
  }
}
console.log(`a_quest_small: ${write('a_quest_small.json')} cases`);
