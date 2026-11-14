// The sprite forge's daggers (tools/sprite-forge/daggers3p.py, fpdaggers.py): each metal drawn after a reference of its
// own is a layer of the forge's own, held where the class sword is on both bodies, in its own colours, and its
// first-person make is the same dagger.
//
//   - the index: each dagger layer drawn on both bodies, only where the sword is drawn, never dyed
//   - the folder: its colour and depth strips in each animation it is drawn in, and its first-person frames, each
//     with its depth, for every frame of every record
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STUDIO = join(root, 'public', 'art', 'studio');
const BODIES = ['male', 'female'];
const DAGGERS = Object.keys(LOOKS.bodies.male.layers).filter((layer) => layer.startsWith('dagger_') && !layer.endsWith('_l'));   // the right hand's: a pair's left is forge_agility's
const metalOf = (layer) => layer[7].toUpperCase() + layer.slice(8);
/** A metal's first-person frames' suffix: steel's are the frames every dagger shares, the rest named for the metal. */
const framesOf = (layer) => (metalOf(layer) === 'Steel' ? '' : `_${metalOf(layer)}`);

test('DG1: each dagger is drawn on both bodies where the sword is - its walk, idle, attack, hurt and spell - and never dyed', () => {
  assert.ok(DAGGERS.includes('dagger_iron'), 'iron\'s, drawn after the owner\'s reference');
  for (const body of BODIES) {
    const sword = LOOKS.bodies[body].layers.sword;
    for (const layer of DAGGERS) {
      const anims = LOOKS.bodies[body].layers[layer];
      assert.ok(anims, `${body} draws ${layer}`);
      for (const anim of ['walk', 'idle', 'attack_sword', 'hurt', 'spell']) assert.ok(anims.includes(anim), `${body} ${layer} ${anim}`);
      assert.ok(anims.every((anim) => sword.includes(anim)), `${body} ${layer}: only where the sword is drawn`);
    }
  }
  assert.ok(!DAGGERS.some((layer) => LOOKS.dye.includes(layer)), 'in its metal\'s own colours');
});

test('DG2: each dagger\'s strips are in the folder for each animation, and its first-person frames for every record\'s frame', () => {
  for (const body of BODIES) {
    for (const layer of DAGGERS) {
      for (const anim of LOOKS.bodies[body].layers[layer]) {
        for (const depth of [false, true]) {
          assert.ok(existsSync(join(STUDIO, layerPath(body, layer, anim, depth))), layerPath(body, layer, anim, depth));
        }
      }
    }
  }
  const spec = JSON.parse(readFileSync(join(root, 'tools', 'sprite-forge', 'specs', 'WEAPON02.json'), 'utf8'));
  for (const layer of DAGGERS) {
    spec.records.forEach((rec, r) => {
      for (let f = 0; f < rec.frames; f++) {
        for (const z of ['', '_z']) {
          const name = `WEAPON02.CIF_${r}-${f}_weapon${framesOf(layer)}${z}.png`;
          assert.ok(existsSync(join(STUDIO, 'forge', 'WEAPON02', 'layers', name)), name);
        }
      }
    });
  }
});
