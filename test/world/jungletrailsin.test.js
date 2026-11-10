// A jungle trail runs on into its town (world/jungle/trailsIn.js): a trail its town's clearing stopped is laid on from its
// tip as a way in is - one dirt tile wide, across the clearing and through the town's ground to its nearest street, road
// or way in, round its houses, never through a model, a flat or a field's crops, never round the town's outside, never
// over water - its tiles the paths'. Pins mutation-checked (tools/mutants/trailsin.json).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { layTrailsIn, TRAIL_IN } from '../../src/world/jungle/trailsIn.js';
import { paintJungleTrails } from '../../src/world/jungle/jungleTrails.js';
import { natureCleared } from '../../src/world/terrain/terrainNature.js';
import { generatePixelTerrain } from '../../src/world/terrain/terrainGen.js';
import { WAY_IN } from '../../src/world/road/waysIn.js';
import { GATE_BLOCK } from '../../src/world/road/gateRoads.js';
import { TILE } from '../../src/world/road/roadPainter.js';
import { DIRT, WATER } from '../../src/world/terrain/terrainTiles.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';

const T = 128, D = 129;
const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const STEPS = [[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]];
const WHOLE = Object.freeze([3, 3, 3, 3, 3, 3, 3, 3, 3]);

/** A town of grass at (50..69, 50..69), its outline its ground, a street down x = 62 and a house at (54..57, 56..62) in
 *  the way; a trail from the west along row 59 to its clearing's edge. */
function town({ street = 62, house = true } = {}) {
  const tilemap = new Uint8Array(T * T), paths = new Uint8Array(T * T), blocked = new Uint8Array(T * T), shape = new Uint8Array(T * T);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 70; x++) { tilemap[y * T + x] = TILE.grass; shape[y * T + x] = 1; }
  if (street != null) for (let y = 50; y < 70; y++) tilemap[y * T + street] = TILE.road;
  if (house) for (let y = 56; y < 63; y++) for (let x = 54; x < 58; x++) blocked[y * T + x] = GATE_BLOCK.hard;
  const rect = { xMin: 48, xMax: 71, yMin: 48, yMax: 71, shape, mask: shape };
  let edge = 0;
  while (!natureCleared(rect, edge, 59)) edge++;
  for (let x = 0; x < edge; x++) paths[59 * T + x] = 1;
  return { tilemap, paths, blocked, rect, corners: new Uint8Array(D * D).fill(TILE.grass), before: new Uint8Array(T * T), edge };
}
const lay = (t) => layTrailsIn(t.tilemap, t.paths, t.before, t.blocked, t.rect, t.corners);
/** Whether the paths join tile `from` to a tile `goal` says. */
function reaches(t, from, goal) {
  const seen = new Set([from]), q = [from];
  while (q.length) {
    const i = q.shift(), x = i % T, y = (i - x) / T;
    if (goal(i)) return true;
    for (const [dx, dy] of STEPS) {
      const j = x + dx + (y + dy) * T;
      if (x + dx >= 0 && y + dy >= 0 && x + dx < T && y + dy < T && !seen.has(j) && (t.paths[j] || goal(j))) { seen.add(j); q.push(j); }
    }
  }
  return false;
}
const onStreet = (x) => (i) => i % T === x && i >= 50 * T && i < 70 * T;

test('TRAILS-IN a trail that ends at its town\'s clearing runs on to the town\'s street: across the clearing worn into the land\'s corners as a trail is, through the town one dirt tile wide, round its house; the trail itself as it was (mutants: the way unlaid, the house crossed, the corners unworn, the town\'s tiles not dirt, the edge tiles unmarked)', () => {
  const t = town(), trail = Uint8Array.from(t.paths);
  assert.equal(lay(t), 1, 'one trail laid in');
  assert.ok(reaches(t, 59 * T, onStreet(62)), 'the trail reaches the street');
  for (let i = 0; i < T * T; i++) {
    if (t.blocked[i]) assert.equal(t.paths[i], 0, 'never through the house');
    if (trail[i]) assert.equal(t.paths[i], 1, 'the trail kept');
  }
  const town_ = [], band = [];
  for (let i = 0; i < T * T; i++) if (t.paths[i] && !trail[i]) (t.rect.shape[i] ? town_ : band).push(i);
  assert.ok(town_.length >= 8 && town_.every((i) => t.tilemap[i] === TILE.dirt), `through the town in dirt (${town_.length})`);
  assert.ok(town_.length < 16, `one tile wide (${town_.length})`);
  const worn = band.filter((i) => { const x = i % T, c = x + ((i - x) / T) * D; return [c, c + 1, c + D, c + D + 1].every((k) => t.corners[k] === DIRT); });
  assert.ok(band.length >= 4 && band.every((i) => t.tilemap[i] === 0) && worn.length >= t.rect.xMin + 2 - t.edge, `across the clearing in the land's own corners (${worn.length} of ${band.length})`);
  // a land tile two of whose corners the way wore is a path, as a trail's edge is
  for (let i = 0; i < T * T; i++) {
    if (t.tilemap[i] !== 0) continue;
    const x = i % T, c = x + ((i - x) / T) * D, n = [c, c + 1, c + D, c + D + 1].filter((k) => t.corners[k] === DIRT).length;
    if (n >= 2) assert.equal(t.paths[i], 1, `a half-dirt tile (${x}, ${(i - x) / T}) the paths'`);
  }
  // the same pixel twice, the same tiles: deterministic
  const again = town();
  lay(again);
  assert.deepEqual(again.paths, t.paths);
  assert.deepEqual(again.corners, t.corners);
});

