// The four spell acts (src/systems/spell/spellActs.js) through the page's one door (realmActs.js doAct) to a home
// whose judge is the game server's own (game-server/src/actVerdict.js judgeBody). Every spell move an honest player
// makes online goes through: a spell of each kind a shop offers, a made spell (one whose effects allow no range in
// common too), a new name, a new icon, the icon hidden and shown, a delete, a swap, a sort, and a curse's spells as it
// starts and ends. The page's own rule predicts each answer, at every checkpoint the home keeps nothing against the
// page (saveOwners.js mergeServerFields), and a boot keeps the book. Then each act's refusals, a made spell's index and
// floor, the full book, the clean entries a boot writes, a clan's name, the edits held while an act waits, and the
// shop's and the maker's prices.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { playerEntity } from '../../../src/characters/playerEntity.js';
import { createBankAccounts, createHouses } from '../../../src/systems/banking.js';
import { snapshotPlayer, restorePlayer } from '../../../src/systems/save/save.js';
import { SKILLS, levelUpSkillSum } from '../../../src/systems/skills.js';
import { SPELLBOOK_TEMPLATE_INDEX, blankEffectSettings, MAX_SPELL_NAME, buildCustomSpell } from '../../../src/systems/spell/spellMaker.js';
import { doAct, setActHome, ACT_REFUSALS } from '../../../src/systems/realmActs.js';
import { runActRule } from '../../../src/systems/realmActRules.js';
import { mergeServerFields, serverFieldsOf } from '../../../src/net/realm/saveOwners.js';
import { BOOT_KIND, SPELL_RENAME_MAX, goldKind } from '../../../src/net/realm/actKinds.js';
import { placeChange } from '../../../src/net/realm/homeChange.js';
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
import { storedBook, heldBook, carriedSpell } from '../../../game-server/src/spellBook.js';
import { spellKey, carriedPart, GS_BOOK_MAX } from '../../../src/net/gsWire.js';
import { calculateCastCost } from '../../../src/systems/spellcost.js';
import { RRI_SPELLS } from '../../../src/systems/roleplayRealismItems/rriSpells.js';
import { bookAct, bookActWaits, bookWaitText } from '../../../src/systems/spell/bookActs.js';
import { createOnlineCheckpointClock } from '../../../src/systems/online/onlineCheckpointClock.js';
import { SpellbookWindow } from '../../../src/ui/spellbookWindow.js';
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
  e.bankAccounts = createBankAccounts();   // a character's 71 rows, as its home keeps them
  e.houses = createHouses(e.bankAccounts.length);
  return e;
}

const saveOf = (entity) => JSON.parse(JSON.stringify(snapshotPlayer(entity, {})));
/** A paid act as the page sends it: with its own id. */
const paid = (body) => (goldKind(body.k) && body.a && body.a.i === undefined ? { ...body, a: { ...body.a, i: '00000000000000a1' } } : body);
const judged = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(paid(body))), { spellsByIndex: STOCK });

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
 * act whose answer the page's own rule did not predict. It answers through the page's `settle` (realmHome.js act).
 */
