// MASTER-ART (2026-10-27; bible/06-Systems/Professions-Arc.md section 57) - THE LAW OF A MASTER'S WORK, ALONE: which
// recipes take one, the affixes a piece may be given, the refusals, the roll in the Rare range, the catalysts' one table and
// the piece it mints. An older work is a Legendary of three signed lines: its record's `l`, its mint and its item law.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { webcrypto } from 'node:crypto';

import {
  MASTER_RANK, MASTER_LINES, MASTER_GRADE, MASTER_CATALYSTS, MASTER_ESSENCE, masterRecipe, masterOptions, masterLineOf, masterChoiceRefusal,
  masterBand, rollMasterLines, masterSignature, masterTrackOf, masterDayOf,
  masterRecordLinesValid, masterLinesOfRecord, masterKeysOf, masterGemOf,
} from '../../src/net/masterLaw.js';
import { RECIPES, recipeById, MASTERWORK, makerMark, gemPlaces } from '../../src/net/recipeLaw.js';
import { HEARTWOOD, PEARL, ARCANE_ESSENCE, PROF_RANK_MAX, minedMaterial, NO_PACK_FORM, STORES_MAX } from '../../src/net/professionLaw.js';
import { haulFinds, treeFinds } from '../../src/net/nodeLaw.js';
import { mintProductRecord, readProductRecord, productRecordValid, gemCraftOf, PRODUCT_RECORD_MAX, MINT_V_MASTER, MINT_V_GEMCRAFT, MINT_VERSION, masterLinesOf } from '../../src/net/productRecord.js';
import { affixRangeAt, craftedRarity } from '../../src/net/gemCraftLaw.js';
import { AFFIX_RANGES, affixBand, affixesWorth } from '../../src/systems/loot/lootRarity.js';
import { TECHNIQUE_PER_MILLE } from '../../src/combat/technique/techniqueRoster.js';
import { GEM_IDS } from '../../src/systems/loot/gemGrades.js';
import { mintPiece, asMinted } from '../../src/systems/smithItems.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { isMasterWork } from '../../src/systems/loot/imprintHome.js';
import { keptEnchantments } from '../../src/systems/enchanting.js';
import { itemMakerFilter } from '../../src/ui/item/itemMakerWindow.js';
import { temperRefusal, reforgeEssence } from '../../src/net/temperLaw.js';
import { itemBaseValue } from '../../src/systems/item/itemTemplates.js';
import { salvageShards } from '../../src/systems/reforge.js';

const { subtle } = webcrypto;
const SWORD = recipeById('longsword:daedric');
const GEMS = ['gem:perfect-ruby', 'gem:perfect-malachite', 'gem:perfect-sapphire'];
const LINES = ['damage', 'stat:strength', 'elemental:frost'];
/** A Perfect gem of each kind named, as a Master's work asks them. */
const perfect = (...kinds) => kinds.map((kind) => `gem:perfect-${kind}`);
/** The lines an older work's record signs, in the Legendary range. */
const SIGNED = [['damage', 31], ['stat', 12, 'strength'], ['elemental', 8, 'frost']];
/** The same as the piece carries them. */
const SIGNED_AFFIXES = [{ id: 'damage', value: 31 }, { id: 'stat', param: 'strength', value: 12 }, { id: 'elemental', param: 'frost', value: 8 }];

