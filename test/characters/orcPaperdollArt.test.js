// @ts-check
// The Orc's paperdoll art, built at load from the player's Redguard files: which names it answers, what a head and a body
// become, and (with the game's files) that a built file keeps its source's shape.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';

import { isOrcArtFile, orcHeadPixels, orcBodyPixels, buildOrcArtFile } from '../../src/characters/paperdoll/orcPaperdollArt.js';
import { raceByKey } from '../../src/systems/races.js';
import { CifRciFile } from '../../src/formats/cifRciFile.js';
import { ImgFile } from '../../src/formats/imgFile.js';

const ARENA2 = process.env.ARENA2_PATH;
const HAS_ARENA2 = !!ARENA2 && existsSync(join(ARENA2, 'FACE01I0.CIF'));

/** Fake colour matchers: every skin colour's green is 170, and a headband's red is 240. */
const GREEN = 170;
const FAKE_COLOURS = { lumaOf: (index) => index, greenOf: () => GREEN, redNear: () => 240 };
/** The orc art file names, as the race table gives them. */
const orc = /** @type {NonNullable<ReturnType<typeof raceByKey>>} */ (raceByKey('Orc'));
const ORC_FILES = [orc.headsMale, orc.headsFemale, orc.vampireHeads, ...orc.bodyMale, ...orc.bodyFemale];
/** The palette's green block, the only colours a skin pixel may become. */
const isGreen = (index) => index >= 160 && index <= 173;

test('the Orc\'s art answers to its own seven names, in any case, and to nothing of Daggerfall\'s', () => {
  assert.equal(ORC_FILES.length, 7);
  for (const name of ORC_FILES) {
    assert.ok(isOrcArtFile(name), name);
    assert.ok(isOrcArtFile(name.toLowerCase()), `${name} in lower case`);
  }
  const redguard = /** @type {NonNullable<ReturnType<typeof raceByKey>>} */ (raceByKey('Redguard'));
  assert.ok(!isOrcArtFile(redguard.headsMale) && !isOrcArtFile(redguard.bodyMale[0]) && !isOrcArtFile(redguard.vampireHeads));
  assert.ok(!isOrcArtFile('SCBG02I0.IMG'));
});

test('a body turns only its skin colours green', () => {
  const everyIndex = Uint8Array.from({ length: 256 }, (_, index) => index);
  const body = orcBodyPixels(everyIndex, FAKE_COLOURS);
  const changed = [...body.keys()].filter((index) => body[index] !== index);
  assert.ok(changed.every((index) => body[index] === GREEN));
  for (const skin of [32, 47, 64, 79, 176, 191, 208, 215, 240, 254]) assert.ok(changed.includes(skin), `skin ${skin}`);
  for (const kept of [0, 48, 112, 160, 192, 255]) assert.ok(!changed.includes(kept), `not skin ${kept}`);
  assert.equal(everyIndex[40], 40, 'the source is never edited');
});

test('a head turns its face green and takes two tusks on its lip', () => {
  const width = 12, height = 12, skin = 40;
  const data = new Uint8Array(width * height);
  for (let y = 2; y < 11; y++) for (let x = 2; x < 10; x++) data[y * width + x] = skin;
  const head = { size: /** @type {[number, number]} */ ([width, height]), tusks: /** @type {[number, number]} */ ([4, 7]), lipRow: 9 };
  const out = orcHeadPixels({ width, height, data }, head, 3, FAKE_COLOURS);
  const at = (x, y) => out[y * width + x];
  assert.equal(at(5, 4), GREEN, 'the face');
  assert.equal(at(0, 0), 0, 'the background stays clear');
  assert.deepEqual([at(4, 7), at(4, 8), at(4, 9)], [64, 65, 66], 'a tusk: tip, body, root');
  assert.deepEqual([at(7, 7), at(7, 8), at(7, 9)], [64, 65, 66]);
  assert.deepEqual([at(3, 9), at(8, 9)], [67, 67], 'a man\'s roots flare outward');
  const short = orcHeadPixels({ width, height, data }, head, 2, FAKE_COLOURS);
  assert.deepEqual([short[8 * width + 4], short[9 * width + 4], short[9 * width + 3]], [64, 66, GREEN], 'a woman\'s tusk is shorter and does not flare');
});

