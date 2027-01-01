// A piece made with gems, from its signed record to the pack: the mint, the item law, the enchanter, the reroll, the hone,
// the temper, the market's word and the judge's signature.
import test from 'node:test';
import assert from 'node:assert/strict';
import { webcrypto } from 'node:crypto';
import { asMinted, temperItem, mintPieces } from '../../src/systems/smithItems.js';
import {
  gemCraftOf,
  MINT_V_GEMCRAFT,
  mintProductRecord,
  mintsGemCraft,
  PRODUCT_RECORD_MAX,
} from '../../src/net/productRecord.js';
import {
  AFFIXES_MOST,
  affixRangeAt,
  gemLinesOf,
  gemMarksValid,
  gemSignature,
  rollGemCraft,
} from '../../src/net/gemCraftLaw.js';
import {
  recipeById,
  RECIPES,
  takesGems,
  gemPlaces,
  makerMark,
  pieceShapeOf,
  MASTERWORK,
} from '../../src/net/recipeLaw.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import {
  itemEnchantmentPower,
  keptEnchantments,
  enchantDecision,
  applyEnchantments,
  openPickerDecision,
  craftedJewelPoints,
  enchantmentRoom,
} from '../../src/systems/enchanting.js';
import { enchantmentSettings } from '../../src/systems/enchantmentCatalogue.js';
import {
  affixBand,
  honeAffix,
  honeableLines,
  isGemCrafted,
  isPerfect,
  reforgeAffix,
  reforgeableLines,
  gemRerollRows,
  setGem,
} from '../../src/systems/loot/lootRarity.js';
import { gemAffixKey, gemListsFor, OVERCHARGED_POINTS } from '../../src/systems/loot/gemAffixes.js';
import { GEM_IDS } from '../../src/systems/loot/gemGrades.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { NOW_S, PROVENANCE, pieceOf, recordOf, rolledWith } from '../gemPieces.mjs';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { validLootItem } from '../../src/systems/loot/loot.js';
import { mintSocketKit } from '../../src/systems/socketKitItems.js';

const markOf = (mark) => (made) => made.marks.includes(mark);

const PLATINUM_RING = recipeById('ring:platinum:set');
const PERFECT = ['gem:perfect-ruby', 'gem:perfect-diamond', 'gem:perfect-amber'];

test('every recipe that takes gems mints a lawful piece at each quality, and its record reads back whole', async () => {
  const recipes = RECIPES.filter(takesGems);
  assert.ok(recipes.length > 300);
  let longest = 0;
  for (const [index, recipe] of recipes.entries()) {
    const gems = Array.from(
      { length: gemPlaces(recipe) },
      (_, at) => `gem:perfect-${GEM_IDS[(index + at) % GEM_IDS.length]}`,
    );
    const quality = index % 5;
    const made = rollGemCraft({ recipe, gems, quality, seed: index * 7919 + 3 });
    const record = await recordOf(recipe, quality, made);
    longest = Math.max(longest, record.length);
    const piece = pieceOf(record);
    assert.deepEqual(itemFindings(piece), [], `${recipe.id}: ${JSON.stringify(piece)}`);
    assert.equal(asMinted(piece), true, recipe.id);
    assert.equal(
      gemSignature(piece.affixes, piece.chaos),
      gemSignature(gemCraftOf(record).affixes, gemCraftOf(record).marks),
    );
    if (!templateByIndex(recipe.templateIndex)) continue; // a weapon of a mod's, whose row this headless test does not load
    const received = validLootItem(structuredClone(piece));
    assert.deepEqual(received?.affixes, piece.affixes, `${recipe.id} crosses the wire`);
    assert.deepEqual(received?.chaos, piece.chaos);
  }
  assert.ok(longest < PRODUCT_RECORD_MAX - 87, `${longest} characters unsigned`);
});

