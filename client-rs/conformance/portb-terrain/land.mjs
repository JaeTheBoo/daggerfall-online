// src/world/land/landLayer.js: a made document's layer (its rows, drops, stamp and edits) and each row's problems.
import { write } from './common.mjs';
import { landLayerOf, landRowProblems } from '../../../src/world/land/landLayer.js';

const edits = [
  { x: 10, y: 10, w: 2, height: 9, climate: 226, note: 'a hill' },
  { x: 11, y: 10, climate: 231, note: 'b' },
  { x: 2000, y: -40, h: 3, height: 0, note: 'a bay past the Bay é' },
  { x: 1005, y: 0, height: 0, note: 'seam' },
  { x: 100, y: -5000, height: 0, note: 'ether' },
  { x: 2000, y: 0, height: 4, note: ' ' },
  { x: 2000.5, y: 0, note: 'n' },
  { x: -3000, y: 2500, w: 1.5, climate: 223, note: 'n' },
  { x: -3000, y: 2500, climate: 223, height: 0, note: 'sea', extra: [1, 2.5] },
  7,
];
const l = landLayerOf({ version: 1, edits });
write('land', {
  edits,
  problems: edits.map(landRowProblems),
  dropped: l.dropped, size: l.size, stamp: l.stamp,
  at: [[10, 10], [11, 10], [12, 10], [2000, -38], [-3000, 2500]].map(([x, y]) => [l.heightAt(x, y) ?? null, l.climateAt(x, y) ?? null]),
  bay: l.bayPixels().map(([x, y]) => [x, y]),
});
