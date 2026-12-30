// @ts-check
// What an equipped gathering tool gives a harvest (src/net/toolGifts.js) and how each law counts it: by a share of what
// the odds or the yield are, added to a specialisation's own and never multiplied into it. The home's signed word on a
// tool, and the Rare spawns a roll keeps. In the Bay and past it where ground matters.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { GATHERING_SLOT_BY_NAME, GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { raisedOdds } from '../../src/net/commonDraws.js';
import {
  GEM_QUALITIES,
  gemFinds,
  gemQualityAt,
  gemQualityOf,
  gradeOdds,
  unknownGemChance,
  unknownGemFind,
} from '../../src/net/gemVeins.js';
import { GATHERER_TOTAL_MOST, gathererChance } from '../../src/net/gathererLaw.js';
import {
  SCHOOLS_PER_PIXEL,
  bodyFinds,
  boulderYield,
  haulFinds,
  haulYield,
  herbPatches,
  herbYield,
  hideYield,
  rarerHerb,
  schoolCount,
  treeFinds,
  treeYield,
  trees,
  veinYield,
  veins,
} from '../../src/net/nodeLaw.js';
import { newSpawnLedger, standSpawns, spawnVoucher, spawnVoucherTrue } from '../../src/net/realm/spawnLaw.js';
import { TOOL_WORD_MAX, toolAskOk, toolCode, toolWord, toolWordTrue, wordGives } from '../../src/net/realm/toolWord.js';
import {
  NO_GIFTS,
  favouredGem,
  giftShare,
  toolGiftsOf,
  slotOfNode,
  spawnShareFor,
  spawnSharesOf,
  spawnSharesOk,
  toolInSlot,
} from '../../src/net/toolGifts.js';
import { isRareAnimal, pickFavouringRare } from '../../src/systems/hunt/rareAnimals.js';
import { TOOL_RANGES } from '../../src/systems/loot/toolAffixes.js';

const VAULT = 'a-vault-key';
const near = (/** @type {number} */ actual, /** @type {number} */ expected, message = '') =>
  assert.ok(Math.abs(actual - expected) < 1e-9, `${message} ${actual} is not ${expected}`);
/** A tool of `template` with `affixes`, by id and value. @param {number} template @param {any[]} affixes */
const tool = (template, affixes, currentCondition = 50) => ({
  group: 'UselessItems2',
  templateIndex: template,
  currentCondition,
  maxCondition: 50,
  affixes,
});
/** The mean of `draw` over a grid of units, for a law that turns a fraction into a chance. @param {(unit: number) => number} draw */
const meanOf = (draw, steps = 10_000) => {
  let sum = 0;
  for (let step = 0; step < steps; step++) sum += draw((step + 0.5) / steps);
  return sum / steps;
};
/** Dice that answer `units` in turn. @param {...number} units */
const dice =
  (...units) =>
  () => {
    assert.ok(units.length, 'a die more than the law draws');
    return /** @type {number} */ (units.shift());
  };

test('a tool gives its affixes only while it works, and a tool of another slot gives nothing', () => {
  const pick = tool(GATHERING_TOOL.PickAxe, [
    { id: 'oreYield', value: 12 },
    { id: 'gemTypeFind', param: 'weapon', value: 40 },
  ]);
  assert.deepEqual(toolGiftsOf(pick), { oreYield: 12, 'gemTypeFind:weapon': 40 });
  assert.deepEqual(favouredGem(toolGiftsOf(pick)), { type: 'weapon', share: 0.4 });
  assert.equal(giftShare(toolGiftsOf(pick), 'oreYield'), 0.12);
  assert.equal(toolGiftsOf({ ...pick, currentCondition: 0 }), NO_GIFTS, 'worn to nothing');
  assert.equal(toolGiftsOf(tool(GATHERING_TOOL.PickAxe, [])), NO_GIFTS);
  assert.equal(toolGiftsOf(null), NO_GIFTS);
  assert.equal(toolGiftsOf({ ...pick, group: 'Weapons' }), NO_GIFTS, 'no gathering tool');
  assert.equal(favouredGem(NO_GIFTS), null);
  assert.equal(toolInSlot(pick, GATHERING_SLOT_BY_NAME.GatheringPick), pick);
  assert.equal(toolInSlot(pick, GATHERING_SLOT_BY_NAME.GatheringAxe), null);
});

