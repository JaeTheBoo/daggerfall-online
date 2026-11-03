// The Armory's catalog: the roster's identity, the tier budget, the ceiling every axis keeps, and the forms' joins to
// the swings, skills and slots the game already has.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { dirname, join } from 'node:path';
import {
  ARMORY_MATERIALS,
  TIER_BUDGET,
  AXES,
  AXIS_TOP,
  ARMORY_CODE_FIRST,
  DAGGERFALL_METALS,
  armoryMaterial,
  armoryMaterialByCode,
  materialPoints,
} from '../../../src/systems/armory/armoryMaterials.js';
import {
  ARMORY_FORMS,
  WEAPON_FORMS,
  ARMOR_FORMS,
  FAMILIES,
  SWINGS,
  ARMORY_TEMPLATE_FIRST,
  ARMORY_TEMPLATE_LAST,
  armoryFormByTemplate,
  formReady,
} from '../../../src/systems/armory/armoryForms.js';
import {
  GUARD,
  LIGHTNESS_WEIGHT,
  ARCANA_ENCHANT,
  TIER_WORTH,
  armoryPiece,
  armoryPieceById,
  armoryPieceOf,
  armoryPieces,
  canMake,
} from '../../../src/systems/armory/armory.js';
import { ARMOR_MATERIAL, materialArmorValue } from '../../../src/systems/armorMaterials.js';
import {
  WEAPON_MATERIALS,
  weightMultipliersByMaterial,
  valueMultipliersByMaterial,
  conditionMultipliersByMaterial,
  weaponMaterialModifier,
  weaponMaxDamage,
  WEAPON_CONDITION_POOL,
} from '../../../src/characters/weapons.js';
import { WEAPON_ENCHANTMENT_MULTIPLIER } from '../../../src/systems/enchanting.js';
import { WEAPON_TYPES } from '../../../src/combat/fpsWeapon.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { SLOT_RULES } from '../../../src/characters/equipRules.js';
import { ITEM_TEMPLATES, templateByIndex, customTemplateRows } from '../../../src/systems/item/itemTemplates.js';
import { RRI_TEMPLATES } from '../../../src/systems/roleplayRealismItems/rriItems.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const metals = Object.values(WEAPON_MATERIALS).filter((m) => m >= 0);
const span = (/** @type {number[]} */ xs) => [Math.min(...xs), Math.max(...xs)];

test('ARMORY the roster: every material keeps its id, code and tier', () => {
  assert.deepEqual(
    ARMORY_MATERIALS.map((m) => [m.id, m.code, m.tier]),
    [
      ['iron', 64, 1], ['chitin', 65, 1], ['pine', 66, 1],
      ['steel', 67, 2], ['leather', 68, 2], ['fur', 69, 2], ['oak', 70, 2],
      ['silver', 71, 3], ['bonemold', 72, 3], ['cherry', 73, 3],
      ['moonstone', 74, 4], ['dwarven', 75, 4], ['teak', 76, 4],
      ['mithril', 77, 5], ['glass', 78, 5], ['hardened-leather', 79, 5], ['dreugh', 80, 5], ['mahogany', 81, 5],
      ['adamantium', 82, 6], ['ebony', 83, 6], ['orichalcum', 84, 6], ['stalhrim', 85, 6], ['dragonscale', 86, 6],
      ['ironwood', 87, 6], ['ghostwood', 88, 6],
      ['daedric', 89, 7],
    ],
  );
  for (const m of ARMORY_MATERIALS) {
    assert.equal(armoryMaterial(m.id), m);
    assert.equal(armoryMaterialByCode(m.code), m);
  }
});

