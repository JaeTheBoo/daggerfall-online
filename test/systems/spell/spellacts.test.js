// The four spell acts (src/systems/spell/spellActs.js) through the page's one door (realmActs.js doAct) to a home
// whose judge is the game server's own (game-server/src/actVerdict.js judgeBody). Every spell move an honest player
// makes online goes through: a spell of each kind a shop offers, a made spell (one whose effects allow no range in
// common too), a new name, a new icon, the icon hidden and shown, a delete, a swap, a sort, and a curse's spells as it
// starts and ends. The page's own rule predicts each answer, and at every checkpoint the home keeps nothing against
// the page (saveOwners.js mergeServerFields). Then each act's refusals, and the shop's and the maker's prices.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../../src/characters/playerEntity.js';
import { snapshotPlayer, restorePlayer } from '../../../src/systems/save/save.js';
import { SKILLS, levelUpSkillSum } from '../../../src/systems/skills.js';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings, MAX_SPELL_NAME } from '../../../src/systems/spell/spellMaker.js';
import { doAct, setActHome, ACT_REFUSALS } from '../../../src/systems/realmActs.js';
import { runActRule } from '../../../src/systems/realmActRules.js';
import { mergeServerFields } from '../../../src/net/realm/saveOwners.js';
import { BOOT_KIND, SPELL_RENAME_MAX } from '../../../src/net/realm/actKinds.js';
import { judgeBody } from '../../../game-server/src/actVerdict.js';
import { resurrectionSpell } from '../../../src/systems/resurrect.js';
import { sharedCartographySpell } from '../../../src/systems/party/partyMap.js';
import { signatureSpell } from '../../../src/systems/signatureSpells.js';
import { PATHS } from '../../../src/systems/arcanePaths.js';
import { createVampirismCurse, cureVampirism, VAMPIRE_BASE_SPELLS, VAMPIRE_CLAN_SPELLS } from '../../../src/systems/vampirism.js';
import { VAMPIRE_CLANS } from '../../../src/systems/infection.js';
import { VAMPIRE_SPELL_TAG } from '../../../src/systems/lycanthropy.js';
import { openCurseBookDoor } from '../../../src/systems/spell/curseBookAsk.js';
import { madeRows, nextMadeIndex, spellNameOk, offeredSpell, curseBookOf } from '../../../src/systems/spell/spellActs.js';
import {
  presentedCost, shopPrice, offerPrice, spellOfferPrice, makerPrice, setShopSky, shopMinutes,
} from '../../../src/systems/spell/spellPrices.js';
import { chapterPriced, CHAPTER_BANDS } from '../../../src/net/npcChapterLaw.js';
import { getHolidayId, HOLIDAYS } from '../../../src/systems/holidays.js';
import { stockEffect, stockSpell, stockOf } from '../../spellShop.mjs';

const { Destruction: DES, Restoration: RES, Alteration: ALT, Illusion: ILL, Thaumaturgy: THA, Mysticism: MYS } = SKILLS;
const { ShortBlade: SB, LongBlade: LB, Archery: AR, HandToHand: HH, Axe: AX, BluntWeapon: BL } = SKILLS;
const WARDEN = PATHS.find((p) => p.id === 'warden');
const CLAN = VAMPIRE_CLANS.Vraseth;

/** The stock records: two spells the shops sell, one they never do, and the records a vampire's curse grants. */
const CURSE_IDS = [...VAMPIRE_BASE_SPELLS, ...VAMPIRE_CLAN_SPELLS[CLAN]];
const RECORDS = [
  stockSpell('Arc Bolt', 30),
  stockSpell('Frost Kiss', 31, { element: 1, rangeType: 1, effects: [stockEffect(4, 0, { magnitudeBaseHigh: 12 }), { type: -1, subType: -1 }, { type: -1, subType: -1 }] }),
  stockSpell('!Hidden', 32),
  ...CURSE_IDS.map((id) => stockSpell(`!Curse ${id}`, id, { rangeType: 0, element: 4, effects: [stockEffect(14, 255), { type: -1, subType: -1 }, { type: -1, subType: -1 }] })),
];
const STOCK = new Map(RECORDS.map((s) => [s.index, s]));

