// The page's side of a power the game server rolls (game-server/src/seatPowers.js). A foe's blow the server rolled
// at the player (scenes/gsFoesHost.js servedRoll) is marked so, and the thorns worn pay it back on the server alone;
// the page's own foe's blow is paid back here, as it always was. The loot's follow-ups are one function the page's
// strike and the server's both call.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import * as LP from '../../src/systems/loot/lootPowers.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { setStruck, _resetSetPowersForTests, _setSetPowersClockForTests } from '../../src/systems/sigil/sigilSetPowers.js';
import { hurtPlayer } from '../../src/characters/playerEntity.js';
import { setPlayerDoor } from '../../src/systems/playerDoor.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { servedRoll } from '../../src/scenes/gsFoesHost.js';
import { setSigilOnline, setSigilRenown, _resetSigilForTests } from '../../src/systems/sigil/sigil.js';
import { _resetSigilSetsForTests } from '../../src/systems/sigil/sigilSets.js';

_setSetPowersClockForTests(() => 0);
const fresh = () => {
  _resetForTests();
  setPref('lootRarity', true);
  LP._resetLootPowersForTests();
  _resetSetPowersForTests();
  _resetSigilForTests();
  _resetSigilSetsForTests();
  setPlayerDoor(null);
};
const stats = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 });
const player = () => ({ isPlayer: true, items: [], stats: stats(), skills: new Array(35).fill(30), level: 20, career: {}, activeEffects: [], health: 1000, maxHealth: 1000, magicka: 0, maxMagicka: 1000 });
const plate = (t, affixes) => Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { rarity: 'rare', affixes });
const wear = (e, it) => (e.items.push(it), equipItem(e, it), it);
const foe = () => ({ entity: { health: 300, maxHealth: 300, careerIndex: 0, career: {}, items: [], activeEffects: [] }, dead: false, ai: { feet: [1, 0, 0] } });
function door(foes) {
  const hurts = [];
  setPlayerDoor({ foes: () => foes.filter((f) => !f.dead), feet: () => [0, 0, 0], hurtFoe: (f, n) => hurts.push(n), castOnPlayer: () => {}, player: () => null });
  return hurts;
}

test('served powers: a foe\'s blow the game server rolled pays no thorns back on the page - the server pays them - and the page\'s own foe\'s blow does', () => {
  fresh();
  const me = player();
  wear(me, plate(102, [{ id: 'thorns', value: 6 }]));
  const f = foe();
  const hurts = door([f]);
  me.health = me.maxHealth;
  const dmg = servedRoll({ dmg: 40, mh: [], pt: null, bp: -1 }).calculateAttackDamage(f.entity, me);
  hurtPlayer(me, dmg);
  assert.ok(me.health < me.maxHealth, 'the blow took health');
  assert.deepEqual(hurts, [], 'the server\'s blow: nothing paid back here');
  me.health = me.maxHealth;
  setStruck(f.entity, me, 40);
  hurtPlayer(me, 40);
  assert.deepEqual(hurts, [14], 'the page\'s own foe\'s blow: 35% of it back, here');
});

test('served powers: the page\'s strike rolls the loot\'s follow-ups through the one function the server calls', () => {
  fresh();
  const me = player();
  const rec = LR.legendaryById('gauntlets-of-the-rose');
  wear(me, Object.assign(LR.applyRarity(mintCondition({ group: rec.group, templateIndex: rec.templates[0], name: 'X', flags: 0 }), 'legendary', () => 0.5, [rec]), { isIdentified: true }));
  const f = foe();
  const hurts = door([f]);
  LP.lootFollowUps(me, f.entity, 20, null, null);
  const viaStrike = [...hurts];
  assert.deepEqual(viaStrike, [10], 'Open Hand: a bare fist strikes again for half');
  hurts.length = 0;
  LP.lootStrike(me, f.entity, 20, null, null);
  assert.deepEqual(hurts, viaStrike, 'the strike\'s follow-ups are the function\'s');
  LP.lootFollowUps({ ...me, isPlayer: false }, f.entity, 20, null, null);
  assert.deepEqual(hurts, viaStrike, 'none for a body that is no player\'s own');
});

test('served powers: Spite of the Spurned pays nothing back on the page for a blow the server rolled, and its share for the page\'s own foe\'s', () => {
  fresh();
  setSigilOnline(true);
  setSigilRenown(1);
  const me = player();
  for (const t of [107, 106, 105, 102]) wear(me, Object.assign(mintCondition({ group: 'Armor', templateIndex: t, material: ARMOR_MATERIAL.Ebony, flags: 0 }), { sigil: { set: 'malacath', party: 1, xp: 0 } }));
  const f = foe();
  const hurts = door([f]);
  me.health = me.maxHealth;
  hurtPlayer(me, servedRoll({ dmg: 80, mh: [], pt: null, bp: -1 }).calculateAttackDamage(f.entity, me));
  assert.deepEqual(hurts, [], 'the server pays it');
  me.health = me.maxHealth;
  setStruck(f.entity, me, 80);
  hurtPlayer(me, 80);
  assert.deepEqual(hurts, [8], 'a tenth of the page\'s own foe\'s blow');
});
