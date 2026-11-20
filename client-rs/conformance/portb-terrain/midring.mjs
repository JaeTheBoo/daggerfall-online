// src/render/midRing.js over a made ring past the Bay: its vertices (hashed), its steps, its order and runs.
import { write, fnv } from './common.mjs';
import { midRingVertexSteps, midRingOrder, midRingRuns, plantCanopy, layGround } from '../../../src/render/midRing.js';
import { floraSpec } from '../../../src/world/terrain/floraCover.js';

const baseX = 1500, baseY = -300, radius = 12, sub = 2, seaY = -100;
const side = (2 * radius + 1) * sub + 1, V = side * side;
const heights = new Float32Array(V);
for (let v = 0; v < V; v++) heights[v] = v % 17 === 0 ? seaY : ((v * 7919) % 1013) * 0.75 - 100;
const flora = new Uint32Array(V), wet = new Uint8Array(V);
for (let v = 0; v < V; v++) {
  flora[v] = ((v * 31) & 255) | (((v * 7) & 63) << 8) | ((((v * 13) & 127) + 64) << 16) | (((v * 3) & 31) << 24);
  wet[v] = v % 23 === 0 ? 1 : 0;
}
const tintAt = (px, py) => [(px * 37 + py * 11) & 255, (px * 5 + 200) & 255, (py * 13) & 255];
const ringAt = (px, py) => (px * 3 - py * 2) * 1.25;
const snowAt = (px, py) => 100 + ((px + py) & 7) * 20;
const art = { rgb: [40.3, 90.6, 30.2], h: 9.5, w: 4.2 };
const ground = { dirt: [120, 90, 60], grass: [50, 110, 40], stone: [128, 128, 128] };
const floraAt = (px, py) =>
  (px + py) % 5 === 0 ? null : { spec: floraSpec(504, false, (px & 1) === 1), art, ground, byte: 100 + (py & 63) };

function run(o) {
  const it = midRingVertexSteps(o);
  let steps = 0, r;
  for (;;) {
    steps++;
    r = it.next();
    if (r.done) break;
  }
  const v = r.value;
  return {
    steps, side: v.side, positions: fnv(v.positions), normals: fnv(v.normals), colors: fnv(v.colors), sea: fnv(v.sea),
    coarse: fnv(v.coarse), flora: v.flora ? fnv(v.flora) : null, sample: [v.positions[3 * 777 + 1], v.colors[3 * 777], v.coarse[777]],
  };
}
const full = run({ heights, baseX, baseY, radius, sub, tintAt, seaY, ringAt, wet, snowAt, flora, floraAt });
const bare = run({ heights, baseX, baseY, radius, sub, tintAt, seaY });
const { indices, order } = midRingOrder({ baseX, baseY, curX: baseX + 3, curY: baseY + 2, radius, sub });
const runs = midRingRuns(order, indices.length, (key) => { const [x, y] = key.split(',').map(Number); return (x + y) % 3 === 0; });
const canopy = new Uint8Array(8);
const lift = plantCanopy(canopy, 1, 0.37, art);
const colors = new Uint8Array(3);
layGround(colors, 0, ground, 0.2, 0.5, 0.3);
write('midring', {
  full, bare,
  order: { n: indices.length, wide: !(indices instanceof Uint16Array), hash: fnv(new Uint32Array(indices)), first: order.slice(0, 5).map((p) => [p.px, p.py, p.at, p.d]) },
  runs, canopy: [...canopy], lift, ground: [...colors],
});