/** A realm character as its page holds it: a spellsword with a spellbook in the pack, the Warden's schools mastered,
 *  and its level's sums as creation sets them, which a boot reads (actVerdict.js bootLeveling). */
function character(gold = 500_000) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  e._online = true;
  e.skills = new Array(35).fill(40);
  e.career = { name: 'Spellsword', primarySkills: [DES, ALT, LB], majorSkills: [SB, RES, AR], minorSkills: [ILL, THA, MYS, HH, AX, BL] };
  Object.assign(e, { masteredSkills: [ALT, RES], arcanePath: WARDEN.id, goldPieces: gold, characterId: 'r0123456789abcdef0123' });
  e.startingLevelUpSkillSum = e.currentLevelUpSkillSum = levelUpSkillSum(e);
  e.items = [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }];
  e.spells = [];
  e.activeEffects = [];
  return e;
}

const saveOf = (entity) => JSON.parse(JSON.stringify(snapshotPlayer(entity, {})));
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(body)), { spellsByIndex: STOCK });

/** The book an act's rule makes of `save` on a page: the prediction the page acts on. */
function predicted(save, k, a) {
  const page = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  assert.ok(restorePlayer(page, structuredClone(save), STOCK, { repairCurses: false }));   // the live page, not a load
  page._online = true;
  const r = runActRule(page, k, a);
  return r.ok ? saveOf(page).spells : null;
}

/**
 * A realm home for `entity`: it boots from the page's save, keeps the server's fields, and judges each act on the
 * page's checkpoint merged with them, as the relay's homes do. It notes each field it kept against the page, and each
 * act whose answer the page's own rule did not predict.
 */
function judgeHome(entity) {
  const home = { lost: null, fields: {}, kept: [], unpredicted: [], asked: [] };
  const boot = judged({ id: 'b', k: BOOT_KIND, save: saveOf(entity) });
  assert.equal(boot.status, 200);
  home.fields = boot.body.set;
  /** The page's checkpoint as the home merges it. */
  home.checkpoint = () => {
    const m = mergeServerFields(home.fields, saveOf(entity));
    home.kept.push(...m.kept);
    return m;
  };
  home.act = (k, a) => {
    home.asked.push(k);
    const save = home.checkpoint().save;
    const r = judged({ id: `a${home.asked.length}`, k, a, save });
    if (r.status !== 200) return { ok: false, why: r.body?.why ?? String(r.status) };
    if (r.body.ok) {
      if (JSON.stringify(predicted(save, k, a)) !== JSON.stringify(r.body.set.spells)) home.unpredicted.push(k);
      home.fields = { ...home.fields, ...r.body.set };
    }
    return r.body;
  };
  return home;
}

const names = (entity) => entity.spells.map((s) => s.name);
const unload = stockOf(RECORDS);
test.after(() => { unload(); setActHome(null); openCurseBookDoor(null); });

