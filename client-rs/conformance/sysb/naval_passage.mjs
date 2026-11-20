// A passage's cases (crates/dfo-sysb/src/naval/passage.rs), past the Bay too.
import * as P from '../../../src/systems/naval/passage.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const pts = [[0, 0], [207, 213], [210, 213], [300, 100], [1500, -300], [1501.7, -299.2], [-40, 2000], [999, 499], [5000, 4000], [207, 216]];
for (const a of pts) for (const b of pts) {
  const f = { x: a[0], y: a[1] }, t = { x: b[0], y: b[1] };
  c.add('passagePixels', [a, b], P.passagePixels(f, t));
  c.add('passageFare', [a, b], P.passageFare(f, t));
  c.add('passageWind', [a, b], P.passageWind(f, t));
  for (const kinds of [null, ['sea'], ['land', 'open'], []]) c.add('voyageSails', [a, b, kinds], P.voyageSails(f, t, kinds && { kinds }));
}
const ports = [
  { key: 'a', name: 'Daggerfall', px: 207, py: 213 }, { key: 'b', name: 'Wayrest', px: 800, py: 180 }, { key: 'c', name: 'Sentinel', px: 300, py: 420 },
  { key: 'd', name: 'windhelm', px: 1500, py: -300 }, { key: 'e', name: 'Windhelm', px: 1500, py: -300 }, { key: 'f', name: '', px: 10, py: 10 },
  { key: 'g', name: 'Anvil', px: 1200, py: 900 }, { key: 'h', name: 'Bravil', px: 1300, py: 1000 }, { key: 'i', name: 'Near', px: 209, py: 215 },
];
for (const here of pts) for (const hereKey of [null, 'b']) for (const knownSet of [null, ['a', 'b', 'd', 'g']]) {
  const known = knownSet ? (p) => knownSet.includes(p.key) : undefined;
  const r = P.passageDestinations(ports, { x: here[0], y: here[1] }, { hereKey, known });
  c.add('passageDestinations', [here, hereKey, knownSet], r.map((d) => [ports.indexOf(d.port), d.fare, d.bearing, d.pixels]));
}
for (const x of [null, 5, {}, { to: null }, { to: { name: 'A', px: 1.7, py: -2.2 }, ship: 'Gull', captain: 7, fare: '30.9' }, { to: { name: '', px: 1, py: 1 } },
  { to: { name: 'B', px: NaN, py: 1 } }, { to: { name: 'C', px: 2e10, py: 3 }, fare: -5 }, { to: { name: 'D', px: '1', py: 3 } }, { to: { name: 'E', px: 1, py: 3 }, fare: NaN, ship: '' }])
  c.add('charterRecord', [x], P.charterRecord(x));
const T = P.PASSAGE_TEXT;
for (const n of [null, 'The Gull', '']) {
  c.add('hint', [n], T.hint(n ?? undefined));
  c.add('ask', [n], T.ask(n ?? undefined, 'Wayrest', 120, 1234567));
  c.add('askWrit', [n], T.askWrit(n ?? undefined, 'Wayrest'));
  c.add('bookedWrit', [n], T.bookedWrit(n ?? undefined, 'Wayrest'));
  for (const cap of [null, 'Hork']) c.add('booked', [n, cap], T.booked(n ?? undefined, cap, 75, 'Wayrest'));
  c.add('comesIn', [n], T.comesIn(n ?? undefined, 'Anvil'));
  c.add('madeFast', [n], T.madeFast(n ?? undefined, 'Anvil'));
  c.add('ended', [n], T.ended(n ?? undefined));
}
for (const writ of [false, true]) for (const b of ['', 'north', 'south-west', 'up']) c.add('row', [writ, b], T.row({ writ, bearing: b, port: { name: 'Anvil' }, fare: 1250 }));
for (const k of ['none', 'noSail', 'booking', 'ether', 'gone', 'failed', 'noWay', 'goods', 'quayFoul']) c.add('plain', [k], T[k]);
c.add('poor', [], T.poor(1500));
c.add('helm', [], T.helm('Anvil'));
c.add('stuck', [], T.stuck('Anvil'));
c.add('holds', [], T.holds('Anvil'));
console.log(`sysb naval_passage: ${c.write('naval_passage.json')} cases`);
