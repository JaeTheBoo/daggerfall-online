// @ts-check
// What only elites, raid leaders and bosses give their Rare and Legendary pieces (src/systems/loot/dropChaos.js): each
// chaos result on each kind of piece, what a piece has no room for, the trade-offs, and the doors that ask for them.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { armorOfMaterial, createWeapon } from '../../../src/combat/enemyEquipment.js';
import { ARMOR_MATERIAL } from '../../../src/systems/armorMaterials.js';
import { rollCorpseKit } from '../../../src/systems/foeLootCap.js';
import { setNewAffixBook } from '../../../src/net/newAffixSwitch.js';
import { itemFindings } from '../../../src/systems/item/itemLaw.js';
import { mintCondition } from '../../../src/systems/item/itemTemplates.js';
import {
  DROP_CHAOS_PER_MILLE,
  DROP_CHAOS_RESULTS,
  OVERCHARGED,
  TRADEOFF_IN,
  _setDropChaosForTests,
  bossPass,
  rollDropChaos,
} from '../../../src/systems/loot/dropChaos.js';
import { isSpellAffix } from '../../../src/systems/loot/gemAffixes.js';
import * as LR from '../../../src/systems/loot/lootRarity.js';
import '../../../src/systems/loot/supportPowers.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { seededRng } from '../../../src/systems/wind/wind.js';

const SEEDS = 80;
const MAKERS = Object.freeze({
  ring: () => mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }),
  robe: () => mintCondition({ group: 'MensClothing', templateIndex: 160, name: 'Robe', flags: 0 }),
  cuirass: () => armorOfMaterial(102, ARMOR_MATERIAL.Steel),
  sword: () => createWeapon(120, 1, () => 0.5),
});

/** A piece as a boss's door mints it, before the last pass of all. @param {() => any} make @param {string} rarity */
function minted(make, rarity, seed = 1) {
  const rolls = seededRng(seed * 7919);
  const piece = LR.applyRarity(make(), rarity === 'exalted' ? 'legendary' : rarity, rolls);
  LR.lastPass([piece], rolls);
  if (rarity === 'exalted') LR.exaltLegendary(piece);
  return piece;
}
/** Every sort of piece at a rarity, on many seeds. @param {string} rarity */
const every = (rarity) =>
  Object.values(MAKERS).flatMap((make) => Array.from({ length: SEEDS }, (_, seed) => minted(make, rarity, seed + 1)));
/** One result, by its name. @param {string} id */
const result = (id) =>
  /** @type {(typeof DROP_CHAOS_RESULTS)[number]} */ (DROP_CHAOS_RESULTS.find((entry) => entry.id === id));
const isTradeoff = (/** @type {any} */ line) => line.id === 'tradeoff';
const lineKey = (/** @type {any} */ line) => `${line.id}:${line.param}:${line.value}`;
/** How many affixes two pieces do not share. @param {any} before @param {any} after */
const changed = (before, after) => {
  const had = new Set(before.affixes.map(lineKey));
  return after.affixes.filter((/** @type {any} */ line) => !had.has(lineKey(line)));
};
/** Gives `id` to every piece with room for it, and hands each with what it was. @param {string} id @param {any[]} pieces
 *  @param {(before: any, after: any) => void} check */
function giveAll(id, pieces, check) {
  let given = 0;
  for (const [seed, piece] of pieces.entries()) {
    if (!result(id).fits(piece)) continue;
    const before = structuredClone(piece);
    result(id).take(piece, seededRng(seed + 31));
    assert.deepEqual(itemFindings(piece), [], `${id}: ${JSON.stringify(piece)}`);
    check(before, piece);
    given++;
  }
  return given;
}

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  LR._setExaltedForTests(0);
});
afterEach(() => {
  _setDropChaosForTests(null);
  LR._setExaltedForTests(null);
  LR._setProcForTests(null);
  _resetForTests();
});

test('a chaos roll is 3 in 100, and its six results share 100', () => {
  assert.equal(DROP_CHAOS_PER_MILLE, 30);
  assert.equal(TRADEOFF_IN, 20);
  assert.deepEqual(
    DROP_CHAOS_RESULTS.map(({ id, weight }) => [id, weight]),
    [
      ['blessed', 20],
      ['overcharged', 15],
      ['twinned', 15],
      ['setting', 15],
      ['twisted', 20],
      ['cursed', 15],
    ],
  );
});

test('Blessed raises one affix to the top of its range, a special one first', () => {
  for (const rarity of ['rare', 'legendary']) {
    const given = giveAll('blessed', every(rarity), (before, after) => {
      const [raised, ...more] = changed(before, after);
      assert.equal(more.length, 0);
      assert.equal(raised.value, LR.AFFIX_RANGES[raised.id][rarity][1]);
      const lowSpecial = before.affixes.some(
        (/** @type {any} */ line, /** @type {number} */ index) =>
          LR.isProcAffix(line) && (LR.affixBand(before, index)?.[1] ?? line.value) > line.value,
      );
      if (lowSpecial) assert.ok(LR.isProcAffix(raised), JSON.stringify(before.affixes));
      assert.ok(after.value >= before.value, 'and it is worth more');
    });
    assert.ok(given > SEEDS, rarity);
  }
});

