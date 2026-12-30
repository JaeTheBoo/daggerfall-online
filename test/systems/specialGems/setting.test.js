// Setting a special gem (src/systems/specialGems/): which piece takes which gem, what refuses one, what a socket's word
// holds, and what each gem's card says. Then the Unknown Gem of an elite or a champion (leaderGem.js).
import '../../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { SPECIAL_GEMS, specialGemOf } from '../../../src/net/specialGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../../src/net/gemVeins.js';
import { unknownGemTypeOf } from '../../../src/net/unknownGemLaw.js';
import { createWeapon } from '../../../src/combat/enemyEquipment.js';
import { techniqueById } from '../../../src/combat/technique/techniqueRoster.js';
import { mintSpecialGem } from '../../../src/systems/gems.js';
import { mintCondition, setItemFields } from '../../../src/systems/item/itemTemplates.js';
import { setRealmLocked } from '../../../src/systems/item/itemBound.js';
import { setLocked } from '../../../src/systems/item/itemLock.js';
import { LOOT_RARITY_KEY } from '../../../src/systems/loot/lootRarity.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { BRANDS, MINDS, gemFitProblem, isGemsPiece, validSetGems } from '../../../src/systems/specialGems/gemFit.js';
import { LEADER_GEM_CHANCE, leaderGem } from '../../../src/systems/specialGems/leaderGem.js';
import { readSetGem, setGemValue, setGemsIn } from '../../../src/systems/specialGems/setGems.js';
import { setSpecialGem, specialGemHomes, specialGemsFor } from '../../../src/systems/specialGems/specialGemSet.js';
import {
  gemSetRefused,
  lostGemLines,
  setGemText,
  specialGemLines,
  specialGemsLostLines,
} from '../../../src/systems/specialGems/specialGemWords.js';
import { gemOfEffect, setGems } from '../../specialGemPieces.mjs';
import { freshRecord } from '../../gemRecords.mjs';

const IRON = 1;
const LONGSWORD = 120;
const LONG_BOW = 130;
const HAND_WRAPS = 563;
const CUIRASS = 102;
const GAUNTLETS = 103;
const ROUND_SHIELD = 110;
const RING = 135;
const EMPTY = 'empty';

const open = (count) => ({ rarity: 'rare', isIdentified: true, sockets: Array(count).fill(EMPTY) });
const weapon = (template, count = 2) => Object.assign(createWeapon(template, IRON), open(count));
const armour = (template, count = 1) =>
  Object.assign(
    mintCondition(setItemFields({ group: 'Armor', templateIndex: template, material: 0x0200, flags: 0 })),
    open(count),
  );
const ring = () => Object.assign(mintCondition({ group: 'Jewellery', templateIndex: RING, flags: 0 }), open(1));
const loose = (effect) => mintSpecialGem(gemOfEffect(effect).id, freshRecord());
const fits = (piece, effect) => isGemsPiece(piece, gemOfEffect(effect));

afterEach(() => setPref(LOOT_RARITY_KEY, true));

test('each kind of gem goes in its own kind of piece: weapons and Hand Wraps, armor, accessories, and the shield gems only in a shield', () => {
  const pieces = {
    weapon: weapon(LONGSWORD),
    wraps: weapon(HAND_WRAPS),
    armour: armour(CUIRASS),
    shield: armour(ROUND_SHIELD),
    accessory: ring(),
  };
  const taken = (gem) => Object.keys(pieces).filter((name) => isGemsPiece(pieces[name], gem));
  for (const gem of SPECIAL_GEMS.filter(({ type }) => type !== 'technique')) {
    const right = {
      weapon: ['weapon', 'wraps'],
      armour: gem.isForShield ? ['shield'] : ['armour', 'shield'],
      accessory: ['accessory'],
    };
    assert.deepEqual(taken(gem), right[gem.type], gem.name);
  }
  assert.equal(isGemsPiece({ group: 'Books', templateIndex: 277 }, gemOfEffect('firebrand')), false);
});

