// The law of a craft with gems: the lists, the odds, the strengths, the chaos roll and what a record signs.
import test from 'node:test';
import assert from 'node:assert/strict';
import { CHAOS_MARKS, OVERCHARGED_POINTS } from '../../src/systems/loot/gemAffixes.js';
import { TRADEOFF_IDS } from '../../src/systems/loot/tradeoffPicks.js';
import {
  AFFIXES_A_PIECE,
  GEM_ODDS,
  GEM_RESULTS,
  CHAOS_RESULTS,
  affixRangeAt,
  affixesOfGemLines,
  chaosPoints,
  listChances,
  craftGemsRefusal,
  craftedRarity,
  gemIdOfKey,
  gemLinesOf,
  gemMarksValid,
  gemOddsOn,
  gemSignature,
  rollGemCraft,
  withWildChoice,
} from '../../src/net/gemCraftLaw.js';
import { RECIPES, gemPlaces, pieceShapeOf, recipeById, takesGems } from '../../src/net/recipeLaw.js';
import { AFFIX_KINDS, AFFIX_RANGES, RARE_FLAVOURS, affixLabel, validAffix } from '../../src/systems/loot/lootRarity.js';
import {
  gemAffixKey,
  gemEnchantmentKey,
  enchantmentOfKey,
  gemListsFor,
  isSpellAffix,
  strengthRange,
} from '../../src/systems/loot/gemAffixes.js';
import { GEM_GRADES, GEM_IDS } from '../../src/systems/loot/gemGrades.js';

const recipe = (id) => {
  const found = recipeById(id);
  assert.ok(found, id);
  return found;
};
const PLATINUM_RING = recipe('ring:platinum:set');
const roll = (over) => rollGemCraft({ recipe: PLATINUM_RING, gems: [], quality: 1, seed: 1, ...over });
/** One craft for each seed up to `count`. */
const rollMany = (count, over) => Array.from({ length: count }, (_, seed) => roll({ ...over, seed: seed * 7919 + 13 }));
const shareOf = (list, test_) => list.filter(test_).length / list.length;

test('a gem gives by its grade: every row of the odds comes to 100, and only the two best grades roll chaos', () => {
  for (const grade of GEM_GRADES)
    assert.equal(
      GEM_RESULTS.reduce((sum, result) => sum + GEM_ODDS[grade][result], 0),
      100,
      grade,
    );
  assert.deepEqual(
    GEM_GRADES.filter((grade) => GEM_ODDS[grade].chaos > 0),
    ['flawless', 'perfect'],
  );
  assert.equal(
    CHAOS_RESULTS.reduce((sum, result) => sum + result.weight, 0),
    100,
  );
  assert.deepEqual(
    [
      gemIdOfKey('gem:perfect-ruby'),
      gemIdOfKey('gem:ruby'),
      gemIdOfKey('gem:pearl'),
      gemIdOfKey('gem:siege'),
      gemIdOfKey('ruby'),
    ],
    ['perfect-ruby', 'ruby', null, null, null],
  );
});

test("a strength is a part of the ladder's own ranges: Good and Strong halve the Rare one, and nothing passes its top", () => {
  const at = (id, strength) => strengthRange(id, AFFIX_RANGES[id], strength);
  assert.deepEqual(
    ['minor', 'good', 'strong', 'prized'].map((strength) => at('stat', strength)),
    [
      [2, 5],
      [5, 7],
      [8, 10],
      [5, 10],
    ],
  );
  assert.deepEqual(
    [at('skill', 'good'), at('skill', 'strong')],
    [
      [10, 15],
      [16, 20],
    ],
  );
  assert.deepEqual(
    [at('resist', 'good'), at('resist', 'strong')],
    [
      [20, 27],
      [28, 35],
    ],
  );
  assert.deepEqual(
    [at('damage', 'good'), at('damage', 'strong')],
    [
      [10, 17],
      [18, 25],
    ],
  );
  assert.deepEqual(
    [at('standing', 'good'), at('standing', 'strong')],
    [
      [3, 4],
      [5, 5],
    ],
  );
});

test('every gem has a Common list on every kind of gear, each affix one that gear can hold', () => {
  for (const made of RECIPES.filter(takesGems)) {
    const shape = pieceShapeOf(made),
      lists = gemListsFor(shape);
    assert.ok(lists, made.id);
    if (made.kind === 'tool') continue; // a tool's lists are its own, in toolcraft.test.js
    for (const gem of GEM_IDS) {
      assert.ok(lists[gem].common.length >= 2 && lists[gem].common.length <= 10, `${made.id} ${gem}`);
      for (const row of [...lists[gem].common, ...lists[gem].prized])
        assert.ok(AFFIX_KINDS[row.id].groups.includes(shape.group), `${made.id} ${gem} ${gemAffixKey(row)}`);
      assert.ok(Math.abs(listChances(gem, shape, 'common').reduce((sum, row) => sum + row.chance, 0) - 100) < 1e-9);
    }
  }
});

