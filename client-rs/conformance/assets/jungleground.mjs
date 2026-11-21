// The jungle's ground as the JS reads it (src/world/jungle): banthaArea.js's area, jungleRegion.js's field, nine,
// depth, shares and floor draw (on the Bay and past it, with a made-up `beyond`), jungleTrails.js's distances, blocks,
// room, clearance and painted tiles, and jungleHaze.js's laws. Each sweep as an FNV hash of its Float64Array.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const area = await import('../../../src/world/jungle/banthaArea.js');
const reg = await import('../../../src/world/jungle/jungleRegion.js');
const tr = await import('../../../src/world/jungle/jungleTrails.js');
const hz = await import('../../../src/world/jungle/jungleHaze.js');
const f64 = (v) => fnv(Float64Array.from(v));

/** The made-up continent past the Bay: a disc of jungle round (-40, 120), radius 9 pixels (the Rust test's same). */
export const stubBeyond = (x, y) => (x + 40) * (x + 40) + (y - 120) * (y - 120) < 81;
/** The pixels the sweeps read: in Bantha, at its edge, far from it, and past the Bay's west edge. */
export const PIXELS = [
  [860, 300],
  [902, 272],
  [700, 279],
  [400, 100],
  [-40, 120],
  [-32, 118],
  [990, 356],
];

