// Every Daggerfall weapon and armour piece converts to an Armory piece that exists, draws today, and keeps its slot,
// its hands, its skill and its metal's strike; nothing outside Daggerfall's catalog converts.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fromDaggerfall, WEAPON_FROM, SHIELD_FROM } from '../../../src/systems/armory/armoryConvert.js';
import { armoryPieceById } from '../../../src/systems/armory/armory.js';
import { armoryForm } from '../../../src/systems/armory/armoryForms.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { WEAPON_MATERIALS, weaponSkillUsed } from '../../../src/characters/weapons.js';
import { SKILLS } from '../../../src/systems/skills.js';
import { SLOT_RULES } from '../../../src/characters/equipRules.js';
import { ITEM_TEMPLATES } from '../../../src/systems/item/itemTemplates.js';
import { GROUP_TEMPLATE_INDICES } from '../../../src/systems/item/itemTemplatesData.js';
import { RRI_CLASSES } from '../../../src/systems/roleplayRealismItems/rriItems.js';
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../../src/characters/thunderlockIds.js';
import { HAND_WRAPS_TEMPLATE } from '../../../src/characters/handWrapsIds.js';

const metals = Object.values(WEAPON_MATERIALS).filter((m) => m >= 0);
const skillName = (/** @type {number | null} */ id) => Object.keys(SKILLS).find((k) => SKILLS[k] === id);
const ARROW = 131;
const classicWeapons = GROUP_TEMPLATE_INDICES.Weapons.filter((t) => t !== ARROW);
const classicArmor = GROUP_TEMPLATE_INDICES.Armor.filter((t) => !SHIELD_FROM[t]);
const plates = metals.map((m) => ARMOR_MATERIAL.Iron + m);

/** The piece a conversion lands on: it must exist and be drawable today. */
function landed(/** @type {number} */ t, /** @type {unknown} */ m) {
  const to = fromDaggerfall(t, m);
  assert.ok(to, `${t}:${m} converts`);
  const piece = armoryPieceById(to.form, to.material);
  assert.ok(piece, `${t}:${m} -> ${to.form}.${to.material} is a piece`);
  assert.ok(piece.ready, `${t}:${m} -> ${piece.key} draws`);
  return piece;
}

test('ARMORY-CONVERT the weapon map: Daggerfall\'s eighteen and Roleplay & Realism\'s two', () => {
  assert.deepEqual(WEAPON_FROM, {
    113: 'dagger', 114: 'dagger', 115: 'staff', 116: 'shortsword', 117: 'shortsword', 118: 'arming-sword',
    119: 'sabre', 120: 'longsword', 121: 'katana', 122: 'greatsword', 123: 'greatsword', 124: 'mace', 125: 'flail',
    126: 'warhammer', 127: 'war-axe', 128: 'battle-axe', 129: 'short-bow', 130: 'long-bow', 513: 'hand-axe',
    514: 'flail',
  });
  assert.deepEqual(Object.keys(WEAPON_FROM).map(Number).filter((t) => t < 288), classicWeapons);
});

test('ARMORY-CONVERT every classic weapon in every metal keeps its skill, its hands and its metal\'s strike', () => {
  for (const t of classicWeapons) {
    for (const m of metals) {
      const p = landed(t, m);
      assert.equal(p.skill, skillName(weaponSkillUsed(t)), `${t} skill`);
      assert.equal(p.hands, ITEM_TEMPLATES[t].isOneHanded ? 1 : 2, `${t} hands`);
      assert.equal(p.strike, m, `${t}:${m} strike`);
      assert.equal(p.group, 'Weapons');
    }
  }
});

test('ARMORY-CONVERT a weapon minted with no metal reads as Iron; one past Daedric does not convert', () => {
  assert.deepEqual(fromDaggerfall(120, undefined), { form: 'longsword', material: 'iron' });
  assert.deepEqual(fromDaggerfall(120, null), { form: 'longsword', material: 'iron' });
  assert.equal(fromDaggerfall(120, 10), null);
  assert.equal(fromDaggerfall(120, -1), null);
  assert.equal(fromDaggerfall(120, 1.5), null);
});

test('ARMORY-CONVERT every classic armour piece keeps its slot: leather is light, chain is steel mail, plate is plate', () => {
  for (const t of classicArmor) {
    const slot = SLOT_RULES.Armor[t].slot;
    const leather = landed(t, ARMOR_MATERIAL.Leather);
    assert.deepEqual([leather.slot, leather.construction, leather.material], [slot, 'light', 'leather'], `${t} leather`);
    for (const chain of [ARMOR_MATERIAL.Chain, ARMOR_MATERIAL.Chain2]) {
      const p = landed(t, chain);
      assert.deepEqual([p.slot, p.construction, p.material], [slot, 'mail', 'steel'], `${t} chain`);
    }
    plates.forEach((code, metal) => {
      const p = landed(t, code);
      assert.deepEqual([p.slot, p.construction, p.strike], [slot, 'plate', metal], `${t} plate ${metal}`);
    });
  }
  assert.deepEqual(fromDaggerfall(102, undefined), { form: 'jerkin', material: 'leather' });
  assert.equal(fromDaggerfall(102, 0x0210), null);
  assert.equal(fromDaggerfall(102, 0x0300), null);
});

test('ARMORY-CONVERT every shield keeps its size and its guard; its material follows the armour\'s', () => {
  assert.deepEqual(SHIELD_FROM, { 109: 'buckler', 110: 'round-shield', 111: 'kite-shield', 112: 'tower-shield' });
  for (const [t, form] of Object.entries(SHIELD_FROM)) {
    assert.equal(SLOT_RULES.Armor[t].slot, armoryForm(form).slot);
    assert.equal(landed(Number(t), ARMOR_MATERIAL.Leather).material, 'leather');
    assert.equal(landed(Number(t), ARMOR_MATERIAL.Chain).material, 'steel');
    plates.forEach((code, metal) => assert.equal(landed(Number(t), code).strike, metal));
  }
});

test('ARMORY-CONVERT Roleplay & Realism\'s armour keeps its slot: its Mail and Brigandine are mail, its Fur is fur', () => {
  const armour = Object.values(RRI_CLASSES).filter((c) => c.group === 'Armor');
  assert.equal(armour.length, 12);
  for (const c of armour) {
    const light = c.index >= 520;
    const chain = landed(c.index, ARMOR_MATERIAL.Chain);
    assert.equal(chain.slot, c.equipSlot, `${c.index} slot`);
    assert.deepEqual([chain.construction, chain.material], light ? ['light', 'fur'] : ['mail', 'steel'], `${c.index}`);
    assert.deepEqual([landed(c.index, ARMOR_MATERIAL.Leather).construction], ['light']);
    plates.forEach((code, metal) => {
      const p = landed(c.index, code);
      assert.deepEqual([p.slot, p.construction, p.strike], [c.equipSlot, 'mail', metal], `${c.index} ${metal}`);
    });
  }
});

test('ARMORY-CONVERT Roleplay & Realism\'s weapons: the Archer\'s Axe is a Hand Axe, the Light Flail a Flail', () => {
  assert.equal(landed(513, WEAPON_MATERIALS.Steel).key, 'hand-axe.steel');
  assert.equal(landed(514, WEAPON_MATERIALS.Ebony).key, 'flail.ebony');
});

test('ARMORY-CONVERT nothing outside Daggerfall\'s weapons and armour converts', () => {
  for (const t of [ARROW, THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE, HAND_WRAPS_TEMPLATE, 0, 101, 132, 287, 700, 761]) {
    assert.equal(fromDaggerfall(t, 0), null, `${t}`);
  }
});