test('the enchantments a gem gives are the ones a found Rare of that gear can carry, each once', () => {
  for (const id of ['longsword:iron', 'cuirass:iron', 'ring:gold:set', 'garment-141:silk']) {
    const shape = pieceShapeOf(recipe(id));
    const given = Object.values(gemListsFor(shape))
      .flatMap((list) => list.prized)
      .filter((row) => row.id === 'enchantment')
      .map((row) => row.param);
    const found = RARE_FLAVOURS[shape.group]
      .filter((row) => !row.retired)
      .map((row) => gemEnchantmentKey(row.type, row.param));
    assert.equal(new Set(given).size, given.length, id);
    assert.deepEqual(
      given.filter((key) => !found.includes(key)),
      [],
      id,
    );
    for (const key of given)
      assert.equal(gemEnchantmentKey(enchantmentOfKey(key).type, enchantmentOfKey(key).param), key);
  }
  assert.equal(enchantmentOfKey('constructor:1'), null);
  assert.equal(enchantmentOfKey('CastWhenHeld:x'), null);
});

test('a material decides how many gems fit', () => {
  const places = (id) => gemPlaces(recipe(id));
  assert.deepEqual(
    ['silver', 'gold', 'platinum'].map((metal) => places(`amulet:${metal}:set`)),
    [1, 2, 3],
  );
  assert.deepEqual(
    ['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril', 'ebony', 'daedric', 'warforged'].map((metal) =>
      gemPlaces(
        RECIPES.find((r) => r.product === 'longsword' && r.name.startsWith(metal[0].toUpperCase() + metal.slice(1))),
      ),
    ),
    [1, 1, 2, 2, 2, 3, 3, 3, 3],
  );
  assert.deepEqual(
    ['pine', 'oak', 'cherry', 'teak', 'mahogany', 'ironwood', 'ghostwood'].map((wood) => places(`longbow:${wood}`)),
    [1, 1, 2, 2, 3, 3, 3],
  );
  assert.deepEqual(
    [
      places('leather-cuirass:cured'),
      places('leather-cuirass:hardened'),
      places('garment-141:linen'),
      places('garment-141:silk'),
      places('garment-141:standard'),
    ],
    [1, 3, 1, 2, 3],
  );
  assert.deepEqual(
    [places('kit:iron'), places('ring:gold'), places('ring:gold:ruby')],
    [0, 0, 0],
  );
  assert.equal(craftGemsRefusal(recipe('ring:silver:set'), ['gem:ruby']), null);
  assert.equal(craftGemsRefusal(recipe('ring:silver:set'), ['gem:ruby', 'gem:ruby']), 'places');
  assert.equal(craftGemsRefusal(recipe('ring:silver:set'), ['gem:pearl']), 'gems');
  assert.equal(craftGemsRefusal(recipe('ring:silver:set'), 'gem:ruby'), 'gems');
});

test('a piece has three affixes whatever its gems, none twice, one spell affix at most, and each of its own gem', () => {
  const gems = ['gem:perfect-ruby', 'gem:perfect-jade', 'gem:perfect-jade'];
  for (const made of rollMany(400, { gems })) {
    const keys = made.affixes.map(gemAffixKey);
    assert.equal(new Set(keys).size, keys.length);
    assert.ok(made.affixes.filter(isSpellAffix).length <= 1);
    assert.ok(made.affixes.every(validAffix) && made.affixes.every((affix) => affixLabel(affix) !== ''));
    assert.equal(
      made.affixes.length,
      AFFIXES_A_PIECE + made.results.filter((entry) => entry.result === 'twinned').length,
    );
    if (made.results[0].result === 'good') assert.equal(made.affixes[0].gemTable, 'ruby');
  }
});

test('without gems a piece has three Minor affixes and is Magic; a Masterwork raises the first to Good, and it is Rare', () => {
  const plain = roll({ quality: 3 }),
    raised = roll({ quality: 4 });
  assert.deepEqual(
    plain.affixes.map((affix) => affix.strength),
    ['minor', 'minor', 'minor'],
  );
  assert.deepEqual(
    raised.affixes.map((affix) => affix.strength),
    ['good', 'minor', 'minor'],
  );
  assert.deepEqual([craftedRarity(plain.affixes), craftedRarity(raised.affixes)], ['magic', 'rare']);
  const [low, high] = affixRangeAt(raised.affixes[0], 'good');
  assert.ok(raised.affixes[0].value >= low && raised.affixes[0].value <= high);
});