test('the widest record a craft with gems signs still fits the bound: the longest ids, five lines and three marks', async () => {
  const { subtle } = webcrypto;
  const key = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const widthOf = (line) => JSON.stringify(gemLinesOf([line])).length;
  const recipes = RECIPES.filter(takesGems);
  const longestIds = [...recipes].sort((one, other) => other.id.length - one.id.length).slice(0, 12);
  let longest = 0;
  for (const recipe of longestIds) {
    const lists = gemListsFor(pieceShapeOf(recipe));
    const lines = GEM_IDS.flatMap((gemTable) =>
      [...lists[gemTable].common, ...lists[gemTable].prized].map(({ id, param }) => {
        const strength = id === 'tradeoff' ? 'twisted' : 'prized';
        const row = param === undefined ? { id } : { id, param };
        return { ...row, value: affixRangeAt(row, strength)[1], gemTable, strength };
      }),
    )
      .sort((one, other) => widthOf(other) - widthOf(one))
      .slice(0, AFFIXES_MOST);
    const technique = { id: 'technique', param: 'shadowstep', value: 999 };
    const record = await mintProductRecord(
      {
        p: 'f'.repeat(16),
        s: 'S'.repeat(40),
        h: 'H'.repeat(64),
        r: recipe.id,
        q: MASTERWORK,
        m: makerMark('中'.repeat(40)),
        c: 0xffffffff,
        a: true,
        u: recipe.kind === 'garment' ? 9 : null,
        v: MINT_V_GEMCRAFT,
        gemCraft: {
          affixes: [...lines, technique],
          marks: ['overcharged', 'overcharged', 'cursed'],
          curse: { type: 65535, param: 65535 },
        },
      },
      key.privateKey,
      { subtle, nowS: 9_999_999_999 },
    );
    longest = Math.max(longest, record.length);
    assert.equal(gemCraftOf(record).affixes.length, AFFIXES_MOST + 1, `${recipe.id}: and it reads back whole`);
  }
  assert.ok(longest > 900 && longest <= PRODUCT_RECORD_MAX, `${longest}`);
});

test('a craft of a page that mints no gems is not a gem craft', () => {
  assert.equal(mintsGemCraft(undefined), false);
  assert.equal(mintsGemCraft(4), false);
  assert.equal(mintsGemCraft(MINT_V_GEMCRAFT), true);
});

test('a record refuses gem claims on a kind of piece no gem goes in, and marks with no affixes', async () => {
  const made = rollGemCraft({ recipe: PLATINUM_RING, gems: [], quality: 1, seed: 5 });
  await assert.rejects(recordOf(recipeById('lute') ?? RECIPES.find((r) => r.kind === 'furniture'), 1, made));
  assert.equal(gemMarksValid(['setting', 'setting']), false);
  assert.equal(gemMarksValid(['dud']), false);
});

test('an accessory reads its metal, its chaos and nothing else into its points', async () => {
  const recipe = PLATINUM_RING;
  const plain = rolledWith(recipe, PERFECT, 2, (made) => !made.marks.length);
  const ring = pieceOf(await recordOf(recipe, 2, plain));
  assert.equal(ring.enchantmentPoints, 2880);
  assert.equal(itemEnchantmentPower(ring), 2880);
  const over = pieceOf(
    await recordOf(
      recipe,
      2,
      rolledWith(recipe, PERFECT, 2, (made) => made.marks.join() === 'overcharged'),
    ),
  );
  assert.equal(craftedJewelPoints(over), 2880 + OVERCHARGED_POINTS);
  assert.equal(
    craftedJewelPoints({ ...over, enchantmentPoints: 3060 }),
    2880 + OVERCHARGED_POINTS,
    'one that stores the points of the older bonus has the new one too',
  );
  assert.equal(
    craftedJewelPoints({ ...over, enchantmentPoints: 99999 }),
    2880 + OVERCHARGED_POINTS,
    'and never more than its marks give',
  );
  const cracked = pieceOf(
    await recordOf(
      recipe,
      2,
      rolledWith(recipe, PERFECT, 2, (made) => made.marks.join() === 'cracked'),
    ),
  );
  assert.equal(itemEnchantmentPower(cracked), 2160);
  const forged = { ...ring, chaos: ['overcharged', 'overcharged', 'overcharged'] };
  assert.notEqual(
    gemSignature(forged.affixes, forged.chaos),
    gemSignature(ring.affixes, ring.chaos),
    'the judge sees marks nobody rolled',
  );
});