function judgeHome(entity) {
  const home = { lost: null, fields: {}, kept: [], unpredicted: [], asked: [] };
  const boot = judged({ id: 'b', k: BOOT_KIND, save: saveOf(entity) });
  assert.equal(boot.status, 200);
  // the home holds the booted save: its server fields, and the server's slots of the skills' lists with them
  home.fields = { ...serverFieldsOf(saveOf(entity)), ...boot.body.set };
  /** The page's checkpoint as the home merges it. */
  home.checkpoint = () => {
    const m = mergeServerFields(home.fields, saveOf(entity));
    home.kept.push(...m.kept);
    return m;
  };
  home.act = (k, a, settle = (/** @type {any} */ r, /** @type {boolean} */ _late) => r) => {
    home.asked.push(k);
    const save = home.checkpoint().save;
    const r = judged({ id: `a${home.asked.length}`, k, a, save });
    if (r.status !== 200) return settle({ ok: false, why: r.body?.why ?? String(r.status) }, false);
    if (r.body.ok) {
      if (JSON.stringify(predicted(save, k, a)) !== JSON.stringify(r.body.set.spells)) home.unpredicted.push(k);
      home.fields = { ...home.fields, ...r.body.set };
    }
    // a paid act's gold is the home's numbered change, which the session places as it comes
    if (r.body.ok && r.body.own) {
      home.ca = (home.ca ?? 0) + 1;
      const own = { ...r.body.own, n: home.ca };
      placeChange(entity, own);
      return settle({ ...r.body, own }, false);
    }
    return settle(r.body, false);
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
      const r = await doAct(me, 'spellBuy', { s: spell.index, q, f });
      assert.equal(r.ok, true, `${spell.name}: ${r.text}`);
      assert.equal(me.goldPieces, gold - price, `${spell.name} costs what the shop showed`);
      gold = me.goldPieces;
    }
    assert.deepEqual(names(me), ['Arc Bolt', 'Frost Kiss', resurrectionSpell().name, sharedCartographySpell().name, signatureSpell(WARDEN.id).name]);
    // the maker's spells: one effect, and two whose ranges have none in common (any range is allowed then)
    const made = (effects, r, l, m) => ({ e: madeRows({ effects: effects.map(([type, subType]) => ({ type, subType, ...blankEffectSettings() })) }), r, l, m, c: 5, f: 1 });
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
    // a boot keeps that book as it stands, and the seat casts all of it: the spell whose effects share no range too,
    // from the book, for a frame carries no made spell
    assert.deepEqual(judged({ id: 'b2', k: BOOT_KIND, save: saveOf(me) }).body.set.spells, saveOf(me).spells);
    const seat = heldBook(me.spells, STOCK, me);
    assert.deepEqual([seat.dropped, seat.held, seat.book.map((s) => s.name)], [0, 0, names(me)]);
    const leap = me.spells.find((s) => s.name === 'Leap and Strike');
    assert.equal(spellKey(seat.book[me.spells.indexOf(leap)]), spellKey(leap));
    assert.equal(carriedSpell(carriedPart(leap), spellKey(leap), STOCK), null);
  } finally {
    setActHome(null);
    openCurseBookDoor(null);
  }
});

