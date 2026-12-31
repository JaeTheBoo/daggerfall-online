// @ts-check
// How a gem vein and an Amber Tree look (src/world/gemNodeArt.js): a rock in 3D for each of the seven vein gems, on the
// model door with its own picture, its foot on the ground, and four sizes of amber drop. Every file is listed with its
// work, its author and its licence, and credited on the About screen.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';

import {
  AMBER_DROP_RECORDS,
  GEM_NODE_ARCHIVE,
  GEM_NODE_ART,
  GEM_ROCK_BOX,
  gemRockModel,
  registerGemNodeArt,
} from '../../src/world/gemNodeArt.js';
import { customModelFor, isClimateFreeModel } from '../../src/world/customModels.js';
import { VEIN_GEM_KINDS } from '../../src/net/gemTables.js';
import { textureReplacementBytes, vendorRecordCount } from '../../src/systems/textureReplacement.js';
import { CREDITS, pictureCredits } from '../../src/ui/credits.js';
import { readPng } from '../../tools/pngIO.mjs';
import PICTURES from '../../src/systems/gemNodePictures.json' with { type: 'json' };
import ROCK from '../../src/assets/gemvein/gemRock.json' with { type: 'json' };

const ART = new URL('../../public/art/gem-nodes/', import.meta.url);
/** @type {string[]} */
const asked = [];
registerGemNodeArt({
  fetchBytes: async (file) => {
    asked.push(file);
    return new Uint8Array(readFileSync(new URL(file, ART)));
  },
});

test('a picture for each vein gem and each size of drop: a file each, a record each, all of them listed', () => {
  assert.deepEqual(
    GEM_NODE_ART.map((art) => art.record),
    GEM_NODE_ART.map((_, index) => index),
  );
  assert.equal(GEM_NODE_ART.length, VEIN_GEM_KINDS.length + AMBER_DROP_RECORDS.length);
  assert.deepEqual(readdirSync(ART).sort(), GEM_NODE_ART.map((art) => art.file).sort());
  const sizes = AMBER_DROP_RECORDS.map(
    (record) => readPng(readFileSync(new URL(GEM_NODE_ART[record].file, ART))).height,
  );
  assert.deepEqual(
    [...sizes].sort((a, b) => a - b),
    sizes,
    'the drops smallest first',
  );
});

test('each gem has its own rock on the model door, in its own picture, that no climate recolours', () => {
  const models = VEIN_GEM_KINDS.map(gemRockModel);
  assert.equal(new Set(models).size, VEIN_GEM_KINDS.length);
  VEIN_GEM_KINDS.forEach((gem, record) => {
    const model = customModelFor(gemRockModel(gem));
    assert.ok(model, `${gem}: a model`);
    assert.ok(isClimateFreeModel(gemRockModel(gem)));
    assert.deepEqual(
      model.subMeshes.map((/** @type {any} */ part) => [part.textureArchive, part.textureRecord, part.primitiveCount]),
      [[GEM_NODE_ARCHIVE, record, model.indices.length / 3]],
      gem,
    );
    assert.equal(model.positions.length, model.normals.length);
    assert.equal(model.positions.length / 3, model.uvs.length / 2);
    assert.ok(Math.max(...model.indices) < model.positions.length / 3, `${gem}: every face on its corners`);
  });
});

test('the rock stands with its foot on the ground, about two metres across', () => {
  const [leastX, leastY, leastZ, mostX, mostY, mostZ] = GEM_ROCK_BOX;
  assert.ok(Math.abs(leastY) < 1e-6);
  assert.ok(mostY > 0.5 && mostY < 2, `${mostY} m high`);
  assert.ok(Math.max(mostX - leastX, mostZ - leastZ) < 2.5);
  assert.ok(leastX < 0 && mostX > 0 && leastZ < 0 && mostZ > 0, 'its middle on its place');
  assert.ok(
    ROCK.uvs.every((value) => value >= 0 && value <= 1),
    'its picture laid on it whole',
  );
});

test('a picture is fetched when it is first drawn, and a second registration adds nothing', async () => {
  assert.equal(vendorRecordCount(GEM_NODE_ARCHIVE), GEM_NODE_ART.length);
  registerGemNodeArt({ fetchBytes: () => assert.fail('registered twice') });
  assert.deepEqual(asked, [], 'nothing fetched before it is drawn');
  assert.ok((await textureReplacementBytes(GEM_NODE_ARCHIVE, AMBER_DROP_RECORDS[0]))?.length);
  assert.deepEqual(asked, ['amber-drop-1.png']);
});

test('the rock and the amber are credited with their authors, their licences and what was changed', () => {
  const rock = CREDITS.builtOn.find((row) => row.author === 'Nicholas DaRocha');
  assert.match(rock?.terms ?? '', /CC BY 4\.0/);
  assert.match(rock?.link ?? '', /^https:\/\/sketchfab\.com\//);
  const [amber] = PICTURES.Pictures;
  const credit = pictureCredits().find((row) => row.link === amber.page);
  assert.ok(credit, 'the amber on the About screen');
  assert.deepEqual([...amber.files].sort(), AMBER_DROP_RECORDS.map((record) => GEM_NODE_ART[record].file).sort());
});