test('each kind of node is worked by the tool of one slot', () => {
  const slots = GATHERING_SLOT_BY_NAME;
  for (const [kind, slot] of /** @type {[string, number][]} */ ([
    ['tree', slots.GatheringAxe],
    ['ambertree', slots.GatheringAxe],
    ['vein', slots.GatheringPick],
    ['boulder', slots.GatheringPick],
    ['dvein', slots.GatheringPick],
    ['gemvein', slots.GatheringPick],
    ['dgemvein', slots.GatheringPick],
    ['herb', slots.GatheringHerbs],
    ['haul', slots.GatheringNet],
    ['body', slots.GatheringKnife],
  ]))
    assert.equal(slotOfNode(kind), slot, kind);
  assert.equal(slotOfNode('mlode'), null);
  assert.equal(slotOfNode('toString'), null);
});

test('the home’s word: what one tool gives, for one character, at one second', async () => {
  const gifts = toolGiftsOf(
    tool(GATHERING_TOOL.PickAxe, [
      { id: 'oreYield', value: 20 },
      { id: 'gemTypeFind', param: 'accessory', value: 60 },
      { id: 'unknownGemFind', value: 50 },
      { id: 'steadyHand', value: 40 },
    ]),
  );
  const slot = GATHERING_SLOT_BY_NAME.GatheringPick;
  const word = /** @type {string} */ (await toolWord(VAULT, 'me', 'char', slot, gifts, 1000));
  assert.ok(word.length <= TOOL_WORD_MAX);
  assert.deepEqual(await toolWordTrue(VAULT, 'me', 'char', word), {
    slot,
    gifts: { oreYield: 20, unknownGemFind: 50, 'gemTypeFind:accessory': 60 },
    t: 1000,
  });
  assert.equal(await toolWordTrue(VAULT, 'you', 'char', word), null, 'another account');
  assert.equal(await toolWordTrue(VAULT, 'me', 'other', word), null, 'another character');
  assert.equal(await toolWordTrue('another key', 'me', 'char', word), null);
  assert.equal(await toolWordTrue(VAULT, 'me', 'char', word.replace('o20', 'o99')), null, 'a value it never signed');
  assert.equal(await toolWordTrue(VAULT, 'me', 'char', word.replace('1000', '2000')), null, 'another second');
  for (const bad of [null, 7, '', 'a.b.c', `${word}0`, word.repeat(3)])
    assert.equal(await toolWordTrue(VAULT, 'me', 'char', bad), null);
  assert.equal(await toolWord('', 'me', 'char', slot, gifts, 1000), null, 'no key, no word');
  assert.equal(await toolWord(VAULT, 'me', 'char', slot, { steadyHand: 40 }, 1000), null, 'nothing for a harvest');
  assert.equal(wordGives(word, toolCode(gifts)), true);
  assert.equal(wordGives(word, toolCode({ oreYield: 20 })), false);
  assert.equal(toolAskOk({ q: 1, s: slot }), true);
  for (const bad of [{ q: 1, s: 3 }, { s: slot }, { q: 1.5, s: slot }, null]) assert.equal(toolAskOk(bad), false);
});

test('every affix a harvest reads fits in a word at its best, eight of them and more', async () => {
  const best = Object.fromEntries(
    Object.entries(TOOL_RANGES).map(([id, bands]) => [id, /** @type {any} */ (bands).legendary[1]]),
  );
  const five = Object.fromEntries(Object.entries(best).slice(0, 5));
  const word = /** @type {string} */ (await toolWord(VAULT, 'p'.repeat(36), 'c'.repeat(36), 28, five, 1_900_000_000));
  assert.ok(word.length <= TOOL_WORD_MAX);
});

