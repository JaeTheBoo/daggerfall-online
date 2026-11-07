// The sprite forge's held weapons: each approved metal's long sword and battleaxe (tools/sprite-forge/layers.py
// SWORD_LAYERS, AXE_LAYERS) is a layer of its own on both bodies, drawn in every animation the class sword or axe is
// drawn in, so a look can carry the one in hand. Each keeps its metal's own colours, so no dye touches it.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { MATERIAL_NAMES } from '../../../src/systems/item/itemInfo.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const HELD = ['sword', 'axe'].flatMap((kind) => MATERIAL_NAMES.map((metal) => ({ kind, layer: `${kind}_${metal.toLowerCase()}` })));

test('FH1: the iron sword is drawn on both bodies', () => {
  for (const body of ['male', 'female']) assert.ok(LOOKS.bodies[body].layers.sword_iron, body);
});

test('FH2: a metal\'s sword or axe is drawn on both bodies or neither, wherever the class weapon is, in its own colours', () => {
  for (const { kind, layer } of HELD) {
    const drawn = ['male', 'female'].filter((body) => LOOKS.bodies[body].layers[layer]);
    if (!drawn.length) continue;
    assert.equal(drawn.length, 2, `${layer}: both bodies`);
    assert.ok(!LOOKS.dye.includes(layer) && !LOOKS.metal.includes(layer), `${layer}: its own colours, undyed`);
    for (const body of drawn) {
      const anims = LOOKS.bodies[body].layers[kind];
      assert.ok(anims.includes(`attack_${kind}`) && anims.includes('walk') && anims.includes('death'), `${body} ${kind}`);
      assert.deepEqual(LOOKS.bodies[body].layers[layer], anims, `${body} ${layer}: the class ${kind}'s animations`);
      for (const anim of anims) {
        for (const depth of [false, true]) {
          assert.ok(existsSync(join(root, 'public/art/studio', layerPath(body, layer, anim, depth))), `${body} ${layer}_${anim}`);
        }
      }
    }
  }
});
