// WG2 A TOWN'S CROPS: a World 2.0 town's fields sown as its blocks' flats - each field a lattice in its own frame, every
// plant inside its field and on the region's ground, in the block whose cell holds it; the plant the climate's and the
// season's, read where the block's flats are; none on water or on a road. Mutation-checked (tools/mutants/wg2crops.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { gen2Install } from '../../../src/world/gen2/gen2Ground.js';
import * as W from '../../../src/formats/worldData/worldDataReplacement.js';
import * as T from '../../../src/world/settle2/settle2Towns.js';
import * as Bk from '../../../src/world/settle2/settle2Blocks.js';
import { townPlants, CROP_SOW } from '../../../src/world/settle2/settle2Crops.js';
import { collectBlockFlats } from '../../../src/world/rmbFlats.js';
import { CROP_ARCHIVE, SOWN_RECORD, cropRecordsFor } from '../../../src/world/flatFields.js';

const bakes = ['hammerfell-test', 'blackmarsh-test'].map((id) => readBake(`${BAKE_DIR}/${id}.wg2.gz`)), fit = decodeBake(bakes[0]).header.fit;
gen2Install(bakes, fit); W.installWorldDataReplacement(); Bk.installSettle2();
const TOWNS = T.settle2Towns(), P = 819.2, B = 102.4;
const served = (name) => W.getDFBlockReplacementData(W.getNewDFBlockIndex(name), name);
const SOWN = T.settle2Towns().filter((at) => at.town.features.some((f) => f.kind === 'field'));
/** Every flat of the crop archives a town's blocks stand under `nature`: pixel-local metres and over the plane. */
function cropsOf(at, nature) {
  const out = [];
  for (let i = 0; i < 64; i++) {
    const bx = i % 8, by = Math.floor(i / 8);
    for (const f of collectBlockFlats(served(T.settle2BlockName(at.town.ordinal, bx, by)), nature)) {
      if (f.archive === CROP_ARCHIVE || f.archive === 511) out.push({ ...f, px: bx * B + f.x, pz: by * B + f.z });
    }
  }
  return out;
}
/** A point (world pixels) in a field's own frame, metres: [along its track, across it]. */
const inField = (field, x, y) => {
  const dx = (x - field.at[0]) * P, dy = (y - field.at[1]) * P;
  return [dx * field.dir[0] + dy * field.dir[1], -dx * field.dir[1] + dy * field.dir[0]];
};

test('WG2-CROPS THE FIELDS SOWN: each field a lattice in its own frame, a plant every CROP_SOW.spacing nudged no more than CROP_SOW.noise, inside its field by its bare edge; each plant one flat of the block whose cell holds it, its foot on the region\'s ground; the same plants every time (mutants: the lattice\'s frame, the nudge unbounded, the edge unkept, the foot off the ground)', () => {
  assert.ok(SOWN.length, 'a baked town with fields');
  for (const at of SOWN) {
    const fields = at.town.features.filter((f) => f.kind === 'field'), plants = townPlants(at.town, (x, y) => at.region.waterAt(x, y));
    let lattice = 0;
    for (const field of fields) {
      const counts = field.size.map((side) => Math.floor((side - 2 * CROP_SOW.edge) / CROP_SOW.spacing) + 1);
      lattice += counts[0] * counts[1];
      const mine = plants.filter(([x, y]) => inField(field, x, y).every((m, k) => Math.abs(m) <= field.size[k] / 2));
      assert.ok(mine.length > 0.9 * counts[0] * counts[1], `${at.town.id}: a field of ${counts.join(' by ')} sown`);
      for (const [x, y] of mine) {
        const m = inField(field, x, y);
        for (let k = 0; k < 2; k++) {
          const row = m[k] / CROP_SOW.spacing + (counts[k] - 1) / 2, off = Math.abs(row - Math.round(row)) * CROP_SOW.spacing;
          assert.ok(off <= CROP_SOW.noise + 1e-9, `${at.town.id}: a plant on its row, nudged ${off.toFixed(2)} m`);
          assert.ok(Math.abs(m[k]) <= field.size[k] / 2 - CROP_SOW.edge + CROP_SOW.noise + 1e-9, `${at.town.id}: a plant inside its field's bare edge`);
        }
      }
    }
    assert.ok(plants.length > 0.9 * lattice && plants.length <= lattice, `${at.town.id}: ${plants.length} of ${lattice} sown`);
    assert.deepEqual(townPlants(at.town, (x, y) => at.region.waterAt(x, y)), plants, 'the same plants every time');
    // each plant a flat of its block, at its place and on the region's ground
    const flats = cropsOf(at, 503), base = T.settle2Base(at.town);
    assert.ok(plants.every(([x, y]) => x >= at.px && x < at.px + 1 && y > at.py && y <= at.py + 1), `${at.town.id}: every plant on the town's pixel`);
    assert.equal(flats.length, plants.length, `${at.town.id}: one flat a plant`);
    for (const [x, y] of plants) {
      const lx = (x - at.px) * P, lz = (at.py + 1 - y) * P, f = flats.find((g) => Math.abs(g.px - lx) < 0.03 && Math.abs(g.pz - lz) < 0.03);
      assert.ok(f, `${at.town.id}: a flat at the plant's place`);
      assert.ok(Math.abs(f.y - (T.sceneOf(at.region.heightAt(x, y)) - base)) < 0.03, `${at.town.id}: its foot on the region's ground`);
    }
  }
});