test('ARMORY the roster: every form keeps its id and template, in the reserved range', () => {
  assert.deepEqual(
    ARMORY_FORMS.map((f) => [f.id, f.templateIndex]),
    [
      ['dagger', 700], ['shortsword', 701], ['arming-sword', 702], ['sabre', 703], ['scimitar', 704],
      ['longsword', 705], ['katana', 706], ['greatsword', 707], ['hand-axe', 708], ['war-axe', 709],
      ['battle-axe', 710], ['halberd', 711], ['mace', 712], ['flail', 713], ['warhammer', 714], ['staff', 715],
      ['spear', 716], ['short-bow', 717], ['long-bow', 718], ['crossbow', 719],
      ['cap', 740], ['jerkin', 741], ['left-bracer', 742], ['right-bracer', 743], ['gloves', 744],
      ['leggings', 745], ['boots', 746],
      ['coif', 750], ['hauberk', 751], ['left-spaulder', 752], ['right-spaulder', 753], ['mitts', 754],
      ['chausses', 755], ['sollerets', 756],
      ['helm', 760], ['cuirass', 761], ['left-pauldron', 762], ['right-pauldron', 763], ['gauntlets', 764],
      ['greaves', 765], ['sabatons', 766],
      ['buckler', 770], ['round-shield', 771], ['kite-shield', 772], ['tower-shield', 773],
    ],
  );
  for (const f of ARMORY_FORMS) {
    assert.ok(f.templateIndex >= ARMORY_TEMPLATE_FIRST && f.templateIndex <= ARMORY_TEMPLATE_LAST, f.id);
    assert.equal(armoryFormByTemplate(f.templateIndex), f);
  }
});

test('ARMORY codes can never be read as a Daggerfall metal or armour material', () => {
  const daggerfall = new Set([...metals, ...Object.values(ARMOR_MATERIAL)]);
  for (const m of ARMORY_MATERIALS) {
    assert.ok(m.code >= ARMORY_CODE_FIRST && m.code < ARMOR_MATERIAL.Chain, m.id);
    assert.ok(!daggerfall.has(m.code), m.id);
  }
});

test('ARMORY every template is its own: no classic, mod or game row stands in 700..799', async () => {
  const registrars = execFileSync('grep', ['-rl', 'registerCustomTemplates(', join(root, 'src'), '--include=*.js'])
    .toString().trim().split('\n');
  for (const file of registrars) await import(pathToFileURL(file).href);
  const taken = [...customTemplateRows(), ...RRI_TEMPLATES].map((r) => r.index);
  assert.ok(taken.length > 100, `only ${taken.length} custom rows loaded`);
  assert.ok(ITEM_TEMPLATES.length <= ARMORY_TEMPLATE_FIRST);
  assert.deepEqual(taken.filter((i) => i >= ARMORY_TEMPLATE_FIRST && i <= ARMORY_TEMPLATE_LAST), []);
});

test('ARMORY THE BUDGET: every material spends its tier\'s points, no axis past its top', () => {
  assert.deepEqual(TIER_BUDGET, [6, 8, 10, 12, 14, 17, 20]);
  assert.deepEqual(AXES, ['might', 'lightness', 'durability', 'arcana']);
  for (const m of ARMORY_MATERIALS) {
    assert.equal(materialPoints(m), TIER_BUDGET[m.tier - 1], m.id);
    for (const axis of AXES) assert.ok(m.points[axis] >= 0 && m.points[axis] <= AXIS_TOP, `${m.id} ${axis}`);
  }
  const tiers = [...new Set(ARMORY_MATERIALS.map((m) => m.tier))].sort();
  assert.deepEqual(tiers, [1, 2, 3, 4, 5, 6, 7], 'every tier the professions open holds a material');
});