test('a weapon and a piece of armour read their chaos into their points too', async () => {
  const blade = RECIPES.find((r) => r.kind === 'weapon' && r.metal === 'ingot:daedric');
  const made = rolledWith(blade, PERFECT, 1, (m) => m.marks.join() === 'overcharged');
  const plain = rolledWith(blade, PERFECT, 1, (m) => !m.marks.length);
  const over = pieceOf(await recordOf(blade, 1, made));
  const usual = pieceOf(await recordOf(blade, 1, plain));
  assert.equal(itemEnchantmentPower(over) - itemEnchantmentPower(usual), OVERCHARGED_POINTS);
  const pauldron = recipeById('lpauldron:daedric');
  const light = pieceOf(
    await recordOf(
      pauldron,
      MASTERWORK,
      rolledWith(pauldron, PERFECT, MASTERWORK, (m) => m.marks.join() === 'overcharged'),
    ),
  );
  assert.equal(itemEnchantmentPower(light), 120 + OVERCHARGED_POINTS, 'a light piece of armour gains as much');
});

test('a piece that spends its Overcharged points past ten enchantments is lawful, and one that spends more is not', async () => {
  setPref('lootRarity', true);
  try {
    const pauldron = recipeById('lpauldron:daedric');
    const made = rolledWith(
      pauldron,
      PERFECT,
      MASTERWORK,
      (m) => m.marks.join() === 'overcharged' && !m.affixes.some((a) => a.id === 'enchantment'),
    );
    const piece = pieceOf(await recordOf(pauldron, MASTERWORK, made));
    const sunlight = enchantmentSettings('UserTakesDamage', 0); // gives 6,000
    const skills = Array.from({ length: 9 }, (_, skill) => enchantmentSettings('EnhancesSkill', skill)); // 900 each
    const cheap = [enchantmentSettings('CastWhenUsed', 4), enchantmentSettings('CastWhenUsed', 7)]; // 330 and 480
    const fits = enchantDecision(piece, [...skills, cheap[0]], [sunlight], { gold: 1e6 });
    assert.deepEqual([fits.kind, fits.cost, fits.power], ['enchant', 2430, 2820]);
    assert.equal(enchantDecision(piece, [...skills, ...cheap], [sunlight], { gold: 1e6 }).kind, 'overLimit');
    applyEnchantments(piece, [...skills, cheap[0], sunlight]);
    assert.equal(piece.enchantments.length, 11);
    assert.deepEqual(itemFindings(piece), []);
    const over = structuredClone(piece);
    applyEnchantments(over, [cheap[1]]);
    assert.deepEqual(itemFindings(over), ['enchantments'], 'the judge counts the same points');
  } finally {
    _resetForTests();
  }
});

test('the enchanter keeps the enchantments the gems gave, free, and past ten an Overcharged piece takes one drawback', async () => {
  setPref('lootRarity', true);
  try {
    const made = rolledWith(
      PLATINUM_RING,
      PERFECT,
      2,
      (m) => m.marks.join() === 'overcharged' && m.affixes.some((a) => a.id === 'enchantment'),
    );
    const ring = pieceOf(await recordOf(PLATINUM_RING, 2, made));
    const kept = keptEnchantments(ring);
    assert.ok(kept.length >= 1);
    assert.ok(kept.every((row) => row.enchantCost === 0));
    const power = enchantmentSettings('FeatherWeight', -1);
    const drawback = enchantmentSettings('ItemDeteriorates', 0);
    const powers = Array.from({ length: 11 }, () => ({ ...power, enchantCost: 1 }));
    assert.equal(openPickerDecision(true, { item: ring, powers }).kind, 'open');
    assert.equal(openPickerDecision(false, { item: ring, powers }).kind, 'open');
    assert.equal(openPickerDecision(false, { item: ring, powers, sideEffects: [drawback] }).kind, 'refuse');
    assert.equal(openPickerDecision(true, { item: ring, powers, sideEffects: [drawback] }).kind, 'open');
    assert.equal(enchantDecision(ring, powers, [drawback, drawback], { gold: 1e6 }).kind, 'pastTen');
    assert.equal(enchantDecision(ring, powers, [drawback], { gold: 1e6 }).kind, 'enchant');
    const usual = pieceOf(
      await recordOf(
        PLATINUM_RING,
        2,
        rolledWith(PLATINUM_RING, PERFECT, 2, (m) => !m.marks.length && !m.affixes.some((a) => a.id === 'enchantment')),
      ),
    );
    assert.deepEqual([enchantmentRoom(ring), enchantmentRoom(usual)], [40, 10], 'the rows the picker leaves room for');
    assert.equal(
      openPickerDecision(true, { item: usual, powers: powers.slice(0, 10) }).kind,
      'refuse',
      'ten is the limit of every other piece',
    );
  } finally {
    _resetForTests();
  }
});