test('WG2-CROPS THE PLANT OF THE CLIMATE AND THE SEASON: a sown flat stands the climate\'s plant in summer and the stubble in winter, read where the block\'s flats are; a read with no nature archive stands none, and no marker ever reaches a batch (mutants: the marker drawn, the season unread)', () => {
  for (const at of SOWN) {
    const n = cropsOf(at, 503).length;
    for (const nature of [503, 504, 510, 500]) {
      const [archive, records] = cropRecordsFor(nature), got = cropsOf(at, nature);
      assert.equal(got.length, n, `${at.town.id}: every plant under ${nature}`);
      assert.ok(got.every((f) => f.archive === archive && records.includes(f.record)), `${at.town.id}: ${nature}'s plants`);
      if (records.length > 1) assert.ok(records.every((r) => got.some((f) => f.record === r)), `${at.town.id}: each of ${nature}'s plants sown`);
    }
    const winter = cropsOf(at, 505);
    assert.ok(winter.length === n && winter.every((f) => f.archive === 511 && f.record === 22), `${at.town.id}: the stubble in winter`);
    assert.equal(cropsOf(at, 0).length, 0, `${at.town.id}: none read with no nature archive`);
    assert.ok([503, 505, 0].every((nature) => cropsOf(at, nature).every((f) => f.record !== SOWN_RECORD)), 'no marker reaches a batch');
  }
});

test('WG2-CROPS THE STUBBLE ON ITS FIELD: in the mountain\'s winter the stubble shares the climate\'s own nature archive (511), yet every plant is a crop, which the pixel build stands on its field\'s height and never lifts again as the climate\'s scenery (mutants: the crop unmarked, the crop read as scenery)', async () => {
  const { readFileSync } = await import('node:fs');
  for (const at of SOWN) {
    const winter = cropsOf(at, 511);
    assert.ok(winter.length > 0 && winter.every((f) => f.archive === 511 && f.crop === true), `${at.town.id}: the mountain's winter stubble, each a crop`);
  }
  const build = readFileSync(new URL('../../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  const crop = build.indexOf('if (flat.crop) { addFlat(flat.archive, flat.record, fx, blockY + flat.y + lift, fz, { block, n }); continue; }');
  assert.ok(crop > 0 && crop < build.indexOf('const off = flat.archive === natureArchive'), 'a crop stands on its field before the scenery\'s lift is read');
});

test('WG2-CROPS KEPT OFF: no plant stands on water or within CROP_SOW.road of a road\'s edge; a boardwalk keeps none off (mutants: the water unread, the roads unread, a road\'s width unread)', () => {
  const mid = [1000.5, 400.5], field = { kind: 'field', at: mid, size: [40, 40], dir: [1, 0] };
  const road = { kind: 'lane', width: 3, pts: [[mid[0] - 30 / P, mid[1]], [mid[0] + 30 / P, mid[1]]] };
  const open = townPlants({ ordinal: 7, features: [field], roads: [] }, () => false);
  assert.equal(open.length, 100, 'a 40 m field: ten rows of ten');
  const wet = (x) => x > mid[0] + 10 / P;
  const kept = townPlants({ ordinal: 7, features: [field], roads: [road] }, (x) => wet(x));
  const across = ([, y]) => Math.abs(y - mid[1]) * P;
  assert.ok(kept.length > 30 && kept.length < open.length, `${kept.length} sown`);
  assert.ok(kept.every((p) => !wet(p[0])), 'none on the water');
  assert.ok(kept.every((p) => across(p) >= road.width / 2 + CROP_SOW.road), 'none on the road or by its edge');
  assert.ok(open.some((p) => !wet(p[0]) && across(p) < road.width / 2 + CROP_SOW.road && across(p) > 1), 'the open field had plants there');
  assert.deepEqual(townPlants({ ordinal: 7, features: [field], roads: [{ ...road, kind: 'boardwalk' }] }, () => false), open, 'a boardwalk keeps none off');
});
