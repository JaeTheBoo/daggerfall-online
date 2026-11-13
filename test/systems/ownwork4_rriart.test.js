// Roleplay & Realism: Items' pictures are the sprite forge's renders (src/systems/roleplayRealismItems/rriArt.js,
// tools/sprite-forge/rripics.py): one for every name, size and doll place the release used. These pins hold each
// render in the tree to its index row, its place on the doll, its hard edge and its kind; the names the studio lists
// and never wears; and that nothing is painted.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { RRI_ART_FOLDER, rriArtPath, rriArtFile } from '../../src/systems/roleplayRealismItems/rriArt.js';
import { RRI_SPRITES } from '../../src/systems/roleplayRealismItems/rriIndex.js';
import { rriSpriteEntries } from '../../src/systems/roleplayRealismItems/rriItems.js';
import { studioFile } from '../../src/systems/studioArt/studioArt.js';
import { pngOffset } from '../../src/formats/pngOffset.js';
import { studioListing } from '../../scripts/studioArtIndex.mjs';
import { forgeRender, assertForgeRender } from '../fixtures/forgeRenders.mjs';

const ROOT = new URL('../../', import.meta.url).pathname;
const NAMES = Object.keys(RRI_SPRITES);
const print = (pic) => createHash('sha256').update(pic.data).digest('hex').slice(0, 16);
const meanLight = (pic) => {
  let sum = 0, n = 0;
  for (let o = 0; o < pic.data.length; o += 4) if (pic.data[o + 3]) { sum += pic.data[o] + pic.data[o + 1] + pic.data[o + 2]; n++; }
  return sum / n / 3;
};

test('RRI ART: each name\'s render is `forge/rri/rri-<name>.png`, listed by the studio and never worn as a texture of its own (mutant: the prefix dropped)', () => {
  assert.equal(RRI_ART_FOLDER, 'forge/rri');
  assert.equal(rriArtPath('520_10-0_Iron'), 'forge/rri/rri-520_10-0_Iron.png');
  assert.deepEqual(rriArtFile('forge/rri/rri-522_9-0_Iron_Mask.png'), { path: 'forge/rri/rri-522_9-0_Iron_Mask.png', name: '522_9-0_Iron_Mask', key: 'rri:522_9-0_Iron_Mask' });
  for (const bad of ['forge/rri/rri-520_99-0.png', 'forge/rri/520_10-0_Iron.png', 'forge/items/rri-520_10-0.png', 'forge/rri/rri-520_10-0_Iron.webp'])
    assert.equal(rriArtFile(bad), null, bad);
  for (const name of NAMES) assert.equal(studioFile(rriArtPath(name)), null, `${name}: the mod's door wears it, gated, never the studio`);
  const listing = studioListing(ROOT);
  assert.deepEqual(listing.problems, []);
  assert.deepEqual(listing.files.filter((path) => path.startsWith(`${RRI_ART_FOLDER}/`)).sort(), NAMES.map(rriArtPath).sort(), 'the 280, and nothing else, in the folder');
});

test('RRI ART: every render stands at its index row\'s size with a hard edge, its place on the doll in its PNG where the index gives one', () => {
  const placed = new Map(rriSpriteEntries().map((entry) => [entry.name, entry.rect]));
  for (const name of NAMES) {
    const pic = forgeRender(rriArtPath(name));
    assert.deepEqual([pic.width, pic.height], RRI_SPRITES[name].slice(0, 2), `${name}: its size`);
    assertForgeRender(pic, name, name.endsWith('_Mask') ? 10 : 60);
    const rect = placed.get(name);
    if (rect) assert.deepEqual(pngOffset(pic.bytes), { x: rect.x, y: rect.y }, `${name}: its place on the doll, the index's`);
  }
});

test('RRI ART: each metal is its own picture, the dark metals darker than steel, and a cap\'s mask marks its hair by its alpha alone (mutants: one metal for all, a mask left empty)', () => {
  const byRecord = new Map();
  for (const name of NAMES.filter((n) => !n.endsWith('_Mask'))) {
    const record = name.replace(/-0.*$/, '');
    byRecord.set(record, [...(byRecord.get(record) ?? []), print(forgeRender(rriArtPath(name)))]);
  }
  for (const [record, prints] of byRecord) assert.equal(new Set(prints).size, prints.length, `${record}: every metal its own`);
  assert.equal([...byRecord.values()].filter((prints) => prints.length === 10).length, 20, 'the weapons\' four records and the plated pieces\' sixteen, each in ten metals');
  for (const record of ['513_0-0', '514_1-0', '520_14-0', '522_13-0']) {
    const light = (metal) => meanLight(forgeRender(rriArtPath(`${record}_${metal}`)));
    assert.ok(light('Ebony') < light('Steel') && light('Daedric') < light('Steel'), `${record}: Ebony and Daedric are darker than steel`);
  }
  const masks = NAMES.filter((n) => n.endsWith('_Mask'));
  assert.equal(masks.length, 48);
  for (const name of masks) {
    assert.ok(name.startsWith('522_'), `${name}: only a cap clears hair`);
    assert.ok(Object.hasOwn(RRI_SPRITES, name.replace(/_Mask$/, '')), `${name}: beside its cap`);
  }
});

test('RRI ART: nothing is painted - the door names paths, the install fetches, no painter is read', () => {
  const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
  assert.doesNotMatch(read('src/systems/roleplayRealismItems/rriArt.js'), /ownPainter|classicArt|createPainter|fetch\(/);
  const install = read('src/systems/roleplayRealismItems/rriInstall.js');
  assert.match(install, /forgeStandIn\(\{\n\s*archive: e\.archive, record: e\.record, frame: e\.frame, path: rriArtPath\(e\.name\), fetchBytes,/);
  assert.match(install, /look: e\.map !== 'Mask',/, 'a mask is worn as decoded: its alpha is the hair it clears');
});