test('a roll keeps the Rare spawns of the tools equipped when it was made, and its voucher says them', async () => {
  const shares = spawnSharesOf((slot) =>
    slot === GATHERING_SLOT_BY_NAME.GatheringPick ? { toolSpawns: 35 } : NO_GIFTS,
  );
  assert.deepEqual(shares, [0, 35, 0]);
  assert.equal(
    spawnSharesOf(() => NO_GIFTS),
    null,
  );
  assert.equal(spawnShareFor(shares, 'gemvein'), 0.35);
  assert.equal(spawnShareFor(shares, 'tree'), 0);
  assert.equal(spawnShareFor(shares, 'haul'), 0, 'a net stands no roll');
  assert.equal(spawnShareFor(undefined, 'vein'), 0);
  for (const bad of [null, [], [0, 0, 0], [1, 2], [0, 100, 0], [0, 1.5, 0], [-1, 5, 0]])
    assert.equal(spawnSharesOk(bad), false);
  const now = 1_800_000_000_000;
  for (const at of /** @type {[number, number][]} */ ([
    [412, 188],
    [-120, 640],
  ])) {
    const { ledger } = standSpawns(newSpawnLedger(now), at, now, shares);
    const rolls = [...ledger.rolls.values()];
    assert.equal(rolls.length, 9);
    for (const roll of rolls) assert.deepEqual(roll.s, [0, 35, 0]);
    // a tool changed since is no part of a roll already made
    const later = standSpawns(ledger, at, now + 1000, null).ledger;
    assert.deepEqual(
      [...later.rolls.values()].map((roll) => roll.s),
      rolls.map((roll) => roll.s),
    );
    const [roll] = rolls;
    const voucher = await spawnVoucher(VAULT, 'me', 'char', roll, 1000);
    assert.deepEqual((await spawnVoucherTrue(VAULT, 'me', 'char', voucher))?.s, [0, 35, 0]);
    assert.equal(await spawnVoucherTrue(VAULT, 'me', 'char', String(voucher).replace('0-35-0', '0-99-0')), null);
  }
});

test('odds are raised by a share of what they are, and the rest gives way', () => {
  const rows = [
    { row: 'rare', weight: 5 },
    { row: 'plain', weight: 95 },
  ];
  const raised = raisedOdds(rows, (row) => row === 'rare', 0.35);
  near(raised[0].weight, 6.75);
  near(raised[1].weight, 93.25);
  assert.equal(
    raisedOdds(rows, () => true, 0.35),
    rows,
    'nothing to give way',
  );
  assert.equal(
    raisedOdds(rows, (row) => row === 'rare', 0),
    rows,
  );
});

test('the best yields: a dungeon’s ore at 2.6 times, and a share of the catch, the logs, the herbs and the hides', () => {
  const best = (/** @type {keyof typeof TOOL_RANGES} */ id) => TOOL_RANGES[id].legendary[1] / 100;
  const deep = { roll: 3, deep: true, yieldShare: best('oreYield'), deepShare: best('deepVeins') };
  near(
    meanOf((unit) => veinYield({ ...deep, deepDelver: true }, unit)),
    3 * 2.6,
  );
  near(
    meanOf((unit) => veinYield(deep, unit)),
    3 * 1.6,
  );
  near(
    meanOf((unit) => veinYield({ ...deep, deep: false }, unit)),
    3 * 1.2,
    'no Deep Veins on the land',
  );
  near(
    meanOf((unit) => treeYield({ roll: 3, yieldShare: 0.2 }, unit)),
    3.6,
  );
  near(
    meanOf((unit) => herbYield({ roll: 2, yieldShare: 0.2 }, unit)),
    2.4,
  );
  near(
    meanOf((unit) => haulYield({ roll: 2, yieldShare: 0.2 }, unit)),
    2.4,
  );
  near(
    meanOf((unit) => hideYield({ clean: true, yieldShare: 0.2 }, unit)),
    1.8,
  );
  near(
    meanOf((unit) => boulderYield({ roll: 3, yieldShare: 0.2 }, unit).qty),
    3.6,
  );
  const school = (/** @type {object} */ more) => haulYield({ roll: 2, school: true, ...more }, 0.99);
  assert.equal(school({ shoal: true }) - school({}), 1, 'a Shoal is one fish more');
  assert.equal(school({ netter: true, shoal: true }) - school({ netter: true }), 1, 'beside a Netter’s own');
});