test('TRAILS-IN never through a model, a flat or a field\'s crops, never over water, never round the town\'s outside, within TRAIL_IN.reach; to the nearest road or way in where it is nearer than a street; a trail no street or road is in reach of, and one that never reaches the clearing, stay as they are (mutants: a flat crossed, water crossed, the outside walked, the reach unbounded, the road no goal, the tips never the clearing\'s)', () => {
  const flats = town();
  for (let y = 50; y < 70; y++) if (y < 66) flats.blocked[y * T + 60] = GATE_BLOCK.soft;   // a hedge of flats, a gap at its north end
  assert.equal(lay(flats), 1);
  for (let i = 0; i < T * T; i++) if (flats.blocked[i]) assert.equal(flats.paths[i], 0, 'never across a flat');
  assert.ok(reaches(flats, 59 * T, onStreet(62)), 'round the hedge, through its gap');
  // water between the trail's tip and the town: never across it
  const wet = town();
  for (let y = 40; y < 80; y++) for (let x = wet.edge; x < 50; x++) wet.corners[x + y * D] = WATER;
  assert.equal(lay(wet), 0, 'never over water');
  // the town's west face shut by houses, its north and south open: no way round its outside in the clearing
  const shut = town();
  for (let y = 50; y < 70; y++) shut.blocked[y * T + 50] = shut.blocked[y * T + 51] = GATE_BLOCK.hard;
  const was = Uint8Array.from(shut.paths);
  assert.equal(lay(shut), 0, 'none round the outside');
  assert.deepEqual(shut.paths, was);
  // a street far past the reach: none
  const far = town({ street: null, house: false });
  for (let y = 50; y < 70; y++) far.tilemap[y * T + 69] = TILE.road;
  far.rect.mask = far.rect.shape = new Uint8Array(T * T);
  for (let y = 50; y < 70; y++) for (let x = 50; x < 120; x++) { far.rect.shape[y * T + x] = 1; if (x > 69) far.tilemap[y * T + x] = 0; }
  for (let y = 50; y < 70; y++) { far.tilemap[y * T + 69] = 0; far.tilemap[y * T + 119] = TILE.road; }
  const far0 = Uint8Array.from(far.paths);
  assert.equal(lay(far), 0, `a street ${119 - far.edge} tiles off is past TRAIL_IN.reach (${TRAIL_IN.reach})`);
  assert.deepEqual(far.paths, far0);
  // a way in nearer than the street: the trail meets it
  const way = town();
  for (let x = 50; x < 54; x++) { way.tilemap[52 * T + x] = TILE.dirt; way.paths[52 * T + x] = 1; way.before[52 * T + x] = 1; }   // a way in, the paths' before the trails
  assert.equal(lay(way), 1);
  assert.ok(reaches(way, 59 * T, (i) => i === 52 * T + 50) && !reaches({ paths: way.paths.map((v, i) => (way.before[i] ? 0 : v)) }, 59 * T, onStreet(62)), 'to the way in, not on to the street');
  // a trail that never reaches the clearing
  const short = town();
  for (let x = short.edge - TRAIL_IN.tip; x < short.edge; x++) short.paths[59 * T + x] = 0;   // its last tile a tile past a tip's reach
  const short0 = Uint8Array.from(short.paths);
  assert.equal(lay(short), 0, 'a trail short of the clearing is the jungle\'s');
  assert.deepEqual(short.paths, short0);
  assert.deepEqual(TRAIL_IN, { reach: WAY_IN.reach, tip: 2, cross: 6 });
});

/** A pixel past the Bay the jungle owns whole, and a town of 16 x 16 tiles set on a trail's line in it, a paved square in
 *  its middle. */
function pastBay() {
  for (let px = 2600; px < 2640; px++) {
    const py = 1100, corners = new Uint8Array(D * D).fill(TILE.grass), probe = paintJungleTrails(corners, new Uint8Array(T * T), null, { px, py, nine: WHOLE, whole: true });
    const on = probe ? [...probe.keys()].find((i) => probe[i] && i % T >= 40 && i % T < 88 && i >= 40 * T && i < 88 * T) : undefined;
    if (on == null) continue;
    const midX = on % T, midY = Math.floor(on / T), shape = new Uint8Array(T * T), tilemap = new Uint8Array(T * T);
    for (let y = midY - 8; y < midY + 8; y++) for (let x = midX - 8; x < midX + 8; x++) { shape[y * T + x] = 1; tilemap[y * T + x] = TILE.grass; }
    for (let y = midY - 2; y < midY + 2; y++) for (let x = midX - 2; x < midX + 2; x++) tilemap[y * T + x] = TILE.road;   // its square
    const rect = { xMin: midX - 10, xMax: midX + 9, yMin: midY - 10, yMax: midY + 9, shape, mask: shape };
    return { px, py, shape, tilemap, rect, midX, midY };
  }
  return null;
}