test('spell acts: what the rules refuse, the page refuses before it asks, and the server refuses for a page that asks anyway', async () => {
  const me = character(1);
  me.spells = [STOCK.get(30)];
  const cases = [
    ['spellBuy', { s: 32, q: 0, f: 1 }, 'That spell is not for sale here.'],
    ['spellBuy', { s: 999, q: 0, f: 1 }, 'That spell is not for sale here.'],
    ['spellBuy', { s: 30, q: 0, f: 0.5 }, 'That spell is not for sale here.'],
    ['spellBuy', { s: 31, q: 0, f: 1 }, 'You do not have enough gold for that spell.'],
    ['spellBuy', { s: resurrectionSpell().index, q: 0, f: 1 }, 'You do not have enough gold for that spell.'],
    ['spellMake', { e: [[4, 0, ...Object.values(blankEffectSettings()).map(() => 1)]], r: 2, l: 0, m: 'Ember', c: 5, f: 1 }, 'You do not have enough gold for that spell.'],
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
  const r = judged({ id: 'c', k: 'spellMake', a: { e: [past], r: 2, l: 0, m: 'Too Much', c: 5, f: 1 }, save: saveOf(rich) });
  assert.deepEqual([r.body.ok, r.body.why], [false, 'The spell maker cannot make that spell.']);
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [past], r: 2, l: 0, m: 'Too Much', c: 5, f: 1 }), 'The spell maker cannot make that spell.');
  // Spell Absorption's chance stops at 50, where the maker's record would lower a higher one: the act refuses it
  const absorb = madeRows({ effects: [{ type: 20, subType: 255, ...blankEffectSettings() }] })[0];
  const sponge = (chance) => ({ e: [[...absorb.slice(0, 5), chance, ...absorb.slice(6)]], r: 0, l: 4, m: 'Sponge', c: 5, f: 1 });
  assert.equal(ACT_REFUSALS.spellMake(rich, sponge(50)), null, 'at the spinner\'s top it is made');
  assert.equal(ACT_REFUSALS.spellMake(rich, sponge(51)), 'The spell maker cannot make that spell.');
  assert.equal(judged({ id: 'c', k: 'spellMake', a: sponge(51), save: saveOf(rich) }).body.why, 'The spell maker cannot make that spell.');
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [row], r: 2, l: 0, m: 'n'.repeat(MAX_SPELL_NAME + 1), c: 5, f: 1 }), `Give the spell a name of 1 to ${MAX_SPELL_NAME} characters.`);
  assert.equal(ACT_REFUSALS.spellMake(rich, { e: [row], r: 2, l: 0, m: 'Ember', c: 70, f: 1 }), 'The spell maker cannot make that spell.');
  // no spellbook, no sale: the classic words
  const bare = character();
  bare.items = [];
  assert.equal(ACT_REFUSALS.spellBuy(bare, { s: 30, q: 0, f: 1 }), 'You have no spellbook!');
  // without the spell records the server cannot read a book's stock spells, so it answers it cannot judge
  const none = judgeBody(new TextEncoder().encode(JSON.stringify({ id: 'c', k: 'spellEdit', a: { x: 0, m: 'Bolt' }, save: saveOf(me) })), { spellsByIndex: null });
  assert.equal(none.status, 503);
});

test('spell acts: offline the rule runs at once, and an unsold, a shelf spell offline and another path\'s signature are no offer', async () => {
  setActHome(null);
  const me = character();
  me._online = false;
  const r = await doAct(me, 'spellBuy', { s: 30, q: 12, f: 1 });
  assert.equal(r.ok, true);
  assert.deepEqual(names(me), ['Arc Bolt']);
  assert.equal(offeredSpell(me, resurrectionSpell().index), null, 'offline the shelf holds no Resurrection');
  assert.equal(offeredSpell(character(), 32), null, 'a record whose name starts with ! is never sold');
  const other = PATHS.find((p) => p.id !== WARDEN.id);
  assert.equal(offeredSpell(character(), signatureSpell(other.id).index), null, 'another path\'s signature is not mine to buy');
  assert.equal(nextMadeIndex({ spells: [{ index: -3 }, { index: resurrectionSpell().index }, { index: 30 }] }), -4, 'a ready-made band never sets the next made index');
  assert.equal(nextMadeIndex({ spells: [{ index: -1 }], lastMadeIndex: -3 }), -4, 'nor a deleted made spell\'s');
  assert.equal(nextMadeIndex({ spells: [], lastMadeIndex: resurrectionSpell().index }), -1, 'a ready-made index is no made one');
  assert.equal(spellNameOk('a'.repeat(MAX_SPELL_NAME)), true);
  assert.equal(spellNameOk('a'.repeat(MAX_SPELL_NAME + 1)), false);
  // a curse's book: its spells kept as they stand, the missing ones added, another curse's taken
  const cursed = character();
  createVampirismCurse(cursed, CLAN, { now: 0 });
  assert.deepEqual(curseBookOf(cursed).filter((s) => s.tag === VAMPIRE_SPELL_TAG).map((s) => s.index), CURSE_IDS);
});

const FULL = 'Your spellbook is full. Delete a spell first.';
const UNMADE = 'The spell maker cannot make that spell.';
/** The spellMake act's arguments for a made Damage Health named `m`: each number 1, as the maker starts it, but `over`. */
const madeAct = (m, over = {}) => ({ e: madeRows({ effects: [{ type: 4, subType: 0, ...blankEffectSettings(), ...over }] }), r: 2, l: 0, m, c: 5, f: 1 });