test('ARMORY THE CEILING: each axis maps onto a span Daggerfall\'s own metals reach, and no further', () => {
  assert.equal(AXIS_TOP + 1, GUARD.plate.length);
  assert.deepEqual(GUARD.plate, [...new Set(metals.map((m) => materialArmorValue(ARMOR_MATERIAL.Iron + m)))]);
  assert.equal(GUARD.light[0], materialArmorValue(ARMOR_MATERIAL.Leather));
  assert.equal(GUARD.mail[0], materialArmorValue(ARMOR_MATERIAL.Chain));
  for (const row of Object.values(GUARD)) assert.ok(Math.max(...row) <= GUARD.plate[AXIS_TOP]);
  assert.deepEqual([...new Set(Object.values(WEAPON_ENCHANTMENT_MULTIPLIER))].sort((a, b) => a - b), ARCANA_ENCHANT);
  assert.deepEqual(span(LIGHTNESS_WEIGHT), span(weightMultipliersByMaterial).map((x) => x / 4));
  assert.deepEqual(span(TIER_WORTH), span(valueMultipliersByMaterial));
  assert.deepEqual([1, 1 + AXIS_TOP], span(conditionMultipliersByMaterial).map((x) => x / 4));
  assert.deepEqual([-1, AXIS_TOP - 1], span(metals.map(weaponMaterialModifier)));
});

test('ARMORY THE CEILING: no piece passes the strongest Daggerfall piece of its kind', () => {
  const pieces = armoryPieces();
  assert.equal(pieces.length, 555);
  const dfMax = Math.max(...[113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130]
    .map(weaponMaxDamage));
  for (const p of pieces) {
    assert.ok(p.value <= 100 * 3 * 512, p.key);
    if (p.group === 'Weapons') {
      assert.ok(p.edge >= -1 && p.edge <= weaponMaterialModifier(WEAPON_MATERIALS.Daedric), p.key);
      assert.equal(p.toHit, p.edge * 10, p.key);
      assert.ok(p.maxDamage <= dfMax && p.minDamage >= 1 && p.minDamage <= 6, p.key);
      assert.ok(p.maxCondition <= (WEAPON_CONDITION_POOL * 32) / 4, p.key);
    } else {
      assert.ok(p.armorValue <= materialArmorValue(ARMOR_MATERIAL.Daedric), p.key);
    }
  }
});

test('ARMORY a piece: the numbers a form made of a material carries', () => {
  assert.deepEqual(armoryPieceById('longsword', 'ebony'), {
    form: 'longsword', material: 'ebony', templateIndex: 705, code: 83, group: 'Weapons',
    name: 'Ebony Longsword', key: 'longsword.ebony', ready: true, weightKg: 4.5,
    value: 15 * 3 * 128, enchantMultiplier: 1, enchantPoints: 600, strike: 7, bane: false,
    skill: 'LongBlade', hands: 1, swing: 'LongBlade', minDamage: 2, maxDamage: 16, edge: 4, toHit: 40,
    maxCondition: 1600 * 6,
  });
  assert.deepEqual(armoryPieceById('hauberk', 'mithril'), {
    form: 'hauberk', material: 'mithril', templateIndex: 751, code: 77, group: 'Armor',
    name: 'Mithril Hauberk', key: 'hauberk.mithril', ready: true, weightKg: 7.5,
    value: 80 * 3 * 32, enchantMultiplier: 0.5, enchantPoints: 400, strike: 5, bane: false,
    slot: 'ChestArmor', construction: 'mail', armorValue: 11, maxCondition: 2048 * 4,
  });
  assert.equal(armoryPieceById('longsword', 'daedric').weightKg, 5.75, 'a half quarter (22.5) rounds up');
  assert.equal(armoryPieceById('dagger', 'glass').weightKg, 0.25, 'never under one quarter');
  assert.equal(armoryPieceById('kite-shield', 'daedric').armorValue, 3, 'a shield\'s guard is its form\'s');
  assert.equal(armoryPieceById('dagger', 'silver').bane, true);
  assert.equal(armoryPieceById('cuirass', 'leather'), null, 'a hide makes no plate');
  assert.equal(armoryPieceById('longsword', 'oak'), null, 'a wood makes no blade');
  assert.deepEqual(armoryPieceOf(705, 83), armoryPieceById('longsword', 'ebony'));
  assert.equal(armoryPieceOf(120, 7), null, 'a Daggerfall longsword is not a piece');
});