test('TRAILS-IN past the Bay (TAMRIEL-WIDE): the field\'s own trails through a town of Cyrodiil\'s jungle, cut at its clearing as its trees are, run on into it - every trail\'s end at the clearing joined to its street, none round its outside', () => {
  const at = pastBay();
  assert.ok(at && !inBay(at.px, at.py), 'a jungle pixel past the Bay with a trail through its middle');
  const corners = new Uint8Array(D * D).fill(TILE.grass), tilemap = Uint8Array.from(at.tilemap), before = new Uint8Array(T * T);
  const paths = paintJungleTrails(corners, tilemap, null, { px: at.px, py: at.py, nine: WHOLE, whole: true, rect: at.rect });
  const trail = Uint8Array.from(paths);
  const cleared = (i) => natureCleared(at.rect, i % T, Math.floor(i / T));
  const ends = [];
  const tip = (i) => { for (let dy = -TRAIL_IN.tip; dy <= TRAIL_IN.tip; dy++) for (let dx = -TRAIL_IN.tip; dx <= TRAIL_IN.tip; dx++) if (cleared(i + dx + dy * T)) return true; return false; };
  for (let i = 0; i < T * T; i++) if (trail[i] && tip(i)) ends.push(i);
  assert.ok(ends.length >= 2, `the trail meets the clearing (${ends.length} tips)`);
  assert.ok(layTrailsIn(tilemap, paths, before, new Uint8Array(T * T), at.rect, corners) >= 1, 'laid in');
  const square = (i) => Math.abs((i % T) - at.midX + 0.5) < 2 && Math.abs(Math.floor(i / T) - at.midY + 0.5) < 2;
  for (const i of ends) assert.ok(reaches({ paths }, i, square), `the trail's end at ${i % T}, ${Math.floor(i / T)} joined to the town's square`);
  const byClearing = (i) => { for (let dy = -3; dy <= 3; dy++) for (let dx = -3; dx <= 3; dx++) if (cleared(i + dx + dy * T)) return true; return false; };
  for (let i = 0; i < T * T; i++) if (paths[i] && !trail[i]) assert.ok(at.shape[i] || byClearing(i), `its way on the town's ground and by its clearing alone (${i % T}, ${Math.floor(i / T)})`);
});

const fakeWoods = {
  getHeightMapValuesRange1Dim(mx, my, d) {
    const a = new Float32Array(d * d);
    for (let r = 0; r < d; r++) for (let c = 0; c < d; c++) a[r + c * d] = 40;
    return a;
  },
  getLargeHeightMapValuesRange(mx, my, span) {
    return new Float32Array(span * 3 * span * 3).fill(3);
  },
  getHeightMapValue() { return 40; },
};

test('TRAILS-IN the kernel: a jungle town\'s trails run on into it before the squares run, its houses as the build hands them; the yards and a grown town\'s outskirts keep the paths without them, so no house\'s key moves for a trail (mutants: the kernel\'s hook gone; the yards on the trails\' ways; the outskirts on them)', () => {
  const at = pastBay();
  const job = (jungle) => {
    const tilemap = Uint8Array.from(at.tilemap);
    return generatePixelTerrain({ woods: fakeWoods, px: at.px, py: at.py, climateType: 228, tilemap, hasLocation: true, locationRect: { ...at.rect, wayBlocks: new Uint8Array(T * T) }, jungle });
  };
  const on = job({ nine: WHOLE }), off = job(null);
  const cleared = (i) => natureCleared(at.rect, i % T, Math.floor(i / T));
  let inTown = 0;
  for (let i = 0; i < T * T; i++) if (on.paths?.[i] && at.shape[i] && !(off.paths?.[i])) inTown++;
  assert.ok(inTown > 2, `the trails' ways on the town's ground (${inTown})`);
  assert.ok(on.yardPaths && [...on.yardPaths].every((v, i) => !v || !at.shape[i]), 'the yards read the paths without the trails\' ways');
  const gen = read('src/world/terrain/terrainGen.js');
  const painted = gen.indexOf('if (jungle) paths = paintJungleTrails('), laid = gen.indexOf('layTrailsIn(tilemap, paths, untrailed, locationRect.wayBlocks, locationRect, tileData)'), squares = gen.indexOf('assignTiles(tileData, tilemap, true);');
  assert.ok(painted > 0 && laid > painted && squares > laid, 'after the trails are painted, before the squares');
  assert.ok(gen.includes('if (layTrailsIn(tilemap, paths, untrailed, locationRect.wayBlocks, locationRect, tileData)) { yardPaths ??= trailed; untrailedIn = trailed; }'), 'the paths as the trails left them kept');
  assert.ok(gen.includes('standTownGrowth(px, py, samples, growth, locationRect, { paths: untrailedIn ?? paths, led, tilemap, camps, wet })'), 'the outskirts read the paths as the trails left them');
});