test('spell acts: a made spell\'s index is never used again, each number starts at 1 as the maker\'s spinners do, and a full book takes no more', async () => {
  const me = character();
  const home = judgeHome(me);
  setActHome(home);
  try {
    assert.ok(!Object.hasOwn(saveOf(me), 'lastMadeIndex'), 'a book that never held a made spell writes none');
    assert.equal((await doAct(me, 'spellMake', madeAct('Ember'))).ok, true);
    me.spells.splice(0, 1);   // the page's delete
    assert.equal(nextMadeIndex(me), -2, 'the deleted spell\'s index stays used');
    assert.equal((await doAct(me, 'spellMake', madeAct('Spark'))).ok, true);
    assert.deepEqual(me.spells.map((s) => [s.name, s.index]), [['Spark', -2]]);
    assert.deepEqual([saveOf(me).lastMadeIndex, home.fields.lastMadeIndex, home.kept, home.unpredicted], [-2, -2, [], []]);
    const again = character();
    assert.ok(restorePlayer(again, saveOf(me), STOCK));
    assert.equal(nextMadeIndex(again), -3, 'a load keeps it');
  } finally {
    setActHome(null);
  }
  // 0 is below every spinner; a boot still takes it, for the mod's Knock holds some
  for (const k of Object.keys(blankEffectSettings())) {
    const a = madeAct('Naught', { [k]: 0 });
    assert.equal(ACT_REFUSALS.spellMake(me, a), UNMADE, `${k} at 0`);
    assert.equal(judged({ id: 'c', k: 'spellMake', a, save: saveOf(me) }).body.why, UNMADE, `${k} at 0, on the server`);
  }
  // a book as long as a cast can name takes no sale and no made spell, and a boot keeps no more of a longer one
  const full = character();
  full.spells = Array.from({ length: GS_BOOK_MAX }, () => STOCK.get(30));
  for (const [k, a] of [['spellBuy', { s: 30, q: 12, f: 1 }], ['spellMake', madeAct('One Too Many')]]) {
    const r = judged({ id: 'c', k, a, save: saveOf(full) });
    assert.deepEqual([ACT_REFUSALS[k](full, a), r.body.ok, r.body.why], [FULL, false, FULL], k);
  }
  assert.equal(storedBook([...full.spells, STOCK.get(31)], STOCK).length, GS_BOOK_MAX);
  assert.equal(heldBook([...full.spells, STOCK.get(31)], STOCK).book.length, GS_BOOK_MAX, 'and a seat casts no more');
  full.spells.pop();
  assert.equal(ACT_REFUSALS.spellBuy(full, { s: 30, q: 12, f: 1 }), null, 'one fewer, and the shop sells');
});

test('spell acts: a boot gives each made spell an index of its own, where one was numbered in a ready-made band or shares an index, and the first under an index keeps it (mutants: a band\'s spell set to -1; a shared index kept; the seat unmended; the mended indices given again)', () => {
  const made = (name, index, n) =>
    buildCustomSpell({ slots: [{ type: 4, subType: 0, settings: { ...blankEffectSettings(), magnitudeBaseHigh: n } }], rangeType: 2, element: 0, name, icon: 5, index });
  const rez = resurrectionSpell();
  const me = character();
  me.spells = [made('Banded', -45037, 3), made('First', -1, 2), rez, made('Kept', -23, 4), made('Second', -1, 5), made('Banded Too', -45040, 6), STOCK.get(30)];
  const r = judged({ id: 'b', k: BOOT_KIND, save: saveOf(me) });
  assert.equal(r.status, 200, r.note);
  const named = (book) => book.map((s) => (typeof s === 'number' ? s : [s.name, s.index]));
  const mended = [['Banded', -24], ['First', -1], [rez.name, rez.index], ['Kept', -23], ['Second', -25], ['Banded Too', -26], 30];
  assert.deepEqual(named(r.body.set.spells), mended, 'each made spell under its own index, below the lowest the book held');
  assert.equal(r.body.set.lastMadeIndex, -26, 'and the maker gives none of them again');
  assert.equal(nextMadeIndex({ spells: r.body.set.spells, lastMadeIndex: r.body.set.lastMadeIndex }), -27);
  const again = judged({ id: 'b', k: BOOT_KIND, save: { ...saveOf(me), spells: r.body.set.spells, lastMadeIndex: -26 } });
  assert.deepEqual(again.body.set.spells, r.body.set.spells, 'a mended book boots as it stands');
  const indices = (book) => book.map((s) => (typeof s === 'number' ? s : s.index));
  assert.deepEqual(indices(heldBook(me.spells, STOCK, me).book), indices(r.body.set.spells), 'the seat numbers them as the boot does');
});