test('an enchanted piece is lawful, and is not as minted any more', async () => {
  const made = rolledWith(
    PLATINUM_RING,
    PERFECT,
    2,
    (m) => m.marks.join() === 'overcharged' && m.affixes.some((a) => a.id === 'enchantment'),
  );
  const ring = pieceOf(await recordOf(PLATINUM_RING, 2, made));
  const rows = Array.from({ length: 12 }, (_, at) => enchantmentSettings('EnhancesSkill', at));
  const cheap = rows.map((row) => ({ ...row }));
  applyEnchantments(ring, cheap);
  assert.equal(
    ring.enchantments.length,
    12 + made.affixes.filter((a) => a.id === 'enchantment').length,
    'no row past ten is dropped',
  );
  assert.deepEqual(itemFindings(ring), ['enchantments'], 'twelve skills cost more than the ring holds');
  const two = pieceOf(await recordOf(PLATINUM_RING, 2, made));
  applyEnchantments(two, [enchantmentSettings('EnhancesSkill', 3)]);
  assert.deepEqual(itemFindings(two), []);
  assert.equal(asMinted(two), false);
});

test('a reroll stays in the gem list and at the strength it came with, and never answers the affix it had', async () => {
  const rolls = seededRng(11);
  for (let seed = 1; seed < 160; seed += 1) {
    const made = rollGemCraft({ recipe: PLATINUM_RING, gems: PERFECT, quality: 2, seed });
    const ring = pieceOf(await recordOf(PLATINUM_RING, 2, made));
    for (const index of reforgeableLines(ring)) {
      const before = structuredClone(ring.affixes[index]);
      const rows = gemRerollRows(ring, index);
      assert.ok(!rows.some((entry) => gemAffixKey(entry) === gemAffixKey(before)));
      const line = reforgeAffix(ring, index, rolls);
      assert.equal(line.gemTable, before.gemTable);
      assert.equal(line.strength, before.strength);
      assert.notEqual(gemAffixKey(line), gemAffixKey(before));
      if (line.strength !== 'twisted') {
        const list = gemListsFor(ring)[line.gemTable];
        assert.ok(
          (line.strength === 'prized' ? list.prized : list.common).some(
            (entry) => gemAffixKey(entry) === gemAffixKey(line),
          ),
        );
      }
      assert.deepEqual(itemFindings(ring), [], JSON.stringify(ring));
    }
    assert.equal(
      gemSignature(ring.affixes, ring.chaos),
      gemSignature(made.affixes, made.marks),
      'the judge still knows the piece',
    );
    assert.equal(asMinted(ring), !(ring.reforges > 0));
  }
});

test('a hone stops at the top of the affix strength, and only Strong and Prized affixes make a Perfect Rare', async () => {
  const made = rolledWith(
    PLATINUM_RING,
    PERFECT,
    2,
    (m) => !m.marks.length && m.affixes.some((a) => a.strength === 'good' && a.id !== 'enchantment'),
  );
  const ring = pieceOf(await recordOf(PLATINUM_RING, 2, made));
  for (let guard = 0; honeableLines(ring).length && guard < 400; guard += 1)
    honeAffix(ring, honeableLines(ring)[0], () => 0.999);
  assert.deepEqual(itemFindings(ring), []);
  for (const [index, affix] of ring.affixes.entries()) {
    const band = affixBand(ring, index);
    if (band) assert.equal(affix.value, band[1]);
  }
  assert.equal(isPerfect(ring), false, 'a Good affix at its best is no perfect one');
  const best = rolledWith(
    PLATINUM_RING,
    PERFECT,
    2,
    (m) => !m.marks.length && m.affixes.every((a) => a.strength === 'strong' || a.strength === 'prized'),
  );
  const strong = pieceOf(await recordOf(PLATINUM_RING, 2, best));
  while (honeableLines(strong).length) honeAffix(strong, honeableLines(strong)[0], () => 0.999);
  assert.equal(isPerfect(strong), true);
});

test('a temper moves the condition and the weight, and leaves the affixes alone', async () => {
  const cuirass = RECIPES.find((r) => r.kind === 'plate' && r.metal === 'ingot:mithril');
  const made = rolledWith(cuirass, ['gem:perfect-ruby'], 1, (m) => m.marks.length === 1);
  const piece = pieceOf(await recordOf(cuirass, 1, made));
  const affixes = structuredClone(piece.affixes);
  const was = piece.maxCondition;
  assert.equal(temperItem(piece, { quality: 2, record: await recordOf(cuirass, 2, made) }), true);
  assert.deepEqual(piece.affixes, affixes);
  assert.equal(piece.quality, 2);
  assert.ok(piece.maxCondition > was);
  assert.deepEqual(itemFindings(piece), []);
});