test("the rolls keep to the odds: a Perfect gem's strengths and chaos, and a gem with no Prized affix gives Strong for it", () => {
  const made = rollMany(6000, { gems: ['gem:perfect-ruby'] }).map((craft) => craft.results[0].result);
  const chaos = shareOf(made, (result) => CHAOS_RESULTS.some((entry) => entry.id === result));
  for (const [result, share] of [
    ['minor', 0.08],
    ['good', 0.32],
    ['strong', 0.4],
    ['prized', 0.15],
  ])
    assert.ok(Math.abs(shareOf(made, (entry) => entry === result) - share) < 0.025, result);
  assert.ok(Math.abs(chaos - 0.05) < 0.012);
  const cuirass = pieceShapeOf(recipe('cuirass:iron'));
  const leather = pieceShapeOf(recipe('leather-cuirass:cured'));
  assert.deepEqual(gemOddsOn('perfect-jade', leather), { minor: 8, good: 32, strong: 55, prized: 0, chaos: 5 });
  assert.equal(gemOddsOn('perfect-jade', cuirass).prized, 15, 'on plate a Jade has one');
  assert.deepEqual(gemOddsOn('chipped-ruby', cuirass), { minor: 75, good: 20, strong: 4, prized: 1, chaos: 0 });
});

test("a Gemcutter's first Minor result rolls again, once a piece, on an accessory alone", () => {
  const minors = (over) =>
    shareOf(rollMany(3000, { gems: ['gem:chipped-ruby'], ...over }), (craft) => craft.results[0].result === 'minor');
  assert.ok(Math.abs(minors({ spec50: 'gemcutter' }) - 0.75 * 0.75) < 0.03);
  assert.ok(Math.abs(minors({ spec50: 'gemcutter', recipe: recipe('longsword:iron') }) - 0.75) < 0.03);
});

/** A craft of three Perfect gems whose chaos came up `result`. */
const craftWith = (result, over = {}) => {
  for (let seed = 0; seed < 60000; seed += 1) {
    const craft = roll({ gems: ['gem:perfect-ruby', 'gem:perfect-sapphire', 'gem:perfect-amber'], ...over, seed });
    if (craft.results.some((entry) => entry.result === result)) return craft;
  }
  throw new Error(`no craft came up ${result}`);
};

test('each chaos result does what it says', () => {
  const at = (craft, result) => craft.affixes[craft.results.findIndex((entry) => entry.result === result)];
  const allBlessed = rollMany(4000, { gems: ['gem:perfect-ruby', 'gem:perfect-sapphire', 'gem:perfect-amber'] }).filter(
    (craft) => craft.results.some((entry) => entry.result === 'blessed'),
  );
  assert.ok(allBlessed.length >= 20, `${allBlessed.length} Blessed crafts are enough to tell a rule from luck`);
  for (const craft of allBlessed) {
    const blessed = at(craft, 'blessed');
    assert.equal(blessed.strength, 'prized');
    assert.equal(blessed.value, AFFIX_RANGES[blessed.id].rare[1], `${blessed.id} at the best value it can have`);
  }
  assert.equal(craftWith('twinned').affixes.length, 4);
  assert.deepEqual([at(craftWith('setting'), 'setting').strength, craftWith('setting').marks], ['good', ['setting']]);
  const twisted = at(craftWith('twisted'), 'twisted');
  assert.ok(twisted.id === 'tradeoff' && TRADEOFF_IDS.includes(twisted.param) && twisted.strength === 'twisted');
  const cursed = craftWith('cursed');
  assert.ok(cursed.curse && at(cursed, 'cursed').strength === 'strong');
  const dud = craftWith('dud');
  assert.deepEqual(
    [dud.kept, at(dud, 'dud').strength],
    [[`gem:${dud.results.find((entry) => entry.result === 'dud').gem}`], 'minor'],
  );
  assert.ok(craftWith('overcharged').marks.includes('overcharged') && craftWith('cracked').marks.includes('cracked'));
});

test("Wild shows three Strong affixes the piece does not have, holds the first, and takes the player's pick", () => {
  const craft = craftWith('wild');
  const [wild] = craft.wild;
  assert.equal(wild.offers.length, 3);
  assert.deepEqual(craft.affixes[wild.at], wild.offers[0]);
  assert.ok(wild.offers.every((offer) => offer.strength === 'strong'));
  const others = craft.affixes.filter((_, index) => index !== wild.at).map(gemAffixKey);
  assert.equal(new Set([...others, ...wild.offers.map(gemAffixKey)]).size, others.length + 3);
  const picked = withWildChoice(craft.affixes, wild, 2);
  assert.deepEqual([picked[wild.at], picked.length], [wild.offers[2], craft.affixes.length]);
});

