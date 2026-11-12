import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { CLASS_KITS, classKitItems, kitUnder } from '../../../src/characters/enemy/classKits.js';
import { garmentsOf } from '../../../src/systems/studioArt/forgeWardrobe.js';
import { EQUIP_SLOTS } from '../../../src/characters/paperdoll/paperdoll.js';
import { foeSpriteDress } from '../../../src/characters/foeBodies.js';

const LOOKS = JSON.parse(readFileSync(new URL('../../../src/systems/studioArt/forgeLooks.json', import.meta.url), 'utf8'));

test('classKits: every class foe, the city watch too, has a kit for each body', () => {
  for (let type = 128; type <= 146; type++) {
    assert.ok(CLASS_KITS[type], `class ${type} has a kit`);
    for (const body of ['male', 'female']) assert.ok(classKitItems(type, body)?.length, `${type} ${body}`);
  }
  assert.equal(classKitItems(0, 'male'), null);   // a rat wears nothing of a class's
});

test('classKits: every garment a kit names is drawn by the forge on its body, in the walk', () => {
  for (const type of Object.keys(CLASS_KITS))
    for (const body of ['male', 'female']) {
      const drawn = LOOKS.bodies[body].layers;
      for (const item of classKitItems(Number(type), body)) {
        const garments = garmentsOf(item);
        assert.ok(garments.length, `${type} ${body}: template ${item.templateIndex} has garments`);
        for (const g of garments)   // a cloak is drawn as its drape alone (forgeWardrobe.js wornLook)
          assert.ok([g, `${g}_drape`].some((n) => drawn[n]?.includes('walk')), `${type} ${body}: ${g} is drawn`);
      }
    }
});

test('classKits: a kit fills only the slots the armour and clothes worn leave empty', () => {
  const kit = classKitItems(145, 'male');   // the knight's: a surcoat, breeches, boots and a cloak
  const worn = [{ templateIndex: 102, material: 513, equipSlot: EQUIP_SLOTS.ChestArmor },
    { templateIndex: 149, variant: 0, dye: 2, equipSlot: EQUIP_SLOTS.Feet }];
  const out = kitUnder(worn, kit);
  assert.equal(out.filter((it) => it.equipSlot === EQUIP_SLOTS.Feet).length, 1);
  assert.equal(out.find((it) => it.equipSlot === EQUIP_SLOTS.Feet).dye, 2);   // the worn boots stay
  assert.ok(out.some((it) => it.equipSlot === EQUIP_SLOTS.ChestClothes && it.templateIndex === 176));
  assert.ok(out.some((it) => it.equipSlot === EQUIP_SLOTS.Cloak1));
});

test('classKits: a class foe is dressed in its kit, the same each time', () => {
  const entity = { isClass: true, mobileType: 128, equipTable: null };
  const a = foeSpriteDress(entity, 'male'), b = foeSpriteDress(entity, 'male');
  assert.deepEqual(a, b);
  assert.equal(a.slots[EQUIP_SLOTS.ChestClothes].templateIndex, 163);   // the mage's hooded robe
});

test('classKits: without its kit a class foe wears the plain clothes, the same race either way', () => {
  const entity = { isClass: true, mobileType: 145, equipTable: null };
  const own = foeSpriteDress(entity, 'male'), plain = foeSpriteDress(entity, 'male', undefined, { kit: false });
  assert.equal(own.race, plain.race);
  assert.notEqual(plain.slots[EQUIP_SLOTS.ChestClothes].templateIndex, 176);   // a shirt, not the knight's surcoat
  assert.equal(plain.slots[EQUIP_SLOTS.Cloak1], undefined);
});