test('ARMORY the Daggerfall metals are the Armory\'s, each striking as its own metal', () => {
  assert.equal(DAGGERFALL_METALS.length, metals.length);
  DAGGERFALL_METALS.forEach((id, i) => {
    assert.equal(armoryMaterial(id)?.strike, i, id);
    assert.equal(armoryMaterial(id)?.kind, 'metal', id);
  });
  assert.deepEqual(ARMORY_MATERIALS.filter((m) => m.bane).map((m) => m.id), ['silver']);
});

test('ARMORY every family is made of some material, and every form of some material', () => {
  for (const m of ARMORY_MATERIALS) for (const fam of m.makes) assert.ok(FAMILIES.includes(fam), `${m.id} ${fam}`);
  for (const fam of FAMILIES) assert.ok(ARMORY_MATERIALS.some((m) => m.makes.includes(fam)), fam);
  for (const f of ARMORY_FORMS) assert.ok(ARMORY_MATERIALS.some((m) => canMake(f, m)), f.id);
});

test('ARMORY readiness: three forms await swings the forge has not made; nothing else waits', () => {
  assert.deepEqual(
    WEAPON_FORMS.filter((f) => !formReady(f)).map((f) => [f.id, f.awaits]),
    [['halberd', 'Halberd'], ['spear', 'Spear'], ['crossbow', 'Crossbow']],
  );
  for (const f of ARMOR_FORMS) assert.ok(formReady(f), f.id);
  for (const s of SWINGS) assert.ok(Number.isInteger(WEAPON_TYPES[s]) && WEAPON_TYPES[s] >= 0, s);
  for (const f of WEAPON_FORMS) {
    assert.ok(Number.isInteger(SKILLS[f.skill]), `${f.id} ${f.skill}`);
    assert.ok(f.hands === 1 || f.hands === 2, f.id);
    assert.ok(f.minDamage >= 1 && f.minDamage < f.maxDamage, f.id);
  }
});

test('ARMORY every armour form wears in one of Daggerfall\'s armour slots', () => {
  const slots = new Set(Object.values(SLOT_RULES.Armor).map((r) => r.slot));
  for (const f of ARMOR_FORMS) assert.ok(slots.has(f.slot), `${f.id} ${f.slot}`);
  for (const fam of ['light', 'mail', 'plate']) {
    const worn = ARMOR_FORMS.filter((f) => f.family === fam).map((f) => f.slot).sort();
    assert.deepEqual(worn, [...slots].filter((s) => s !== 'LeftHand').sort(), `${fam} covers every slot once`);
  }
  assert.deepEqual(ARMOR_FORMS.filter((f) => f.family === 'shield').map((f) => f.shieldGuard), [1, 2, 3, 4]);
});

test('ARMORY names and art keys: one of each a piece', () => {
  const pieces = armoryPieces();
  assert.equal(new Set(ARMORY_FORMS.map((f) => f.name)).size, ARMORY_FORMS.length);
  assert.equal(new Set(ARMORY_MATERIALS.map((m) => m.name)).size, ARMORY_MATERIALS.length);
  assert.equal(new Set(pieces.map((p) => p.name)).size, pieces.length);
  assert.equal(new Set(pieces.map((p) => p.key)).size, pieces.length);
  for (const p of pieces) assert.match(p.key, /^[a-z]+(-[a-z]+)*\.[a-z]+(-[a-z]+)*$/);
});

test('ARMORY sources: each material is gathered or made from a row that exists, or waits for its node', async () => {
  await import('../../../src/systems/professions/profTemplates.js');
  for (const m of ARMORY_MATERIALS) for (const t of m.sources) assert.ok(templateByIndex(t), `${m.id} ${t}`);
  assert.deepEqual(ARMORY_MATERIALS.filter((m) => m.sources.length === 0).map((m) => m.id), ['bonemold', 'stalhrim']);
});

test('ARMORY a piece is null for a form or material it does not know', () => {
  assert.equal(armoryPiece(null, armoryMaterial('iron')), null);
  assert.equal(armoryPiece(ARMORY_FORMS[0], null), null);
  assert.equal(armoryPieceOf(700, 9), null);
  assert.equal(armoryPieceById('pike', 'iron'), null);
});