test('spell acts, the honest flow: every spell move a player makes online passes the server, and the page and the home never disagree', async () => {
  const me = character();
  const home = judgeHome(me);
  setActHome(home);
  openCurseBookDoor(me);
  try {
    // a shop's every kind of offer: a stock spell, the online shelf's two ready-made spells, the path's signature
    let gold = me.goldPieces;
    for (const [spell, q, f] of [[STOCK.get(30), 12, 1], [STOCK.get(31), 255, CHAPTER_BANDS[0].price], [resurrectionSpell(), 0, 1], [sharedCartographySpell(), 40, 1], [signatureSpell(WARDEN.id), 20, 1]]) {
      const price = spellOfferPrice(spell, me, { quality: q, factor: f });
      const r = await doAct(me, 'spellBuy', { i: spell.index, q, f });
      assert.equal(r.ok, true, `${spell.name}: ${r.text}`);
      assert.equal(me.goldPieces, gold - price, `${spell.name} costs what the shop showed`);
      gold = me.goldPieces;
    }
    assert.deepEqual(names(me), ['Arc Bolt', 'Frost Kiss', resurrectionSpell().name, sharedCartographySpell().name, signatureSpell(WARDEN.id).name]);
    // the maker's spells: one effect, and two whose ranges have none in common (any range is allowed then)
    const made = (effects, r, l, m) => ({ e: madeRows({ effects: effects.map(([type, subType]) => ({ type, subType, ...blankEffectSettings() })) }), r, l, m, i: 5, f: 1 });
    for (const a of [made([[4, 0]], 2, 0, 'Ember'), made([[14, 255], [4, 0]], 0, 4, 'Leap and Strike')]) {
      const r = await doAct(me, 'spellMake', a);
      assert.equal(r.ok, true, `${a.m}: ${r.text}`);
    }
    assert.deepEqual(me.spells.slice(-2).map((s) => [s.name, s.index]), [['Ember', -1], ['Leap and Strike', -2]]);
    // the book's edits: a name (in a translated name's longer bound too), an icon, the icon hidden and shown again
    for (const a of [{ x: 0, m: 'Bolt of Arcs' }, { x: 1, m: 'x'.repeat(SPELL_RENAME_MAX) }, { x: 0, i: 33 }, { x: 0, o: 1 }, { x: 0, o: 0 }]) {
      const r = await doAct(me, 'spellEdit', a);
      assert.equal(r.ok, true, `${JSON.stringify(a)}: ${r.text}`);
    }
    assert.deepEqual([me.spells[0].name, me.spells[0].icon, me.spells[0].noIcon, me.spells[0].custom], ['Bolt of Arcs', 33, false, true]);
    // the page's own edits, which the home takes as they stand: a delete, a swap, a sort
    me.spells.splice(2, 1);
    assert.deepEqual(home.checkpoint().kept, []);
    [me.spells[0], me.spells[1]] = [me.spells[1], me.spells[0]];
    assert.deepEqual(home.checkpoint().kept, []);
    me.spells.sort((a, b) => a.name.localeCompare(b.name));
    assert.deepEqual(home.checkpoint().kept, []);
    // a curse's spells: asked of the realm as it starts, and as it ends
    createVampirismCurse(me, CLAN, { now: 0 });
    for (let i = 0; i < 8; i++) await new Promise((r) => setImmediate(r));
    assert.deepEqual(me.spells.filter((s) => s.tag === VAMPIRE_SPELL_TAG).map((s) => s.index), CURSE_IDS, 'the curse\'s spells, from the server');
    assert.deepEqual(home.checkpoint().kept, []);
    cureVampirism(me);
    for (let i = 0; i < 8; i++) await new Promise((r) => setImmediate(r));
    assert.ok(!me.spells.some((s) => s.tag === VAMPIRE_SPELL_TAG), 'the cure takes them, through the server too');
    assert.equal(home.asked.filter((k) => k === 'curseSpells').length, 2);
    assert.equal(home.asked.length, 5 + 2 + 5 + 2, 'every act went to the server: five sales, two makes, five edits, the curse twice');
    assert.deepEqual(home.checkpoint().kept, []);
    assert.deepEqual(home.kept, [], 'no field was ever kept against the page');
    assert.deepEqual(home.unpredicted, [], 'the page\'s rule predicted every answer');
    // and the book the home keeps is the page's, through a save and a load
    const again = character();
    assert.ok(restorePlayer(again, saveOf(me), STOCK));
    assert.deepEqual(saveOf(again).spells, saveOf(me).spells);
    assert.deepEqual(saveOf(me).spells, home.fields.spells);
  } finally {
    setActHome(null);
    openCurseBookDoor(null);
  }
});