test('a vampire head keeps its blood red, and its greys are fangs, not eye whites', () => {
  const width = 12, height = 12, skin = 40, blood = 245, fang = 113, shadow = 253;
  const data = new Uint8Array(width * height);
  for (let y = 2; y < 11; y++) for (let x = 2; x < 10; x++) data[y * width + x] = skin;
  data[5 * width + 5] = blood;
  data[6 * width + 3] = fang;
  data[6 * width + 5] = shadow;
  const head = { size: /** @type {[number, number]} */ ([width, height]), tusks: /** @type {[number, number]} */ ([4, 7]), lipRow: 9 };
  const living = orcHeadPixels({ width, height, data }, head, 3, FAKE_COLOURS);
  assert.equal(living[5 * width + 5], GREEN, 'on a living face that red is a shadow, and turns');
  assert.equal(living[6 * width + 5], 253, 'beside a grey taken for an eye white, a shadow is an iris');
  const vampire = orcHeadPixels({ width, height, data }, { ...head, vampire: true }, 3, FAKE_COLOURS);
  assert.equal(vampire[5 * width + 5], blood, 'a vampire\'s blood stays red');
  assert.equal(vampire[6 * width + 5], GREEN, 'a vampire has no eye whites, so a grey is a fang and its shadow is face');
  assert.equal(vampire[6 * width + 3], fang);
});

test('no Daggerfall file has an Orc art name, so the built art never hides one', { skip: !HAS_ARENA2 }, () => {
  const names = new Set(readdirSync(/** @type {string} */ (ARENA2)).map((name) => name.toUpperCase()));
  for (const name of ORC_FILES) assert.ok(!names.has(name), `${name} is in ARENA2`);
});

test('a built head file keeps its records\' shapes and turns every head green', { skip: !HAS_ARENA2 }, async () => {
  const readFile = async (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
  for (const name of [orc.headsMale, orc.headsFemale]) {
    const built = await buildOrcArtFile(name, readFile);
    const heads = new CifRciFile();
    heads.load(built, name);
    assert.equal(heads.recordCount, 10, name);
    for (let record = 0; record < heads.recordCount; record++) {
      const { data } = heads.getDFBitmap(record, 0);
      const greens = data.filter(isGreen).length;
      assert.ok(greens > 100, `${name} head ${record} has ${greens} green pixels`);
    }
  }
});

test('a built vampire file changes only the Redguard\'s two heads, green with their blood kept', { skip: !HAS_ARENA2 }, async () => {
  const readFile = async (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
  const redguard = /** @type {NonNullable<ReturnType<typeof raceByKey>>} */ (raceByKey('Redguard'));
  const sourceBytes = await readFile(redguard.vampireHeads);
  const builtBytes = await buildOrcArtFile(orc.vampireHeads, readFile);
  assert.equal(builtBytes.length, sourceBytes.length);
  const [source, built] = [new CifRciFile(), new CifRciFile()];
  source.load(sourceBytes, redguard.vampireHeads);
  built.load(builtBytes, orc.vampireHeads);
  const redguardRecords = [redguard.id - 1, 8 + redguard.id - 1];
  const isBlood = (index) => index >= 240 && index <= 251;
  const isTusk = (index) => index >= 64 && index <= 67;
  for (let record = 0; record < source.recordCount; record++) {
    const before = source.getDFBitmap(record, 0).data;
    const after = built.getDFBitmap(record, 0).data;
    if (!redguardRecords.includes(record)) {
      assert.deepEqual(after, before, `record ${record} is another race's, untouched`);
      continue;
    }
    assert.ok(after.filter(isGreen).length > 100, `record ${record} is green`);
    before.forEach((index, at) => {
      if (isBlood(index)) assert.ok(after[at] === index || isTusk(after[at]), `record ${record} pixel ${at} kept its red`);
    });
  }
});

test('a built body keeps its source\'s header and size, and only its skin changes', { skip: !HAS_ARENA2 }, async () => {
  const readFile = async (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));
  const redguard = /** @type {NonNullable<ReturnType<typeof raceByKey>>} */ (raceByKey('Redguard'));
  const source = await readFile(redguard.bodyMale[0]);
  const built = await buildOrcArtFile(orc.bodyMale[0], readFile);
  assert.equal(built.length, source.length);
  const body = new ImgFile();
  body.load(source, redguard.bodyMale[0]);
  const start = body.pixelDataPosition;
  assert.deepEqual(built.subarray(0, start), source.subarray(0, start), 'the header is the source\'s');
  let changed = 0;
  for (let at = start; at < built.length; at++) {
    if (built[at] === source[at]) continue;
    changed++;
    assert.ok(isGreen(built[at]), `byte ${at} became ${built[at]}`);
  }
  assert.ok(changed > 1000, `${changed} skin pixels turned`);
});
