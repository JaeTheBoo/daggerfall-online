// The game server rolls a blow through the combat mods an online page rolls it through. The world's tick installs
// PCAAO's overrides when a room imports it, and they read the switches here. The server keeps no store, so each
// switch reads its shipped default; online, the lane owns PCAAO, Roleplay Realism and Meaner Monsters whole, at
// their shipped defaults too. This file runs alone, so no other file's pinned formula stands in the way.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../game-server/src/foes.js';
import { formulaOverride } from '../../src/combat/formulas.js';
import { PCAAO_VENDOR, pcaaoModules } from '../../src/combat/pcaao.js';
import { RR_VENDOR } from '../../src/systems/roleplayRealism/rrRealism.js';
import { MEANER_MONSTERS_VENDOR } from '../../src/characters/meanerMonsters.js';
import { MOD_SETTINGS, modSetting, modSettingIfDeclared, onlineModSetting } from '../../src/systems/modSettings.js';

const ONLINE = '?online';
/** A switch as the online page reads it: the room's, where the room owns it, else the page's own. */
const online = (vendor, key) => onlineModSetting(vendor, key, ONLINE) ?? modSettingIfDeclared(vendor, key);

test('pcaao on the server: a room\'s import stands the overrides, so the server\'s rolls take the overhaul\'s core and its archery', () => {
  for (const name of ['calculateAttackDamage', 'damageModifier', 'damageEquipment', 'adjustWeaponHitChanceMod', 'adjustWeaponAttackDamage']) {
    assert.equal(typeof formulaOverride(name), 'function', name);
  }
});

test('pcaao on the server: every switch of the mods a roll reads is the one the online page reads, so the two roll alike', () => {
  for (const vendor of [PCAAO_VENDOR, RR_VENDOR, MEANER_MONSTERS_VENDOR]) {
    assert.ok(MOD_SETTINGS[vendor], `${vendor} is declared`);
    for (const key of Object.keys(MOD_SETTINGS[vendor].keys)) {
      const room = onlineModSetting(vendor, key, ONLINE);
      if (room === undefined) continue;   // a key each page keeps (Roleplay Realism's residents): looks, not rolls
      // the judge's alone: it judges every act as the online page (actVerdict.js asOnlinePage), and no blow reads it
      if (vendor === RR_VENDOR && key === 'RefinedTraining.intensiveTraining') continue;
      assert.deepEqual(modSetting(vendor, key), room, `${vendor}.${key}`);
    }
  }
  const page = pcaaoModules((key) => online(PCAAO_VENDOR, key), online);
  assert.deepEqual(pcaaoModules(), page, 'the switches the overrides read');
  assert.equal(page.armorHitFormulaRedone, true, 'online, the overhaul\'s core rolls');
  assert.equal(page.rolePlayRealismArchery, true, 'and the draw bends a bow\'s blow');
});