test("a technique gem goes in a weapon of the technique's own kind, and in Gauntlets when bare hands know it", () => {
  const families = { [LONGSWORD]: 'longBlade', [LONG_BOW]: 'archery', [HAND_WRAPS]: 'handToHand' };
  for (const gem of SPECIAL_GEMS.filter(({ type }) => type === 'technique')) {
    const known = techniqueById(gem.effect)?.families ?? [];
    for (const [template, family] of Object.entries(families))
      assert.equal(isGemsPiece(weapon(Number(template)), gem), known.includes(family), `${gem.name} ${family}`);
    assert.equal(isGemsPiece(armour(GAUNTLETS), gem), known.includes('handToHand'), `${gem.name} Gauntlets`);
    assert.equal(isGemsPiece(armour(CUIRASS), gem), false);
  }
});

test('a piece holds a gem once, a weapon one Brand, one Mind and one technique, its own technique counted', () => {
  const problem = (held, effect, piece = weapon(LONGSWORD, 3)) =>
    gemFitProblem(setGems(piece, held), gemOfEffect(effect));
  assert.equal(problem(['firebrand'], 'firebrand'), 'same');
  assert.equal(problem(['firebrand'], 'frostbrand'), 'brand');
  assert.equal(problem(['mindOfFire'], 'mindOfVenom'), 'mind');
  assert.equal(problem(['firebrand'], 'mindOfFire'), null, 'a Brand and a Mind go together');
  const [first, second] = SPECIAL_GEMS.filter((gem) => gem.type === 'technique' && fits(weapon(LONGSWORD), gem.effect));
  assert.equal(problem([first.effect], second.effect), 'technique');
  const found = Object.assign(weapon(LONGSWORD), { affixes: [{ id: 'technique', value: 'cleave' }] });
  assert.equal(gemFitProblem(found, first), 'technique');
  assert.equal(gemFitProblem(found, gemOfEffect('firebrand')), null);
  assert.equal(gemFitProblem(ring(), gemOfEffect('firebrand')), 'fit');
  assert.deepEqual(
    [BRANDS, MINDS].flat().filter((effect) => gemOfEffect(effect).type !== 'weapon'),
    [],
  );
  const sword = (...effects) => validSetGems(setGems(weapon(LONGSWORD), effects));
  assert.deepEqual([sword('firebrand', 'mindOfFire'), sword('firebrand', 'frostbrand')], [true, false]);
});

test("a set gem leaves the pack for the first empty socket, for good, with its record in the socket's word", () => {
  const sword = Object.assign(weapon(LONGSWORD), { sockets: ['ruby', EMPTY, EMPTY] });
  const gem = loose('firebrand');
  const player = { items: [gem, sword] };
  assert.deepEqual(setSpecialGem(sword, gem, player), { ok: true, id: 'pyrope' });
  assert.deepEqual([sword.sockets, player.items], [['ruby', `pyrope:${gem.provenance}`, EMPTY], [sword]]);
  assert.deepEqual(setGemsIn(sword), [{ gem: specialGemOf(gem), record: gem.provenance, at: 1 }]);
  assert.deepEqual(setSpecialGem(sword, gem, player), { ok: false, reason: 'gone' });
  for (const word of [EMPTY, 'ruby', 'pyrope', 'pyrope:', 'pyrope:12', `no-gem:${freshRecord()}`, null, 3])
    assert.equal(readSetGem(word), null, String(word));
  assert.equal(readSetGem(setGemValue('pyrope', freshRecord()))?.gem.id, 'pyrope');
});

