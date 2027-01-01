// What worn armour adds to the magicka of a player's own spells (src/combat/armourSpellCost.js), and the Unburdened
// affix that takes part of it off again: the same on the page and on a game server's record, only while the switch says
// so, and never in a fight with a player, which has numbers of its own. Driven through the real price of a cast.
import { test, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import {
  UNBURDENED_MOST,
  armourSpellCost,
  bodyArmourFamily,
  pieceSpellCost,
} from '../../src/combat/armourSpellCost.js';
import { pvpArmourCast } from '../../src/combat/pvpArmourCasting.js';
import { resetPvpPotions, setPvpFight } from '../../src/combat/pvpPotions.js';
import { armourCostOn, setArmourCostBook } from '../../src/net/armourCostSwitch.js';
import { RECIPES, groupOfRecipe } from '../../src/net/recipeLaw.js';
import { MATERIAL_FAMILY } from '../../src/systems/armorMaterials.js';
import { castRate } from '../../src/systems/castSpeed.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { lootCastCost, wornArmourCost } from '../../src/systems/loot/lootPowers.js';
import { itemSpellCostLine } from '../../src/systems/item/itemInfo.js';
import { mintPiece } from '../../src/systems/smithItems.js';
import { buildCustomSpell } from '../../src/systems/spell/spellMaker.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';

const PROVENANCE = '0123456789abcdef';
/** The seven slots of body armour, each with the plate, Mail and Brigandine pattern worn there. */
const SUIT = Object.freeze({
  ChestArmor: ['cuirass', 'mail-hauberk', 'brigandine-jerkin'],
  LegsArmor: ['greaves', 'mail-chausses', 'brigandine-cuisse'],
  Head: ['helm', 'mail-coif', 'brigandine-helmet'],
  LeftArm: ['lpauldron', 'mail-lspaulder', 'brigandine-lvambrace'],
  RightArm: ['rpauldron', 'mail-rspaulder', 'brigandine-rvambrace'],
  Gloves: ['gauntlets', 'mail-gloves', 'brigandine-gloves'],
  Feet: ['boots', 'mail-sollerets', 'brigandine-boots'],
});
const PLATE = 0,
  MAIL = 1,
  BRIGANDINE = 2;
const BOLT = buildCustomSpell({
  slots: [{ type: 4, subType: 0, settings: { magnitudeBaseLow: 60, magnitudeBaseHigh: 60, magnitudePerLevel: 20 } }],
  rangeType: 2,
  element: 0,
  name: 'Bolt',
});
const made = (/** @type {string} */ recipe) => mintPiece({ recipe, quality: 1, seed: 1 }, PROVENANCE);
/** A caster wearing `pieces`, `[slot, piece]`. @param {any[][]} pieces @param {object} [more] */
function caster(pieces, more = {}) {
  const attributes = ['strength', 'intelligence', 'willpower', 'agility', 'endurance', 'personality', 'speed', 'luck'];
  const entity = {
    isPlayer: true,
    level: 10,
    stats: Object.fromEntries(attributes.map((name) => [name, 50])),
    skills: new Array(35).fill(40),
    items: pieces.map(([, piece]) => piece),
    activeEffects: [],
    ...more,
  };
  for (const [slot, piece] of pieces) equipTableOf(entity)[EQUIP_SLOTS[slot]] = piece;
  return entity;
}
/** A whole suit of one kind and metal, each piece with `affixes`. @param {number} kind @param {string} metal @param {any[]} [affixes] */
const suited = (kind, metal, affixes = []) =>
  caster(Object.entries(SUIT).map(([slot, patterns]) => [slot, { ...made(`${patterns[kind]}:${metal}`), affixes }]));
const priceOf = (/** @type {any} */ entity, options = {}) =>
  calculateCastCost(BOLT, entity, { online: true, ...options }).sp;
const unburdened = (/** @type {number} */ value) => [{ id: 'unburdened', value }];

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  resetPvpPotions();
  setArmourCostBook({ spellCostOpen: () => true });
});
afterEach(() => {
  setArmourCostBook(null);
  resetPvpPotions();
  _resetForTests();
});

test('a piece adds by its kind and never by its metal: plate 3%, Mail half, Brigandine, leather and shields nothing', () => {
  const armour = RECIPES.filter((recipe) => groupOfRecipe(recipe) === 'Armor' && made(recipe.id)?.group === 'Armor');
  assert.ok(armour.length > 200);
  const seen = new Set();
  for (const recipe of armour) {
    const piece = made(recipe.id);
    const shield = [109, 110, 111, 112].includes(piece.templateIndex);
    const expected = shield || /^(leather|brigandine)-/.test(recipe.id) ? 0 : /^mail-/.test(recipe.id) ? 1.5 : 3;
    assert.equal(pieceSpellCost(piece), expected, recipe.id);
    assert.equal(bodyArmourFamily(piece) === null, shield, recipe.id);
    seen.add(expected);
  }
  assert.equal(seen.size, 3);
  assert.equal(bodyArmourFamily(made('cuirass:iron')), MATERIAL_FAMILY.Plate);
  assert.equal(pieceSpellCost({ group: 'Weapons', templateIndex: 120, material: 0x0200 }), 0);
  assert.equal(pieceSpellCost(null), 0, 'an empty place of the equip table');
});

