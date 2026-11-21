// The Imperial City from afar (src/world/imperialImpostor.js): the landmarks', walls' and lake's quads, every slice's
// streets' masses and every slice's landmark mesh, as counts and FNV hashes of their buffers. Each quad is 24 numbers
// (its corners, normal, middle, slice, sea, ground and colour) in a Float32Array: the drawn precision, since V8's
// Math.sin and the Rust port's can part by an ulp in 64 bits.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const im = await import('../../../src/world/imperialImpostor.js');
const { IMPERIAL_SPAN } = await import('../../../src/world/imperialCity.js');

const quads = (qs) => {
  const a = new Float32Array(qs.length * 24);
  qs.forEach((q, i) => a.set([...q.v.flat(), ...q.n, ...q.mid, q.s, q.sea, q.ground, ...q.c], i * 24));
  return [qs.length, fnv(a)];
};

export default async function () {
  const slices = [];
  for (let s = 0; s < IMPERIAL_SPAN * IMPERIAL_SPAN; s++) {
    const m = im.imperialLandmarkMesh(s);
    slices.push({
      quads: quads(im.impostorQuads([], s)),
      mesh: m && [m.positions.length / 3, fnv(m.positions), fnv(m.normals), fnv(m.colors), m.indices.BYTES_PER_ELEMENT, fnv(m.indices)],
    });
  }
  return {
    whole: quads(im.impostorQuads([], null)),
    sliceAt: [[0, 0], [-1e5, 0], [5000, -3000], [-20479, 20479], [20480, 0]].map(([x, z]) => im.impostorSliceAt(x, z)),
    slices,
  };
}
