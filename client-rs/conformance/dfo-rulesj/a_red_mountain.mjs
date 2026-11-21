// Red Mountain and the Ghostfence against the Rust (crates/dfo-rulesj red_mountain, ghostfence):
// src/world/tamriel/redMountain.js and src/world/tamriel/ghostfence.js, on the default fit and on a moved one (the frame
// follows the fit). Each case's first argument is the fit's index in FITS.
import * as rm from '../../../src/world/tamriel/redMountain.js';
import * as gf from '../../../src/world/tamriel/ghostfence.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(31);
const FITS = [null, { ox: 800, oy: 900, ppu: 18 }];
/** The land the lava's levels are read off, the same expression in the Rust test. */
const baseAt = (gx, gy) => 30 + 0.001 * gx - 0.002 * gy;
const arr = (a) => Array.from(a);

for (const t of [0, 0.13, 0.36, 0.62, 0.75, 0.5, 1, -0.25, 2.3, 1e-7, 0.999999])
  add('dirOf', [t], rm.dirOf(t));
for (const d of [0, -10, 1, 500, 4999, 5000, 9999.5, 10000, 20000, 35000, 60000, 94999, 95000, 1e6])
  add('coneProfile', [d], [rm.coneProfile(d), rm.coneGrade(d)]);
add('consts', [], {
  reach: rm.RED_MOUNTAIN_REACH, floorLift: rm.CRATER_FLOOR_LIFT, top: rm.RED_MOUNTAIN_TOP,
  pylons: gf.GHOSTFENCE_PYLONS, half: gf.GHOSTGATE_HALF, steps: gf.CURTAIN_STEPS,
});
for (const [ux, uy] of [[1, 0], [0, 1], [-0.6, 0.8], [0.28, -0.96], [0, 0]]) {
  add('crown', [ux, uy], rm.redMountainCrown(ux, uy));
  add('fenceRadius', [ux, uy], gf.ghostfenceRadius(ux, uy));
}
for (const [gx, gy] of [[0, 0], [1e5, -3e4], [496864.5, 92928.25], [-127.5, 64000]])
  add('sampleToPixel', [gx, gy], gf.sampleToPixel(gx, gy));

