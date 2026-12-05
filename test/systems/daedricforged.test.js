// Daedric gear is made at the forge. A random piece (a pile's, a body's, a foe's kit, a shop's shelf, an event's
// spoils) never rolls it, a Daedra's drop is Ebony, and the abyss raises nothing to it. Gilded pieces, sets and the
// named rewards (a lord's piece, a revenant's trophy, a questline's named piece) may still be Daedric.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  randomMaterial,
  randomArmorMaterial,
  randomMaterialWithDaedric,
  randomArmorMaterialWithDaedric,
  withoutDaedric,
  weaponOfMaterial,
  armorOfMaterial,
  WEAPONS_ENUM,
  ARMOR_ENUM,
} from '../../src/combat/enemyEquipment.js';
import { createRandomWeapon, createRandomArmor } from '../../src/systems/loot/loot.js';
import { spoilsBase } from '../../src/systems/gate/gateSpoils.js';
import { upgradeAbyssLoot } from '../../src/systems/loot/abyssLoot.js';
import { egLordArm } from '../../src/systems/eliteGates/egLordArms.js';
import {
  addDaedric,
  addOrcish,
  unlevelDroppedLoot,
  installUnleveledLoot,
  uninstallUnleveledLoot,
  setUnleveledLootWorld,
  _worldReader,
  _resetUnleveledLoot,
  UNLEVELED_LOOT_VENDOR,
} from '../../src/systems/unleveledLoot.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const DAEDRIC = 9;
const ORCISH = 8;
const EBONY = 7;
const PLATE = 0x0200;
const DAEDRA_LORD = 31;
const ORC_WARLORD = 24;
const LEVELS = [1, 10, 20, 30, 45, 60];

/** Whether a weapon or armour piece is Daedric. */
const isDaedric = (item) => (item.group === 'Armor' ? item.material === PLATE + DAEDRIC : item.material === DAEDRIC);
/** A stream that answers `value` on every draw. */
const always = (value) => () => value;
/** A stream that answers `values` in turn, round and round. */
const inTurn = (...values) => {
  let index = 0;
  return () => values[index++ % values.length];
};
const career = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, attackModifierFlags: 0 });
const savedWorld = _worldReader();
const worldAt = (level) =>
  setUnleveledLootWorld({
    playerEntity: () => ({ level, stats: { luck: 50 }, gender: 'male', raceId: 1 }),
    insideOpenShop: () => false,
    buildingQuality: () => 0,
    insideDungeon: () => true,
    regionIndex: () => 17,
    locationDungeonType: () => 7,
  });

test('withoutDaedric: Daedric is Ebony, as a weapon metal and as plate; every other material as it came (mutants: the step-down moved; plate left Daedric)', () => {
  assert.equal(withoutDaedric(DAEDRIC), EBONY);
  assert.equal(withoutDaedric(PLATE + DAEDRIC), PLATE + EBONY);
  for (let metal = 0; metal < DAEDRIC; metal++) {
    assert.equal(withoutDaedric(metal), metal, `weapon metal ${metal}`);
    assert.equal(withoutDaedric(PLATE + metal), PLATE + metal, `plate ${metal}`);
  }
  for (const material of [0x0000, 0x0100, 0x0103]) assert.equal(withoutDaedric(material), material, 'leather and chain');
});

test('DFU\'s roll: a random piece is never Daedric at any level, on any roll - its top roll is Ebony; the named rewards\' roll still reaches Daedric (mutants: the clamp unasked; the armour roll unclamped)', () => {
  for (const level of LEVELS) {
    for (let roll = 0; roll < 256; roll++) {
      const rolls = always((roll + 0.5) / 256);
      assert.notEqual(randomMaterial(level, rolls), DAEDRIC, `level ${level}, roll ${roll}`);
    }
  }
  assert.equal(randomMaterialWithDaedric(30, always(0.999)), DAEDRIC, 'the top roll at 30 is Daedric on the whole ladder');
  assert.equal(randomMaterial(30, always(0.999)), EBONY, 'and Ebony on a random piece');
  const armourRolls = seededRng(0xdaed);
  let plate = 0;
  for (let i = 0; i < 5000; i++) {
    const material = randomArmorMaterial(45, armourRolls);
    assert.notEqual(material, PLATE + DAEDRIC);
    if (material === PLATE + EBONY) plate++;
  }
  assert.ok(plate > 0, 'Ebony plate still drops');
  assert.equal(randomArmorMaterialWithDaedric(30, always(0.999)), PLATE + DAEDRIC, 'a named reward\'s plate may be Daedric');
});

