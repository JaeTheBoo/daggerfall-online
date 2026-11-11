// The sprite forge's maces, flails and warhammers (tools/sprite-forge/blunts3p.py): each metal's is the first-person
// forge's make, a layer of its own on both bodies, held where Daggerfall's hands hold it, in its own colours.
//
//   - the hands: a mace in either hand, a flail and a warhammer in both, as the game's equip law says
//   - the index: a layer drawn on both bodies or neither, in its class weapon's animations and never the other's
//     attack, never dyed
//   - the folder: its colour and depth strips in each animation it is drawn in
// FORGE_LOOKS and FORGE_STRIPS read a trial render's index and strips (layers.py --out <dir>) in place of the game's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { layerPath, LAYER_DIR } from '../../../src/systems/studioArt/forgeLayers.js';
import { getItemHands, ITEM_HANDS } from '../../../src/characters/equipTable.js';
import { ITEM_GROUPS } from '../../../src/characters/equipRules.js';
import { WEAPONS } from '../../../src/characters/weapons.js';
import { MATERIAL_NAMES } from '../../../src/systems/item/itemInfo.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const LOOKS = JSON.parse(readFileSync(process.env.FORGE_LOOKS || join(root, 'src/systems/studioArt/forgeLooks.json'), 'utf8'));
const strip = (path) => (process.env.FORGE_STRIPS
  ? join(process.env.FORGE_STRIPS, path.slice(LAYER_DIR.length + 1)) : join(root, 'public/art/studio', path));
const BODIES = ['male', 'female'];
/** Each weapon, its template and the class weapon it is held as. */
const KINDS = [
  { kind: 'mace', template: WEAPONS.Mace, held: 'sword' },
  { kind: 'flail', template: WEAPONS.Flail, held: 'axe' },
  { kind: 'warhammer', template: WEAPONS.Warhammer, held: 'axe' },
];
const LAYERS = KINDS.flatMap((k) => MATERIAL_NAMES.map((metal) => ({ ...k, layer: `${k.kind}_${metal.toLowerCase()}` })));

test('BW1: a mace is held in either hand and a flail and a warhammer in both, so the forge holds them as the sword and the axe', () => {
  const hands = (template) => getItemHands({ group: ITEM_GROUPS.Weapons, templateIndex: template });
  for (const { kind, template, held } of KINDS) {
    assert.equal(hands(template), held === 'sword' ? ITEM_HANDS.Either : ITEM_HANDS.Both, kind);
  }
});

test('BW2: each layer is drawn on both bodies or neither, in its class weapon\'s animations, in its own colours', () => {
  for (const { layer, held } of LAYERS) {
    const drawn = BODIES.filter((body) => LOOKS.bodies[body].layers[layer]);
    if (!drawn.length) continue;
    assert.equal(drawn.length, 2, `${layer}: both bodies`);
    assert.ok(!LOOKS.dye?.includes(layer) && !LOOKS.metal?.includes(layer), `${layer}: its own colours, undyed`);
    const other = held === 'sword' ? 'attack_axe' : 'attack_sword';
    for (const body of drawn) {
      const anims = LOOKS.bodies[body].layers[layer], own = LOOKS.bodies[body].layers[held];
      for (const anim of ['walk', 'idle', `attack_${held}`]) assert.ok(anims.includes(anim), `${body} ${layer} ${anim}`);
      assert.ok(!anims.includes(other), `${body} ${layer}: never the ${other}`);
      assert.ok(anims.every((anim) => own.includes(anim)), `${body} ${layer}: only where the class ${held} is drawn`);
    }
  }
});

test('BW3: each drawn layer\'s colour and depth strips are in the folder for each of its animations', () => {
  for (const { layer } of LAYERS) {
    for (const body of BODIES) {
      for (const anim of LOOKS.bodies[body].layers[layer] ?? []) {
        for (const depth of [false, true]) assert.ok(existsSync(strip(layerPath(body, layer, anim, depth))), `${body} ${layer}_${anim}`);
      }
    }
  }
});
