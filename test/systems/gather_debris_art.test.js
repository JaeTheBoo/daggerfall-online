// THE GATHERING'S OWN DEBRIS: each picture is the sprite forge's render of a model of its own
// (tools/sprite-forge/items/gather.py) - hard-edged, in the canvas whose aspect is its size in metres, since a billboard
// stretches its picture to that size; a piece that lies on the ground stands on its canvas's bottom row, the axe's cut
// sits by its middle; no two alike. The door registers each once as a stand-in of the archive, cut by its alpha, snapped
// as decoded, fetching its own render. tools/mutants/gather_art.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';

import { GATHER_ART, GATHER_ART_ARCHIVE, GATHER_ART_SIZE, FIND_RECORDS, gatherArtPath, registerGatherArt, _resetGatherArt } from '../../src/systems/gatherDebrisArt.js';
import { pseudoArchiveOwner } from '../../src/world/eliteGates/pseudoArchives.js';
import { forgeRender, fromTree, assertForgeRender, assertForgeStandIn, decodeInNode } from '../fixtures/forgeRenders.mjs';
import { addVendorTextures, preloadTextureRecord, vendorCutout } from '../../src/systems/textureReplacement.js';

/** Each picture's canvas, texels: the painted pictures' own, so every door that sizes a piece by its picture keeps it. */
const CANVAS = Object.freeze({
  notch: [14, 10], chip: [6, 4], log: [36, 13], leaves: [24, 18], twig: [22, 9], dust: [20, 14],
  mushrooms: [12, 9], eggs: [12, 7], berries: [12, 10], herbBits: [6, 4],
});
/** The pieces whose picture stands by its middle; every other lies on the ground, on its canvas's bottom row. */
const BY_MIDDLE = new Set(['notch']);

test('GATHER-ART each render: in its canvas, its aspect its size\'s in metres, hard-edged, shaded in many tones, standing on its foot where it lies on the ground; no two alike', () => {
  const seen = new Map();
  for (const [name, record] of Object.entries(GATHER_ART)) {
    const img = forgeRender(gatherArtPath(record));
    const [w, h] = CANVAS[/** @type {keyof typeof CANVAS} */ (name)];
    assert.deepEqual([img.width, img.height], [w, h], `${name}: its canvas`);
    const size = GATHER_ART_SIZE[/** @type {keyof typeof GATHER_ART_SIZE} */ (name)];
    assert.ok(Math.abs(w / h / (size.w / size.h) - 1) < 0.06, `${name}: drawn at its size's aspect (${w}x${h} for ${size.w}x${size.h} m)`);
    const drawn = assertForgeRender(img, name, Math.ceil(w * h * 0.25));
    const tones = new Set();
    for (let o = 0; o < img.data.length; o += 4) if (img.data[o + 3]) tones.add(`${img.data[o]},${img.data[o + 1]},${img.data[o + 2]}`);
    assert.ok(tones.size >= Math.min(8, drawn / 2), `${name}: shaded (${tones.size} tones)`);
    let bottom = 0;
    for (let x = 0; x < w; x++) if (img.data[((h - 1) * w + x) * 4 + 3]) bottom++;
    if (BY_MIDDLE.has(name)) assert.equal(bottom, 0, `${name}: set by its middle`);
    else assert.ok(bottom > 0, `${name}: on its foot`);
    const sig = createHash('sha256').update(img.bytes).digest('hex');
    assert.equal(seen.get(sig), undefined, `${name} draws ${seen.get(sig)}'s picture`);
    seen.set(sig, name);
  }
  assert.deepEqual(FIND_RECORDS, [GATHER_ART.mushrooms, GATHER_ART.eggs, GATHER_ART.berries], 'the Basket\'s finds');
});

test('GATHER-ART the door: once, every record a stand-in of the archive, cut by its alpha, snapped as decoded, never painted, fetching its own render; the door answers each at its canvas; the archive the registry\'s (mutants: the look dropped, the cut-out dropped, another record\'s render)', async () => {
  _resetGatherArt();
  const got = [], asked = [];
  const serve = (/** @type {string} */ path) => (asked.push(path), fromTree(path));
  assert.equal(registerGatherArt((e) => { got.push(...e); return e.length; }, serve), Object.keys(GATHER_ART).length);
  assert.equal(registerGatherArt((e) => { got.push(...e); return e.length; }), 0, 'once');
  assert.deepEqual(got.map((e) => e.record), Object.values(GATHER_ART));
  assert.deepEqual(asked, [], 'nothing fetched until asked');
  for (const entry of got) {
    assert.equal(entry.cutout, true, `${entry.record}: cut by its alpha`);
    await assertForgeStandIn(entry, { archive: GATHER_ART_ARCHIVE, record: entry.record, path: gatherArtPath(entry.record) }, asked);
  }
  addVendorTextures(got);
  for (const [name, record] of Object.entries(GATHER_ART)) {
    const pic = await preloadTextureRecord(GATHER_ART_ARCHIVE, record, 0, 'Albedo', null, { decode: decodeInNode });
    assert.deepEqual([pic?.width, pic?.height], CANVAS[/** @type {keyof typeof CANVAS} */ (name)], `${name}: answered at its canvas`);
    assert.equal(vendorCutout(GATHER_ART_ARCHIVE, record), true, `${name}: uploaded as a cut-out`);
  }
  assert.equal(pseudoArchiveOwner(GATHER_ART_ARCHIVE)?.name, 'GATHER_ART_ARCHIVE');
  _resetGatherArt();
});
