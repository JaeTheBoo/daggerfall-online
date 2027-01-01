// An Aetheric piece at the item maker: taken as a Rare is, with its own points, its lines and its name its record's.
// Every fixture is its real producer's: the gate boss's spoils, the Sigil Broker's ware, a raid's thanks.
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

test('the item maker takes an Aetheric piece - the gate boss\'s Regalia, the Broker\'s and a town\'s raid set - by its own points, and leaves its lines and its name alone; one still unknown it refuses', () => {
  setPref('lootRarity', true);
  let seed = 1;
  while (!rollSpoils(seed, 12).pieces.some((p) => p.item.aetheric === 'ruhn-gatecleaver')) seed++;
  const axe = rollSpoils(seed, 12).pieces.find((p) => p.item.aetheric === 'ruhn-gatecleaver').item;
  const ware = brokerStock(20000).find((o) => o.kind === 'regalia').item;
  let raid = null;
  for (let s = 1; s < 5000 && !raid; s++) raid = rollRaidSpoils(s, 12, 1).pieces?.find((p) => p.item?.rarity === 'aetheric')?.item ?? null;
  assert.ok(raid, 'a raid set piece off a real receipt');
  const plain = createWeapon(127, WEAPON_MATERIALS.Daedric);
  for (const it of [axe, ware, raid]) assert.deepEqual(TAB_PAGES.filter((tab) => itemMakerFilter(it, tab)), ['WeaponsAndArmor'], it.name);
  const player = { goldPieces: 10_000_000, items: [axe, ware, raid, plain] };
  const w = new ItemMakerWindow({ player, entity: player, packItems: () => player.items });
  assert.deepEqual(w.items(), [axe, ware, raid, plain]);
  // one not yet identified: refused in words, on the list and on the commit path alike
  const potent = enchantmentSettings('PotentVs', 1);
  const unknown = { ...axe, isIdentified: undefined };
  assert.equal(itemMakerFilter(unknown, 'WeaponsAndArmor'), false);
  assert.deepEqual(enchantDecision(unknown, [potent], [], { gold: 10_000_000 }), { kind: 'refused', text: makerRefusesText() });
  // and one that holds an enchantment the maker never laid
  const foreign = { ...axe, enchantments: [{ type: potent.type, param: potent.param }] };
  assert.equal(itemMakerFilter(foreign, 'WeaponsAndArmor'), false);
  // enchanted as a player does it
  const lines = structuredClone(axe.affixes);
  assert.ok(itemEnchantmentPower(axe) >= potent.enchantCost);
  w._selectItem(axe);
  w._openRename();
  assert.deepEqual([w.renameBox, w.box.rows.map((r) => r.text)], [null, [keepsNameText()]], 'never renamed');
  w.box = null;
  w.itemName = 'Choppy';
  w.powers = [potent];
  w._enchant();
  assert.deepEqual([axe.name, axe.affixes, axe.enchantments.length], ["Ruhn's Gatecleaver", lines, 1]);
  assert.equal(player.goldPieces, 10_000_000 - potent.enchantCost * 10, 'paid as for any piece');
  assert.deepEqual(itemFindings(axe), [], 'lawful');
  assert.equal(itemMakerFilter(axe, 'WeaponsAndArmor'), true, 'and taken again');
  // with loot rarity off the maker is Daggerfall's, and no enchanted piece goes back in
  setPref('lootRarity', false);
  assert.equal(itemMakerFilter(axe, 'WeaponsAndArmor'), false);
  setPref('lootRarity', true);
});

test('the item maker takes every piece with a set bonus: each Aetheric record, and a Magic, a Rare and a Legendary piece with each world set\'s sigil', () => {
  setPref('lootRarity', true);
  const rows = () => [enchantmentSettings('FeatherWeight', -1), enchantmentSettings('BadReactionsFrom', 1)];
  for (const record of AETHERIC_RECORDS) {
    const piece = mintAetheric(record);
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
