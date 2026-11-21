// The rules of src/ui files A to H (crates/dfo-scenerules src/ui/top): the boats' marks, the raid and fissure map
// marks, the hit numbers and the bank's acts.
import { boatMarkAt, boatCompassPoints } from '../../../src/ui/boatMarks.js';
import { raidMapMarks, readTip, readRaidMarksIn, raidMarksKey, raidPartyWord } from '../../../src/ui/eventMapMarks.js';
import { readFissureMarksIn } from '../../../src/ui/fissureMapMark.js';
import { numberFor, healNumberFor } from '../../../src/ui/hitNumbers.js';
import { BANK_ACT_OF_TYPE } from '../../../src/ui/bankActAsk.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const PIX = 819.2;
const world = { pixelTranslation: (x, y, out = [0, 0, 0]) => ((out[0] = x * PIX), (out[1] = 0), (out[2] = -y * PIX), out) };
const boats = [
  { GameObject: { position: [100, 5, 200], activeSelf: true } },
  { GameObject: { position: [100, 5, 200], activeSelf: true }, inside: true, MapPixel: { X: 10, Y: 20 } },
  { GameObject: { position: [10 * PIX + 50, 0, -20 * PIX + 30], activeSelf: false }, MapPixel: { X: 10, Y: 20 } },
  { GameObject: { position: [10 * PIX - 500, 0, 0], activeSelf: false }, MapPixel: { X: 10, Y: 20 } },
  { GameObject: { position: [NaN, 0, 1], activeSelf: false }, MapPixel: { X: 3000, Y: 2500 } }, // past the Bay
  { MapPixel: { X: 1.5, Y: 2 } },
  { GameObject: { activeSelf: true } },
  {},
  { GameObject: { position: [1, 2, 3], activeSelf: false }, inside: true, MapPixel: { X: 2999, Y: 0 } },
];
for (const b of boats) c.add('boatMarkAt', [b], boatMarkAt(b, world, PIX, [0, 0]));
for (const feet of [null, [100, 0, 200], [0, 0, 0], [8192, 0, -16384], [NaN, 0, NaN]])
  for (const cur of [null, 0, 2]) {
    const got = boatCompassPoints(boats, cur == null ? null : boats[cur], feet, world, PIX);
    c.add('boatCompassPoints', [cur, feet], got && got.map((p) => [p[0], p[1]]));
  }

const raids = [
  { px: 207, py: 213, locationName: 'Daggerfall', regionIndex: 17, locationIndex: 3, startDay: 9, startMinute: 100, endMinute: 900, type: 1, killed: 4, attackAmount: 10 },
  { key: 's.ev1', px: 3100, py: 2400, locationName: '', regionIndex: 60, startMinute: 0, endMinute: 3000, type: 0, killed: 0, attackAmount: 5, kind: 'defend' },
  { px: 5, py: 6, locationName: 'Wayrest', regionIndex: 2, locationIndex: 1, startDay: 1, startMinute: 0, endMinute: 2000, type: 2, killed: 12, attackAmount: 8, cleansed: true },
  { px: 5.5, py: 6, startMinute: 0, endMinute: 2000 },
  { px: 7, py: 8, locationName: 'Sentinel', regionIndex: 5, locationIndex: 2, startDay: 4, startMinute: 0, endMinute: 1501, type: 1, killed: '3', attackAmount: 9 },
  { key: 42, px: 9, py: 9, locationName: 'Numbered', regionIndex: 1, startMinute: 0, endMinute: 3000, type: 1, killed: 2, attackAmount: 6 },
  null,
];
const regionName = (i) => (i === 17 ? 'Daggerfall' : i === 60 ? 'Skyrim' : '');
const localTime = (m) => (m === 900 ? '3:00 PM' : null);
const relay = (k) => (k === 's.ev1' ? { n: 3, tg: 4 } : String(k).startsWith('5:') ? { n: 1.5, tg: 0 } : k === 42 ? { n: 5, tg: 7 } : null);
for (const now of [-5, 0, 100, 500, 899, 900, 1500, 2999])
  for (const opts of [0, 1]) {
    const o = opts ? { regionName, localTime, relay } : {};
    c.add('raidMapMarks', [raids, now, opts], raidMapMarks(raids, now, o));
  }
c.add('raidPartyWord', [[0, 1, 2, 7]], [0, 1, 2, 7].map(raidPartyWord));

const long = 'x'.repeat(90) + '\u{1F600}';
const tips = [null, 5, {}, { title: '' }, { title: 'T' }, { title: long, lines: ['a', '', null, 7, long, 'b', 'c', 'd'] }, { title: 9, lines: 'no' }];
for (const tip of tips) {
  c.add('readTip', [tip, 80, 5], readTip(tip));
  c.add('readTip', [tip, 160, 7], readTip(tip, { textMax: 160, linesMax: 7 }));
}
const marks = [
  { px: 1, py: 2, label: 'a', tip: { title: 'T', lines: ['x'] } },
  { key: 'k', px: 999, py: 499, label: long, heart: true },
  { key: 'h', px: 3000, py: 2600, heart: true },
  { px: 3001, py: 2601, heart: true },
  { px: -1, py: 0 },
  { px: 1.5, py: 2 },
  null,
  'm',
  { key: 7, px: 4, py: 4, heart: 'yes' },
];
for (const box of [{ x0: 0, y0: 0, w: 1000, h: 500 }, { x0: 0, y0: 0, w: 5000, h: 5000 }, { x0: 2990, y0: 2590, w: 20, h: 20 }]) {
  const got = readRaidMarksIn(() => marks, box);
  c.add('readRaidMarksIn', [marks, box], got);
  c.add('raidMarksKey', [got], raidMarksKey(got));
  c.add('readFissureMarksIn', [marks, box], readFissureMarksIn(() => marks, box));
}
c.add('readRaidMarksIn', ['nope', { x0: 0, y0: 0, w: 9, h: 9 }], readRaidMarksIn(() => 'nope', { x0: 0, y0: 0, w: 9, h: 9 }));

const results = [
  null, {}, { ineffective: true, hit: true }, { hit: false }, { hit: true, target: { warded: true } },
  { hit: true, target: { warded: 1, wardText: 'Shielded' } }, { hit: true, target: { landsByWord: true } },
  { hit: true, damage: 0.4 }, { hit: true, damage: 12.5, backstab: true }, { hit: true, damage: 7.49, critical: 1 },
  { hit: true, damage: -3 }, { hit: true, damage: 44 }, { hit: true, damage: '9' },
];
for (const r of results) c.add('numberFor', [r], numberFor(r));
for (const [a, b] of [[null, 5], [10, 15], [10, 10.4], [10, 10.6], [NaN, 3], [5, Infinity], [20, 10], [0, 1e21]])
  c.add('healNumberFor', [a, b], healNumberFor(a, b));
c.add('bankActOfType', [], BANK_ACT_OF_TYPE);
console.log(`scenerules ui_top_ah: ${c.write('ui_top_ah.json')} cases`);
