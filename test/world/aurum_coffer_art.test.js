// THE AURUM COFFER'S PICTURES: the sprite forge's renders of the coffer's model (tools/sprite-forge/items/coffer.py), shut
// and open; each a hard-edged picture in its own canvas, standing on its foot, the open one the same body with its lid
// thrown back and its gilded hollow aglow; both on the texture door as stand-ins of the coffer's own archive, which the
// registry holds, each fetching its own render. tools/mutants/aurum_caches.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { AURUM_COFFER_ARCHIVE, AURUM_COFFER_ART, AURUM_COFFER_SIZE, aurumCofferPath, registerAurumCofferArt, _resetAurumCofferArt } from '../../src/world/aurumCofferArt.js';
import { pseudoArchiveOwner } from '../../src/world/eliteGates/pseudoArchives.js';
import { forgeRender, fromTree, assertForgeRender, assertForgeStandIn, decodeInNode } from '../fixtures/forgeRenders.mjs';
import { addVendorTextures, preloadTextureRecord } from '../../src/systems/textureReplacement.js';

const at = (img, x, y) => { const i = (y * img.width + x) * 4; return [...img.data.slice(i, i + 4)]; };
const lum = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
/** The body's rows: the plinth up to the band under the lid, the bottom of either picture. */
const BODY_ROWS = 12;

test('AURUM-CACHES the coffer\'s renders: 33 x 24 shut and 33 x 32 open, hard-edged, each standing on its whole width with its corners above clear (mutants: the sizes)', () => {
  for (const [name, record] of Object.entries(AURUM_COFFER_ART)) {
    const img = forgeRender(aurumCofferPath(record));
    const size = AURUM_COFFER_SIZE[/** @type {'shut'|'open'} */ (name)];
    assert.deepEqual([img.width, img.height], [size.w, size.h], name);
    const drawn = assertForgeRender(img, name);
    assert.ok(drawn > img.width * img.height * 0.7, `${name}: a solid chest (${drawn})`);
    for (let x = 0; x < img.width; x++) assert.equal(at(img, x, img.height - 1)[3], 255, `${name}: the plinth stands on its whole width (${x})`);
    assert.equal(at(img, 0, 0)[3], 0, `${name}: the corner above the lid is clear`);
  }
  assert.equal(AURUM_COFFER_SIZE.shut.w % 2, 1, 'odd wide: the coin has a middle texel');
});

test('AURUM-CACHES one chest: the open coffer\'s body stands on the same rows as the shut one\'s, texel for texel in outline, and only its lid stands above; the coin\'s white heart glows on both; the open hollow shows its gold aglow', () => {
  const shut = forgeRender(aurumCofferPath(AURUM_COFFER_ART.shut));
  const open = forgeRender(aurumCofferPath(AURUM_COFFER_ART.open));
  let near = 0;
  for (let k = 1; k <= BODY_ROWS; k++)
    for (let x = 0; x < shut.width; x++) {
      const a = at(shut, x, shut.height - k), b = at(open, x, open.height - k);
      assert.equal(a[3], b[3], `the body's outline at ${x}, ${k} up`);
      if (Math.abs(lum(a) - lum(b)) < 12) near++;
    }
  assert.ok(near > shut.width * BODY_ROWS * 0.9, `the body drawn alike (${near})`);
  // the coin's heart: the brightest texel of the body's middle column band, white-gold
  for (const [name, img] of [['shut', shut], ['open', open]]) {
    let best = [0, 0, 0, 0];
    for (let k = 3; k <= BODY_ROWS - 2; k++) for (let x = 13; x <= 19; x++) { const p = at(img, x, img.height - k); if (lum(p) > lum(best)) best = p; }
    assert.ok(lum(best) > 200 && best[2] > 120, `${name}: the sun's white heart (${best})`);
  }
  // the hollow: just over the open body, a run of bright gold (its lining aglow) where the shut lid is oak and its band
  const glowing = (/** @type {any} */ img) => {
    let n = 0;
    for (let k = BODY_ROWS + 1; k <= BODY_ROWS + 4; k++)
      for (let x = 4; x < 29; x++) { const p = at(img, x, img.height - k); if (lum(p) > 165 && p[0] > p[2] * 1.6) n++; }
    return n;
  };
  assert.ok(glowing(open) > 20, `the open hollow's gilded lining glows (${glowing(open)})`);
  assert.ok(glowing(shut) < 8, `the shut lid there is no glow (${glowing(shut)})`);
});

test('AURUM-CACHES the pictures on the texture door: once, two stand-ins of AURUM_COFFER_ARCHIVE, each the forge\'s render fetched by its own path, snapped as decoded, never painted; the door answers each at its render\'s size; the archive the registry\'s (mutants: a record lost, registered twice, the look dropped, another record\'s render)', async () => {
  _resetAurumCofferArt();
  const got = [], asked = [];
  const serve = (/** @type {string} */ path) => (asked.push(path), fromTree(path));
  assert.equal(registerAurumCofferArt((e) => { got.push(...e); return e.length; }, serve), 2);
  assert.equal(registerAurumCofferArt((e) => { got.push(...e); return e.length; }), 0, 'once');
  assert.deepEqual(got.map((e) => e.record), [AURUM_COFFER_ART.shut, AURUM_COFFER_ART.open]);
  assert.deepEqual(asked, [], 'nothing fetched until asked');
  for (const entry of got) await assertForgeStandIn(entry, { archive: AURUM_COFFER_ARCHIVE, record: entry.record, path: aurumCofferPath(entry.record) }, asked);
  addVendorTextures(got);
  for (const [name, record] of Object.entries(AURUM_COFFER_ART)) {
    const pic = await preloadTextureRecord(AURUM_COFFER_ARCHIVE, record, 0, 'Albedo', null, { decode: decodeInNode });
    const size = AURUM_COFFER_SIZE[/** @type {'shut'|'open'} */ (name)];
    assert.deepEqual([pic?.width, pic?.height], [size.w, size.h], `${name}: answered at its render's size`);
  }
  assert.equal(pseudoArchiveOwner(AURUM_COFFER_ARCHIVE)?.name, 'AURUM_COFFER_ARCHIVE');
  _resetAurumCofferArt();
});