test('Overcharged leaves its one mark, on any piece', () => {
  for (const rarity of ['rare', 'legendary', 'exalted'])
    assert.equal(
      giveAll('overcharged', every(rarity), (before, after) => {
        assert.deepEqual(after.chaos, [OVERCHARGED]);
        assert.deepEqual(after.affixes, before.affixes);
      }),
      SEEDS * 4,
    );
});

test('the card says what chaos left on a piece’s enchantment points', () => {
  const sword = Object.assign(minted(MAKERS.sword, 'rare'), { isIdentified: true });
  const plain = LR.rarityLines(sword);
  const added = (/** @type {string[]} */ chaos) =>
    LR.rarityLines({ ...sword, chaos }).filter((line) => !plain.includes(line));
  assert.deepEqual(added([OVERCHARGED]), [
    'Overcharged: 2,700 more enchantment points. Past ten enchantments, one drawback or bound soul.',
  ]);
  assert.deepEqual(added(['cracked', 'setting']), ['Cracked: a quarter of its enchantment points lost']);
  assert.deepEqual(
    LR.rarityLines({ ...sword, isIdentified: false, chaos: [OVERCHARGED] }).length,
    2,
    'an unknown one keeps it to itself',
  );
});

test('Twinned gives a Rare piece one more affix, a special one where it has none, and never a Legendary', () => {
  const given = giveAll('twinned', every('rare'), (before, after) => {
    assert.equal(after.affixes.length, before.affixes.length + 1);
    assert.ok(LR.ownAffixes(after).length <= LR.LEGENDARY_AFFIXES);
    if (!before.affixes.some(LR.isProcAffix))
      assert.ok(changed(before, after).some(LR.isProcAffix), JSON.stringify(after.affixes));
  });
  assert.ok(given > SEEDS);
  for (const rarity of ['legendary', 'exalted'])
    assert.equal(
      giveAll('twinned', every(rarity), () => {}),
      0,
    );
});

test('Open Setting adds an empty socket, up to the two that found gear can have, and none to a garment', () => {
  for (const rarity of ['rare', 'legendary', 'exalted']) {
    giveAll('setting', every(rarity), (before, after) => {
      assert.equal(LR.socketsOf(after).length, LR.socketsOf(before).length + 1);
      assert.equal(LR.socketsOf(after).at(-1), LR.SOCKET_EMPTY);
    });
    assert.equal(result('setting').fits(minted(MAKERS.robe, rarity)), false);
  }
  for (const [make, most] of /** @type {const} */ ([
    [MAKERS.ring, 1],
    [MAKERS.cuirass, 2],
    [MAKERS.sword, 2],
  ])) {
    const piece = minted(make, 'rare');
    LR.writeSockets(piece, []);
    while (result('setting').fits(piece)) result('setting').take(piece, () => 0);
    assert.equal(LR.socketsOf(piece).length, most, piece.name);
  }
});

test('Twisted puts one trade-off in the place of an affix that a roll made, a special one first', () => {
  for (const rarity of ['rare', 'legendary', 'exalted']) {
    const given = giveAll('twisted', every(rarity), (before, after) => {
      assert.equal(after.affixes.length, before.affixes.length);
      assert.equal(after.affixes.filter(isTradeoff).length, 1);
      const index = after.affixes.findIndex(isTradeoff);
      assert.ok(!LR.isTechniqueAffix(before.affixes[index]));
      const special = before.affixes.some(
        (/** @type {any} */ line, /** @type {number} */ at) => LR.isProcAffix(line) && LR.affixBand(before, at),
      );
      if (special) assert.ok(LR.isProcAffix(before.affixes[index]), JSON.stringify(before.affixes));
      assert.ok(after.affixes.filter(isSpellAffix).length <= 1 || !isSpellAffix(after.affixes[index]), 'no two spells');
      assert.equal(result('twisted').fits(after), false, 'and never a second one');
    });
    assert.ok(given > SEEDS, rarity);
  }
});

test('Cursed gives an affix more, or a better one on a piece with five, and a drawback, and never on an Exalted', () => {
  for (const rarity of ['rare', 'legendary']) {
    const given = giveAll('cursed', every(rarity), (before, after) => {
      assert.ok(LR.isCursed(after), JSON.stringify(after));
      const more = after.affixes.length - before.affixes.length;
      assert.equal(more, LR.ownAffixes(before).length < LR.LEGENDARY_AFFIXES ? 1 : 0);
      assert.ok(LR.ownAffixes(after).length <= LR.LEGENDARY_AFFIXES);
      assert.ok(after.value > before.value);
    });
    assert.ok(given > SEEDS, rarity);
  }
  assert.equal(
    giveAll('cursed', every('exalted'), () => {}),
    0,
  );
  // an Exalted garment has fewer than five while the newer affixes' switch is off, and is passed over all the same
  setNewAffixBook({ newAffixesOpen: () => false });
  const robe = minted(MAKERS.robe, 'exalted');
  setNewAffixBook(null);
  assert.ok(LR.ownAffixes(robe).length < LR.LEGENDARY_AFFIXES);
  assert.equal(result('cursed').fits(robe), false);
  const swords = Array.from({ length: SEEDS }, (_, seed) => minted(MAKERS.sword, 'legendary', seed + 1));
  let damned = 0;
  giveAll('cursed', swords, (_, after) => (damned += LR.isDamned(after) ? 1 : 0));
  assert.ok(damned > SEEDS / 10 && damned < SEEDS / 2, `${damned} damned, about one in four`);
});