test('spell acts: a vampire who bought a curse\'s spell in a shop keeps it beside the curse\'s own copy, through the act, the boot, the seat and the cure', () => {
  const levitate = stockSpell('Levitate', 4, { rangeType: 0, element: 4, effects: [stockEffect(14, 255), { type: -1, subType: -1 }, { type: -1, subType: -1 }] });
  const sold = new Map([...STOCK, [4, levitate]]);
  const judgedSold = (body) => judgeBody(new TextEncoder().encode(JSON.stringify(paid(body))), { spellsByIndex: sold });
  stockOf([...sold.values()]);
  try {
    const me = character();
    const bought = judgedSold({ id: 'c', k: 'spellBuy', a: { s: 4, q: 12, f: 1 }, save: saveOf(me) });
    assert.deepEqual([bought.body.ok, bought.body.set.spells], [true, [4]]);
    me.spells = [levitate];
    createVampirismCurse(me, CLAN, { now: 0 });
    const save = { ...saveOf(me), spells: [4] };   // the book as the realm holds it when the curse asks
    const book = judgedSold({ id: 'c', k: 'curseSpells', a: {}, save }).body.set.spells;
    const curse = CURSE_IDS.map((id) => [id, VAMPIRE_SPELL_TAG]);
    assert.deepEqual(book.map((s) => (typeof s === 'number' ? s : [s.index, s.tag])), [4, ...curse], 'the bought one, and the curse\'s copy of it');
    assert.deepEqual(judgedSold({ id: 'b', k: BOOT_KIND, save: { ...save, spells: book } }).body.set.spells, book, 'a boot keeps both');
    const page = character();
    assert.ok(restorePlayer(page, structuredClone({ ...save, spells: book }), sold));
    const seat = heldBook(page.spells, sold, page).book.filter((s) => s.index === 4);
    assert.deepEqual(seat.map((s) => [s.tag ?? null, s.minimumCastingCost ?? false]), [[null, false], [VAMPIRE_SPELL_TAG, true]], 'the seat casts each at its own price');
    const planted = { ...STOCK.get(31), tag: VAMPIRE_SPELL_TAG, minimumCastingCost: true };
    assert.deepEqual(heldBook([planted], sold, page).book, [STOCK.get(31)], 'a curse\'s tag on a spell no curse grants is no mark');
    for (const effects of ['x', undefined, [null]]) {
      const hole = { index: 4, tag: VAMPIRE_SPELL_TAG, effects };
      assert.deepEqual(heldBook([hole], sold, page).book.map((s) => [s.index, s.tag]), [[4, VAMPIRE_SPELL_TAG]], `the curse's own, its effects ${effects}`);
    }
    cureVampirism(me);
    const cured = judgedSold({ id: 'c', k: 'curseSpells', a: {}, save: { ...saveOf(me), spells: book } });
    assert.deepEqual(cured.body.set.spells, [4], 'the cure takes the curse\'s copy alone');
  } finally {
    stockOf(RECORDS);
  }
});