test('a Master\'s work is made of every wearable piece whose material holds three gems, at Master in its craft; never of a lesser material, a tool, a kit, an arrow, furniture, a dish or an accessory no bench makes any more', () => {
  assert.equal(MASTER_RANK, PROF_RANK_MAX);
  const taken = RECIPES.filter(masterRecipe);
  assert.deepEqual(taken, RECIPES.filter((r) => gemPlaces(r) === MASTER_LINES && r.kind !== 'tool'), 'three places, and never a tool');
  assert.deepEqual([...new Set(taken.map((r) => r.kind))].sort(), ['bow', 'brigandine', 'garment', 'jewel', 'leather', 'mail', 'plate', 'shield', 'staff', 'weapon'].filter((kind) => taken.some((r) => r.kind === kind)));
  assert.deepEqual([...new Set(taken.filter((r) => r.kind === 'jewel').map((r) => r.metal))], ['metal:platinum']);
  assert.deepEqual(['dagger:iron', 'cuirass:dwarven', 'staff:teak', 'leather-cuirass:cured', 'garment-141:silk', 'ring:gold:set', 'ring:platinum:ruby', 'wand:ghostwood:ruby', 'kit:iron'].filter((id) => masterRecipe(recipeById(id))), []);
  assert.deepEqual(['dagger:mithril', 'cuirass:ebony', 'mail-hauberk:mithril', 'brigandine-jerkin:daedric', 'staff:mahogany', 'longbow:ghostwood', 'leather-cuirass:hardened', 'garment-141:standard', 'ring:platinum:set'].filter((id) => !masterRecipe(recipeById(id))), []);
  assert.deepEqual(['dagger:mithril', 'staff:mahogany', 'leather-cuirass:hardened', 'ring:platinum:set'].map((id) => masterTrackOf(recipeById(id))), ['smithing', 'building', 'outfitting', 'jewelcrafting'], 'each its craft\'s track');
});

test('each Perfect gem offers its own affixes for the piece, the Common ones and then the Prized ones; a gem of a lower grade offers none, and no enchantment, trade-off or technique is offered', () => {
  const keys = (id, kind) => masterOptions(recipeById(id), `gem:perfect-${kind}`).map((option) => option.key);
  assert.deepEqual(keys('longsword:daedric', 'ruby'), ['damage', 'skill:29', 'stat:strength', 'statPct:strength', 'elemental:fire', 'flurry', 'venomStrike', 'ruthless', 'skill:34']);
  assert.deepEqual(keys('longsword:daedric', 'emerald'), ['stat:endurance', 'statPct:endurance', 'skill:0', 'skill:17', 'leech']);
  assert.deepEqual(keys('cuirass:ebony', 'diamond'), ['armor', 'resist:magic', 'resist:shock', 'skill:20', 'bracing', 'spellguard', 'tempered', 'ward']);
  assert.deepEqual(keys('ring:platinum:set', 'jade'), ['stat:willpower', 'statPct:willpower', 'skill:23', 'skill:27', 'skill:26', 'focus', 'castSpeed', 'lasting']);
  assert.deepEqual(keys('garment-141:standard', 'turquoise').filter((key) => key.startsWith('standing:')).length, 5, 'only a garment holds standing');
  const every = RECIPES.filter(masterRecipe).flatMap((r) => GEM_IDS.flatMap((kind) => masterOptions(r, `gem:perfect-${kind}`)));
  assert.deepEqual(every.filter((option) => !AFFIX_RANGES[option.id]?.rare), [], 'each has a Rare range');
  assert.equal(every.some((option) => ['technique', 'enchantment', 'tradeoff'].includes(option.id)), false);
  assert.equal(MASTER_GRADE, 'perfect');
  assert.deepEqual(['gem:perfect-ruby', 'gem:flawless-ruby', 'gem:ruby', 'gem:pearl', 'gem:siege', 'perfect-ruby', null].map(masterGemOf), ['perfect-ruby', null, null, null, null, null, null]);
  assert.deepEqual(masterOptions(SWORD, 'gem:flawless-ruby'), []);
  assert.deepEqual(masterLineOf(SWORD, 'gem:perfect-ruby', 'skill:29'), { id: 'skill', param: 29, key: 'skill:29', spell: false, prized: false });
  assert.equal(masterLineOf(SWORD, 'gem:perfect-ruby', 'elemental:fire').prized, true);
  assert.equal(masterLineOf(SWORD, 'gem:perfect-emerald', 'damage'), null, 'another gem\'s');
  assert.deepEqual(masterOptions(recipeById('kit:iron'), 'gem:perfect-ruby'), []);
});

