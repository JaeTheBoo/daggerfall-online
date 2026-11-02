// The settlements (world/settlement/) and World 2.0's towns (world/gen2/settle/, world/settle2/) in one world: their model
// lanes, their map id lane, the outskirts law and the registry's order agree, whichever of them a client stands.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  SETTLEMENT_MODEL_BASE, SETTLEMENT_MODEL_RUN, SETTLEMENT_SLOTS, isSettlementModelId, groundModelId, featuresModelId,
} from '../../../src/world/settlement/settlementModels.js';
import { SETTLE2_SHELL_MODEL, SETTLE2_KINDS, SETTLE2_CODE_BITS, shellModelId } from '../../../src/world/settle2/settle2Shell.js';
import { isSettle2ModelId, wallId, deckId } from '../../../src/world/settle2/settle2Features.js';
import { SETTLEMENT_LANE, SETTLEMENT_ORDINAL_LIMIT, settlementPlaceId, isSettlementPlaceId } from '../../../src/world/settlement/settlementPlaces.js';
import { WG2_SETTLEMENT_LANE, WG2_ORDINAL_BASE, settlementMapId } from '../../../src/world/gen2/settle/buildingRecord.js';
import { townGrowthJob } from '../../../src/world/settlement/townGrowth.js';
import { arenaPlaceId } from '../../../src/world/arenaLocations.js';
import { registerCustomModelFamily, customModelFor, _resetCustomModels } from '../../../src/world/customModels.js';
import { gen2Install, gen2WaterAt, paintGen2Waters, gen2Regions } from '../../../src/world/gen2/gen2Ground.js';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { worldManifest } from '../../../src/world/gen2/manifest.js';
import { pixelWaters, sampleEnv } from '../../../src/world/settlement/settlementStand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE } from '../../../src/world/terrain/terrainSampler.js';
import { readBake, BAKE_DIR } from '../../../tools/wg2Bake.mjs';

const read = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
afterEach(() => _resetCustomModels());

const SETTLEMENT_END = SETTLEMENT_MODEL_BASE + SETTLEMENT_SLOTS * SETTLEMENT_MODEL_RUN;
const SETTLE2_END = SETTLE2_SHELL_MODEL + SETTLE2_KINDS * 2 ** SETTLE2_CODE_BITS;
const SMALL_SHELL = { w: 0.5, d: 0.5, storeys: 1, roof: 0, wall: 0, roofRec: 0, foot: 0, stilts: false };

test('the settlements\' model runs end under World 2.0\'s lane, and its lane stays an int32', () => {
  assert.ok(SETTLEMENT_END <= SETTLE2_SHELL_MODEL, `the settlements' runs [${SETTLEMENT_MODEL_BASE}, ${SETTLEMENT_END}) and World 2.0's from ${SETTLE2_SHELL_MODEL} share ids`);
  assert.ok(SETTLE2_END <= 2 ** 31, 'World 2.0\'s lane fits a signed 32-bit id');
  for (const slot of [0, 97, 98, SETTLEMENT_SLOTS - 1]) {
    for (const id of [groundModelId(slot), featuresModelId(slot)]) {
      assert.ok(isSettlementModelId(id) && !isSettle2ModelId(id), `slot ${slot}'s id ${id} is the settlements' alone`);
    }
  }
  for (const id of [shellModelId(SMALL_SHELL), wallId(4, 3), deckId(2, 8, 2, 0, 1)]) {
    assert.ok(isSettle2ModelId(id) && !isSettlementModelId(id), `World 2.0's id ${id} is its own alone`);
  }
});

test('each family builds its own ids whichever registers first: the first family that owns an id would take it', () => {
  const ids = { settlement: [groundModelId(0), groundModelId(98) + 7, featuresModelId(SETTLEMENT_SLOTS - 1)], settle2: [shellModelId(SMALL_SHELL), wallId(4, 3)] };
  const families = {
    settlement: { owns: isSettlementModelId, build: (id) => ({ settlement: id }), keep: 16, climateFree: true },
    settle2: { owns: isSettle2ModelId, build: (id) => ({ settle2: id }), keep: 16, climateFree: false },
  };
  for (const order of [['settlement', 'settle2'], ['settle2', 'settlement']]) {
    _resetCustomModels();
    for (const name of order) registerCustomModelFamily(families[name]);
    for (const [name, list] of Object.entries(ids)) {
      for (const id of list) assert.deepEqual(customModelFor(id), { [name]: id }, `${id} built by ${name}'s family with ${order.join(' first, ')}`);
    }
  }
});

test('map id lane 0x342 is one lane split once: the settlements\' ordinals under the limit, World 2.0\'s from it', () => {
  assert.equal(WG2_SETTLEMENT_LANE, SETTLEMENT_LANE, 'one lane');
  assert.equal(WG2_ORDINAL_BASE, SETTLEMENT_ORDINAL_LIMIT, 'World 2.0\'s half starts where the settlements\' ends');
  const lastSettlement = settlementPlaceId(SETTLEMENT_ORDINAL_LIMIT - 1), firstTown = settlementMapId(0);
  assert.ok(lastSettlement < firstTown, `${lastSettlement.toString(16)} under ${firstTown.toString(16)}`);
  assert.ok(isSettlementPlaceId(lastSettlement) && isSettlementPlaceId(firstTown), 'both read as a town made without RMB blocks');
});