test('spell acts: the boot and the seat write each entry back clean - no price, mark or field of its own, no spell the shops never sell, and no throw on a hole', () => {
  const me = character();
  const boot = (spells) => {
    const r = judged({ id: 'b', k: BOOT_KIND, save: { ...saveOf(me), spells } });
    assert.equal(r.status, 200, r.note);
    return r.body.set.spells;
  };
  // copies of stock spells saved with a price of their own, a curse's flat price, and marks no book holds
  const priced = [{ ...STOCK.get(31), custom: true, pvpKitCost: 1 }, { ...STOCK.get(30), custom: true, minimumCastingCost: true, pvpKit: true, junk: 'x'.repeat(1000) }];
  assert.deepEqual(boot(priced), [{ ...STOCK.get(31), custom: true }, { ...STOCK.get(30), custom: true }]);
  const cost = (s) => calculateCastCost(s, me, { online: true }).sp;
  assert.deepEqual(heldBook(priced, STOCK, me).book.map(cost), [STOCK.get(31), STOCK.get(30)].map(cost), 'the seat casts each at its record\'s price');
  // an entry whose effects hold a hole, one no shop sells and an index no record answers: the boot answers without them
  assert.deepEqual(boot([{ index: 31, name: 'x', custom: true, rangeType: 1, element: 1, effects: [null] }, 32, 30, 9999]), [30]);
  assert.deepEqual(heldBook([STOCK.get(32)], STOCK, me).book, []);
  // the mod's spell a newborn holds, with a price, a name past a book's bound and a field of its own: the mod's record
  const shock = RRI_SPELLS.minorShock;
  const named = [{ ...shock, name: 'Shock', custom: true, pvpKitCost: 1 }, { ...shock, name: 'n'.repeat(100_000), junk: 'y' }];
  assert.deepEqual(boot(named), [{ ...shock, name: 'Shock', custom: true }, { ...shock }]);
});

test('spell acts: a vampire\'s clan named like an object\'s own key has no spells of its own, and the boot and the act answer', () => {
  for (const clan of ['constructor', 'toString', '__proto__', 'hasOwnProperty', 999]) {
    const me = character();
    createVampirismCurse(me, CLAN, { now: 0 });
    const save = { ...saveOf(me), spells: [] };
    for (const a of save.activeEffects) if (a?.kind === 'racialOverride') a.clan = clan;
    for (const k of [BOOT_KIND, 'curseSpells']) {
      const r = judged({ id: 'c', k, a: {}, save });
      assert.equal(r.status, 200, `${clan} ${k}: ${r.note}`);
      assert.deepEqual(r.body.set.spells.map((s) => [s.index, s.tag]), VAMPIRE_BASE_SPELLS.map((i) => [i, VAMPIRE_SPELL_TAG]), `${clan} ${k}`);
    }
  }
});

