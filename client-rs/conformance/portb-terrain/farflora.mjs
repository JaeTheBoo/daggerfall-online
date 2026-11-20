// src/render/farFlora.js with made pictures: the opaque mean, a climate's Trees' and ground's art, a zone's Trees, and
// the book's answers before and after its reads land.
import { write } from './common.mjs';
import { landsTreePicks } from '../../../src/world/terrain/floraCover.js';
import { opaqueMean, treeArt, groundArt, landTreeArt, createFloraArt, floraDisabled } from '../../../src/render/farFlora.js';

const pic = (a, r) => {
  const n = 3 + ((a + r) % 5), data = new Uint8Array(n * 4);
  for (let i = 0; i < n; i++) data.set([(a * 7 + r * 13 + i * 29) & 255, (r * 31 + i * 5) & 255, (a + i * 17) & 255, (i + r) % 3 ? 255 : 0], i * 4);
  return { data };
};
const read = {
  rgba: async (a, r) => (r === 13 ? null : pic(a, r)),
  size: async (a, r) => (r === 15 ? null : { w: 1 + (r % 4) * 0.5, h: 2 + (r % 7) * 0.75 }),
};
const means = [[pic(504, 12).data, false], [pic(504, 12).data, true], [new Uint8Array(3), false]].map(([d, all]) => opaqueMean(d, all));
const trees = {};
for (const a of [500, 502, 504, 506, 510, 999]) trees[a] = await treeArt(a, read);
const grounds = {};
for (const a of [2, 302, 402]) grounds[a] = await groundArt(a, read);
const recipe = { woods: 0.4, trees: [[504, 12, 2], [504, 14, 1], [510, 5, 3]], cover: [[504, 16, 1], [504, 99, 1]] };
const land = await landTreeArt(recipe, read);
const picks = landsTreePicks(recipe);
const book = createFloraArt({ read: () => read, forests: () => false });
const before = [231, 224, 226].map((c) => book.floraOf(c));
await new Promise((go) => setTimeout(go, 10));
const after = [231, 224, 226].map((c) => book.floraOf(c));
write('farflora', {
  means, trees, grounds, land, picks, version: book.version,
  before: before.map((f) => [f.spec, f.art, f.ground]), after: after.map((f) => [f.spec, f.art, f.ground]),
  flags: ['?farflora=off', '?a&farflora=off', '?farflora=offx', 'farflora=off'].map((s) => floraDisabled(s)),
});
