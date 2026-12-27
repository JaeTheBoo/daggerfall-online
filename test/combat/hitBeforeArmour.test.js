// How much larger a blow was before the struck body's armour cut it (combat/hitBeforeArmour.js): what the loot's thorns
// answer. The overhaul notes its cut, the stock core notes none, and every way a blow reaches the player carries it.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { noteArmourCut, beforeArmourTimes } from '../../src/combat/hitBeforeArmour.js';
import { calculateAttackDamage, registerPlayerStruckListener, registerFormulaOverride } from '../../src/combat/formulas.js';
import { pcaaoAttackDamage, pcaaoModules } from '../../src/combat/pcaao.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { equipItem } from '../../src/systems/equip.js';
import { setStruck, heldPlayerBlow, remarkPlayerBlow, registerPlayerBlowLanded } from '../../src/systems/sigil/sigilSetPowers.js';
import { hurtPlayer } from '../../src/characters/playerEntity.js';

const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
const FULL_PLATE = [102, 103, 104, 105, 106, 107, 108];
/** A player in full Ebony plate, or in nothing. */
function player(armoured) {
  const entity = { isPlayer: true, level: 20, items: [], stats: { ...STATS }, skills: new Array(35).fill(0), career: {}, activeEffects: [], health: 1000, maxHealth: 1000, armorValues: new Array(7).fill(100) };
  for (const templateIndex of armoured ? FULL_PLATE : []) {
    const plate = mintCondition({ group: 'Armor', templateIndex, material: ARMOR_MATERIAL.Ebony, flags: 0 });
    entity.items.push(plate);
    equipItem(entity, plate);
  }
  return entity;
}
const foe = () => ({ isPlayer: false, isClass: false, level: 20, stats: { ...STATS }, skills: 120, career: {}, items: [], activeEffects: [], armorValues: new Array(7).fill(50), basics: { minDamage: 60, maxDamage: 60 }, health: 500, maxHealth: 500 });
const landing = () => ({ rolls: () => 0.5, dfRand: () => 0 });

test('hit before armour: the share is what went in over what came out, never under one', () => {
  const noted = (before, after) => {
    const notes = {};
    noteArmourCut(notes, before, after);
    return beforeArmourTimes(notes);
  };
  assert.deepEqual([noted(40, 10), noted(10, 10), noted(10, 12), noted(10, 0)], [4, 1, 1, 1]);
  assert.deepEqual([null, undefined, {}].map(beforeArmourTimes), [1, 1, 1]);
  noteArmourCut(null, 40, 10);
});

test('hit before armour: the overhaul notes what plate took off a foe’s blow, and nothing for a bare body', () => {
  const modules = pcaaoModules(() => false, () => undefined);
  const blow = (armoured) => {
    const notes = {};
    const damage = pcaaoAttackDamage(foe(), player(armoured), { ...landing(), modules, notes });
    return { damage, notes };
  };
  const bare = blow(false), plated = blow(true);
  assert.ok(plated.damage < bare.damage, `plate cuts it: ${plated.damage} of ${bare.damage}`);
  assert.equal(beforeArmourTimes(bare.notes), 1);
  assert.equal(Math.round(plated.damage * beforeArmourTimes(plated.notes)), bare.damage, 'the hit is the bare body’s');
});

test('hit before armour: the struck listeners, a blow held back and the door’s listeners all carry it', (t) => {
  const me = player(false), rat = foe();
  let told = null;
  registerPlayerStruckListener('test:before', (_attacker, _target, _damage, armourTimes) => { told = armourTimes; });
  registerFormulaOverride('calculateAttackDamage', (_attacker, _target, { notes }) => {
    noteArmourCut(notes, 30, 10);
    return 10;
  });
  const landed = [];
  registerPlayerBlowLanded('test:before', (_entity, _attacker, took, _served, armourTimes) => landed.push([took, armourTimes]));
  t.after(() => {
    registerPlayerStruckListener('test:before', null);
    registerFormulaOverride('calculateAttackDamage', null);
    registerPlayerBlowLanded('test:before', null);
  });
  assert.equal(calculateAttackDamage(rat, me, landing()), 10);
  assert.equal(told, 3);
  hurtPlayer(me, 10);
  setStruck(rat, me, 10, 3);
  const held = heldPlayerBlow();
  assert.deepEqual(held, { attacker: rat, armourTimes: 3 });
  setStruck(rat, me, 0);
  remarkPlayerBlow(held);
  hurtPlayer(me, 10);
  assert.deepEqual(landed, [[10, 3], [10, 3]], 'as it was rolled, and as it was held and marked again');
});