test('spell acts: while a book act waits the book takes no delete, swap or sort, and a paid yes asks for a checkpoint at once', async () => {
  const me = character();
  me.spells = [STOCK.get(31), STOCK.get(30)];
  const home = judgeHome(me);
  /** @type {(() => void)[]} */
  const asked = [];
  const answer = () => { for (const f of asked.splice(0)) f(); };
  setActHome({ act: (k, a, settle) => new Promise((resolve) => { asked.push(() => resolve(home.act(k, a, settle))); }) });
  let checkpoints = 0;
  // a checkpoint that lands moves the last save, which is how the clock knows its ask got past the gate
  const clock = createOnlineCheckpointClock({ session: { lost: false, savedAt: 1000 }, checkpoint: () => { checkpoints++; }, lastAt: () => 1000 + checkpoints, say: () => {}, now: () => 1000 });
  clock.frame(1000);   // an ask an earlier test left
  checkpoints = 0;
  try {
    const book = new SpellbookWindow({ spells: () => me.spells, entity: me, castCost: () => 5 });
    book.deleteButton();   // the question asked before the act
    const bought = bookAct(me, 'spellBuy', { s: 30, q: 12, f: 1 });
    assert.equal(bookActWaits(me), true);
    book.confirmDelete(true);
    assert.deepEqual([book.top, book._noteRows, me.spells.length], ['note', [bookWaitText()], 2], 'its Yes is held, and the book says why');
    book.top = null;
    book.deleteButton();
    assert.deepEqual([book.top, book._noteRows], ['note', [bookWaitText()]], 'and a new delete asks nothing');
    book.top = null;
    book.swap(1);
    book.confirmSort(true);
    assert.deepEqual(names(me), ['Frost Kiss', 'Arc Bolt'], 'and so are the swap and the sort');
    // the sort closed that book: an open one holds the edit and says so at once
    const editing = new SpellbookWindow({ spells: () => me.spells, entity: me, castCost: () => 5 });
    editing._editAct({ x: 0, m: 'Held' });
    assert.deepEqual([editing.top, editing._noteRows], ['note', [bookWaitText()]], 'an edit is held at once, in the book\'s own words');
    assert.equal(asked.length, 1, 'and an edit is not asked');
    answer();
    assert.equal((await bought).ok, true);
    assert.equal(bookActWaits(me), false);
    clock.frame(1000);
    assert.equal(checkpoints, 1, 'the sale\'s yes asked for a checkpoint');
    const renamed = bookAct(me, 'spellEdit', { x: 0, m: 'Chill' });
    answer();
    assert.equal((await renamed).ok, true);
    clock.frame(1000);
    assert.equal(checkpoints, 1, 'an edit costs no gold, and asks none');
    const open = new SpellbookWindow({ spells: () => me.spells, entity: me, castCost: () => 5 });
    open.deleteButton();
    open.confirmDelete(true);
    assert.deepEqual(names(me), ['Arc Bolt', 'Arc Bolt'], 'with nothing waiting, the delete goes');
    assert.deepEqual([home.checkpoint().kept, home.kept, home.unpredicted], [[], [], []]);
  } finally {
    setActHome(null);
  }
});

test('spell acts: a sale the realm answers late holds the book until it lands, and its late yes asks for a checkpoint (mutants: the book let go at the timeout; the late sale never saved)', async () => {
  const me = character();
  me.spells = [STOCK.get(31)];
  const home = judgeHome(me);
  /** @type {(() => unknown)[]} */
  const late = [];
  // the home's timeout: the page hears it at once, and the answer judged on the ask comes later (realmHome.js act)
  setActHome({ act: (k, a, settle) => {
    const r = home.act(k, a);
    late.push(() => settle(r, true));
    return Promise.resolve(settle({ ok: false, why: 'timeout' }, false));
  } });
  let checkpoints = 0;
  // a checkpoint that lands moves the last save, which is how the clock knows its ask got past the gate
  const clock = createOnlineCheckpointClock({ session: { lost: false, savedAt: 1000 }, checkpoint: () => { checkpoints++; }, lastAt: () => 1000 + checkpoints, say: () => {}, now: () => 1000 });
  clock.frame(1000);   // an ask an earlier test left
  checkpoints = 0;
  try {
    assert.equal((await bookAct(me, 'spellBuy', { s: 30, q: 12, f: 1 })).ok, false);
    assert.equal(bookActWaits(me), true, 'the late answer may still write the book');
    const book = new SpellbookWindow({ spells: () => me.spells, entity: me, castCost: () => 5 });
    book.deleteButton();
    assert.deepEqual([book.top, book._noteRows, names(me)], ['note', [bookWaitText()], ['Frost Kiss']], 'so a delete asks nothing');
    clock.frame(1000);
    assert.equal(checkpoints, 0);
    late.splice(0).forEach((f) => f());
    assert.equal(bookActWaits(me), false);
    assert.deepEqual(names(me), ['Frost Kiss', 'Arc Bolt'], 'the late yes wrote the book');
    clock.frame(1000);
    assert.equal(checkpoints, 1, 'and asked for a checkpoint, so the save holds the gold it cost');
  } finally {
    setActHome(null);
  }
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
