// DIVERSE WEAPONS' SPRITES ARE NOT IN THE TREE. The game carries no set of the mod's and none of its own: a weapon's
// first-person frames are the forge's, and the mod's art is only a copy a player attaches. Pins: the PNG helpers the
// other extractors share, and nothing of the mod's left in the tree.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import { readPng, writeIndexedPng, encodeSprite, sameOnScreen } from '../../tools/pngIO.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..');
const tracked = (...p) => execFileSync('git', ['ls-files', ...p], { cwd: root, encoding: 'utf8' }).split('\n').filter(Boolean);

test('DW2 tool: the PNG helpers the extractors share (tools/pngIO.mjs) - the indexed round trip, RGBA where the picture will not fit, the on-screen comparison', () => {
  const data = new Uint8Array([255, 0, 0, 255, 7, 7, 7, 0, 0, 255, 0, 255, 0, 0, 255, 255, 255, 0, 0, 255, 0, 0, 0, 0]);
  const img = { width: 3, height: 2, data };
  const indexed = writeIndexedPng(img);
  assert.ok(indexed, 'fits: three colours, alpha 0 or 255');
  assert.equal(indexed[25], 3, 'colour type 3');
  const back = readPng(indexed);
  assert.ok(sameOnScreen(img, back), 'every drawn pixel identical, every hidden pixel hidden');
  assert.deepEqual([...back.data].slice(4, 8), [0, 0, 0, 0], 'the ghost colour under a transparent pixel collapsed to the one index');
  assert.ok(!sameOnScreen(img, { ...img, data: data.map((v, i) => (i === 0 ? 254 : v)) }), 'a drawn pixel off by one is not the same');
  assert.ok(!sameOnScreen(img, { ...img, data: data.map((v, i) => (i === 7 ? 255 : v)) }), 'a hidden pixel shown is not the same');
  assert.equal(writeIndexedPng({ width: 1, height: 1, data: new Uint8Array([1, 2, 3, 128]) }), null, 'a soft alpha does not fit');
  const many = new Uint8Array(256 * 4); for (let i = 0; i < 256; i++) { many[i * 4] = i; many[i * 4 + 3] = 255; }
  assert.equal(writeIndexedPng({ width: 256, height: 1, data: many }), null, '256 opaque colours do not fit beside the transparent index');
  assert.equal(encodeSprite(img).indexed, true);
  const soft = encodeSprite({ width: 1, height: 1, data: new Uint8Array([1, 2, 3, 128]) });
  assert.equal(soft.indexed, false); assert.equal(soft.png[25], 6, 'RGBA for the rest');
  assert.deepEqual([...readPng(soft.png).data], [1, 2, 3, 128]);
  assert.deepEqual([...writeIndexedPng(img)], [...indexed], 'the same picture writes the same bytes');
});

test('DW2: nothing of the mod is left in the tree - no sprite folder, no vendored directory, no set of our own, no source that names any', () => {
  assert.deepEqual(tracked('public/art/diverse-weapons', 'vendor/diverse-weapons'), [], 'the sprites and the vendored record left the tree');
  const named = tracked('src').filter((f) => /\.m?js$/.test(f) && /art\/diverse-weapons|vendor\/diverse-weapons/.test(readFileSync(join(root, f), 'utf8')));
  assert.deepEqual(named, [], 'no source reaches for them');
  assert.deepEqual(tracked('src/combat/diverseWeapons').sort(), ['src/combat/diverseWeapons/diverseWeapons.js', 'src/combat/diverseWeapons/diverseWeaponsAssets.js'],
    'the mod\'s law and the door to a copy the player attached: no painter, no index, no icons');
});