test('a World 2.0 town grows no outskirts, as a published settlement grows none; a town of the Bay and one past it still grow', () => {
  const town = (mapId) => ({ name: 'T', mapTableData: { mapId, locationType: 2 }, exterior: { exteriorData: { width: 2, height: 2 } } });
  assert.equal(townGrowthJob(town(settlementMapId(3)), 'skyrim', 61), null, 'World 2.0\'s town is whole on its own ground');
  assert.equal(townGrowthJob(town(settlementPlaceId(3)), 'hammerfell', 51), null, 'a published settlement too');
  assert.ok(townGrowthJob(town(163591276), 'highRock', 40), 'a Bay town (Knightston\'s map id) grows');
  assert.ok(townGrowthJob(town(arenaPlaceId({ provinceIndex: 6, id: 4 })), 'skyrim', 61), 'an Arena town past the Bay grows');
});

test('the registry lists the published settlements before World 2.0\'s towns, so a pixel both claim stays the settlement\'s', () => {
  const host = read('src/scenes/tamrielPlacesHost.js');
  const settlements = host.indexOf('worldPlaces.registerLive(SETTLEMENTS_SOURCE'), towns = host.indexOf('createSettle2Places({');
  assert.ok(settlements > 0 && towns > 0, 'both are wired');
  assert.ok(settlements < towns, 'the settlements register first');
  assert.match(read('src/scenes/settle2Host.js'), /const heldBy = \(px, py, town\) => \{\n\s+const p = worldPlaces\?\.at\(px, py\) \?\? null;/, 'a town yields to the registry\'s holder');
  assert.match(read('src/world/terrain/terrainGen.js'), /const settlement = hasLocation \? \(growth && locationRect && roads \? standTownGrowth\(/, 'and a settlement stands only where no location does');
});

test('a World 2.0 region\'s rivers and lakes are water to a settlement, at the very corners its paint lays water; with none installed nothing moves', () => {
  const fit = worldManifest().fit, bytes = readBake(`${BAKE_DIR}/blackmarsh-test.wg2.gz`), R = decodeBake(bytes).header.rect;
  const D = HEIGHTMAP_DIMENSION, span = D - 1, WATER = 9;
  setTamrielFit(fit);
  try {
    gen2Install([], fit);
    assert.equal(pixelWaters(R.x + 40, R.y + 40), null, 'no region, no carved river: no water to keep off');
    assert.equal(gen2WaterAt(R.x + 40.5, R.y + 40.5), false);
    assert.equal(gen2Install([bytes], fit).length, 1);
    const paint = (x, y) => { const tiles = new Uint8Array(D * D); return paintGen2Waters(tiles, x, y, null, D, null, WATER) > 0 ? tiles : null; };
    /** Every corner of a pixel: the paint's water and the settlement's agree; answers how many are wet, and how many the
     *  region calls water where it holds under half the ground (the band, where both leave the world's own). */
    const agree = (px, py, painted) => {
      const wet = pixelWaters(px, py), region = gen2Regions()[0];
      assert.ok(wet, `${px},${py} answers a water law`);
      let wetCorners = 0, bandWater = 0;
      for (let ty = 0; ty < D; ty++) {
        for (let tx = 0; tx < D; tx++) {
          const e = (tx / span) * TERRAIN_SIZE, n = (ty / span) * TERRAIN_SIZE, laid = painted?.[ty * D + tx] === WATER;
          assert.equal(wet(e, n), laid, `corner ${tx},${ty} of ${px},${py}: the paint and the settlement agree`);
          const x = px + tx / span, y = py + 1 - ty / span;
          if (laid) wetCorners++;
          else if (region.owns(x, y) && region.weight(x, y) < 0.5 && region.waterAt(x, y)) bandWater++;
        }
      }
      return { wetCorners, bandWater };
    };
    let wetPixel = null, painted = null;
    for (let y = R.y + 8; y < R.y + R.h - 8 && !wetPixel; y += 2) {
      for (let x = R.x + 8; x < R.x + R.w - 8 && !wetPixel; x += 2) if ((painted = paint(x, y))) wetPixel = [x, y];
    }
    assert.ok(wetPixel, 'the Black Marsh prototype paints water on some pixel');
    const { wetCorners } = agree(wetPixel[0], wetPixel[1], painted);
    assert.ok(agree(R.x, R.y, paint(R.x, R.y)).bandWater > 0, 'on its corner pixel the region\'s water under half its share is dry to both');
    const flat = new Float32Array(D * D).fill(0.5), env = sampleEnv(flat, pixelWaters(wetPixel[0], wetPixel[1]));
    const at = painted.findIndex((v) => v === WATER), tx = at % D, ty = Math.floor(at / D);
    assert.ok(wetCorners > 0 && env.waterAt((tx / span) * TERRAIN_SIZE, (ty / span) * TERRAIN_SIZE), 'the generator\'s ground calls it water');
  } finally {
    gen2Install([], fit);
  }
});