test('loot piles, bodies and event spoils at level 60: no Daedric weapon or armour, Ebony still among them (mutants: the clamp unasked)', () => {
  const rolls = seededRng(0x5eed);
  let ebony = 0;
  for (let i = 0; i < 3000; i++) {
    for (const piece of [createRandomWeapon(60, rolls), createRandomArmor(60, rolls), spoilsBase(60, rolls)]) {
      assert.ok(!isDaedric(piece), `${piece.group} ${piece.templateIndex} rolled Daedric`);
      if (piece.material === EBONY || piece.material === PLATE + EBONY) ebony++;
    }
  }
  assert.ok(ebony > 0, 'Ebony is the top a random piece reaches');
});

test('Unleveled Loot: its roll never gives Daedric, its top tier and a Mods pane switch to Daedric alike; a Daedra\'s drop is Ebony; an Orc\'s switched to Daedric is Ebony too (mutants: the override unclamped; a drop minted Daedric)', () => {
  _resetUnleveledLoot();
  worldAt(30);
  const everyKeyDaedric = (key) => (key === 'Enabled' ? true : DAEDRIC);
  installUnleveledLoot({ read: everyKeyDaedric });
  try {
    const rolls = seededRng(0xab1e);
    for (let i = 0; i < 2000; i++) {
      assert.equal(randomMaterial(30, rolls), EBONY, 'every switch reads Daedric: Ebony');
      assert.notEqual(randomArmorMaterial(30, rolls), PLATE + DAEDRIC);
    }
    const lordLoot = [];
    addDaedric(lordLoot, DAEDRA_LORD, always(0.999), 30);
    assert.deepEqual([lordLoot[0].group, lordLoot[0].material], ['Weapons', EBONY]);
    const lordPlateLoot = [];
    addDaedric(lordPlateLoot, DAEDRA_LORD, inTurn(0.999, 0.2, 0.5, 0.2, 0.999, 0.999), 30);
    assert.deepEqual([lordPlateLoot[0].group, lordPlateLoot[0].material], ['Armor', PLATE + EBONY], 'its plate too');
    setModSetting(UNLEVELED_LOOT_VENDOR, 'Mithril', DAEDRIC); // the level 10 ramp's rung, switched in the Mods pane
    const orcLoot = [];
    addOrcish(orcLoot, ORC_WARLORD, always(0.999), 10);
    assert.equal(orcLoot[0].material, EBONY, 'an Orc\'s ramp metal switched to Daedric is Ebony');
  } finally {
    _resetModSettings();
    uninstallUnleveledLoot();
    setUnleveledLootWorld(savedWorld);
    _resetUnleveledLoot();
  }
});

test('a Daedra Lord\'s drop, measured on a seeded stream: of 30,000 at level 30 about three in ten drop (the mod\'s rate), and every one is Ebony (mutants: a drop minted Daedric; the drop rate moved)', () => {
  _resetUnleveledLoot();
  worldAt(30);
  try {
    const rolls = seededRng(0x5eed);
    const kills = 30000;
    let drops = 0;
    for (let i = 0; i < kills; i++) {
      const lord = makeEnemyEntity(DAEDRA_LORD, ENEMY_BASICS[DAEDRA_LORD], career(), 30, always(0.5));
      lord.items = [];
      unlevelDroppedLoot(lord, { rolls, luck: 50, level: 30 });
      if (!lord.items.length) continue;
      drops++;
      const piece = lord.items[0];
      assert.equal(piece.group === 'Armor' ? piece.material - PLATE : piece.material, EBONY);
    }
    assert.ok(drops / kills > 0.28 && drops / kills < 0.31, `the mod's rate: ${drops} of ${kills}`);
  } finally {
    setUnleveledLootWorld(savedWorld);
    _resetUnleveledLoot();
  }
});

test('the abyss raises an Ebony piece to Orcish and an Orcish one no further (mutants: the remint unrefused)', () => {
  const ebonySword = weaponOfMaterial(WEAPONS_ENUM.Longsword, EBONY);
  const orcishSword = weaponOfMaterial(WEAPONS_ENUM.Longsword, ORCISH);
  const orcishCuirass = armorOfMaterial(ARMOR_ENUM.Cuirass, PLATE + ORCISH, 1);
  const items = [ebonySword, orcishSword, orcishCuirass];
  upgradeAbyssLoot('-', items, [], always(0.999), { level: 30, gender: 'male' });
  assert.deepEqual(
    items.map((item) => item.material),
    [ORCISH, ORCISH, PLATE + ORCISH],
  );
});

test('a named reward may still be Daedric: an Elite Gate lord\'s piece at level 45 is Daedric on some draws (mutants: the named roll clamped)', () => {
  const rolls = seededRng(0x10fd);
  let daedric = 0;
  for (let i = 0; i < 500; i++) if (egLordArm('hound', 45, rolls)?.material === DAEDRIC) daedric++;
  assert.ok(daedric > 0, 'the whole ladder, Daedric included');
});
