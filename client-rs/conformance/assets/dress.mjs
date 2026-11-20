// The ground's dress past the Bay as the JS lays it (src/world/tamriel/groundDress.js dressLayers): a made-up ground set
// of 56 records (`stubSet`, the Rust test's same: solids, transitions, the paving, a wide record, an empty one) dressed
// in a few zones' own ground (tamrielLands.js LANDS) and two made-up dresses. Each record's dressed texels as a hash,
// with the prototypes, the compiled ramps and the exposure.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const gd = await import('../../../src/world/tamriel/groundDress.js');
const { LANDS } = await import('../../../src/world/tamriel/tamrielLands.js');
const f64 = (v) => fnv(Float64Array.from(v));

const BASE = [
  [40, 60, 110],
  [120, 90, 60],
  [70, 110, 50],
  [128, 128, 120],
  [150, 140, 130],
];
/** A record's texel noise, -128..127. */
const noise = (r, x, y) =>
  ((Math.imul(x + 1, 0x9e3779b1) ^ Math.imul(y + 7, 0x85ebca77) ^ Math.imul(r + 3, 0xc2b2ae3d)) >>> 24) - 128;
/** The made-up set: record r's class at each texel, its colour that class's base pushed by the noise. */
export function stubSet(scale = 1) {
  const out = [];
  for (let r = 0; r < 56; r++) {
    const w = r === 10 ? 0 : r === 9 ? 128 : 64;
    const colors = new Uint8Array(w * w * 4);
    for (let y = 0; y < w; y++)
      for (let x = 0; x < w; x++) {
        const n = noise(r, x, y);
        const c =
          r < 4 ? r : r === 46 ? 4 : r === 47 ? (x < y ? 1 : 4) : r === 55 ? (x + y < w ? 2 : 4) : x * 2 + y + (n >> 4) < w * 1.5 ? r % 4 : (r * 3 + 1) % 4;
        const o = (y * w + x) * 4;
        for (let i = 0; i < 3; i++) colors[o + i] = Math.max(0, Math.min(255, Math.floor((BASE[c][i] + ((n >> (i * 2)) % 20)) * scale)));
        colors[o + 3] = n & 1 ? 255 : 200;
      }
    out.push({ width: w, height: w, colors });
  }
  return out;
}

const DRESSES = {
  skyrimFrozenCoast: LANDS.skyrimFrozenCoast.ground,
  ...Object.fromEntries(
    Object.entries(LANDS)
      .filter(([k, v]) => v.ground && k !== 'skyrimFrozenCoast')
      .slice(0, 3)
      .map(([k, v]) => [k, v.ground]),
  ),
  grassOnly: { grass: { ramp: ['#203010', '#90c060'], keep: 0.4, contrast: 1.3, fleck: { colors: ['#ff0000'], share: 0.3 } } },
  none: {},
};

export default async function () {
  const set = stubSet();
  const classic = stubSet(0.9);
  const protos = gd.setPrototypes(set);
  const exposure = gd.setExposure(set, classic);
  const dresses = Object.entries(DRESSES).map(([name, dress]) => {
    const mats = gd.compileDress(dress);
    const out = gd.dressLayers(set, dress, exposure);
    return {
      name,
      dress,
      compiled: mats.map((m) => (m ? { stops: f64(m.stops.flat()), lum: f64(m.lum), mid: f64([m.mid]), fleck: m.fleck?.salt ?? null } : null)),
      records: out.map((l, r) => (l === set[r] ? 'same' : fnv(l.colors))),
    };
  });
  const draws = [];
  for (let i = 0; i < 64; i++) draws.push(gd.fleckDraw(i * 7 - 100, i * 13 - 300, i % 56, i * 131 + 7));
  return {
    protos: protos.map((p) => (p ? f64([...p.rgb, p.lum, p.sd]) : null)),
    exposure: f64([exposure]),
    dresses,
    fleckDraws: f64(draws),
  };
}