test('spell acts: what the rules refuse, the page refuses before it asks, and the server refuses for a page that asks anyway', async () => {
  const me = character(1);
  me.spells = [STOCK.get(30)];
  const cases = [
    ['spellBuy', { i: 32, q: 0, f: 1 }, 'That spell is not for sale here.'],
    ['spellBuy', { i: 999, q: 0, f: 1 }, 'That spell is not for sale here.'],
    ['spellBuy', { i: 30, q: 0, f: 0.5 }, 'That spell is not for sale here.'],
    ['spellBuy', { i: 31, q: 0, f: 1 }, 'You do not have enough gold for that spell.'],
    ['spellBuy', { i: resurrectionSpell().index, q: 0, f: 1 }, 'You do not have enough gold for that spell.'],
    ['spellMake', { e: [[4, 0, ...Object.values(blankEffectSettings()).map(() => 1)]], r: 2, l: 0, m: 'Ember', i: 5, f: 1 }, 'You do not have enough gold for that spell.'],
    ['spellEdit', { x: 1, m: 'Elsewhere' }, 'That spell is not in your book.'],
    // the next ones no page sends: the server's door refuses their shape before any rule (actKinds.js)
    ['spellEdit', { x: -1, i: 2 }, 'That spell is not in your book.', 'shape'],
    ['spellEdit', { x: 0, i: 69 }, 'That spell icon does not exist.', 'shape'],
    ['spellEdit', { x: 0, o: 2 }, 'That spell icon does not exist.', 'shape'],
    ['spellEdit', { x: 0, m: '' }, `Give the spell a name of 1 to ${SPELL_RENAME_MAX} characters.`, 'shape'],
    ['spellEdit', { x: 0, m: 'a\u0007b' }, `Give the spell a name of 1 to ${SPELL_RENAME_MAX} characters.`, 'shape'],
    ['spellEdit', { x: 0 }, `Give the spell a name of 1 to ${SPELL_RENAME_MAX} characters.`, 'shape'],
  ];
  for (const [k, a, text, door] of cases) {
    assert.equal(ACT_REFUSALS[k](me, a), text, `${k} ${JSON.stringify(a)}: the page's own refusal`);
    const r = judged({ id: 'c', k, a, save: saveOf(me) });
    if (door) assert.deepEqual([r.status, r.body.why], [400, door], `${k} ${JSON.stringify(a)}: the server's door`);
    else assert.deepEqual([r.status, r.body.ok, r.body.why], [200, false, text], `${k} ${JSON.stringify(a)}: the server's rule`);
  }
  // with the gold, a made number past its spinner is refused, never lowered to it
  const rich = character();
  const row = madeRows({ effects: [{ type: 4, subType: 0, ...blankEffectSettings() }] })[0];
  const past = [...row];
  past[9] = 200;   // magnitudeBaseHigh: a byte, past the spinner's top of 100
  const r = judged({ id: 'c', k: 'spellMake', a: { e: [past], r: 2, l: 0, m: 'Too Much', i: 5, f: 1 }, save: saveOf(rich) });
  assert.deepEqual([r.body.ok, r.body.why], [false, 'The spell maker cannot make that spell.']);
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [past], r: 2, l: 0, m: 'Too Much', i: 5, f: 1 }), 'The spell maker cannot make that spell.');
  // Spell Absorption's chance stops at 50, where the maker's record would lower a higher one: the act refuses it
  const absorb = madeRows({ effects: [{ type: 20, subType: 255, ...blankEffectSettings() }] })[0];
  const sponge = (chance) => ({ e: [[...absorb.slice(0, 5), chance, ...absorb.slice(6)]], r: 0, l: 4, m: 'Sponge', i: 5, f: 1 });
  assert.equal(ACT_REFUSALS.spellMake(rich, sponge(50)), null, 'at the spinner\'s top it is made');
  assert.equal(ACT_REFUSALS.spellMake(rich, sponge(51)), 'The spell maker cannot make that spell.');
  assert.equal(judged({ id: 'c', k: 'spellMake', a: sponge(51), save: saveOf(rich) }).body.why, 'The spell maker cannot make that spell.');
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [row], r: 2, l: 0, m: 'n'.repeat(MAX_SPELL_NAME + 1), i: 5, f: 1 }), `Give the spell a name of 1 to ${MAX_SPELL_NAME} characters.`);
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [row], r: 2, l: 0, m: 'Ember', i: 70, f: 1 }), 'The spell maker cannot make that spell.');
  // no spellbook, no sale: the classic words
  const bare = character();
  bare.items = [];
  assert.equal(ACT_REFUSALS.spellBuy(bare, { i: 30, q: 0, f: 1 }), 'You have no spellbook!');
  // without the spell records the server cannot read a book's stock spells, so it answers it cannot judge
  const none = judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'c', k: 'spellEdit', a: { x: 0, m: 'Bolt' }, save: saveOf(me) })), { spellsByIndex: null });
  assert.equal(none.status, 503);
});