test('what refuses a gem, each with its own words, and nothing moves', () => {
  const sword = () => weapon(LONGSWORD, 1);
  const refused = (piece, gem) => {
    const player = { items: [piece, gem] };
    const before = JSON.stringify(piece);
    const answer = setSpecialGem(piece, gem, player);
    assert.deepEqual([answer.ok, JSON.stringify(piece), player.items.length], [false, before, 2]);
    assert.notEqual(gemSetRefused(answer), gemSetRefused({}), `${answer.reason} has words`);
    return answer.reason;
  };
  const bare = loose('firebrand');
  delete bare.provenance;
  const locked = loose('firebrand');
  setLocked(locked, true);
  assert.equal(refused(sword(), bare), 'gem', 'a gem with no record');
  assert.equal(refused(ring(), loose('firebrand')), 'fit');
  assert.equal(
    refused(Object.assign(sword(), { isIdentified: false, enchantments: [{ type: 0, param: 0 }] }), loose('firebrand')),
    'unknown',
  );
  const heldGem = loose('firebrand');
  setRealmLocked([heldGem.provenance]);
  assert.equal(refused(sword(), heldGem), 'held');
  setRealmLocked([]);
  assert.equal(refused(sword(), locked), 'locked');
  assert.equal(refused(Object.assign(sword(), { sockets: [] }), loose('firebrand')), 'socket');
  const gem = loose('firebrand');
  setPref(LOOT_RARITY_KEY, false);
  assert.equal(setSpecialGem(sword(), gem, { items: [] }).ok, false);
  assert.equal(refused(sword(), gem), 'off');
});

test('the lists of the pack: the gems a piece takes and the pieces a gem goes in', () => {
  const sword = weapon(LONGSWORD, 1);
  const helm = armour(CUIRASS, 1);
  const full = weapon(LONGSWORD, 0);
  const brand = loose('firebrand');
  const guard = mintSpecialGem(SPECIAL_GEMS.find((gem) => gem.type === 'armour' && !gem.isForShield).id, freshRecord());
  const items = [sword, helm, full, brand, guard];
  assert.deepEqual([specialGemsFor(sword, items), specialGemsFor(helm, items)], [[brand], [guard]]);
  assert.deepEqual([specialGemHomes(brand, items), specialGemHomes(guard, items)], [[sword], [helm]]);
});

test("each gem's card has its power's name, what it does and where it goes, and breaking a piece says what goes with it", () => {
  const named = SPECIAL_GEMS.filter(({ type, effect }) => type !== 'technique' || techniqueById(effect));
  const cards = named.map((gem) => specialGemLines(mintSpecialGem(gem.id, freshRecord())).join(' '));
  assert.equal(new Set(cards).size, named.length, 'no two cards say the same');
  assert.ok(cards.every((card) => !/undefined|NaN|\{|\}/.test(card)));
  assert.match(setGemText(gemOfEffect('firebrand')), /^Pyrope, .+: .+\.$/);
  const sword = setGems(weapon(LONGSWORD), ['firebrand', 'mindOfFire']);
  assert.deepEqual(lostGemLines(sword), ['The 2 special gems set in it are destroyed too.']);
  assert.deepEqual(specialGemsLostLines([sword, setGems(ring(), [])]), ['2 special gems are destroyed with them.']);
  assert.deepEqual([lostGemLines(ring()), specialGemsLostLines([ring()])], [[], []]);
});

test("a leader's Unknown Gem: one body in twenty, each type as likely as the next, with a record's id from the same dice", () => {
  assert.equal(LEADER_GEM_CHANCE, 0.05);
  const steered =
    (...draws) =>
    () =>
      draws.shift() ?? 0.5;
  assert.equal(leaderGem(steered(0.05)), null, 'the chance itself is a miss');
  const types = UNKNOWN_GEM_TYPES.map((_, at) => leaderGem(steered(0.0499, (at + 0.5) / UNKNOWN_GEM_TYPES.length)));
  assert.deepEqual(types.map(unknownGemTypeOf), [...UNKNOWN_GEM_TYPES]);
  assert.match(types[0].provenance, /^[0-9a-f]{16}$/);
  assert.equal(leaderGem(steered(0, 0)).provenance, types[0].provenance, 'the same dice, the same record');
});
