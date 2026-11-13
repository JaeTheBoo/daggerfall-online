// A gun's first-person frames are drawn with the hand in the gauntlets worn (gun/gunForge.js), so their textures and
// the sprint's are keyed by that hand: the renderer keeps the first texture a key names, and gauntlets put on would
// otherwise keep the bare hand until a reload.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { readPng } from '../../../tools/pngIO.mjs';
import { loadPistoletArt } from '../../../src/combat/gun/pistoletArt.js';
import { loadThunderlockArt } from '../../../src/combat/thunderlockArt.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';

const ARENA2 = process.env.ARENA2_PATH;
const HELD = new URL('../../../public/art/studio/forge/held/', import.meta.url).pathname;

test('GUNHAND1 (ARENA2): the Pistolet\'s and the Thunderlock\'s frames and sprints are keyed by the gauntlets\' hand', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, async () => {
  const palette = new DFPalette();
  palette.load(new Uint8Array(readFileSync(join(ARENA2, 'ART_PAL.COL'))));
  const ask = async (archive, record, frame, layer) => {
    const at = join(HELD, `${archive}_${record}-${frame}_${layer}.png`);
    return existsSync(at) ? readPng(readFileSync(at)) : null;
  };
  for (const [name, load] of [['pistolet', loadPistoletArt], ['thunderlock', loadThunderlockArt]]) {
    const uploads = new Map();
    const renderer = { uploadTexture: (kind, key, colors) => { if (!uploads.has(key)) uploads.set(key, colors); return key; } };
    const bare = await load(renderer, { hand: null, palette, ask });
    const daedric = await load(renderer, { hand: 'Daedric', handDye: 25, palette, ask });
    assert.ok(bare && daedric, `${name}: drawn`);
    assert.notEqual(daedric.records[1].frames[0], bare.records[1].frames[0], `${name}: the frames keyed apart`);
    const sprint = (art) => art.sprint?.record?.frames?.[0];
    assert.ok(sprint(bare) != null, `${name}: a sprint`);
    assert.notEqual(sprint(daedric), sprint(bare), `${name}: the sprint keyed apart`);
    const again = await load(renderer, { hand: null, palette, ask });
    assert.equal(again.records[1].frames[0], bare.records[1].frames[0], `${name}: the bare hand keeps its key`);
  }
});