test('a choice is refused where the piece takes none, the gems are not three Perfect ones, it is not an affix a gem, an affix is not its gem\'s, one is chosen twice, or two are spell affixes', () => {
  const ring = recipeById('ring:platinum:set');
  const cases = [
    [recipeById('kit:iron'), GEMS, LINES, 'recipe'], [recipeById('longsword:iron'), GEMS, LINES, 'recipe'],
    [SWORD, GEMS.slice(0, 2), LINES, 'gems'], [SWORD, [...GEMS, 'gem:perfect-jade'], LINES, 'gems'], [SWORD, ['gem:flawless-ruby', GEMS[1], GEMS[2]], LINES, 'gems'], [SWORD, undefined, LINES, 'gems'],
    [SWORD, GEMS, LINES.slice(0, 2), 'count'], [SWORD, GEMS, [...LINES, 'leech'], 'count'], [SWORD, GEMS, 'damage', 'count'],
    [SWORD, GEMS, ['stat:strength', 'damage', 'elemental:frost'], 'line'], [SWORD, GEMS, ['damage', 'stat:strength', 'stat:moxie'], 'line'], [SWORD, GEMS, ['damage', 'stat:strength', 7], 'line'],
    [SWORD, GEMS, ['stat:strength', 'stat:strength', 'elemental:frost'], 'twice'], [SWORD, perfect('ruby', 'ruby', 'ruby'), ['damage', 'elemental:fire', 'damage'], 'twice'],
    [ring, perfect('emerald', 'sapphire', 'amber'), ['wellspring', 'potency', 'stat:luck'], 'spell'],
    [SWORD, GEMS, LINES, null], [SWORD, perfect('ruby', 'ruby', 'emerald'), ['damage', 'elemental:fire', 'leech'], null], [ring, perfect('jade', 'sapphire', 'amber'), ['focus', 'stat:intelligence', 'stat:luck'], null],
  ];
  for (const [r, gems, lines, why] of cases) assert.equal(masterChoiceRefusal(r, gems, lines), why, JSON.stringify([r.id, gems, lines]));
});

test('the roll: each chosen affix in the Rare range off the seed, in the order chosen, never past the top of any other craft (POWER-CEILING); its strength is the part of the range its value is in, and a Masterwork\'s weakest comes one higher; a weapon has a Rare one\'s chance of a technique, last (mutants: the Legendary range read; the raise dropped; the technique dropped)', () => {
  const ring = recipeById('ring:platinum:set');
  const lines = ['stat:luck', 'resist:magic', 'focus'], gems = perfect('amber', 'diamond', 'jade');
  assert.deepEqual(rollMasterLines(ring, gems, lines, 77), rollMasterLines(ring, gems, lines, 77), 'one seed, one roll');
  assert.equal(rollMasterLines(ring, perfect('amber', 'jade', 'emerald'), ['stat:luck', 'focus', 'wellspring'], 77), null, 'a refused choice rolls nothing');
  assert.equal(rollMasterLines(ring, gems, lines, 1.5), null);
  const SEEDS = 4000;
  for (const [r, set, ks] of [[SWORD, perfect('ruby', 'ruby', 'jade'), ['damage', 'elemental:fire', 'slayer:undead']], [ring, gems, lines],
    [recipeById('garment-141:standard'), perfect('turquoise', 'ruby', 'sapphire'), ['standing:nobility', 'warmth', 'dry']], [recipeById('cuirass:ebony'), perfect('diamond', 'malachite', 'ruby'), ['armor', 'weight', 'thorns']]]) {
    const seen = ks.map(() => new Set());
    let techniques = 0;
    for (let seed = 0; seed < SEEDS; seed++) {
      const got = rollMasterLines(r, set, ks, seed * 2654435761 >>> 0);
      const chosen = got.slice(0, MASTER_LINES);
      assert.deepEqual(masterKeysOf(got), ks, 'the affixes chosen, in their order');
      chosen.forEach((affix, i) => {
        const [lo, hi] = affixRangeAt(affix, affix.strength);
        assert.ok(affix.value >= lo && affix.value <= hi, `${affix.id} ${affix.value} is ${affix.strength}`);
        assert.equal(`gem:perfect-${affix.gemTable}`, set[i], 'of its own gem');
        seen[i].add(affix.value);
      });
      assert.equal(craftedRarity(got), 'rare');
      const common = chosen.filter((affix) => affix.strength !== 'prized');
      assert.ok(common.length === 0 || common.some((affix) => affix.strength === 'strong'), 'a Masterwork\'s weakest is raised');
      for (const technique of got.slice(MASTER_LINES)) {
        const [lo, hi] = AFFIX_RANGES.technique.rare;
        assert.ok(technique.id === 'technique' && technique.value >= lo && technique.value <= hi);
        techniques += 1;
      }
    }
    ks.forEach((key, i) => {
      const [lo, hi] = AFFIX_RANGES[masterLineOf(r, set[i], key).id].rare;
      assert.ok(Math.min(...seen[i]) >= lo, `${key} stays in the range`);
      assert.equal(Math.max(...seen[i]), hi, `${key} reaches the Rare top and no more`);
    });
    const share = (1000 * techniques) / SEEDS;
    if (r === SWORD) assert.ok(Math.abs(share - TECHNIQUE_PER_MILLE.rare) < 30, `${share} a thousand`);
    else assert.equal(share, 0, `${r.id} takes no technique`);
  }
  assert.deepEqual(masterBand('damage'), AFFIX_RANGES.damage.rare);
  assert.equal(masterSignature([{ id: 'damage', value: 31 }, { id: 'skill', param: 29, value: 22 }]), 'damage::31|skill:29:22');
  assert.equal(masterDayOf(86_400 * 3 + 5), 3);
});