test('Rare Finds: Resin from one tree in four to one in three, Heartwood from 2% to 2.7%, a net’s and a knife’s finds', () => {
  const resin = (/** @type {number} */ unit, findShare = 0) =>
    treeFinds({ cuts: 0, confirmed: true, findShare }, dice(unit)).resin !== null;
  near(
    meanOf((unit) => Number(resin(unit, 0.35))),
    0.3375,
  );
  near(
    meanOf((unit) => Number(resin(unit))),
    0.25,
  );
  const heartwood = (/** @type {number} */ unit) =>
    treeFinds({ cuts: 1, confirmed: true, findShare: 0.35 }, dice(0.99, unit)).heartwood !== null;
  near(
    meanOf((unit) => Number(heartwood(unit))),
    0.027,
  );
  const sea = (/** @type {number[]} */ units, findShare = 0) =>
    haulFinds({ sea: true, confirmed: true, findShare }, dice(...units));
  const pearlChance = meanOf((unit) => Number(sea([unit, 0.99, 0.99]).pearl !== null));
  near(
    meanOf((unit) => Number(sea([unit, 0.99, 0.99], 0.35).pearl !== null)),
    pearlChance * 1.35,
  );
  const trophyChance = meanOf((unit) => Number(sea([0.99, 0.99, unit]).trophy));
  near(
    meanOf((unit) => Number(sea([0.99, 0.99, unit], 0.5).trophy)),
    trophyChance * 1.5,
  );
  const hide = { part: 'part:tooth', meat: 'food:meat' };
  const partChance = meanOf((unit) => Number(bodyFinds({ hide }, dice(unit)).part !== null));
  near(
    meanOf((unit) => Number(bodyFinds({ hide, findShare: 0.2 }, dice(unit)).part !== null)),
    partChance * 1.2,
  );
  assert.equal(bodyFinds({ hide, cutShare: 0.6 }, dice(0.99, 0.59)).meatQty, 2, 'a Butcher’s Cut');
  assert.equal(bodyFinds({ hide, cutShare: 0.6 }, dice(0.99, 0.6)).meatQty, 1);
  assert.equal(bodyFinds({ hide, butcher: true, cutShare: 0.6 }, dice(0.99, 0)).meatQty, 3);
  assert.equal(bodyFinds({ hide: { part: null, meat: null }, cutShare: 0.6 }, dice()).meatQty, 0);
});

test('Gem Yield, Gem Quality and Unknown Gem Find at a Bountiful vein', () => {
  const bountiful = /** @type {any} */ (gemQualityOf('bountiful'));
  const sparse = /** @type {any} */ (gemQualityOf('sparse'));
  const best = gradeOdds(bountiful, 100, 0.35);
  near(best[4], 10.8, 'Perfect from 8 to 10.8 of a hundred');
  near(best[3], 35.1);
  near(
    best.reduce((sum, odds) => sum + odds, 0),
    100,
  );
  assert.deepEqual(gradeOdds(bountiful, 100, 0), gradeOdds(bountiful, 100));
  assert.equal(gemFinds({ kind: 'ruby', vein: bountiful, rank: 60, more: 1 }, dice(0, 0)).extraQty, 3);
  const poor = gemFinds({ kind: 'ruby', vein: sparse, rank: 60, more: 1 }, dice(0, 0));
  assert.equal(poor.extraQty, 1, 'a poor vein gives a second gem by the tool alone');
  assert.ok(poor.extra);
  assert.equal(gemFinds({ kind: 'ruby', vein: sparse, rank: 60 }, dice(0)).extra, null);
  near(unknownGemChance(bountiful, 0, 0.5), 0.3);
  const weapon = (/** @type {number} */ unit) =>
    unknownGemFind(
      { vein: bountiful, misses: 0, findShare: 0.5, favoured: { type: 'weapon', share: 0.6 } },
      dice(0, unit),
    );
  near(
    meanOf((unit) => Number(weapon(unit) === 'weapon')),
    0.4,
  );
  near(
    meanOf((unit) => Number(weapon(unit) === 'armour')),
    0.2,
  );
  const rich = GEM_QUALITIES.reduce((sum, row) => sum + (row.extras > 0 ? row.weight : 0), 0) / 100;
  near(
    meanOf((unit) => Number(gemQualityAt(unit, 0.35).extras > 0)),
    rich * 1.35,
    'Plentiful and Bountiful veins',
  );
});