FITS.forEach((fit, fi) => {
  setTamrielFit(fit);
  const f = rm.redMountainFrame();
  add('frame', [fi], {
    cx: f.cx, cy: f.cy, bx: f.bx, by: f.by, reach: f.reach,
    foyada: f.foyada.map((l) => ({ name: l.name, pts: arr(l.pts), s: arr(l.s), box: [l.x0, l.x1, l.y0, l.y1], chunks: arr(l.chunks) })),
  });
  const g = rm.redMountainGround(baseAt, {});
  add('ground', [fi], { floor: g.floor, chan: g.chan.map(arr) });

  // the samples asked: about the centre, on and beside each foyada's line, across the flank and past the reach
  const pts = [[f.cx, f.cy], [f.cx + 1, f.cy], [f.cx - f.reach - 1, f.cy], [f.cx + f.reach - 0.5, f.cy + 3]];
  for (let i = 0; i < 160; i++) {
    const a = rng() * 2 * Math.PI, r = (i < 80 ? rng() * 0.3 : rng() * 1.05) * f.reach;
    pts.push([f.cx + Math.cos(a) * r, f.cy + Math.sin(a) * r]);
  }
  for (const l of f.foyada)
    for (let i = 0; i < l.s.length; i += 3) {
      const side = (rng() - 0.5) * 120;
      pts.push([l.pts[2 * i] + side, l.pts[2 * i + 1] - side * 0.5]);
    }
  for (const [gx, gy] of pts) {
    const base = 20 + rng() * 300, hills = rng() * 40 - 10;
    add('land', [fi, gx, gy, base, hills], rm.redMountainLand(gx, gy, base, hills, g));
    add('smooth', [fi, gx, gy], rm.redMountainSmooth(gx, gy));
    add('lavaBed', [fi, gx, gy], rm.redMountainLavaBed(gx, gy));
    add('fenceNear', [fi, gx, gy, 30], gf.ghostfenceNear(gx, gy, 30));
  }
  for (const b of [[f.cx - 10, f.cy - 10, f.cx + 10, f.cy + 10], [0, 0, 128, 128], [f.cx + f.reach, f.cy, f.cx + f.reach + 128, f.cy + 128], [f.cx + f.reach - 1, f.cy, f.cx + f.reach + 128, f.cy + 128]])
    add('reaches', [fi, ...b], rm.redMountainReaches(...b));
  const px0 = Math.floor(f.bx), py0 = Math.floor(f.by);
  for (let dy = -130; dy <= 130; dy += 10)
    for (let dx = -130; dx <= 130; dx += 10) {
      const px = px0 + dx, py = py0 + dy;
      add('px', [fi, px, py], [rm.redMountainTopNear(px, py), rm.redMountainLiftAt(px, py), rm.redMountainNodeLift(px + 0.25, py + 0.75),
        rm.redMountainLavaIn(px, py), gf.insideGhostfence(px, py), gf.onGhostfence(px, py), gf.ghostfenceShuts(px, py),
        gf.ghostfencePylonsIn(px, py), gf.ghostfenceBeside(px, py)]);
    }
  for (let dy = -8; dy <= 8; dy++) for (let dx = -8; dx <= 8; dx++) add('lavaIn', [fi, px0 + dx, py0 + dy], rm.redMountainLavaIn(px0 + dx, py0 + dy));

  const h = gf.ghostfenceFrame();
  add('fence', [fi], {
    cx: h.cx, cy: h.cy, n: h.n, pts: arr(h.pts), tan: arr(h.tan), gate: h.gate, band: [...h.band], open: [...h.open],
    byPixel: [...h.byPixel], runsBy: [...h.runsBy], gatePixel: h.gatePixel, box: [h.x0, h.x1, h.y0, h.y1],
  });
  add('roadBlocks', [fi], gf.ghostfenceRoadBlocks());
  // the band's own pixels and their neighbours
  for (const k of [...h.band].filter((_, i) => i % 3 === 0)) {
    const [x, y] = k.split(',').map(Number);
    add('px', [fi, x, y + 1], [rm.redMountainTopNear(x, y + 1), rm.redMountainLiftAt(x, y + 1), rm.redMountainNodeLift(x + 0.25, y + 1.75),
      rm.redMountainLavaIn(x, y + 1), gf.insideGhostfence(x, y + 1), gf.onGhostfence(x, y + 1), gf.ghostfenceShuts(x, y + 1),
      gf.ghostfencePylonsIn(x, y + 1), gf.ghostfenceBeside(x, y + 1)]);
  }
  for (const i of [0, 1, h.gate - 1, h.gate, h.gate + 1, 917, h.n - 1]) {
    add('panel', [fi, i], gf.ghostfencePanel(h, i));
    add('runCuts', [fi, i], arr(gf.ghostfenceRunCuts(h, i)));
    for (const k of [0, 3, 8]) add('curtainPoint', [fi, i, k], gf.ghostfenceCurtainPoint(h, i, k));
  }
  // beside the fence: near its pylons and at Ghostgate
  for (let i = 0; i < h.n; i += 37) {
    for (const m of [5, 30]) {
      const gx = h.pts[2 * i] + (rng() - 0.5) * 20, gy = h.pts[2 * i + 1] + (rng() - 0.5) * 20;
      add('fenceNear', [fi, gx, gy, m], gf.ghostfenceNear(gx, gy, m));
    }
  }
  const gx = h.pts[2 * h.gate], gy = h.pts[2 * h.gate + 1];
  for (const [ox, oy] of [[0, 0], [1, 0.3], [-2, 0.1], [0, 1.2]]) add('fenceNear', [fi, gx + ox, gy + oy, 6], gf.ghostfenceNear(gx + ox, gy + oy, 6));
});

console.log(`dfo-rulesj a_red_mountain: ${write('a_red_mountain.json')} cases`);