test('a lifted curse and a filled socket are changes the market refuses', async () => {
  const cursed = pieceOf(await recordOf(PLATINUM_RING, 2, rolledWith(PLATINUM_RING, PERFECT, 2, markOf('cursed'))));
  assert.equal(asMinted(cursed), true);
  const lifted = { ...cursed, enchantments: cursed.enchantments.slice(0, -1) };
  delete lifted.cursed;
  assert.deepEqual(itemFindings(lifted), [], 'lawful');
  assert.equal(asMinted(lifted), false);
  const open = pieceOf(await recordOf(PLATINUM_RING, 2, rolledWith(PLATINUM_RING, PERFECT, 2, markOf('setting'))));
  assert.deepEqual(open.sockets, ['empty']);
  assert.equal(asMinted(open), true);
  assert.ok(!itemFindings(open).includes('socket'));
  assert.ok(itemFindings({ ...open, sockets: undefined }).includes('socket'), 'an Open Setting never closes');
});

test('the item law finds an affix of another list, a value past its strength and a rarity the strengths do not give', async () => {
  const ring = pieceOf(
    await recordOf(
      PLATINUM_RING,
      2,
      rolledWith(PLATINUM_RING, PERFECT, 2, (m) => !m.marks.length && !m.affixes.some((a) => a.id === 'enchantment')),
    ),
  );
  const changed = (at, more) => ({ ...ring, affixes: ring.affixes.map((a, i) => (i === at ? { ...a, ...more } : a)) });
  assert.ok(itemFindings(changed(0, { value: affixBand(ring, 0)[1] + 1 })).includes('affixes'));
  const other = GEM_IDS.find(
    (gem) =>
      ![...gemListsFor(ring)[gem].common, ...gemListsFor(ring)[gem].prized].some(
        (entry) => gemAffixKey(entry) === gemAffixKey(ring.affixes[0]),
      ),
  );
  assert.ok(itemFindings(changed(0, { gemTable: other })).includes('affixes'));
  assert.ok(itemFindings({ ...ring, rarity: 'magic' }).length > 0);
  assert.ok(itemFindings({ ...ring, provenance: undefined }).includes('crafted'));
  assert.ok(!itemFindings({ ...ring, sockets: ['empty'] }).includes('socket'), 'a socket added since');
  assert.ok(itemFindings({ ...ring, sockets: ['empty', 'empty'] }).includes('socket'), 'one more than an accessory can have');
  assert.ok(isGemCrafted(ring));
  // a socket made since, or a failed try for one, is a change the record does not know
  assert.ok(asMinted(ring));
  assert.equal(asMinted({ ...ring, sockets: ['empty'] }), false);
  assert.equal(asMinted({ ...ring, socketFails: 1 }), false);
  // an ordinary gem was only ever set in found gear
  const jade = { ...ring, sockets: ['empty'] };
  setGem(jade, 'jade');
  assert.ok(itemFindings(jade).includes('socket'), 'an ordinary gem in a crafted piece');
  // only a Socket Kit names a gem to give back, and one its try uses
  assert.ok(itemFindings({ ...ring, gemBack: 'jade' }).includes('crafted'));
  const kit = mintSocketKit({ recipe: 'socket-kit-accessory:gold', gemBack: 'jade' }, PROVENANCE);
  assert.deepEqual(itemFindings(kit), []);
  assert.deepEqual(itemFindings({ ...kit, gemBack: 'flawless-jade' }), ['crafted']);
});

test('two pieces of one answer mint from their own records', async () => {
  const made = rollGemCraft({ recipe: PLATINUM_RING, gems: PERFECT, quality: MASTERWORK, seed: 9 });
  const record = await recordOf(PLATINUM_RING, MASTERWORK, made, { a: true });
  const [piece] = mintPieces({
    recipe: PLATINUM_RING.id,
    quality: MASTERWORK,
    seed: 7,
    maker: 'Silverthorn',
    marked: true,
    pieces: [{ provenance: PROVENANCE, record }],
  });
  assert.deepEqual(piece.affixes, made.affixes);
  assert.equal(piece.name, 'Platinum Ring');
});
