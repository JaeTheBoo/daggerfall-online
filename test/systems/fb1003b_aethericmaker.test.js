// An Aetheric piece at the item maker: armour and a shield are taken as a Rare is, with their own points, their lines and
// name their record's; a weapon never is. Every fixture is its real producer's: the gate boss's spoils, the Sigil
// Broker's ware, a raid's thanks.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPref } from '../../src/systems/uiPrefs.js';
import { rollSpoils } from '../../src/systems/gate/gateSpoils.js';
import { rollRaidSpoils } from '../../src/systems/raidSpoils.js';
import { brokerStock } from '../../src/systems/sigil/sigilBroker.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPON_MATERIALS } from '../../src/characters/weapons.js';
import { ItemMakerWindow, itemMakerFilter, TAB_PAGES } from '../../src/ui/item/itemMakerWindow.js';
import { applyEnchantments, enchantDecision, itemEnchantmentPower, keepsNameText, keptEnchantments, makerRefusesText } from '../../src/systems/enchanting.js';
import { applyRarity, rarityOf } from '../../src/systems/loot/lootRarity.js';
import { AETHERIC_RECORDS, mintAetheric } from '../../src/systems/aetheric.js';
import { WORLD_SET_IDS } from '../../src/systems/sigil/sigilSets.js';
import { rollSigil } from '../../src/systems/sigil/sigil.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { enchantmentSettings } from '../../src/systems/enchantmentCatalogue.js';

test('the item maker takes Aetheric armour - the gate boss\'s Regalia, the Broker\'s and a town\'s raid set - by its own points, and leaves its lines and its name alone; one still unknown, and a weapon, it refuses', () => {
  setPref('lootRarity', true);
  const isArmour = (item) => item?.rarity === 'aetheric' && item.group === 'Armor';
  const firstOf = (roll, wanted) => Array.from({ length: 5000 }, (_, at) => at + 1).reduce((got, seed) => got ?? roll(seed).pieces?.find((p) => wanted(p.item))?.item ?? null, null);
  const axe = firstOf((seed) => rollSpoils(seed, 12), (item) => item?.aetheric === 'ruhn-gatecleaver');
  const plate = firstOf((seed) => rollSpoils(seed, 12), (item) => item?.aetheric === 'ruhn-warden-plate');
  const raid = firstOf((seed) => rollRaidSpoils(seed, 12, 1), isArmour);
  const ware = Array.from({ length: 50 }, (_, at) => brokerStock(20000 + at).find((o) => o.kind === 'regalia')?.item).find(isArmour);
  assert.ok(axe && plate && raid && ware, 'each off a real receipt');
  const plain = createWeapon(127, WEAPON_MATERIALS.Daedric);
  for (const it of [plate, ware, raid]) assert.deepEqual(TAB_PAGES.filter((tab) => itemMakerFilter(it, tab)), ['WeaponsAndArmor'], it.name);
  const player = { goldPieces: 10_000_000, items: [axe, plate, ware, raid, plain] };
  const w = new ItemMakerWindow({ player, entity: player, packItems: () => player.items });
  assert.deepEqual(w.items(), [plate, ware, raid, plain], 'the axe is not on the list');
  // a weapon, and a piece not yet identified: refused in words on the commit path too
  const potent = enchantmentSettings('FeatherWeight', -1);
  assert.deepEqual(enchantDecision(axe, [potent], [], { gold: 10_000_000 }), { kind: 'refused', text: makerRefusesText() });
  const unknown = { ...plate, isIdentified: undefined };
  assert.equal(itemMakerFilter(unknown, 'WeaponsAndArmor'), false);
  assert.deepEqual(enchantDecision(unknown, [potent], [], { gold: 10_000_000 }), { kind: 'refused', text: makerRefusesText() });
  // and one that holds an enchantment the maker never laid
  const foreign = { ...plate, enchantments: [{ type: potent.type, param: potent.param }] };
  assert.equal(itemMakerFilter(foreign, 'WeaponsAndArmor'), false);
  // enchanted as a player does it
  const lines = structuredClone(plate.affixes);
  assert.ok(itemEnchantmentPower(plate) >= potent.enchantCost);
  w._selectItem(plate);
  w._openRename();
  assert.deepEqual([w.renameBox, w.box.rows.map((r) => r.text)], [null, [keepsNameText()]], 'never renamed');
  w.box = null;
  w.itemName = 'Choppy';
  w.powers = [potent];
  w._enchant();
  assert.deepEqual([plate.name, plate.affixes, plate.enchantments.length], ["Ruhn's Warden-Plate", lines, 1]);
  assert.equal(player.goldPieces, 10_000_000 - potent.enchantCost * 10, 'paid as for any piece');
  assert.deepEqual(itemFindings(plate), [], 'lawful');
  assert.equal(itemMakerFilter(plate, 'WeaponsAndArmor'), true, 'and taken again');
  // with loot rarity off the maker is Daggerfall's, and no enchanted piece goes back in
  setPref('lootRarity', false);
  assert.equal(itemMakerFilter(plate, 'WeaponsAndArmor'), false);
  setPref('lootRarity', true);
});

test('the item maker takes every Aetheric record\'s armour and shield and no Aetheric weapon, and a Magic, a Rare and a Legendary weapon with each world set\'s sigil', () => {
  setPref('lootRarity', true);
  const rows = () => [enchantmentSettings('FeatherWeight', -1), enchantmentSettings('BadReactionsFrom', 1)];
  for (const record of AETHERIC_RECORDS) {
    const piece = mintAetheric(record);
    if (record.group === 'Weapons') {
      assert.deepEqual([keptEnchantments(piece), itemMakerFilter(piece, 'WeaponsAndArmor')], [null, false], record.id);
      continue;
    }
    assert.deepEqual(keptEnchantments(piece), [], record.id);
    applyEnchantments(piece, rows());
    assert.deepEqual([piece.name, itemFindings(piece)], [record.name, []], record.id);
  }
  const roll = seededRolls('a piece with a set\'s sigil');
  for (const set of WORLD_SET_IDS)
    for (const tier of ['magic', 'rare', 'legendary']) {
      const piece = applyRarity(createWeapon(120, WEAPON_MATERIALS.Daedric), tier, roll);
      Object.assign(piece, { isIdentified: true, sigil: { ...rollSigil(tier, 1, () => 0), set } });
      assert.equal(rarityOf(piece), tier);
      assert.equal(itemMakerFilter(piece, 'WeaponsAndArmor'), true, `${set} ${tier}`);
      applyEnchantments(piece, [...keptEnchantments(piece), ...rows()]);
      assert.deepEqual(itemFindings(piece), [], `${set} ${tier}, enchanted`);
    }
});