test('spell acts: offline the rule runs at once, and an unsold, a shelf spell offline and another path\'s signature are no offer', async () => {
  setActHome(null);
  const me = character();
  me._online = false;
  const r = await doAct(me, 'spellBuy', { i: 30, q: 12, f: 1 });
  assert.equal(r.ok, true);
  assert.deepEqual(names(me), ['Arc Bolt']);
  assert.equal(offeredSpell(me, resurrectionSpell().index), null, 'offline the shelf holds no Resurrection');
  assert.equal(offeredSpell(character(), 32), null, 'a record whose name starts with ! is never sold');
  const other = PATHS.find((p) => p.id !== WARDEN.id);
  assert.equal(offeredSpell(character(), signatureSpell(other.id).index), null, 'another path\'s signature is not mine to buy');
  assert.equal(nextMadeIndex([{ index: -3 }, { index: resurrectionSpell().index }, { index: 30 }]), -4, 'a ready-made band never sets the next made index');
  assert.equal(spellNameOk('a'.repeat(MAX_SPELL_NAME)), true);
  assert.equal(spellNameOk('a'.repeat(MAX_SPELL_NAME + 1)), false);
  // a curse's book: its spells kept as they stand, the missing ones added, another curse's taken
  const cursed = character();
  createVampirismCurse(cursed, CLAN, { now: 0 });
  assert.deepEqual(curseBookOf(cursed).filter((s) => s.tag === VAMPIRE_SPELL_TAG).map((s) => s.index), CURSE_IDS);
});

test('spell prices: the shop\'s is the cast cost times four, halved in the Witches Festival, haggled and banded; the maker\'s is its gold, banded; the server reads the sky through its own clock', () => {
  const festival = Array.from({ length: 400 }, (_, day) => day * 1440 + 720).find((m) => getHolidayId(m, 0) === HOLIDAYS.Witches_Festival);
  assert.ok(festival > 0);
  assert.equal(presentedCost(10, 0), 40);
  assert.equal(presentedCost(10, festival), 20, 'the Witches Festival halves it');
  assert.equal(presentedCost(0, festival), 1, 'and never to nothing');
  const skills = { mercantile: 40, personality: 50 };
  const plain = shopPrice(40, { quality: 12, skills, online: true });
  assert.equal(offerPrice({ castCost: 10, minutes: 0, quality: 12, skills, online: true }), plain);
  for (const band of CHAPTER_BANDS) assert.equal(shopPrice(40, { quality: 12, skills, factor: band.price, online: true }), chapterPriced(plain, band.price));
  const me = character();
  const spell = STOCK.get(30);
  assert.equal(makerPrice(spell, me, 1) > 0, true);
  for (const band of CHAPTER_BANDS) assert.equal(makerPrice(spell, me, band.price), chapterPriced(makerPrice(spell, me, 1), band.price));
  try {
    setShopSky(() => 123_456.7);
    assert.equal(shopMinutes(), 123_456, 'the server\'s sky, in whole minutes');
  } finally {
    setShopSky(null);
  }
});