test('a spell costs 21% more in full plate and 10.5% more in full Mail, in any metal, and casts as fast', () => {
  const bare = priceOf(caster([]));
  assert.ok(bare > 100, `a price wide enough to tell the shares apart: ${bare}`);
  for (const metal of ['iron', 'ebony', 'daedric']) {
    assert.equal(priceOf(suited(PLATE, metal)), Math.round(bare * 1.21), `${metal} plate`);
    assert.equal(priceOf(suited(MAIL, metal)), Math.round(bare * 1.105), `${metal} Mail`);
    assert.equal(priceOf(suited(BRIGANDINE, metal)), bare, `${metal} Brigandine`);
  }
  const shielded = caster([
    ['ChestArmor', made('cuirass:iron')],
    ['LeftHand', made('kiteshield:iron')],
  ]);
  assert.equal(wornArmourCost(shielded), 3, 'the shield adds nothing');
  assert.equal(castRate(suited(PLATE, 'iron')), 1);
});

test('Unburdened takes its share off what the armour adds, three quarters at most, so plate never costs what leather does', () => {
  const bare = priceOf(caster([]));
  const three = suited(PLATE, 'steel');
  for (const slot of ['ChestArmor', 'LegsArmor', 'Head'])
    equipTableOf(three)[EQUIP_SLOTS[slot]].affixes = unburdened(20);
  assert.ok(Math.abs(wornArmourCost(three) - 8.4) < 1e-9, `three Rare pieces of 20%: ${wornArmourCost(three)}`);
  assert.equal(priceOf(three), Math.round(bare * 1.084));
  const all = suited(PLATE, 'steel', unburdened(40));
  assert.equal(wornArmourCost(all), 21 * (1 - UNBURDENED_MOST / 100), 'seven of 40%: held to the most');
  assert.ok(priceOf(all) > bare);
  assert.equal(armourSpellCost([], 40), 0, 'nothing worn: nothing to take off');
  assert.equal(armourSpellCost([made('cuirass:iron')], 100), 0.75);
  setPref('lootRarity', false);
  assert.equal(wornArmourCost(all), 21, 'the armour adds whatever the loot switch; the affix reads it');
});

test("a spell-cost affix takes its share off the dearer price, and a trade-off's price comes after", () => {
  const plate = suited(PLATE, 'iron');
  const ring = { group: 'Jewellery', templateIndex: 135, affixes: [{ id: 'focus', value: 10 }] };
  equipTableOf(plate)[EQUIP_SLOTS.Ring0] = ring;
  assert.ok(Math.abs(lootCastCost(plate, 1000) - 1089) < 1e-9, '1000 and 21%, less 10%');
});

test("the cost is a player's own: a foe's cast, a peer's body and an item's cast pay none, and a server's record pays as its page", () => {
  const bare = priceOf(caster([]));
  const plate = suited(PLATE, 'iron');
  assert.equal(priceOf(plate, { portMods: false }), bare, "a foe's cast, priced on the player");
  assert.equal(priceOf({ ...plate, peer: true }), bare, "a peer's stand-in");
  assert.equal(
    priceOf({ ...plate, peer: true, servedPlayer: true }),
    Math.round(bare * 1.21),
    "a game server's record",
  );
  assert.equal(priceOf({ ...plate, isPlayer: false }), bare);
  assert.deepEqual([plate, { ...plate, peer: true }].map(wornArmourCost), [21, 0], "nor is a peer's armour counted");
});

test('with the switch off, before its first word and offline armour adds nothing, and no card says it does', () => {
  const plate = suited(PLATE, 'iron');
  const bare = priceOf(caster([]));
  assert.equal(itemSpellCostLine(made('cuirass:iron')), '+3%');
  assert.equal(itemSpellCostLine(made('mail-hauberk:iron')), '+1.5%');
  assert.equal(itemSpellCostLine(made('brigandine-jerkin:iron')), null);
  assert.equal(itemSpellCostLine(made('kiteshield:iron')), null);
  for (const book of [null, { spellCostOpen: () => false }]) {
    setArmourCostBook(book);
    assert.equal(armourCostOn(), false);
    assert.equal(priceOf(plate), bare);
    assert.equal(wornArmourCost(plate), 0);
    assert.equal(itemSpellCostLine(made('cuirass:iron')), null);
  }
});

test('in a fight with a player the duel numbers stand alone, and Unburdened takes nothing off them', () => {
  const bare = priceOf(caster([]));
  const plate = suited(PLATE, 'iron', unburdened(40));
  setPvpFight(true);
  assert.deepEqual(pvpArmourCast(plate), { cost: 42, slow: 21 });
  assert.equal(wornArmourCost(plate), 0);
  assert.equal(priceOf(plate), Math.round(bare * 1.42));
  setPvpFight(false);
  assert.equal(priceOf(plate), Math.round(bare * 1.0525));
});
