// The room the roads leave a point, as the JS measures it (src/world/road/roadBand.js), and the curves past the Bay it
// reads (src/world/road/roadCurves.js): every byte's curves, distances and apexes, and the room and the near-road test
// at points about pixels on the Bay and past it, over the roadclearance part's network and layer. Floats are hashed.
import { fnv } from './_util.mjs';
import { installLayer, modRoads, lcg } from './roadclearance.mjs';

const rb = await import('../../../src/world/road/roadBand.js');
const cv = await import('../../../src/world/road/roadCurves.js');
const f64 = (v) => fnv(Float64Array.from(v));

export default async function () {
  installLayer();
  const net = modRoads();
  const curves = [];
  const apex = [];
  const bitsOf = [128, 64, 32, 16, 8, 4, 2, 1];
  for (let b = 0; b < 256; b++) {
    const c = cv.curvesOf(b);
    curves.push(c.hub ? 1 : 0, c.curves.length);
    for (const q of c.curves) curves.push(...q, ...cv.curvePolyline(q));
    for (const i of bitsOf) for (const o of bitsOf) apex.push(...cv.curveApex(b, i, o));
  }
  let s = 77;
  const dist = [];
  for (let i = 0; i < 30000; i++) {
    s = lcg(s);
    const b = s >>> 24;
    s = lcg(s);
    const x = ((s >>> 8) / 16777216) * 160 - 16;
    s = lcg(s);
    const y = ((s >>> 8) / 16777216) * 160 - 16;
    dist.push(cv.curveDistance(b, x, y));
  }
  const pixels = [[497, -20], [497, -10], [498, -1], [-25, 111], [-10, 105], [1030, 263], [1010, 255], [-40, 300], [500, 3], [996, 250], [2, 100], [300, 200], [999, 499], [0, 0]];
  for (let i = 0; i < 200; i++) {
    s = lcg(s);
    pixels.push([(s >>> 8) % 1000, (s >>> 18) % 500]);
  }
  const room = [];
  const near = [];
  for (const [px, py] of pixels)
    for (let k = 0; k < 12; k++) {
      s = lcg(s);
      const x = ((s >>> 8) / 16777216) * 2457.6 - 819.2;
      s = lcg(s);
      const z = ((s >>> 8) / 16777216) * 2457.6 - 819.2;
      s = lcg(s);
      const reach = k === 0 ? 0 : k === 1 ? -3 : ((s >>> 8) / 16777216) * (k < 6 ? 60 : 900);
      room.push(rb.roadRoom(net, px, py, x, z, reach));
      near.push(rb.nearRoad(net, px, py, x * 40, z * 40, reach * 40) ? 1 : 0);
    }
  return {
    consts: [rb.PATH_HALF_M].map(String),
    curves: f64(curves),
    apex: f64(apex),
    dist: f64(dist),
    pixels,
    room: f64(room),
    roomOpen: room.filter((r, i) => r > 0 && r < 900).length,
    near: fnv(Uint8Array.from(near)),
    nullRoom: [rb.roadRoom(null, 0, 0, 0, 0, 5), rb.roadRoom(null, 0, 0, 0, 0, -5)].map(String),
  };
}
