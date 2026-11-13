// Climates & Calories' rotten cooked fish (536_1-0) was the author's re-shade of TEXTURE.211 record 10. It left the
// tree. In its place, and in place of every spoiled face, is the item forge's render of the fresh food's own model at
// its spoil stage (tools/sprite-forge/items/kit.py SPOIL): nothing of the player's files is read, and nothing of the
// author's is drawn.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createHash } from 'node:crypto';

import { installSurvivalIcons, OWN_ICONS, ownIconSpec, derivedIconSpec } from '../../../src/systems/survival/itemIcons.js';
import { VENDOR_ICON_FILES } from '../../../src/systems/survival/items.js';
import { clearVendorTextures, preloadTextureArchive, decodedTextureTopDown, setTextureDeriveContext, textureDeriveContext } from '../../../src/systems/textureReplacement.js';
import { forgeRender, fromTree, decodeInNode, assertForgeRender } from '../../fixtures/forgeRenders.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const printOf = (p) => createHash('sha256').update(`${p.width}x${p.height}:`).update(p.data).digest('hex').slice(0, 16);

test('NO-BETHESDA3: the rotten and the mouldy cooked fish are ours - the forge\'s renders at their spoil stage, fetched, never built from the player\'s cooked fish; the mouldy face is not the rotten one, nor the author\'s (mutant: NB3-the-mouldy-fish-is-the-rotten-fish)', async () => {
  assert.equal(existsSync(join(root, 'vendor/climates-calories')), false, 'the author\'s re-shade left the tree, and OWN-WORK4 the folder');
  assert.equal(Object.keys(OWN_ICONS).length, 16, 'our sixteen, the mouldy cooked fish among them');
  assert.deepEqual(ownIconSpec('536_1-0'), { path: 'forge/survival/536_1-0.png' });
  assert.deepEqual(ownIconSpec('536_0-0'), { path: 'forge/survival/536_0-0.png' });
  assert.equal(derivedIconSpec('536_0-0'), null);
  assert.equal(derivedIconSpec('536_1-0'), null);
  assert.ok(VENDOR_ICON_FILES.includes('536_1-0'), 'the dress law still draws it');
  const was = textureDeriveContext();
  clearVendorTextures();
  setTextureDeriveContext({ classicRgba: async () => assert.fail('nothing of the player\'s files is read') });
  try {
    const fetched = [];
    const art = { build: async () => assert.fail('no spoiled face is built from a classic record') };
    assert.equal(installSurvivalIcons({ art, fetchBytes: (path) => (fetched.push(path), fromTree(path)) }), 18);
    await preloadTextureArchive(536, { decode: decodeInNode });
    assert.deepEqual(fetched.sort(), ['forge/survival/536_0-0.png', 'forge/survival/536_1-0.png'], 'both faces fetched, by their paths');
    const mouldy = forgeRender('forge/survival/536_0-0.png'), rotten = forgeRender('forge/survival/536_1-0.png');
    assertForgeRender(mouldy, 'the mouldy cooked fish');
    assertForgeRender(rotten, 'the rotten cooked fish');
    const shown = decodedTextureTopDown(536, 0);
    assert.deepEqual([shown.width, shown.height], [mouldy.width, mouldy.height], 'the door wears the mouldy render');
    assert.notEqual(printOf(mouldy), printOf(rotten), 'the mouldy face is not the rotten one');
    for (const pic of [mouldy, rotten]) {
      assert.notEqual(printOf(pic), 'f34194eea2c22305', 'not the author\'s re-shade (its print, taken before it left)');
      assert.notEqual(printOf(pic), 'af7fa8af9e9c3a78', 'not the plain cooked fish');
    }
  } finally {
    setTextureDeriveContext(was);
    clearVendorTextures();
  }
});

test('NO-BETHESDA3: every spoiled face is darker and greener than its fresh food - its stage drawn toward a sick green-grey, mould grown over it - and the rotten face the further gone', () => {
  const lean = (pic) => {
    let lum = 0, green = 0, n = 0;
    for (let o = 0; o < pic.data.length; o += 4) {
      if (!pic.data[o + 3]) continue;
      const [r, g, b] = [pic.data[o], pic.data[o + 1], pic.data[o + 2]];
      lum += 0.3 * r + 0.59 * g + 0.11 * b; green += g - (r + b) / 2; n++;
    }
    return { lum: lum / n, green: green / n };
  };
  for (const archive of [532, 533, 534, 535, 536, 537]) {
    const fresh = lean(forgeRender(`forge/items/${archive}.png`));
    const mouldy = lean(forgeRender(`forge/survival/${archive}_0-0.png`)), rotten = lean(forgeRender(`forge/survival/${archive}_1-0.png`));
    assert.ok(rotten.lum < fresh.lum, `${archive}: the rotten face darker than the fresh`);
    assert.ok(rotten.green > fresh.green, `${archive}: and greener`);
    assert.ok(rotten.lum < mouldy.lum, `${archive}: the rotten face further gone than the mouldy`);
  }
});
