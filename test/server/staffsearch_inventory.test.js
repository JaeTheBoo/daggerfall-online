// The panel's Inventories searched by the market's own affix lines (marketAffixLaw.js), a potion named
// as the pack names it (a bottle saved with no name read "(no name)"), and the census finding potions by that word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { saveViewOf, pieceNameOf, carriesAffixes } from '../../server-account/src/staffPlayers.js';
import { findKinds, kindName, censusTally, _forgetCensusForTests } from '../../server-account/src/staffCensus.js';
import { marketAffixesOf } from '../../src/net/marketAffixLaw.js';
import { createPotion } from '../../src/systems/loot/loot.js';
import { POTION_RECIPES, potionRecipeKey } from '../../src/systems/potionRecipes.js';
import { potionRecipeByKey } from '../../src/systems/potions.js';

const KEY = potionRecipeKey(POTION_RECIPES[0].ingredients);
const NAME = potionRecipeByKey(KEY).displayName;

test('a potion saved with no name is named as the pack names it', () => {
  const bottle = createPotion(KEY);
  assert.equal(bottle.name, undefined, 'the mint writes no name (the reason it read "(no name)")');
  assert.equal(pieceNameOf(bottle), `Potion of ${NAME}`);
  assert.equal(pieceNameOf({ ...bottle, potent: 1 }), `Potent Potion of ${NAME}`);
  assert.equal(pieceNameOf({ ...bottle, potionRecipeKey: 1 }), 'Potion of Unknown Powers');
  assert.equal(pieceNameOf({ group: 'MiscItems', templateIndex: 278, potionRecipeKey: KEY }), `Potion recipe: ${NAME}`);
  assert.equal(pieceNameOf({ group: 'Weapons', templateIndex: 120 }), 'Longsword', 'any nameless piece: its template');
  assert.equal(pieceNameOf({ name: 'Brisk\'s Blade', group: 'Weapons', templateIndex: 120 }), 'Brisk\'s Blade', 'its own name first');
  assert.equal(pieceNameOf({}), null);
  const rows = saveViewOf({ items: [bottle, { name: 'Bread', group: 'Food', templateIndex: 9999 }] }).items;
  assert.deepEqual(rows.map((r) => r.name), [`Potion of ${NAME}`, 'Bread']);
});

test('a row carries its affix lines, and the search asks each at least its value, every line required', () => {
  const sword = { name: 'Steel Longsword', group: 'Weapons', templateIndex: 120,
    affixes: [{ id: 'stat', param: 'strength', value: 5 }, { id: 'leech', value: 3 }, { id: 'bad' }] };
  const [row] = saveViewOf({ items: [sword] }).items;
  assert.deepEqual(row.af, [['stat', 'strength', 5], ['leech', null, 3]], 'a line of no value is left out');
  const asked = (/** @type {any[]} */ a) => carriesAffixes(row, marketAffixesOf(a));
  assert.equal(asked([]), true, 'nothing asked, everything matches');
  assert.equal(asked([{ id: 'stat', param: 'strength', min: 5 }]), true);
  assert.equal(asked([{ id: 'stat', param: 'strength', min: 6 }]), false, 'at least its value');
  assert.equal(asked([{ id: 'stat', param: 'agility' }]), false, 'its param too');
  assert.equal(asked([{ id: 'stat', param: 'strength' }, { id: 'leech' }]), true);
  assert.equal(asked([{ id: 'stat', param: 'strength' }, { id: 'leech', min: 4 }]), false, 'every line required');
  assert.equal(carriesAffixes({ name: 'Bread' }, marketAffixesOf([{ id: 'leech' }])), false, 'a piece of no affixes');
});

test('the census finds potions by that word, and names the bottle kind plainly', () => {
  _forgetCensusForTests();
  for (const q of ['pot', 'potion', 'Potions', 'bottle']) assert.equal(findKinds(q)[0]?.kind, 't83', q);
  assert.equal(kindName('t83'), 'Potions, every kind (and empty bottles)');
  assert.ok(findKinds('glass').some((k) => k.kind === 't83' && k.name === kindName('t83')), 'named the same found by its template');
  assert.equal(findKinds('83').filter((k) => k.kind === 't83').length, 1, 'once');
  assert.ok(findKinds('gold').some((k) => k.kind === 'gold'));
  const tally = JSON.parse(/** @type {string} */ (censusTally({ items: [createPotion(KEY), { ...createPotion(KEY), stackCount: 3 }] })));
  assert.equal(tally.t83, 4, 'every potion a save holds is counted as the bottle');
});
