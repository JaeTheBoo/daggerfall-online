// src/world/ships/shipLiveryArt.js and the carrack's pictures (src/world/ships/carrackArt.js) against
// dfo_scene::ships::{ship_livery_art, carrack_art}: her pictures and glow by record, and each port ship's livery
// pictures for a set of liveries (sails, sailcloths with arms, canvas only). Procedural: no ARENA2 bytes.
import '../assets/_worldpins.mjs';
import { fnv, write } from './_util.mjs';

const K = await import('../../../src/world/ships/carrackArt.js');
const L = await import('../../../src/world/ships/shipLiveryArt.js');
const pic = (p) => (p ? [p.width, p.height, fnv(p.data)] : null);
const out = {};
out.carrack = K.carrackArt().map(([r, p]) => [r, ...pic(p)]);
out.carrackGlow = [0, 6, 21, 106, 121].map((r) => [r, pic(K.carrackGlow(r))]);
const emblem = { width: 8, height: 8, data: new Uint8Array(256).map((_, i) => (i % 4 === 3 ? (i % 7 ? 255 : 0) : (i * 37) % 256)) };
out.emblem = Array.from(emblem.data);
const liveries = [
  { strake: 5, accent: 9, sail: 0 },
  { strake: 0, accent: 10, sail: 11 },
  { strake: 2, accent: 0, sail: 3, cloth: { pattern: 'stripes', second: 4, arms: true } },
  { strake: 13, accent: 14, sail: 0, cloth: { pattern: 'saltire', second: 0, arms: false } },
  { strake: 0, accent: 0, sail: 0 },
];
out.liveries = liveries;
out.cases = [];
for (const archive of [38131, 38141, 38171, 1]) {
  for (const [i, l] of liveries.entries())
    for (const canvasOnly of [false, true]) {
      const got = L.liveryArtOf(archive, l, emblem, { canvasOnly });
      out.cases.push([archive, i, canvasOnly, got.map((x) => [x.record, pic(x.picture), pic(x.glow), x.night])]);
    }
}
write('ships', out);