test('a Master\'s work is the piece any craft with gems makes: Rare, lawful, its record signing each affix with its gem and its strength, its worth and its ranges a Rare\'s, and a reroll, a hone\'s range and the item maker open to it as to any Rare (mutants: the older Legendary minted; the strength unsigned)', async () => {
  for (const [id, gems, keys] of [[SWORD.id, perfect('ruby', 'ruby', 'jade'), ['damage', 'elemental:fire', 'slayer:undead']], ['ring:platinum:set', perfect('amber', 'diamond', 'jade'), ['stat:luck', 'resist:magic', 'focus']],
    ['garment-141:standard', perfect('turquoise', 'ruby', 'sapphire'), ['standing:nobility', 'warmth', 'dry']], ['cuirass:ebony', perfect('diamond', 'malachite', 'ruby'), ['armor', 'weight', 'thorns']]]) {
    const r = recipeById(id);
    for (let seed = 1; seed <= 60; seed++) {
      const affixes = rollMasterLines(r, gems, keys, seed * 2654435761 >>> 0);
      const record = await mintProductRecord({ p: 'a1b2c3d4e5f60718', s: 'acct-0001', h: 'char-0001', r: id, q: MASTERWORK, m: 'Mac', c: seed, a: true, v: MINT_V_GEMCRAFT, gemCraft: { affixes, marks: [], curse: null } }, null, { subtle, nowS: 1 });
      assert.equal(masterLinesOf(record), null, 'no older work\'s lines');
      assert.deepEqual(gemCraftOf(record).affixes, affixes, 'signed as rolled');
      const piece = mintPiece({ recipe: id, quality: MASTERWORK, seed, maker: 'Mac', marked: true, version: MINT_V_GEMCRAFT, gemCraft: gemCraftOf(record) }, 'a1b2c3d4e5f60718');
      assert.deepEqual([piece.rarity, piece.affixes, piece.legendary, piece.enchantments ?? []], ['rare', affixes, undefined, []]);
      assert.deepEqual(itemFindings(piece), [], `${id} at seed ${seed}`);
      assert.deepEqual([isMasterWork(piece), asMinted(piece)], [false, true], 'no Legendary of the older kind, and the market takes it');
      affixes.slice(0, MASTER_LINES).forEach((affix, i) => assert.deepEqual(affixBand(piece, i), affixRangeAt(affix, affix.strength)));
      assert.notEqual(reforgeEssence(piece.rarity), null, 'a reroll');
      assert.deepEqual(keptEnchantments(piece), [], 'the item maker');
    }
  }
});

