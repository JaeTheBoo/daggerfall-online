// The item maker's rows on an Aetheric piece by the item law: lawful on armour and shields, and on the four weapons the
// maker once took, held to the maker's own law; on any other weapon, and any other enchantment, a finding. The pieces are
// the real producers': aetheric.js mintAetheric, and enchanting.js applyEnchantments, the item maker's write.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { itemFindings, lawfulItem, ITEM_LAW_VERSION } from '../../../src/systems/item/itemLaw.js';
import { AETHERIC_RECORDS, mintAetheric, REGALIA, RAID_SET_PIECES } from '../../../src/systems/aetheric.js';
import { applyEnchantments } from '../../../src/systems/enchanting.js';
import { enchantmentSettings } from '../../../src/systems/enchantmentCatalogue.js';

const copy = (v) => JSON.parse(JSON.stringify(v));
/** A piece of record `r` as the item maker left it: a row any piece takes and a drawback that pays for it (a raiding
 *  party's pauldrons and greaves have the power of 50 and 62 - the maker's budget, which the piece is held to). */
const enchanted = (r, rows = [enchantmentSettings('FeatherWeight', -1), enchantmentSettings('BadReactionsFrom', 1)]) => {
  const item = mintAetheric(r);
  applyEnchantments(item, rows);
  return item;
};
/** The Aetheric weapons the item maker took before, by record. */
const ONCE_TAKEN = ['ruhn-gatecleaver', 'oath-longsword', 'thieftaker-saber', 'orcsbane-mace'];
test('MAKER-KEPT: Aetheric armour, a shield and a weapon the maker once took, enchanted, carry no finding in the save or on the market (mutant: the maker\'s rows refused)', () => {
  assert.equal(ITEM_LAW_VERSION, 19);
  assert.deepEqual([...REGALIA, ...RAID_SET_PIECES].filter((r) => r.group === 'Weapons').map((r) => r.id), ONCE_TAKEN);
  for (const r of AETHERIC_RECORDS) {
    if (r.group === 'Weapons' && !ONCE_TAKEN.includes(r.id)) {
      assert.deepEqual([itemFindings(mintAetheric(r)), itemFindings(enchanted(r))], [[], ['aetheric', 'enchantments']], `${r.id}: no maker took it`);
      continue;
    }
    assert.deepEqual(itemFindings(mintAetheric(r)), [], `${r.id}: fresh`);
    const item = enchanted(r);
    assert.ok(item.enchantments.length && item.enchantments.every((e) => e.enchantCost !== undefined), `${r.id}: the maker's rows`);
    assert.deepEqual(itemFindings(item), [], `${r.id}: enchanted`);
    assert.deepEqual(itemFindings(copy(item)), [], `${r.id}: as it rides the wire`);
    assert.equal(lawfulItem(item), true, `${r.id}: the market takes it`);
  }
});

test('MAKER-KEPT: what the law caught it still catches - a row no maker laid, the maker\'s law broken, a roll\'s mark (mutant: a found row kept)', () => {
  const cleaver = REGALIA.find((r) => r.id === 'ruhn-gatecleaver');
  assert.deepEqual(itemFindings(enchanted(cleaver, [enchantmentSettings('PotentVs', 1)])), [], 'the Gatecleaver as the report\'s: a weapon\'s row, kept');
  const own = enchanted(cleaver);
  own.enchantments = [{ type: own.enchantments[0].type, param: own.enchantments[0].param }];
  assert.deepEqual(itemFindings(own), ['aetheric', 'enchantments'], 'a row no maker laid (no enchantCost)');
  const mixed = enchanted(cleaver);
  mixed.enchantments.push({ type: mixed.enchantments[0].type, param: 2 });
  assert.ok(itemFindings(mixed).includes('aetheric'), 'a found row beside the maker\'s');
  const twice = enchanted(cleaver, [enchantmentSettings('PotentVs', 1), enchantmentSettings('PotentVs', 1)]);
  assert.deepEqual(itemFindings(twice), ['enchantments'], 'one of a kind where the kind allows one - the maker\'s law, held on a kept piece');
  const over = enchanted(cleaver, Array.from({ length: 10 }, (_, i) => enchantmentSettings('RegensHealth', i % 3)));
  assert.ok(itemFindings(over).includes('enchantments'), 'past the piece\'s power, or past a kind\'s one');
  const plate = REGALIA.find((r) => r.group === 'Armor');
  const shield = enchanted(plate, [enchantmentSettings('PotentVs', 1)]);
  assert.deepEqual(itemFindings(shield), ['enchantments'], 'a weapon\'s effect on armour');
  const marked = enchanted(cleaver);
  marked.exalted = true;
  assert.deepEqual(itemFindings(marked), ['aetheric'], 'a roll\'s mark on a record');
  const forged = enchanted(cleaver);
  forged.sigil = { ...forged.sigil, set: 'oath' };
  assert.ok(itemFindings(forged).includes('aetheric'), 'its record\'s set moved');
  const thin = enchanted(plate, [enchantmentSettings('FeatherWeight', -1)]);
  const pauldron = enchanted(RAID_SET_PIECES.find((r) => r.id === 'oath-right-pauldron'), [enchantmentSettings('FeatherWeight', -1)]);
  assert.deepEqual([itemFindings(thin), itemFindings(pauldron)], [[], ['enchantments']], 'the maker\'s budget: 100 on Ruhn\'s plate fits, on a raider\'s pauldron (50) it does not');
});

test('MAKER-KEPT: migration 0123 reads the era\'s templates - exactly the templates its records stand on (mutant: a template dropped)', () => {
  const sql = readFileSync(new URL('../../../server-account/migrations/0123_maker_kept.sql', import.meta.url), 'utf8');
  const lists = [...sql.matchAll(/'\$\.t'\) IN \(([\d, ]+)\)/g)].map((m) => m[1].split(',').map(Number));
  const want = [...new Set([...REGALIA, ...RAID_SET_PIECES].map((r) => r.templateIndex))].sort((a, b) => a - b);
  assert.deepEqual(lists, [want, want], 'the lift\'s two statements, the same templates');
});
