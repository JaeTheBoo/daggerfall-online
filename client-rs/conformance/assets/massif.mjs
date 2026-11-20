// A range's relief as the JS shapes it (src/world/peaks/massif.js massifAt, massifShape, massifAmp, with
// tamrielLandforms.js orient): a sweep of world samples, fall lines, grades and heights over the knee, hashed.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const { massifAt, massifShape, massifAmp } = await import('../../../src/world/peaks/massif.js');
const { orient } = await import('../../../src/world/tamriel/tamrielLandforms.js');
const f64 = (v) => fnv(Float64Array.from(v));

/** The sweep's points: (wx, wy) on a coarse grid past the Bay and in it, a fall line turning, a grade and a height. */
export function sweep(each) {
  for (let i = 0; i < 24; i++)
    for (let j = 0; j < 24; j++) {
      // a unit direction by its half-angle's tangent, no trig: libm's and V8's cos can part by an ulp
      const t = ((i * 24 + j) % 41) / 10 - 2;
      const c2 = (1 - t * t) / (1 + t * t),
        s2 = (2 * t) / (1 + t * t);
      each(-90000 + i * 7919.3, -40000 + j * 5021.7, c2, s2, ((i + j) % 9) * 0.015, ((i * 7 + j) % 13) * 140);
    }
}

export default async function () {
  const at = [],
    shape = [],
    amp = [],
    frames = [];
  sweep((wx, wy, c2, s2, grade, e) => {
    at.push(massifAt(wx, wy, c2, s2, grade, e));
    shape.push(massifShape(wx, wy, c2, s2, grade));
    amp.push(massifAmp(e));
    frames.push(...orient(c2, s2, new Float64Array(4)));
  });
  return { count: at.length, at: f64(at), shape: f64(shape), amp: f64(amp), orient: f64(frames) };
}