test('a piece takes one Twinned, one Open Setting and one curse at most, and clothing never an open setting', () => {
  const gems = ['gem:perfect-ruby', 'gem:perfect-ruby', 'gem:perfect-ruby'];
  const crafts = rollMany(4000, { gems });
  for (const once of ['twinned', 'setting', 'cursed'])
    assert.ok(
      crafts.every((craft) => craft.results.filter((entry) => entry.result === once).length <= 1),
      once,
    );
  assert.ok(
    rollMany(3000, { gems, recipe: recipe('garment-141:standard') }).every((craft) => !craft.marks.includes('setting')),
  );
});

test('a weapon and gauntlets may roll a technique beside their three affixes, never an accessory', () => {
  const share = (id, over) =>
    shareOf(rollMany(2000, { recipe: recipe(id), ...over }), (craft) =>
      craft.affixes.some((affix) => affix.id === 'technique'),
    );
  assert.ok(Math.abs(share('longsword:iron') - 0.12) < 0.03);
  assert.ok(Math.abs(share('gauntlets:iron', { quality: 4 }) - 0.3) < 0.04);
  assert.equal(share('ring:gold:set'), 0);
});

test('chaos changes the points: 2,700 more for each Overcharged gem, then a quarter off for each Cracked one', () => {
  assert.equal(OVERCHARGED_POINTS, 2700);
  assert.equal(chaosPoints(2880, undefined), 2880);
  assert.equal(chaosPoints(2880, ['overcharged']), 5580);
  assert.equal(chaosPoints(120, ['overcharged']), 2820, 'the same on a piece with few points of its own');
  assert.equal(chaosPoints(2880, ['overcharged', 'overcharged']), 8280);
  assert.equal(chaosPoints(2880, ['cracked']), 2160);
  assert.equal(chaosPoints(2880, ['cracked', 'overcharged']), 4185);
  assert.equal(chaosPoints(2880, ['setting']), 2880);
});

test('a record signs every affix as rolled, and reads back the same; a line of no shape is refused', () => {
  for (const craft of rollMany(300, {
    gems: ['gem:perfect-ruby', 'gem:perfect-diamond', 'gem:perfect-turquoise'],
    recipe: recipe('longsword:mithril'),
  }))
    assert.deepEqual(affixesOfGemLines(gemLinesOf(craft.affixes)), craft.affixes);
  const good = gemLinesOf(roll().affixes);
  assert.ok(affixesOfGemLines(good));
  const refused = (change) => assert.equal(affixesOfGemLines(change(good.map((line) => [...line]))), null);
  refused((lines) => lines.slice(1));
  refused((lines) => [...lines, ...lines]);
  refused(([first, ...rest]) => [['glass', ...first.slice(1)], ...rest]);
  refused(([first, ...rest]) => [[first[0], 'great', ...first.slice(2)], ...rest]);
  refused(([first, ...rest]) => [[...first.slice(0, 3), 0, ...first.slice(4)], ...rest]);
  refused(([first, ...rest]) => [['ruby', 'good', 'technique', 9, 'x'], ...rest, first].slice(0, 3));
  assert.deepEqual(
    [
      gemMarksValid(['cracked', 'setting']),
      gemMarksValid(['setting', 'setting']),
      gemMarksValid(['gold']),
      gemMarksValid([]),
    ],
    [true, false, false, false],
  );
  assert.deepEqual([...CHAOS_MARKS].sort(), ['cracked', 'cursed', 'overcharged', 'setting']);
});

test('the signature is the gems and strengths and the chaos marks, whatever a reroll made of the values', () => {
  const affixes = [
    { id: 'stat', param: 'luck', value: 5, gemTable: 'amber', strength: 'minor' },
    { id: 'skill', param: 30, value: 12, gemTable: 'ruby', strength: 'good' },
    { id: 'technique', param: 'volley', value: 9 },
  ];
  const rerolled = [
    { ...affixes[1], param: 29, value: 10 },
    { ...affixes[0], param: 'speed' },
  ];
  assert.equal(gemSignature(affixes, ['setting', 'cracked']), gemSignature(rerolled, ['cracked', 'setting']));
  assert.notEqual(gemSignature(affixes, []), gemSignature([{ ...affixes[0], strength: 'strong' }, affixes[1]], []));
});