test('MASTER-ART THE CATALYSTS ARE ONE TABLE, three pursuits: Logging\'s rarest find (Heartwood, on witnessed ground alone), the sea\'s own (a Pearl, a haul at sea alone) and Enchanting\'s Arcane Essence - each a registered material, a later one a row; each takes a unit of any origin, as the goods do (mutants: a row\'s count moved; the Pearl found ashore; a catalyst given origins of its own)', () => {
  assert.deepEqual(MASTER_CATALYSTS.map((c) => ({ ...c })), [
    { key: HEARTWOOD.key, n: 2, pursuit: 'gathering' }, { key: PEARL.key, n: 3, pursuit: 'sea' }, { key: ARCANE_ESSENCE.key, n: 1000, pursuit: 'enchanting' },
  ]);
  assert.equal(MASTER_ESSENCE * 5, STORES_MAX, 'a fifth of the Stores: a character can always hold the price');
  assert.equal(new Set(MASTER_CATALYSTS.map((c) => c.pursuit)).size, MASTER_CATALYSTS.length, 'every catalyst its own pursuit');
  assert.equal(MASTER_CATALYSTS.some((c) => Object.keys(c).some((k) => !['key', 'n', 'pursuit'].includes(k))), false, 'no catalyst its own origins: each spent as goods are');
  for (const c of MASTER_CATALYSTS) assert.ok(minedMaterial(c.key), c.key);
  const always = () => 0;
  assert.equal(haulFinds({ sea: false, confirmed: true }, always).pearl, null, 'no Pearl from a river or a lake');
  assert.equal(haulFinds({ sea: true, confirmed: true }, always).pearl, PEARL.key, 'a Pearl at sea, on witnessed ground');
  assert.equal(treeFinds({ cuts: 4, confirmed: false }, always).heartwood, null, 'no Heartwood on unwitnessed ground');
  assert.equal(treeFinds({ cuts: 4, confirmed: true }, always).heartwood, HEARTWOOD.key);
  assert.ok(NO_PACK_FORM.includes(ARCANE_ESSENCE.key), 'the Essence stays in the Stores - its count is the service\'s alone');
});

test('MASTER-ART AN OLDER WORK\'S RECORD names the lines (`l`) only for a Masterwork at the master\'s mint version; AUDIT HORIZONTAL B1: it signs their values, `[kind, value]` or `[kind, value, param]`, held to their shape and never to today\'s pool; the widest the law signs still fits its bound (mutants: `l` on a Superior; on the craft\'s version; the bound back at 512 or 640; two lines let through; a line twice let through)', async () => {
  const base = { p: 'a1b2c3d4e5f60718', s: 'acct-0001', h: 'char-0001', r: SWORD.id, q: MASTERWORK, m: 'Mac', c: 4242, i: 1, v: MINT_V_MASTER, l: SIGNED };
  assert.equal(productRecordValid(base), true);
  assert.ok(MINT_V_MASTER < MINT_VERSION, 'a mint version of its own, before the gems of a craft');
  assert.equal(productRecordValid({ ...base, q: 3 }), false);
  assert.equal(productRecordValid({ ...base, v: MINT_V_MASTER - 1 }), false);
  assert.equal(productRecordValid({ ...base, v: undefined }), false);
  assert.equal(productRecordValid({ ...base, l: undefined }), true, 'a Masterwork of the master\'s version without lines is the old shape');
  // the shape: three lines, each a kind's word, a whole value and a param (a word or a whole number) or none, none twice
  for (const l of [LINES, SIGNED.slice(0, 2), [...SIGNED, ['leech', 8]], [SIGNED[0], SIGNED[1], SIGNED[1]], [['damage', 31.5], SIGNED[1], SIGNED[2]],
    [['damage', '31'], SIGNED[1], SIGNED[2]], [['damage'], SIGNED[1], SIGNED[2]], [SIGNED[0], ['stat', 12, 'Str ength'], SIGNED[2]],
    [SIGNED[0], ['skill', 22, -1], SIGNED[2]], [SIGNED[0], ['stat', 12, 'strength', 1], SIGNED[2]], 'damage']) {
    assert.equal(productRecordValid({ ...base, l }), false, JSON.stringify(l));
  }
  assert.equal(masterRecordLinesValid([['damage', 31], ['skill', 22, 29], ['slayer', 25, 'undead']]), true, 'a skill\'s param a number');
  // the law of the day it was made was the service's: a line today's pool gives no sword is still the record's word
  assert.equal(masterChoiceRefusal(SWORD, GEMS, ['armor', 'stat:strength', 'elemental:frost']), 'line');
  assert.equal(productRecordValid({ ...base, l: [['armor', 15], SIGNED[1], SIGNED[2]] }), true, 'history, not today\'s pool');
  const rec = await mintProductRecord({ ...base, i: undefined }, null, { subtle, nowS: 1 });
  assert.deepEqual(masterLinesOf(rec), SIGNED);
  assert.deepEqual(masterLinesOfRecord(masterLinesOf(rec)), SIGNED_AFFIXES, 'read back as the piece carries them');
  assert.deepEqual(masterKeysOf(SIGNED_AFFIXES), LINES, 'and the keys the station chose');
  assert.equal(masterLinesOf(await mintProductRecord({ ...base, l: null, i: undefined }, null, { subtle, nowS: 1 })), null);
  // the widest: the longest master recipe, its three widest lines at their Legendary tops, the longest ids, and a mark of 32
  // three-byte letters (makerMark keeps them; it strips a control character)
  let worst = null;
  const lineAtTop = (o) => [o.id, AFFIX_RANGES[o.id].legendary[1], ...(o.param === undefined ? [] : [o.param])];
  const wide = (o) => JSON.stringify(lineAtTop(o)).length;
  for (const r of RECIPES.filter(masterRecipe)) {
    const every = GEM_IDS.flatMap((kind) => masterOptions(r, `gem:perfect-${kind}`).map((option) => ({ ...option, gem: `gem:perfect-${kind}` })));
    const nums = every.filter((option, at) => !option.spell && every.findIndex((other) => other.key === option.key) === at).sort((a, b) => wide(b) - wide(a)).slice(0, 3);
    const len = r.id.length + nums.reduce((n, o) => n + wide(o), 0);
    if (!worst || len > worst.len) worst = { len, r, nums };
  }
  assert.equal(masterChoiceRefusal(worst.r, worst.nums.map((o) => o.gem), worst.nums.map((o) => o.key)), null);
  const l = worst.nums.map(lineAtTop);
  const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const widest = await mintProductRecord({ p: 'f'.repeat(16), s: 'S'.repeat(40), h: 'H'.repeat(64), r: worst.r.id, q: MASTERWORK, m: makerMark('中'.repeat(40)), c: 0xffffffff, a: true,
    u: worst.r.kind === 'garment' ? 9 : null, v: MINT_V_MASTER, l }, kp.privateKey, { subtle, nowS: 9_999_999_999 });
  assert.ok(widest.length > 600 && widest.length <= PRODUCT_RECORD_MAX, `${widest.length}`);
  assert.deepEqual(readProductRecord(widest).l, l, 'and read back whole');
});