export default async function () {
  const has = [];
  for (let y = 265; y < 365; y += 1) for (let x = 580; x < 1000; x += 3) has.push(area.banthaAreaHas(x, y) ? 1 : 0);
  const field = reg.jungleField({ width: 1000, height: 500, beyond: stubBeyond });
  const bay = reg.jungleField({ width: 1000, height: 500 });
  const at = [];
  for (const [px, py] of PIXELS) for (let d = -3; d <= 3; d++) at.push(field.at(px + d, py - d), bay.at(px + d, py + d));
  const nines = [],
    depths = [],
    signed = [];
  for (const [px, py] of PIXELS) {
    const nine = reg.jungleNine(field, px, py);
    nines.push(nine ? [...nine] : null);
    if (!nine) continue;
    for (let i = 0; i <= 8; i++)
      for (let j = 0; j <= 8; j++) {
        const x = i * 102.4 + 0.3,
          z = j * 102.4 - 0.2;
        signed.push(reg.jungleSignedAt(nine, x, z));
        depths.push(reg.jungleDepthAt(px, py, nine, x, z));
      }
  }
  const shares = [],
    draws = [];
  for (let d = -2500; d <= 4500; d += 37.5) shares.push(reg.jungleShare(d), reg.jungleAirShare(d), hz.hazeShare(d));
  for (let k = 0; k < 200; k++) draws.push(reg.jungleFloorDraw(k * 13.37 - 900, 400 - k * 7.91));
  // trails
  const dist = [];
  for (let k = 0; k < 400; k++) dist.push(tr.trailDistance(k * 17.3 - 3000, k * -9.7 + 1200));
  const blocks = [],
    room = [],
    clear = [];
  for (const [px, py] of PIXELS) {
    blocks.push(f64(tr.trailBlocks(px, py)));
    for (let k = 0; k < 40; k++) {
      const x = (k * 97.3) % 819.2,
        z = (k * 53.1) % 819.2;
      room.push(tr.trailRoom(px, py, x, z));
      clear.push(tr.trailClear(px, py, x, z, (k % 5) * 1.5) ? 1 : 0);
    }
  }
  const reach = PIXELS.map(([px, py]) => {
    const n = reg.jungleNine(field, px, py);
    return n ? tr.trailsReach(n) : null;
  });
  const shape = new Uint8Array(128 * 128);
  for (let y = 50; y < 70; y++) for (let x = 40; x < 75; x++) shape[y * 128 + x] = 1;
  const rects = [
    { xMin: 40, xMax: 70, yMin: 50, yMax: 80 },
    { xMin: 40, xMax: 75, yMin: 50, yMax: 70, shape },
  ];
  const cleared = rects.map((r) => {
    const o = [];
    for (let y = 0; y <= 128; y += 2) for (let x = 0; x <= 128; x += 2) o.push(tr.cornerCleared(r, x, y) ? 1 : 0);
    return f64(o);
  });
  const paints = [];
  for (const [px, py] of PIXELS)
    for (const [whole, rect] of [
      [false, null],
      [true, null],
      [true, rects[1]],
    ]) {
      const tileData = Uint8Array.from({ length: 129 * 129 }, (_, i) => (i % 11 === 0 ? 0 : 2 + (i % 3)));
      const tilemap = Uint8Array.from({ length: 128 * 128 }, (_, i) => (i % 7 === 0 ? 5 : 0));
      const nine = reg.jungleNine(field, px, py) ?? (whole ? new Array(9).fill(3) : null);
      const paths = tr.paintJungleTrails(tileData, tilemap, null, { px, py, nine, whole, rect });
      paints.push({ tiles: fnv(tileData), paths: paths ? fnv(paths) : null });
    }
  // haze
  const day = [],
    drift = [],
    mean = [];
  for (let h = -6; h <= 30; h += 0.35) day.push(hz.hazeDayFactor(h));
  for (let k = 0; k < 150; k++) {
    const wind = k % 3 === 0 ? null : k % 3 === 1 ? [3, -4] : [0, 0];
    drift.push(hz.hazeDrift(k * 91.7 - 5000, 3000 - k * 41.3, k * 13.1, wind));
  }
  for (let a = -2; a <= 4; a += 0.5) for (let b = -2; b <= 4; b += 0.25) mean.push(hz.hazeMean(a, b));
  const s = hz.createHazeState();
  const steps = [];
  const eyes = [
    [0, 30, 0],
    [3, 31, 4],
    [400, 20, 0],
    [402, 20, 1],
  ];
  for (let k = 0; k < eyes.length; k++) {
    hz.stepHaze(s, { dt: 0.016 * (k + 1), eye: eyes[k], share: 0.2 * k, density: 0.004 + 0.001 * k, floor: 20 + k });
    steps.push(s.share, s.density, s.floor, ...hz.hazeUniforms(s));
  }
  const u = hz.hazeUniforms(s);
  const off = hz.hazeUniforms(hz.createHazeState());
  const looks = [];
  for (const uu of [u, off])
    for (let k = 0; k < 60; k++) {
      const eye = [k * 3.1, 10 + (k % 9) * 7, -k * 2.3],
        p = [k * 31.1 - 500, (k % 13) * 11, k * 17.9 - 300];
      looks.push(
        hz.hazeTransmittance(uu, eye, p),
        hz.hazeDensityAt(uu, p[1]),
        hz.hazeColumn(uu, eye[1]),
        hz.hazeHides(uu, eye, [p[0], p[1], p[2], p[0] + 20, p[1] + 15, p[2] + 9], [1, 2, -3]) ? 1 : 0,
      );
    }
  const colours = [];
  for (const fog of [
    [0.5, 0.6, 0.7],
    [0.9, 0.2, 0.1],
    [0, 0, 0],
  ])
    for (const ff of [null, 0.5, 0.0001, 1]) {
      colours.push(...hz.hazeColorOf(fog), ...hz.fogColorWith(fog, ff === null ? null : { mode: 'exp', density: -Math.log(ff) / 300 }, u, 25));
      colours.push(...hz.hazeSkyUniform(fog, u, 25));
    }
  const weather = ['sunny', 'rain', 'thunder', 'ashfall', 'nope'].map(hz.hazeWeatherFactor);
  return {
    area: f64(has),
    at: f64(at),
    nines: nines.map((n) => (n ? f64(n) : null)),
    signed: f64(signed),
    depths: f64(depths),
    shares: f64(shares),
    draws: f64(draws),
    trailDistance: f64(dist),
    blocks,
    room: f64(room),
    clear: f64(clear),
    reach,
    cleared,
    paints,
    haze: {
      day: f64(day),
      drift: f64(drift),
      mean: f64(mean),
      steps: f64(steps),
      looks: f64(looks),
      colours: f64(colours),
      weather: f64(weather),
      fogFactors: f64([null, 0.5, 0.0001, 1].map((ff) => (ff === null ? 1 : Math.exp((-(-Math.log(ff) / 300)) * 300)))),
    },
  };
}