test('a chaos roll draws only what the piece has room for', () => {
  const seen = { rare: new Set(), legendary: new Set(), exalted: new Set() };
  for (const rarity of /** @type {const} */ (['rare', 'legendary', 'exalted']))
    for (const [seed, piece] of every(rarity).entries()) seen[rarity].add(rollDropChaos(piece, seededRng(seed + 11)));
  assert.deepEqual([...seen.rare].sort(), ['blessed', 'cursed', 'overcharged', 'setting', 'twinned', 'twisted']);
  assert.deepEqual([...seen.legendary].sort(), ['blessed', 'cursed', 'overcharged', 'setting', 'twisted']);
  assert.deepEqual([...seen.exalted].sort(), ['overcharged', 'setting', 'twisted']);
});

test('about 3 in 100 of a boss’s Rare and Legendary pieces have a chaos roll, whatever they are', () => {
  _setDropChaosForTests(null, 1e9); // no trade-off, so that a changed piece is a chaos roll's
  const base = minted(MAKERS.ring, 'rare');
  const rolls = seededRng(5);
  let changedPieces = 0;
  const DROPS = 20000;
  for (let drop = 0; drop < DROPS; drop++) {
    const piece = structuredClone(base);
    bossPass([piece], rolls);
    if (JSON.stringify(piece) !== JSON.stringify(base)) changedPieces++;
  }
  assert.ok(changedPieces > DROPS * 0.026 && changedPieces < DROPS * 0.034, `${changedPieces} of ${DROPS}`);
});

test('one special affix in 20 on a boss’s piece is a trade-off, and a piece has one at most', () => {
  _setDropChaosForTests(0);
  LR._setProcForTests({ magic: 1000, rare: 1000 });
  const rolls = seededRng(9);
  let special = 0;
  let twisted = 0;
  for (let seed = 1; seed <= 3000; seed++) {
    const piece = minted(MAKERS.cuirass, 'rare', seed);
    special += piece.affixes.filter(LR.isProcAffix).length;
    bossPass([piece], rolls);
    twisted += piece.affixes.filter(isTradeoff).length;
    assert.deepEqual(itemFindings(piece), []);
  }
  assert.ok(twisted > special / 28 && twisted < special / 14, `${twisted} of ${special}`);
  _setDropChaosForTests(1000, 1); // both, each time
  for (const rarity of ['rare', 'legendary', 'exalted'])
    for (const [seed, piece] of every(rarity).entries()) {
      bossPass([piece], seededRng(seed + 3));
      assert.ok(piece.affixes.filter(isTradeoff).length <= 1);
      assert.deepEqual(itemFindings(piece), [], JSON.stringify(piece));
    }
});

test('plain and Magic pieces, other finds, and every piece with loot rarity off are passed over', () => {
  _setDropChaosForTests(1000, 1);
  const pieces = [
    MAKERS.ring(),
    minted(MAKERS.ring, 'magic'),
    { group: 'Gold', stackCount: 5 },
    null,
    { rarity: 'rare' },
  ];
  const before = structuredClone(pieces);
  assert.equal(
    bossPass(pieces, () => 0),
    pieces,
  );
  assert.deepEqual(pieces, before);
  assert.equal(bossPass(null), null);
  const rare = minted(MAKERS.ring, 'rare');
  setPref('lootRarity', false);
  assert.deepEqual(
    bossPass([structuredClone(rare)], () => 0),
    [rare],
  );
});

test('all that an elite or a Greater Giant carries goes through the pass, and a plain foe’s or a champion’s does not', () => {
  _setDropChaosForTests(1000, 1);
  const body = (/** @type {any} */ marks) => {
    const items = Array.from({ length: 6 }, (_, seed) => ({ ...minted(MAKERS.ring, 'rare', seed + 1), untaken: true }));
    const entity = { mobileType: 20, level: 10, items: structuredClone(items), ...marks };
    rollCorpseKit(entity, { rolls: seededRng(3), quarters: 4, find: 1 });
    return entity.items.filter(
      (/** @type {any} */ piece, /** @type {number} */ index) => JSON.stringify(piece) !== JSON.stringify(items[index]),
    ).length;
  };
  assert.equal(body({ eliteFoe: true }), 6);
  assert.equal(body({ wildGiant: true }), 6);
  assert.equal(body({}), 0);
  assert.equal(body({ champion: 'vampiric' }), 0);
  assert.equal(body({ elite: true }), 0, 'a plain foe of an Elite Dungeon');
});