test('MASTER-ART AN OLDER WORK\'S MINT: its record makes a Legendary of exactly its lines at the values it signs - its maker\'s mark its name, no record, no enchantment, its worth its lines\'; the same record without its lines makes the Masterwork it always did; the market takes it as minted; no temper, no Reforge, no item maker (mutants: the lines laid at another version; the Rare roll laid over them; a Legendary let into the item maker; AUDIT HORIZONTAL B1: the values read at today\'s band)', () => {
  const made = { recipe: SWORD.id, quality: MASTERWORK, seed: 4242, maker: 'Mac', marked: true, version: MINT_V_MASTER, lines: SIGNED };
  const sword = mintPiece(made, 'a1b2c3d4e5f60718');
  const lines = SIGNED_AFFIXES;
  assert.deepEqual([sword.rarity, sword.affixes, sword.legendary, sword.enchantments ?? [], sword.isIdentified], ['legendary', lines, undefined, [], true]);
  // the values are the record's, never the seed's roll under today's ranges
  const signedElsewhere = [['damage', 23], ['stat', 11, 'strength'], ['elemental', 7, 'frost']];
  assert.deepEqual(mintPiece({ ...made, lines: signedElsewhere }, 'a1b2c3d4e5f60718').affixes, [{ id: 'damage', value: 23 }, { id: 'stat', param: 'strength', value: 11 }, { id: 'elemental', param: 'frost', value: 7 }]);
  assert.equal(mintPiece({ ...made, lines: LINES }, 'a1b2c3d4e5f60718').rarity, 'rare', 'keys of no value are no Master\'s record: the Masterwork\'s Rare roll');
  assert.equal(sword.name, 'Longsword', 'a Masterwork\'s mark is its name (itemNameParts)');
  assert.equal(sword.value, itemBaseValue(sword) + affixesWorth(lines, sword));
  assert.equal(isMasterWork(sword), true);
  assert.equal(asMinted(sword), true);
  assert.deepEqual(itemFindings(sword), []);
  const plain = mintPiece({ ...made, lines: null }, 'a1b2c3d4e5f60718');
  assert.equal(plain.rarity, 'rare', 'no lines: the Masterwork\'s Rare roll');
  const before = mintPiece({ ...made, version: MINT_V_MASTER - 1 }, 'a1b2c3d4e5f60718');
  assert.equal(before.rarity, 'rare', 'lines on a record of the craft\'s version are not laid');
  const unmarked = mintPiece({ ...made, maker: null }, 'a1b2c3d4e5f60718');
  assert.match(unmarked.name, /^Slayer's Longsword of the Titan$/, 'no mark: the name its lines give, at the Legendary band');
  const gl = [['standing', 6, 'nobility'], ['warmth', 8], ['dry', 40]];
  const garment = mintPiece({ recipe: 'garment-141:standard', quality: MASTERWORK, seed: 9, maker: 'Mac', version: MINT_V_MASTER, lines: gl, dye: 3 }, 'b1b2c3d4e5f60718');
  assert.deepEqual([garment.rarity, garment.affixes.map((a) => a.id), garment.dye], ['legendary', ['standing', 'warmth', 'dry'], 3], 'a garment\'s too, whatever the switch');
  assert.equal(temperRefusal(sword), 'rarity', 'no temper - law 7\'s tiers');
  assert.equal(salvageShards(sword), 0, 'no shards - a made piece breaks at the Enchanting Station alone');
  assert.equal(reforgeEssence(sword.rarity), null, 'no Reforge with Essence');
  assert.deepEqual([sword.isIdentified, keptEnchantments(sword)], [true, []], 'the item maker takes a Master\'s work too');
  assert.equal(itemMakerFilter(sword, 'WeaponsAndArmor'), true);
  assert.equal(itemMakerFilter(mintPiece({ ...made, lines: null }, 'c1b2c3d4e5f60718'), 'WeaponsAndArmor'), true, 'a Masterwork Rare still goes in (MAKER-RARE)');
});

test('MASTER-ART THE ITEM LAW holds an older Master\'s work to its shape - a made Legendary of no record, a Masterwork, three lines in the Legendary band, one spell affix at most, nothing laid on after; a found Legendary keeps its record\'s law (mutants: the count unread; a line past the band let through; an enchantment let through; the quality unread)', () => {
  const sword = mintPiece({ recipe: SWORD.id, quality: MASTERWORK, seed: 4242, maker: 'Mac', marked: true, version: MINT_V_MASTER, lines: SIGNED }, 'a1b2c3d4e5f60718');
  const top = AFFIX_RANGES.damage.legendary[1];
  const cases = [
    [{}, []],
    [{ affixes: [{ id: 'damage', value: top + 1 }, ...sword.affixes.slice(1)] }, ['affixes', 'shape']],   // past every band: the field's own shape too
    [{ affixes: [{ id: 'damage', value: 19 }, ...sword.affixes.slice(1)] }, ['affixes']],
    [{ affixes: sword.affixes.slice(0, 2) }, ['legendary']],
    [{ affixes: [...sword.affixes, { id: 'leech', value: 8 }] }, ['legendary']],
    [{ affixes: [sword.affixes[0], { id: 'castSpeed', value: AFFIX_RANGES.castSpeed.legendary[0] }, { id: 'potency', value: AFFIX_RANGES.potency.legendary[0] }] }, ['legendary']],
    [{ quality: 3 }, ['legendary']],
    [{ enchantments: [{ type: 1, param: 1 }] }, ['enchantments']],
    [{ exalted: true }, ['legendary']],
    [{ honed: 1 }, ['legendary']],
  ];
  for (const [over, want] of cases) assert.deepEqual(itemFindings({ ...sword, ...over }), want, JSON.stringify(over));
  const found = { ...sword, provenance: undefined, quality: undefined, maker: undefined, recipe: undefined };
  assert.deepEqual(itemFindings(found), ['legendary'], 'no provenance: a Legendary of no record is no Legendary at all');
});