for (const [where, x, region] of /** @type {[string, number, number][]} */ ([
  ['in the Bay', 405, 59],
  ['past the Bay', -120, regionOfTheatre(9)],
])) {
  test(`Rare spawns ${where}: more rare ore, rare wood and rarer herbs, and never fewer nodes`, () => {
    const climate = CLIMATES.Woodlands;
    const tally = (/** @type {number} */ rareShare) => {
      const counted = { ore: 0, wood: 0, herb: 0, nodes: 0 };
      for (let y = 100; y < 1300; y++) {
        const ground = { x, y, day: 20000, seed: y, climate, region, confirmed: true, rareShare };
        const [stoodVeins, stoodTrees, stoodHerbs] = [veins(ground), trees(ground), herbPatches(ground)];
        counted.ore += stoodVeins.filter((node) => node.regional).length;
        counted.wood += stoodTrees.filter((node) => node.rare).length;
        counted.herb += stoodHerbs.filter((node) => node.tier >= 3).length;
        counted.nodes += stoodVeins.length + stoodTrees.length + stoodHerbs.length;
      }
      return counted;
    };
    const [plain, raised] = [tally(0), tally(0.35)];
    assert.equal(raised.nodes, plain.nodes);
    for (const kind of /** @type {const} */ (['ore', 'wood', 'herb'])) {
      if (!plain[kind]) continue;
      const ratio = raised[kind] / plain[kind];
      assert.ok(ratio > 1.12 && ratio < 1.6, `${kind}: ${plain[kind]} to ${raised[kind]}`);
    }
    assert.ok(plain.herb > 0 && plain.ore + plain.wood > 0, 'the ground has rare ones to raise');
  });

  test(`a second herb ${where} is rarer than the patch’s and within the gatherer’s rank`, () => {
    const patch = { day: 20000, climate: CLIMATES.Woodlands, region, confirmed: true, tier: 1, topTier: 3 };
    for (let step = 0; step < 50; step++) {
      const herb = /** @type {any} */ (rarerHerb(patch, step / 50));
      assert.ok(herb.tier > 1 && herb.tier <= 3, `tier ${herb.tier}`);
    }
    assert.equal(rarerHerb({ ...patch, topTier: 1 }, 0.5), null, 'a novice finds none');
    assert.equal(rarerHerb({ ...patch, climate: CLIMATES.Ocean }, 0.5), null);
  });
}

test('a net’s Rare spawns: a third school by twice the share, and none without', () => {
  let third = 0;
  for (let x = -2000; x < 2000; x++) {
    assert.equal(schoolCount(x, 300, 20000), SCHOOLS_PER_PIXEL);
    third += schoolCount(x, 300, 20000, 0.35) - SCHOOLS_PER_PIXEL;
  }
  assert.ok(Math.abs(third / 4000 - 0.7) < 0.03, `${third} of 4000`);
});

test('a knife’s Rare spawns: a second pick kept only if it is a rare animal, and no die without a share', () => {
  const [RAT, HARPY, ORC] = [0, 13, 7];
  assert.deepEqual([RAT, HARPY, ORC].map(isRareAnimal), [false, true, false]);
  const picks =
    (/** @type {number[]} */ ...foes) =>
    () =>
      /** @type {number} */ (foes.shift());
  assert.equal(pickFavouringRare(picks(RAT), 0, dice()), RAT);
  assert.equal(pickFavouringRare(picks(HARPY), 0.35, dice()), HARPY, 'already rare');
  assert.equal(pickFavouringRare(picks(ORC, HARPY), 0.35, dice(0.34)), HARPY);
  assert.equal(pickFavouringRare(picks(ORC, RAT), 0.35, dice(0.34)), ORC, 'a plain second pick changes nothing');
  assert.equal(pickFavouringRare(picks(ORC, HARPY), 0.35, dice(0.35)), ORC);
});

test('Gatherer: the clothing and the tool add up, 25% of the one at most and 40% of both', () => {
  assert.equal(gathererChance({ gatherer: 10 }, 12), 0.22);
  assert.equal(gathererChance({ gatherer: 900 }, 0), 0.25);
  assert.equal(gathererChance({ gatherer: 25 }, 30), GATHERER_TOTAL_MOST / 100);
  assert.equal(gathererChance({}, 30), 0.3);
});
