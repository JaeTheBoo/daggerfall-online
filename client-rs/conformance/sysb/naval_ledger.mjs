// The captain's ledger's rules (crates/dfo-sysb/src/naval/captain_ledger.rs).
import * as L from '../../../src/systems/naval/captainLedger.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
for (const s of [-200, -1, 0, 14, 15, 49.9, 50, 120, 249, 250, 999, NaN, '60']) {
  c.add('crownRankOf', [Number(s)], L.crownRankOf(s));
  c.add('nextRankOf', [Number(s)], L.nextRankOf(s));
}
for (const r of [-1, 0, 1, 2, 3, 4, 5, 2.7, NaN]) for (const n of [0, 24, 25, NaN]) c.add('perksOf', [r, n], L.perksOf(r, n));
for (const act of ['sink', 'board', 'repel', 'fire', 'x']) for (const f of ['pirate', 'merchant', 'navy', 'beast', null]) for (const cargo of [undefined, 0, 1, 3, 9, 2.5]) for (const marque of [false, true])
  c.add('standingFor', [act, f, cargo ?? null, marque], L.standingFor(act, f ? { faction: f, cargo } : null, { marque }));
for (const v of [null, 5, { n: 1, deepest: 0, legends: 0 }, { n: 0, deepest: 0, legends: 0 }, { n: 3, deepest: 1365, legends: 2 }, { n: 3, deepest: 1366, legends: 2 }, { n: 1.5, deepest: 1, legends: 1 }, { n: 2, deepest: 3, legends: -1 }])
  c.add('restoreSeason', [v], L.restoreSeason(v));
for (const [x, y] of [[100, 200], [100.7, -3.2], [8192, 0], [-8191.5, 0], [100, -3000], [100, -2600], [NaN, 1], [2000, 900]]) c.add('wayOutOf', [x, y], L.wayOutOf({ px: x, py: y }));
for (const d of [null, { port: 'a', sailed: 5 }, { port: '', sailed: 5 }, { port: 'x'.repeat(65), sailed: 1 }, { port: 'p', sailed: 11 }, { port: 'p', sailed: -1 }, { port: 'p', sailed: '3' }])
  c.add('restoreDeparted', [d, 10], L.restoreDeparted(d, 10));
c.add('newLog', [], L.newLog());
c.add('newEther', [], L.newEther());
for (const m of [0, 4828, 12345.6, -5, NaN, 1e10, 2414]) c.add('leagueWords', [m], L.leagueWords(m));
const logs = [L.newLog(),
  { ...L.newLog(), sunk: { pirate: 1, merchant: 2, navy: 0, ether: 3, legend: 1 }, taken: { pirate: 2, navy: 1 }, repelled: 3, claimed: 1, plunder: 12345.6, best: { name: 'Gull', worth: 9999.5 },
    contracts: { bounty: 1, hunt: 2, delivery: 0, salvage: 1, survey: 5 }, earned: 1500, traded: 999999, sailed: 48280, maps: 1, islands: 4, deepest: 1, legends: ['Wake', 'Queen'] },
  { ...L.newLog(), maps: 3, deepest: 12, sailed: 1e6, legends: [] }];
for (const l of logs) c.add('logLines', [l], L.logLines(l));
console.log(`sysb naval_ledger: ${c.write('naval_ledger.json')} cases`);
