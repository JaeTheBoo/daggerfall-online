// The Bjoulsae (src/world/tamriel/tamrielWaters.js): past the Iliac Bay's east end the river comes down from where High
// Rock, Hammerfell and Skyrim meet, beside the border of the first two, into the Bay's own water. So the Bay's channel
// runs on as a river where it once stopped at the Bay's edge. Held on the lore land where ARENA2_PATH names the data.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { arena2Bytes, installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';
import { BORDER_LINES } from '../../src/world/tamriel/loreBorders.js';
import { BAY_W, bayToPicture } from '../../src/world/tamriel/tamrielFrame.js';
import { provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';
import { HEIGHTMAP_DIMENSION } from '../../src/world/terrain/terrainSampler.js';
import { isWaterPixel } from '../../src/ui/overworldModel.js';

/** A border line's points, in map squares. @param {string} a @param {string} b */
const borderBetween = (a, b) => BORDER_LINES.find((line) => line.between.includes(a) && line.between.includes(b)).points;

/** How far a point lies from a polyline, in the polyline's units. */
function distanceToLine(x, y, points) {
  let least = Infinity;
  for (let i = 1; i < points.length; i++) {
    const [ax, ay] = points[i - 1];
    const vx = points[i][0] - ax;
    const vy = points[i][1] - ay;
    const along = Math.max(0, Math.min(1, ((x - ax) * vx + (y - ay) * vy) / (vx * vx + vy * vy || 1)));
    least = Math.min(least, Math.hypot(ax + vx * along - x, ay + vy * along - y));
  }
  return least;
}

test("the Bjoulsae with ARENA2: it comes down from where High Rock, Hammerfell and Skyrim meet, beside the first two's border, into the Bay's own water at the Bay's east edge, and the Bay's water runs on into it unbroken (mutants: the river unlaid, its mouth short of the Bay)", { skip: NO_ARENA2 }, async () => {
  const { maps } = await installLoreWorld();
  const { WoodsFile } = await import('../../src/formats/woodsFile.js');
  const ground = await import('../../src/world/tamriel/tamrielGround.js');
  const waters = await import('../../src/world/tamriel/tamrielWaters.js');
  const bay = new WoodsFile();
  bay.load(arena2Bytes('WOODS.WLD'));
  ground.dropGroundCache();
  ground.groundMaps(maps);
  const woods = ground.groundWoods(bay);
  const wet = (x, y) => isWaterPixel(ground.tamrielClimateAt(x, y), woods.getHeightMapValue(x, y));

  const river = waters.tamrielWaters().rivers.find((r) => r.key === 'bjoulsae');
  assert.ok(river, 'the law lays the Bjoulsae');
  assert.equal(river.name, 'Bjoulsae River');

  // the mouth: at the Bay's east edge, on the Bay's own water
  const mouthX = river.pts[2 * river.n - 2];
  const mouthY = river.pts[2 * river.n - 1];
  assert.ok(mouthX >= BAY_W && mouthX < BAY_W + 3, `the mouth at the Bay's east edge (${mouthX.toFixed(2)})`);
  let mouthWet = false;
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) mouthWet ||= wet(Math.floor(mouthX) + dx, Math.floor(mouthY) + dy);
  assert.ok(mouthWet, "the mouth on the Bay's water");

  // the source: where the three provinces' lines meet
  const meeting = borderBetween('HighRock', 'Hammerfell').at(-1);
  assert.deepEqual(borderBetween('HighRock', 'Skyrim').at(-1), meeting, 'High Rock, Hammerfell and Skyrim meet there');
  const [sourceU, sourceV] = bayToPicture(river.pts[0], river.pts[1]);
  assert.ok(Math.hypot(sourceU - meeting[0], sourceV - meeting[1]) < 1, `the source by the meeting (${sourceU.toFixed(2)}, ${sourceV.toFixed(2)})`);

  // the course: beside the High Rock | Hammerfell border all the way, within a square and a half of it
  const border = borderBetween('HighRock', 'Hammerfell');
  for (let i = 0; i < river.n; i += 5) {
    const [u, v] = bayToPicture(river.pts[2 * i], river.pts[2 * i + 1]);
    assert.ok(distanceToLine(u, v, border) < 1.5, `point ${i} beside the border (${distanceToLine(u, v, border).toFixed(2)} squares off)`);
  }

  // the Bay's water runs on: every point of the river's last stretch past the edge is water, the Bay's or the river's
  let checked = 0;
  for (let i = river.n - 1; i >= 0 && river.pts[2 * i] < BAY_W + 12; i--) {
    const x = river.pts[2 * i];
    const y = river.pts[2 * i + 1];
    const water = wet(Math.floor(x), Math.floor(y)) || waters.waterAt(x, y)?.key === 'bjoulsae';
    assert.ok(water, `the river's line at ${x.toFixed(2)}, ${y.toFixed(2)} is water`);
    checked++;
  }
  assert.ok(checked > 20, `the stretch by the Bay (${checked} points)`);
});

test("the waters by the Bay with ARENA2: a river is painted and answered wherever the shaper carves it, from the seam on, so the Bjoulsae is wet through the seam's blend; the trace's sea is named only past the blend, where the seam no longer bends its coasts (mutants: the paint, the river's answer or the sea's held to the blend)", { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  const ground = await import('../../src/world/tamriel/tamrielGround.js');
  const waters = await import('../../src/world/tamriel/tamrielWaters.js');
  const river = waters.tamrielWaters().rivers.find((r) => r.key === 'bjoulsae');
  const blend = new Set();
  for (let i = river.n - 1; i >= 0; i--) {
    const x = Math.floor(river.pts[2 * i]);
    const y = Math.floor(river.pts[2 * i + 1]);
    const fromBay = ground.bayEdgeDistance(x, y);
    if (fromBay > ground.SEAM_PX && fromBay <= ground.SEAM_PX + ground.BLEND_PX) blend.add(`${x},${y}`);
  }
  assert.ok(blend.size > 10, `the river's pixels in the blend (${blend.size})`);
  for (const key of blend) {
    const [x, y] = key.split(',').map(Number);
    const tiles = new Uint8Array(HEIGHTMAP_DIMENSION * HEIGHTMAP_DIMENSION);
    assert.ok(waters.paintTamrielWaters(tiles, x, y) > 0, `${key}: the channel painted`);
  }
  const i = river.n - 8;
  assert.equal(waters.waterAt(river.pts[2 * i], river.pts[2 * i + 1])?.key, 'bjoulsae', 'the channel answered by the Bay');
  // west of the Bay the trace is open sea: inside the blend no name, past it the sea
  for (const x of [-8, -30]) assert.equal(provinceKeyAt(...bayToPicture(x + 0.5, 250.5)), null, `${x}, 250: the trace's sea`);
  assert.equal(waters.waterAt(-7.5, 250.5), null, 'the sea inside the blend unnamed');
  assert.equal(waters.waterAt(-29.5, 250.5)?.kind, 'sea', 'the sea past the blend');
});
