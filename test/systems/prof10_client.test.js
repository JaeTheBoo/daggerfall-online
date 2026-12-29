// PROF10 (2026-10-02) - JEWELCRAFTING AS THE CLIENT MAKES IT: The Jeweler's Bench on the Stores page (a Pawn Shop's or a
// Gem Store's, 50 gold a piece; a home's jeweller's bench): DFU's eight pieces by piece and base, a gem a recipe, their
// inputs and ranks, the points each piece will carry, the odds; THE FACET (the stone turning toward the light, stopped in
// its window - every facet caught a clean act); Quick craft, Gentle acts, one act a page, Escape setting the stone down; a
// Wand's Heartwood and a Lapidary's Siege-cracked Gem; Jewelcrafting practised on the Professions page; the pieces as items
// (DFU's own jewellery, its quality, its name of its metal and gem, its enchantment points read by DFU's item maker); and
// the done-when, driven through the real Worker: A GOLD RUBY RING CUT WITH A CLEAN FACET AT A GEM STORE'S BENCH FROM THE
// STORES' GOLD AND RUBY, INTO THE PACK AS DFU'S OWN RING CARRYING GOLD'S AND THE GEM'S POINTS TO THE ITEM MAKER; A
// GEMCUTTER'S RING AT +30%, LISTED AND MINTED AGAIN FROM THE MARKET WITH ITS HAND; A LAPIDARY'S SIEGE-CRACKED GEM SET AS A
// DIAMOND. Then the hosts' wiring. bible/06-Systems/Professions-Arc.md 3.3, 9.3, 9.4, 36.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { T0, sessionStorageOf } from '../accountDb.mjs';
import { recordOf, layRecord } from '../realmSeat.mjs';   // INT19: the pack's piece in the record the listing takes it out of
import { accountProf, SESSION_KEY, accountRefusalText } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { xpForRank, JEWEL_FEE } from '../../src/net/professionLaw.js';
import { recipeById, MASTERWORK, QUALITY_EFFECTS } from '../../src/net/recipeLaw.js';
import { mintPiece, mintPieces, craftedText, asMinted, JEWEL_KEPT_TEXT, pieceOfRecipe, jewelItem } from '../../src/systems/smithItems.js';
import { materialLabel } from '../../src/systems/professions/profItems.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { itemEnchantmentPower, craftedJewelPoints, applyEnchantments, craftedJewelRecipe, keptEnchantments, enchantDecision } from '../../src/systems/enchanting.js';
import { enchantmentSettings } from '../../src/systems/enchantmentCatalogue.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { ItemMakerWindow, itemMakerFilter, ITEM_RECTS } from '../../src/ui/item/itemMakerWindow.js';
import { validLootItem } from '../../src/systems/loot/loot.js';
import { rarityEligible, RARE_FLAVOURS } from '../../src/systems/loot/lootRarity.js';
import { PORT_SPECS } from '../../src/ui/enhanced/enhancedPorts.js';   // AUDIT PROF-541 J3: the Enhanced+ skin's item maker
import { enchantmentRowCost } from '../../src/systems/enchanting.js';   // AUDIT PROF-541 J4
import { MAX_ENCHANTMENTS } from '../../src/systems/enchanting.js';   // AUDIT PROF-541 R2-C5
import { pieceLines } from '../../src/net/recipeLaw.js';   // AUDIT PROF-541 R2-C4
import { scrollerToolTipText } from '../../src/ui/item/itemScroller.js';
import { itemPowerLines } from '../../src/ui/enhanced/enhancedInventory.js';
import { drawProfessionsPage, setDownProfAct, profActUnderWay, _jewelForTests, _cookForTests, PROF_STATIONS, stationColdLine, JEWEL_COLD_LINE } from '../../src/ui/professions/profPages.js';
import { crafted, grindAll, hostStations, later, openPage, pickGem } from '../craftStation.mjs';
import { standJeweler } from '../jewelStand.mjs';
import { setPref } from '../../src/systems/uiPrefs.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { hostText } from '../hostText.mjs';   // PIN MOVED (HOST-SPLIT PROFESSIONS): the world host whole

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const noWait = () => Promise.resolve();
const memStorage = () => { const m = new Map(); return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) }; };
const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const PROV = '0123456789abcdef';
const DF = 17;
const HUBS = { [DF]: [207, 212], 23: [590, 166] };
// the act's capture listeners on the document, heard as a browser dispatches them (a stopImmediatePropagation ends it)
const heard = { keydown: new Set(), keyup: new Set() };
const realAdd = document.addEventListener, realRemove = document.removeEventListener;
document.addEventListener = (type, listener, how) => { heard[type]?.add(listener); return realAdd.call(document, type, listener, how); };
document.removeEventListener = (type, listener, how) => { heard[type]?.delete(listener); return realRemove?.call(document, type, listener, how); };
const key = ({ type = 'keydown', ...more }) => {
  let stopped = false;
  const event = { code: 'Space', target: document.body, preventDefault() {}, stopPropagation() {}, stopImmediatePropagation() { stopped = true; }, ...more };
  for (const listener of [...heard[type]]) { if (stopped) break; listener(event); }
};

// ─── THE DONE-WHEN ───────────────────────────────────────────────────

test('PROF10 DONE WHEN: a Gold Ring with two gems, ground clean at a Gem Store\'s bench from the Stores\' Gold and gems, into the pack as DFU\'s own Ring with Gold\'s points and three affixes, two from its gems; a second one, asked with Quick craft and no gems, listed and minted again from the market', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const s = await standJeweler({ now: () => NOON });
  const mac = await s.seated('Mac');
  s.setXp(mac, xpForRank(25));
  s.stock(mac, 'ring:gold:set', 2);
  // plain gems, which never roll chaos: a Dud would give its gem back, and a Twinned piece would hold four affixes
  s.give(mac, 'gem:ruby', 'own', 1);
  s.give(mac, 'gem:emerald', 'own', 1);
  const door = accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, now: () => NOON * 1000, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  const pack = [], paid = [];
  hostStations({
    stations: { jeweller: { kind: 'shop', fee: JEWEL_FEE } },
    over: {
      book, name: materialLabel, gemsOpen: (wake) => book.regional.gemCraftingOpen(wake), smelt: undefined,
      craft: async (recipe, asked) => {
        const mint = (data, kept) => { pack.push(...mintPieces(data)); paid.push(kept?.fee); };
        const r = await book.craft(recipe, { ...asked, name: 'Silverthorn', fee: JEWEL_FEE }, mint);
        return { ok: r.ok, text: r.ok ? `${craftedText(mintPieces(r.data))}.` : accountRefusalText(r.error) };
      },
    },
  });
  const page = openPage();
  try {
    assert.match(page.text(), /The Jeweler's BenchJewelcraftingApprentice 25[^]*?The jeweler's bench - 50 gold a piece\./);
    page.pattern('Ring').onclick();
    page.choice('Gold').onclick();
    for (let tries = 0; tries < 200 && !page.sockets().length; tries += 1) { await later(5); page.draw(); }   // the page asks once whether gems are open to this account
    assert.match(page.text(), /Gold Ring - rank 25/);
    assert.deepEqual(page.sockets().map((socket) => socket.disabled), [false, false, true], 'Gold holds two gems');
    pickGem(page, 0, 'Ruby');
    pickGem(page, 1, 'Emerald');
    assert.match(page.text(), /2,340 enchantment points/, 'Gold\'s 30% over the Ring\'s 1,800');
    assert.match(page.text(), /60 Jewelcrafting experience, plus a 2,000 first-time bonus\./);
    page.button('Grind the 2 gems').onclick();
    assert.equal(profActUnderWay(), true);
    await grindAll();
    assert.equal(profActUnderWay(), false);
    assert.equal(pack.length, 1, page.text());
    const [ring] = pack;
    assert.deepEqual([ring.group, ring.templateIndex, ring.recipe, ring.maker, ring.affixes.length, ring.chaos],
      ['Jewellery', 135, 'ring:gold:set', 'Silverthorn', 3, undefined]);
    assert.ok(ring.name.includes('Gold Ring') || ring.quality === MASTERWORK, ring.name);
    assert.ok(ring.quality >= 1, 'a clean wheel at margin 0 is Standard or better');
    const tables = ring.affixes.map((affix) => affix.gemTable);
    assert.ok(tables.includes('emerald') && tables.includes('ruby'), 'an affix from each gem, and one of no gem');
    assert.match(ring.provenance, /^[0-9a-f]{16}$/);
    assert.deepEqual([book.track('jewelcrafting').xp, book.track('smithing').xp], [xpForRank(25) + 60 + 2000, 0]);
    assert.deepEqual([book.held('metal:gold'), book.held('gem:ruby'), book.held('gem:emerald'), paid], [1, 0, 0, [JEWEL_FEE]]);
    // the sockets keep their gems and say there is none left: the second ring is made without them
    assert.equal(page.button('Grind the 2 gems').disabled, true);
    for (const place of [0, 1]) {
      page.sockets()[place].onclick();
      [...document.body.querySelectorAll('button')].find((button) => button.textContent === 'Leave it empty').onclick();
    }
    assert.equal(page.button('Quick craft'), null, 'with no gem to grind there is one button');
    page.button('Make the piece').onclick();
    await crafted();
    const plain = pack[1];
    assert.deepEqual([plain.affixes.length, plain.affixes.every((affix) => affix.strength === 'minor'), plain.enchantmentPoints], [3, true, 2340]);
    s.fund(mac, 100);
    layRecord(s.env, mac.character, { ...recordOf(s.env, mac.character), items: [JSON.parse(JSON.stringify(plain))] });
    const listed = await s.call('/v1/market/list', { character: mac.character, region: DF, kind: 'piece', provenance: plain.provenance, wear: 1000, price: 25, hubs: HUBS, rid: 'jewel-list-01' }, mac.secret);
    assert.equal(listed.status, 200, JSON.stringify(listed.body));
    const read = await s.call('/v1/market/read', { character: mac.character, region: DF, view: 'crafted', family: 'jewellery', hubs: HUBS }, mac.secret);
    const piece = read.body.rows.find((row) => row.piece?.provenance === plain.provenance)?.piece;
    const again = mintPiece(piece, piece.provenance);
    assert.deepEqual([again.name, again.affixes, again.quality, asMinted(again)], [plain.name, plain.affixes, plain.quality, true], 'the market\'s piece is the jeweler\'s');
  } finally { page.close(); }
});

// ─── THE PAGE ────────────────────────────────────────────────────────

const JEWEL_GOODS = Object.freeze({ 'metal:silver': 9, 'metal:gold': 9, 'metal:platinum': 9, 'leather:cured': 9, 'gem:ruby': 3, 'gem:perfect-diamond': 1, 'gem:flawed-jade': 2 });
/** The bench with goods for every piece, the jeweler at `rank`. */
const bench = ({ rank = 100, specs = { 50: null, 100: null }, held = JEWEL_GOODS, ...more } = {}) =>
  hostStations({ held, ranks: { jewelcrafting: rank }, specs: { jewelcrafting: specs }, ...more });
/** What the last craft was asked with. */
const lastCraft = (calls) => { const { id, asked } = calls.at(-1); return [id, asked.clean, asked.gems ?? []]; };

test('PROF10 pages: The Jeweler\'s Bench - away, the word; six pieces in three metals; the metal says its gems and its points; the purse short; a home\'s bench asks no fee', () => {
  bench({ stations: { jeweller: null } });
  let page = openPage();
  try {
    assert.deepEqual([...PROF_STATIONS], ['forge', 'workbench', 'loom', 'mason', 'jeweller']);
    assert.equal(stationColdLine('jeweller'), JEWEL_COLD_LINE);
    assert.match(page.text(), /The Jeweler's BenchJewelcrafting is done at a jeweler's bench: a Pawn Shop's or a Gem Store's \(50 gold a piece\), or your own home's\./);
    assert.equal(page.pattern('Ring'), null, 'no piece offered away from a bench');
    page.close();
    bench({ rank: 25 });
    page = openPage();
    const tabs = page.buttons().filter((button) => button.className.includes('prof-family')).map((button) => button.textContent);
    assert.deepEqual(tabs.slice(tabs.indexOf('Make jewelry')), ['Make jewelry', 'Combine gems']);
    assert.deepEqual(page.buttons().filter((button) => button.className.includes('prof-recipe')).map((button) => button.querySelector('b').textContent), ['Ring', 'Mark', 'Bracelet', 'Bracer', 'Amulet', 'Torc'], 'no Cloth Amulet and no Wand');
    page.pattern('Torc').onclick();
    const metals = page.buttons().filter((button) => button.parentNode.className.includes('prof-made')).map((button) => button.textContent);
    assert.deepEqual(metals, ['Silver1 gem', 'Gold2 gems, +30% points', 'PlatinumOpens at rank 55']);
    page.choice('Platinum').onclick();
    assert.equal(page.button('Make the piece').disabled, true, 'past the rank');
    page.close();
    bench({ stations: { jeweller: { kind: 'shop', fee: JEWEL_FEE } }, over: { purse: () => 20 } });
    page = openPage();
    page.pattern('Ring').onclick();
    assert.match(page.text(), /The jeweler asks 50 gold a piece; you carry 20\./);
    assert.equal(page.button('Make the piece').disabled, true);
    page.close();
    bench({ over: { purse: () => 0 } });
    page = openPage();
    assert.match(page.text(), /Your jeweler's bench\./);
    page.pattern('Ring').onclick();
    assert.equal(page.button('Make the piece').disabled, false, 'a home\'s asks no fee');
  } finally { page.close(); }
});

test('PROF10 pages: the sockets and what goes into the piece - a gem chosen in its window, its card with the odds of its five results and the affixes behind each; the same gem set no more often than it is held; a closed socket names the metal that opens it; gems shut, the sockets gone', () => {
  bench();
  let page = openPage();
  try {
    page.pattern('Ring').onclick();
    page.choice('Gold').onclick();
    assert.match(page.text(), /First gemChoose a gem\+Second gemChoose a gemThird gemOpens with PlatinumGold Ring2,340 enchantment pointsUsually Magic: three Minor affixes/);
    assert.match(page.text(), /Every piece has three affixes\. Without a gem, they are Minor and random\./);
    pickGem(page, 0, 'gem:perfect-diamond');
    assert.match(page.text(), /gem:perfect-diamondDefense/);
    page.sockets()[1].onclick();
    const same = [...document.body.querySelectorAll('button')].find((button) => button.getAttribute('aria-label') === 'gem:perfect-diamond, 0 left');
    assert.equal(same.disabled, true, 'the only Perfect Diamond is in the first socket');
    [...document.body.querySelectorAll('button')].find((button) => button.textContent === 'Close').onclick();
    assert.match(page.text(), /Minor8%Good32%Strong40%Prized15%Chaos5%/, 'a Perfect gem\'s odds');
    assert.match(page.text(), /Usually Magic or Rare/);
    assert.match(page.text(), /The other two affixes are Minor and random/);
    const strong = page.nodes('li').map((row) => row.textContent);
    page.buttons().find((button) => button.className.includes('gem-tone-chaos')).onclick();
    const chaos = page.nodes('li').map((row) => row.textContent);
    assert.equal(chaos.length, 9, 'the nine results of chaos');
    assert.notDeepEqual(chaos, strong);
    assert.match(chaos[0], /^Wild: three Strong affixes/);
    page.choice('Platinum').onclick();
    assert.equal(page.sockets().every((socket) => !socket.disabled), true, 'the gem kept, the third place open');
    assert.match(page.text(), /gem:perfect-diamondDefense/);
    page.close();
    bench({ gemsOpen: false });
    page = openPage();
    page.pattern('Ring').onclick();
    assert.equal(page.sockets().length, 0);
    assert.match(page.text(), /Gems cannot be set right now\./);
    assert.ok(page.button('Make the piece'), 'and the piece is still made');
  } finally { page.close(); }
});

test('PROF10 pages: the grinding - a stone a gem, every facet smooth asks the piece clean, one too deep does not; Quick craft and Gentle acts skip the wheel; nothing else is picked while it turns', async () => {
  const { calls } = bench({ rank: 0 });
  const page = openPage();
  try {
    page.pattern('Ring').onclick();
    pickGem(page, 0, 'gem:ruby');
    page.button('Grind the gem').onclick();
    assert.deepEqual([page.pattern('Mark').disabled, page.choice('Combine gems').disabled, page.sockets()[0].disabled, page.button('Quick craft')], [true, true, true, null]);
    assert.match(page.text(), /gem:ruby: facet 1 of 4/);
    await grindAll();
    assert.deepEqual(lastCraft(calls), ['ring:silver:set', true, ['gem:ruby']]);
    page.button('Grind the gem').onclick();
    await grindAll(1);
    assert.deepEqual(lastCraft(calls), ['ring:silver:set', false, ['gem:ruby']], 'one facet too deep');
    page.button('Quick craft').onclick();
    await crafted();
    assert.deepEqual(lastCraft(calls), ['ring:silver:set', false, ['gem:ruby']]);
    assert.equal(calls.length, 3);
    setPref('gentleActs', true);
    page.draw();
    assert.equal(page.button('Quick craft'), null);
    page.button('Make the piece').onclick();
    await crafted();
    assert.deepEqual([calls.length, _jewelForTests().act], [4, null], 'Gentle acts: no wheel');
  } finally { page.close(); setPref('gentleActs', false); }
});

test('PROF10 pages: the odds in their boxes - a Master Jeweler\'s, the steps a guild hall adds, whole ones alone', () => {
  bench({ specs: { 50: null, 100: 'master-jeweller' } });
  let page = openPage();
  try {
    page.pattern('Ring').onclick();
    assert.match(page.text(), /0%Crude0%Standard35%Fine52%Superior13%Masterwork/);
    page.close();
    for (const [steps, boxes, word] of [[2, /0%Crude0%Standard20%Fine60%Superior20%Masterwork|0%Crude0%Standard20%Fine80%Superior0%Masterwork/, /The odds include 2 steps up/], [1.6, /0%Crude20%Standard60%Fine20%Superior0%Masterwork/, /The odds include 1 step up/],
      [0, /20%Crude60%Standard20%Fine0%Superior0%Masterwork/, null], [-2, /20%Crude60%Standard20%Fine0%Superior0%Masterwork/, null]]) {
      bench({ rank: 25, over: { hallSteps: (profession) => (profession === 'jewelcrafting' ? steps : 9) } });
      page = openPage();
      page.pattern('Ring').onclick();
      page.choice('Gold').onclick();
      assert.match(page.text(), boxes, String(steps));
      if (word) assert.match(page.text(), word);
      else assert.doesNotMatch(page.text(), /The odds include/);
      page.close();
    }
  } finally { page.close(); }
  assert.match(hostText('src/scenes/world.js'), /hallSteps: \(profession\) => myHall\(profession\)\.steps,/);
});

test('PROF10 pages: the wheel\'s keys - Space holds the stone and lets it go (a held key\'s repeat nothing); Escape sets the stones down, nothing spent; the page shut under it stops it; one act a page - the fire\'s pan holds the bench, and the bench the pan', async () => {
  const { calls } = bench({
    rank: 0,
    held: { ...JEWEL_GOODS, 'food:meat': 9, 'food:mushroom': 9, 'p1:13': 9 },
    stations: { jeweller: { kind: 'home', fee: 0 }, fire: { kind: 'fire', fee: 0 } },
    over: { panBand: () => 1, skillet: () => false },
  });
  const page = openPage();
  const wheel = () => page.button('Grind the gem');
  try {
    page.pattern('Ring').onclick();
    pickGem(page, 0, 'gem:ruby');
    wheel().onclick();
    const { act } = _jewelForTests();
    while (act.state.phase !== 'ready') act.tick(0.01);
    key({});
    assert.equal(act.state.isHeld, true, 'Space lowers the stone');
    key({ repeat: true });
    key({ type: 'keyup' });
    assert.equal(act.state.isHeld, false, 'and letting it go lifts it');
    assert.equal(setDownProfAct(), true);
    page.draw();
    assert.match(page.text(), /You set the stones down\. Nothing is spent\./);
    assert.equal(calls.length, 0);
    page.pattern('Hunter\'s Stew').onclick();
    wheel().onclick();
    page.draw();
    assert.equal(page.button('Cook').disabled, true, 'the wheel holds the fire');
    assert.match(page.text(), /Your hands are at the jeweler's bench\. Finish there first\./);
    setDownProfAct();
    page.draw();
    page.button('Cook').onclick();
    page.draw();
    assert.equal(wheel().disabled, true, 'the pan holds the bench');
    assert.match(page.text(), /Your hands are at the fire\. Finish there first\./);
    assert.ok(_cookForTests().act);
    setDownProfAct();
    page.draw();
    wheel().onclick();
    page.root().remove();
    for (let i = 0; i < 6; i++) await later(20);
    assert.deepEqual([_jewelForTests().act, calls.length], [null, 0], 'the page gone: the stones let go, nothing asked');
  } finally { page.close(); }
});

test('PROF10 pages: Combine gems - three of a kind and grade into one of the next, once or for all held; a Perfect gem and too few combine into nothing; the answer said', async () => {
  const { calls, held } = bench({ held: { 'gem:ruby': 7, 'gem:flawed-jade': 2, 'gem:perfect-diamond': 5 }, answer: () => ({ ok: true, text: 'Combined gems into 1 Flawless Ruby' }) });
  const page = openPage();
  const tile = (name) => page.buttons().find((button) => button.getAttribute('aria-label')?.startsWith(`${name},`));
  try {
    page.choice('Combine gems').onclick();
    assert.match(page.text(), /Three gems of one kind and grade make one of the next grade, up to Flawless\./);
    assert.equal(tile('gem:perfect-diamond').disabled, true);
    tile('gem:flawed-jade').onclick();
    assert.equal(page.button('Combine three').disabled, true, 'two are too few');
    tile('gem:ruby').onclick();
    assert.match(page.text(), /3 gem:ruby of 7make1 gem:flawless-ruby/);
    page.button('Combine all 6').onclick();
    await later();
    assert.deepEqual(calls, [{ kind: 'smelt', id: 'combine:flawless-ruby', asked: 2 }]);
    assert.match(page.text(), /Combined gems into 1 Flawless Ruby/);
    held.set('gem:ruby', 3);
    page.draw();
    page.button('Combine three').onclick();
    await later();
    assert.deepEqual(calls.at(-1), { kind: 'smelt', id: 'combine:flawless-ruby', asked: 1 });
  } finally { page.close(); }
});

test('PROF10 pages: Jewelcrafting practised on the Professions page - its four cards chosen at their ranks, its unlocks by the jeweler\'s ladder, the metals and the sockets each at their rank', () => {
  bench({ rank: 55, specs: { 50: 'goldsmith', 100: null } });
  const page = openPage(drawProfessionsPage);
  try {
    // Jewelcrafting is a craft of its own - the seven crafts listed, its row under Smithing's
    const rows = page.buttons().filter((b) => b.className.includes('prof-row')).map((b) => b.querySelector('.prof-name').textContent);
    assert.deepEqual(rows, ['Mining', 'Logging', 'Herbalism', 'Hunting', 'Fishing', 'Smithing', 'Jewelcrafting', 'Building', 'Outfitting', 'Provisioning', 'Alchemy', 'Enchanting']);
    page.buttons().find((b) => b.textContent.startsWith('Jewelcrafting')).onclick();
    page.draw();
    assert.doesNotMatch(page.text(), /not practiced yet/);   // PIN MOVED (AUDIT TAMRIEL-WIDE D6): the line names no place
    const cards = page.buttons().filter((b) => b.className.includes('prof-spec'));
    // a craft of one discipline: its own two a rank, none named for a discipline
    assert.deepEqual(cards.map((c) => [c.querySelector('b').textContent, c.querySelector('.prof-of')?.textContent ?? null, c.disabled]),
      [['Gemcutter', null, false], ['Goldsmith', null, true], ['Master Jeweler', null, true], ['Lapidary', null, true]],
      'the Gemcutter offered (a change), the Goldsmith chosen, the two at 100 shut below it');
    // the jeweler's own ladder, by the rank each line opens at
    // PIN MOVED (CRAFT-HALL): the unlocks' rows, not the What raises rows beside them (prof-raise)
    const unlocks = [...page.root().querySelectorAll('.px-stat')].filter((r) => !r.className.includes('prof-raise')).map((r) => [r.querySelector('.k').textContent, r.querySelector('.v').textContent, r.className.includes('prof-locked')]);
    assert.deepEqual(unlocks, [
      ['Silver jewelry', 'rank 0', false], ['The first socket of a weapon or armor', 'rank 10', false],
      ['Gold jewelry; the socket of an accessory', 'rank 25', false], ['The second socket of a weapon or armor', 'rank 40', false],
      ['Platinum jewelry', 'rank 55', false], ['The third socket of a weapon', 'rank 70', true],
    ]);
  } finally { page.close(); }
});

// ─── THE ITEMS ───────────────────────────────────────────────────────

test('PROF10 items: a piece is DFU\'s own jewellery - its template and group, its quality on its condition and weight, a Superior\'s Magic roll and a Masterwork\'s Rare one keeping its metal\'s and gem\'s name, a Masterwork\'s mark before it; its points the item maker reads (a loot piece\'s and a sword\'s untouched); its worth the template\'s by its share and its gem\'s; what a craft says', () => {
  const ring = templateByIndex(135);
  const plain = mintPiece({ recipe: 'ring:silver', quality: 1, seed: 3, maker: 'Silverthorn' }, PROV);
  assert.deepEqual([plain.group, plain.templateIndex, plain.material, plain.name, plain.quality, plain.recipe, plain.maker, plain.enchantmentPoints, plain.value, plain.maxCondition, plain.rarity],
    ['Jewellery', 135, 0, 'Silver Ring', 1, 'ring:silver', 'Silverthorn', 1800, ring.basePrice, ring.hitPoints, undefined]);
  assert.equal(itemLongName(plain), 'Silver Ring');
  assert.equal(craftedText([plain]), 'You made a Standard Silver Ring');
  const gold = mintPiece({ recipe: 'ring:gold:ruby', quality: 0, seed: 3 }, PROV);
  assert.deepEqual([gold.enchantmentPoints, gold.value, gold.maxCondition], [2160, Math.round(ring.basePrice * 1.2) + templateByIndex(0).basePrice, Math.round(ring.hitPoints * QUALITY_EFFECTS[0].condition)], 'Gold\'s and the gem\'s +20%; a Ruby\'s 250 carried; Crude\'s condition');
  const superior = mintPiece({ recipe: 'amulet:gold:pearl', quality: 3, seed: 7 }, PROV);
  assert.equal(rarityEligible(jewelItem(recipeById('amulet:gold:pearl'))), true, 'DFU\'s jewellery takes Loot Rarity\'s roll');
  assert.equal(superior.rarity, 'magic');
  assert.ok(superior.name.includes('Gold Black Pearl Amulet') && superior.name !== 'Gold Black Pearl Amulet', `a Magic roll's words about the piece's own name: ${superior.name}`);
  assert.equal(asMinted(superior), true);
  const mw = mintPiece({ recipe: 'torc:platinum', quality: MASTERWORK, seed: 7, maker: 'Silverthorn' }, PROV);
  assert.deepEqual([mw.rarity, mw.name, itemLongName(mw), mw.enchantmentPoints], ['rare', 'Platinum Torc', 'Silverthorn\'s Platinum Torc', Math.floor(templateByIndex(138).enchantmentPoints * 1.2)]);
  assert.equal(craftedText([mw]), 'You made Silverthorn\'s Platinum Torc');
  assert.equal(asMinted(mw), true);
  // the hand the record carries
  assert.deepEqual([mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1, hand: 1 }, PROV).enchantmentPoints, mintPiece({ recipe: 'mark:gold:jade', quality: 1, seed: 1, hand: 2 }, PROV).enchantmentPoints],
    [1980, Math.floor(templateByIndex(137).enchantmentPoints * 1.3)], 'a Goldsmith\'s Silver Gold\'s; a Gemcutter\'s gem +20%');
  // the item maker: the piece's own points; a looted piece and a crafted sword their template's
  assert.deepEqual([craftedJewelPoints(gold), craftedJewelPoints({ ...gold, provenance: 'nope' }), craftedJewelPoints({ ...gold, group: 'Weapons' }), craftedJewelPoints({ ...gold, enchantmentPoints: -1 })], [2160, null, null, null]);
  const ls = templateByIndex(120).enchantmentPoints;
  assert.equal(itemEnchantmentPower(mintPiece({ recipe: 'longsword:iron', quality: 1, seed: 1 }, PROV)), ls + Math.floor(ls * -0.25), 'a crafted sword: its template\'s and its metal\'s');
  // enchanted at the item maker since: no longer as minted, it lists nowhere
  const enchanted = mintPiece({ recipe: 'ring:gold:ruby', quality: 1, seed: 3 }, PROV);
  applyEnchantments(enchanted, [{ type: 1, param: 0 }]);
  assert.equal(asMinted(enchanted), false);
  assert.deepEqual([pieceOfRecipe(gold, 'ring:gold:ruby'), pieceOfRecipe(gold, 'ring:gold:emerald')], [true, false], 'a commission\'s piece is its recipe\'s');
  const wand = mintPiece({ recipe: 'wand:ghostwood:diamond', quality: 2, seed: 3 }, PROV);
  assert.deepEqual([wand.templateIndex, wand.name, wand.enchantmentPoints], [140, 'Ghostwood Diamond Wand', 1320]);
  assert.match(JEWEL_KEPT_TEXT, /The last facet caught the light, but the realm has not answered yet/);
});

// ─── THE BOOK AND THE DOOR ───────────────────────────────────────────

test('PROF10 book: a craft carries its gems to the door, none as an empty list; a lost answer asked again is the same piece, its gems with it; the door sends no `gems` for none', async () => {
  const asked = [];
  const door = {
    account: () => 'acct-1',
    craft: async (c, r, clean, name, rid, heartwood, dye, seat, gems) => {
      asked.push([r, rid, gems]);
      return asked.length === 1 ? { ok: false, error: 'offline' } : { ok: true, data: { recipe: r, quality: 2, count: 1, seed: 1, xp: 20, first: false, hand: null, pieces: [{ provenance: PROV, record: null }], track: null, stores: [] } };
    },
  };
  const book = createProfBook({ door, storage: memStorage(), character: () => 'c1', now: () => 0, sleep: noWait });
  const minted = [];
  const r = await book.craft('ring:gold:set', { clean: true, gems: ['gem:ruby', 'gem:flawless-jade'] }, (data) => minted.push(...mintPieces(data)));
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.deepEqual(asked.map(([recipe, , gems]) => [recipe, gems]), [['ring:gold:set', ['gem:ruby', 'gem:flawless-jade']], ['ring:gold:set', ['gem:ruby', 'gem:flawless-jade']]], 'asked again by the book\'s own retry, the gems with it');
  assert.equal(asked[0][1], asked[1][1], 'the same id');
  assert.equal(minted.length, 1);
  await book.craft('ring:gold:set', { clean: true }, () => {});
  assert.deepEqual(asked.at(-1)[2], []);
  assert.match(src('src/net/accountClient.js'), /craft: \(character, recipe, clean, name, rid, heartwood = false, dye = null, seat = null, gems = \[\], st = null, ore = null\) => post\('\/v1\/prof\/craft', \{ character, recipe, clean, name, rid, heartwood, \.\.\.\(dye == null \? \{\} : \{ dye \}\), \.\.\.\(seat == null \? \{\} : \{ seat \}\), \.\.\.\(gems\.length \? \{ gems \} : \{\}\), \.\.\.\(ore == null \? \{\} : \{ ore \}\), mint: MINT_VERSION, \.\.\.stationWord\(st\) \}\),/);
  for (const word of ['prof-gems', 'prof-gems-closed', 'prof-reload', 'prof-wild', 'prof-wild-late']) assert.doesNotMatch(accountRefusalText(word), /problem|could not be read/, word);
});

// ─── THE WIRING ──────────────────────────────────────────────────────

test('PROF10 wiring: the jeweller\'s bench a Pawn Shop\'s or a Gem Store\'s (open for trade) or a home\'s station; the world crafts a piece there by Jewelcrafting\'s station, the wheel\'s band off WIL and LUC, its gems through the book; the service\'s route reads them and answers a piece\'s hand; the pages draw the bench beside the fire; the bench sold where it works', () => {
  const m = src('src/scenes/worldModes.js');
  assert.match(m, /if \(t === BUILDING_TYPES\.PawnShop \|\| t === BUILDING_TYPES\.GemStore\) return interiorBuilding\.insideOpenShop === false \? null : \{ kind: 'shop', fee: JEWEL_FEE \};/);
  assert.match(m, /if \(stationOwnerHere\(\) && interiorDecor\.list\(\)\.some\(\(p\) => p\?\.station === 'jeweller'\)\) return \{ kind: 'home', fee: 0 \};/);   // PIN MOVED (FB1018D HOME-BENCH, test/scenes/fb1018d_homebench.test.js): a home's stations serve its owner's account
  assert.match(m, /if \(hallMemberHere\(\) && interiorDecor\.list\(\)\.some\(\(p\) => p\?\.station === 'jeweller'\)\) return \{ kind: 'home', fee: 0 \};/);
  const w = hostText('src/scenes/world.js');
  assert.match(w, /: profession === 'jewelcrafting'[^\n]*\n\s*\? \{ here: \(\) => modes\?\.jewellerHere\?\.\(\) \?\? null, a: 'a jeweller\\'s bench', who: 'jeweller', noun: 'jeweller\\'s bench', kept: JEWEL_KEPT_TEXT, xp: professionName\('jewelcrafting'\) \}/);   // PIN MOVED (AUDIT PROF-541 R2-C2): no station's own busy word; PIN MOVED (CRAFT3): the XP word the craft's track's
  assert.match(w, /jeweller: \(\) => host\.modes\?\.jewellerHere\?\.\(\) \?\? null,/);
  assert.match(w, /\.\.\.createGemBench\(\{ book: profBook, player: playerEntity, audio \}\),/);
  assert.match(src('src/scenes/gemBenchHost.js'), /grindBand: \(\) => grindBand\(\{ willpower: liveStat\(player, 'willpower'\), luck: lootLuck\(player\) \}\),/);
  assert.match(w, /craft: async \(recipe, \{ clean, heartwood = false, dye = null, \.\.\.more \}\) => \{/);   // the door hands the page's other asks (the gems, a Master's work's lines) on
  assert.match(w, /const r = await profBook\.craft\(recipe, \{ clean, heartwood, dye, fee: [^\n]*\.\.\.more, pay: press\.pay, payAt \}, profMintCraft\);/);
  const b = src('src/net/profBook.js');
  assert.match(b, /Number\.isSafeInteger\(w\.seat\) \? w\.seat : null, gems, st, typeof w\.ore === 'string' \? w\.ore : null\)\), key\);/);   // PIN MOVED (PROF12): a brew kept as a craft is asks its own door first
  const svc = src('server-account/src/professions.js');
  assert.match(svc, /export async function craftAtAnvil\(ctx, player, env, \{ character, recipe: id, clean, name, heartwood = false, dye = null, rid, seat = null, gems = \[\], ore = null, mint = null \} = \{\}, claim = null\)/);   // PIN MOVED (AUDIT FB1026d C3): and the service stamps it, at most its own
  assert.match(svc, /const hand = dishHand\(r, specs\[100\]\) \?\? jewelHand\(r, specs\[50\]\);/);
  assert.match(svc, /qualityOdds\(qualityMargin\(r, rank, race\), \{ masterwright: masterworkSpec\(specs\[100\], r\) \}\)/);   // PIN MOVED (CRAFT3): the Master Jeweler's points asked of the recipe (a jewel's alone)
  const idx = src('server-account/src/index.js');
  assert.match(idx, /'prof-gems': 400,/);
  assert.match(idx, /POST \/v1\/prof\/craft \{ character, recipe, clean, name\?, heartwood\?, dye\?, gems\?, ore\?, mint\?, rid \}/);
  const p = src('src/ui/professions/profPages.js');
  assert.match(p, /\['fire', \(d\) => drawCookFire\(d, rerender, kit\)\],   \/\/ PROF9\n\s*\['jeweller', \(d\) => drawJewellerBench\(d, rerender, kit\)\],   \/\/ PROF10/);   // PIN MOVED (MENU-ORDER): the stations a list of tiles
  assert.match(src('src/ui/enhanced/enhancedPlusStyle.js'), /\$\{GEM_CRAFT_CSS\}/);
  assert.match(src('src/scenes/decor/decorTool.js'), /if \(PROF_STATIONS\.includes\(want\) && !forgeOffered\(\)\) \{ deps\.say\?\.\(stationColdLine\(want\)\); return false; \}/, 'the jeweller\'s bench sold where the bench works, as the forge');
  // INT1 (PIN MOVED): the template read through `lookup` - templateByIndex by default, the item law's own on the service
  assert.match(src('src/systems/enchanting.js'), /export function itemEnchantmentPower\(item, lookup = templateByIndex\) \{[^]*?craftedJewelPoints\(item\)[^]*?const basePower = lookup\(item\.templateIndex\)\?\.enchantmentPoints \?\? 0;/);
});

// ─── AUDIT PROF10 (2026-10-03): THE ITEM MAKER'S BUDGET ──────────────

test('AUDIT PROF10 J1: a crafted piece\'s own points only where its record is a jeweller\'s of its very template, and never past what that recipe mints in its own hand (AUDIT PROF-541 J6: the hand kept on the piece) - a ring forged over the wire with two billion carries a plain Silver Ring\'s 1,800 (a Goldsmith\'s 1,980); an honest Goldsmith\'s and Gemcutter\'s their own; one under its most its own', () => {
  const forged = { ...mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1 }, PROV), enchantmentPoints: 2_000_000_000 };
  const wire = validLootItem(JSON.parse(JSON.stringify(forged)));
  assert.equal(wire.enchantmentPoints, 2_000_000_000, 'the wire carries the field as it came');
  assert.deepEqual([wire.hand, craftedJewelPoints(wire), itemEnchantmentPower(wire)], [undefined, 1800, 1800], 'a Silver Ring of no hand: its template\'s, Silver\'s +0%');
  const smithWire = validLootItem(JSON.parse(JSON.stringify({ ...mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1, hand: 1 }, PROV), enchantmentPoints: 2_000_000_000 })));
  assert.deepEqual([smithWire.hand, craftedJewelPoints(smithWire)], [1, 1980], 'a Goldsmith\'s: Gold\'s +10%, its hand carried');
  assert.equal(validLootItem(JSON.parse(JSON.stringify({ ...forged, hand: 7 }))), null, 'a hand out of its bounds: the record refused (itemFields.js)');
  assert.deepEqual([mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1, hand: 2 }, PROV).hand, mintPiece({ recipe: 'ring:gold', quality: 1, seed: 1, hand: 1 }, PROV).hand], [undefined, undefined], 'a hand its recipe does not take is never kept');
  assert.deepEqual([craftedJewelRecipe(wire)?.id, craftedJewelRecipe({ ...wire, recipe: undefined }), craftedJewelRecipe({ ...wire, recipe: 'longsword:iron' }), craftedJewelRecipe({ ...wire, recipe: 'mark:gold:jade' }), craftedJewelRecipe({ ...wire, recipe: 'ring:nope' })],
    ['ring:silver', null, null, null, null], 'a jeweller\'s record of its own template, or none');
  assert.equal(itemEnchantmentPower({ ...wire, recipe: undefined }), 1800, 'no record: its template\'s, as any ring');
  assert.equal(itemEnchantmentPower({ ...wire, recipe: 'mark:platinum:diamond' }), 1800, 'another template\'s record: its template\'s');
  const goldsmith = mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1, hand: 1 }, PROV);
  const gemcutter = mintPiece({ recipe: 'mark:gold:jade', quality: 1, seed: 1, hand: 2 }, PROV);
  assert.deepEqual([craftedJewelPoints(goldsmith), craftedJewelPoints(gemcutter)], [1980, Math.floor(templateByIndex(137).enchantmentPoints * 1.3)], 'each hand\'s own most');
  assert.equal(craftedJewelPoints({ ...gemcutter, enchantmentPoints: 1_000_000 }), Math.floor(templateByIndex(137).enchantmentPoints * 1.3), 'a forged Mark: a Gemcutter\'s at most');
  assert.equal(craftedJewelPoints({ ...goldsmith, enchantmentPoints: 1000 }), 1000, 'under its most: its own');
  assert.equal(craftedJewelPoints({ ...goldsmith, enchantmentPoints: 0 }), 0);
});

test('AUDIT PROF10 J2 (DECIDED, Mac: "Item maker can add to it"): DFU\'s item maker takes a crafted piece with its Masterwork\'s Rare roll - its row kept, costed against the points, shown at the list\'s head in the forced colour, never removed, counted in the guard; enchanted, the new rows land after it; every other enchanted item but an identified Rare (MAKER-RARE) refused as DFU refuses it', () => {
  const mw = mintPiece({ recipe: 'mark:platinum:diamond', quality: MASTERWORK, seed: 1, maker: 'X' }, PROV);
  assert.deepEqual(mw.enchantments, [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: 45 }], 'a Rare roll: Shadow Form when held');
  assert.equal(itemEnchantmentPower(mw), 1040);
  assert.deepEqual(keptEnchantments(mw).map((e) => [e.type, e.param, e.enchantCost, e.parentEnchantment, e.kept]), [['CastWhenHeld', 45, 150, 0, true]]);
  assert.deepEqual([keptEnchantments(mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1 }, PROV)), keptEnchantments({ ...jewelItem(recipeById('ring:silver')), enchantments: [{ type: 1, param: 45 }] }), keptEnchantments({ ...mw, enchantments: [{ type: 1, param: 9999 }] })],
    [[], null, null], 'none; a looted ring\'s; an uncostable row');
  // PIN MOVED (MAKER-RARE, FIELD BUGS 2026-10-26): a piece no jeweller's record of its own names (no provenance, another
  // recipe) is no crafted jewel - and, an identified Rare, the maker takes it with its roll riding free (enchanting.js
  // rareKeeps), never costed as a jewel's 150
  assert.deepEqual([{ ...mw, provenance: undefined }, { ...mw, recipe: 'ring:silver' }].map((it) => keptEnchantments(it).map((e) => [e.type, e.enchantCost])), [[['CastWhenHeld', 0]], [['CastWhenHeld', 0]]]);
  assert.deepEqual([itemMakerFilter(mw, 'ClothingAndMisc'), itemMakerFilter({ ...jewelItem(recipeById('ring:silver')), enchantments: [{ type: 1, param: 45 }] }, 'ClothingAndMisc'), itemMakerFilter({ ...mw, recipe: 'ring:silver' }, 'ClothingAndMisc'), itemMakerFilter({ ...mw, enchantments: [{ type: 1, param: 9999 }] }, 'ClothingAndMisc')],
    [true, false, true, false], 'the crafted piece taken; a Rare taken (MAKER-RARE); every other enchanted item refused');
  // the decision: the kept row's 150 against the 1,040, its gold none
  const talent = enchantmentSettings('ImprovesTalents', 0);
  const ok = enchantDecision(mw, [talent], [], { gold: 10 ** 9 });
  assert.deepEqual([ok.kind, ok.cost, ok.power, ok.goldCost], ['enchant', 650, 1040, 5000]);
  assert.deepEqual([enchantDecision(mw, [enchantmentSettings('CastWhenHeld', 39)], [], { gold: 10 ** 9 }).kind, enchantDecision(mw, [enchantmentSettings('CastWhenHeld', 39)], [], { gold: 10 ** 9 }).cost], ['overLimit', 1380]);
  assert.equal(enchantDecision(mw, [], [], { gold: 10 ** 9 }).kind, 'noEnchantments', 'nothing new prepared');
  // a bound soul's forced row the piece keeps is forced still: no points (GetTotalEnchantmentCost's walk)
  const souled = { ...mw, enchantments: [...mw.enchantments, { type: ENCHANTMENT_TYPES.PotentVs, param: 1, parentEnchantment: 'SoulBound:20' }] };
  assert.deepEqual(keptEnchantments(souled).map((e) => [e.type, e.parentEnchantment]), [['CastWhenHeld', 0], ['PotentVs', 'SoulBound:20']]);
  assert.equal(enchantDecision(souled, [talent], [], { gold: 10 ** 9 }).cost, 650);
  // the window
  const player = { goldPieces: 100_000, items: [mw] };
  const w = new ItemMakerWindow({ player, packItems: () => player.items });
  w.tab = 'ClothingAndMisc';
  assert.deepEqual(w.items(), [mw]);
  w._selectItem(mw);
  assert.deepEqual([w.labels().enchantmentCost, w.labels().goldCost, w.powers.length], ['150/1040', '0', 0]);
  assert.deepEqual(w._lists().powers.map((e) => [e.type, e.kept]), [['CastWhenHeld', true]]);
  w.powers = [talent];
  assert.deepEqual([w.labels().enchantmentCost, w.labels().goldCost], ['650/1040', '5000']);
  // the kept row is not the player's to take off; their own is
  const [px, py] = ITEM_RECTS.powersList;
  w.click(px + 2, py + 4);
  assert.deepEqual(w.powers, [talent], 'the kept row stays');
  w.click(px + 2, py + 21);
  assert.deepEqual(w.powers, [], 'the player\'s own row removed');
  const twin = enchantmentSettings('CastWhenHeld', 45);
  w.powers = [twin];
  w.click(px + 2, py + 4);
  assert.deepEqual(w.powers, [twin], 'a click on the kept row takes off nothing - not even the player\'s own row of its key');
  w.click(px + 2, py + 21);
  assert.deepEqual(w.powers, []);
  // the guard counts the kept row: nine of the player's and the piece's one are ten
  w.powers = Array.from({ length: 9 }, (_, i) => enchantmentSettings('EnhancesSkill', i));
  w._openPicker(true);
  assert.deepEqual(w.box?.rows?.[0]?.text, 'You cannot enchant this item with any more powers.');
  w.box = null;
  w.powers = [talent];
  w._enchant();
  assert.deepEqual(mw.enchantments.map((e) => [e.type, e.param]), [[ENCHANTMENT_TYPES.CastWhenHeld, 45], [ENCHANTMENT_TYPES.ImprovesTalents, 0]], 'the Rare roll kept, the new row after it');
  assert.equal(player.goldPieces, 95_000);
  assert.equal(asMinted(mw), false, 'enchanted since: no longer as minted');
  // back again: both rows kept, costed
  assert.equal(itemMakerFilter(mw, 'ClothingAndMisc'), true);
  w._selectItem(mw);
  assert.equal(w.labels().enchantmentCost, '650/1040');
  // a plain piece enchanted at the maker as DFU does: its rows its own
  const plain = mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1 }, PROV);
  applyEnchantments(plain, [talent]);
  assert.deepEqual(plain.enchantments.map((e) => [e.type, e.param]), [[ENCHANTMENT_TYPES.ImprovesTalents, 0]]);
  assert.match(src('src/ui/item/itemMakerWindow.js'), /if \(!keptEnchantments\(item\) \|\| item\.group === 'UselessItems2'\) return false;/);
});

// ─── AUDIT PROF-541 (2026-10-03) ─────────────────────────────────────

test('AUDIT PROF-541 J3: the Enhanced+ item maker draws the lists as the classic window does - a crafted piece\'s kept rows at their head, muted, with no act (never removed, as a forced row is), the player\'s own after them removable; the probe seam clicks the rows as drawn', () => {
  const mw = mintPiece({ recipe: 'mark:platinum:diamond', quality: MASTERWORK, seed: 1, maker: 'X' }, PROV);
  const player = { goldPieces: 100_000, items: [mw] };
  const w = new ItemMakerWindow({ player, packItems: () => player.items });
  w.tab = 'ClothingAndMisc';
  w._selectItem(mw);
  const talent = enchantmentSettings('ImprovesTalents', 0);
  w.powers = [talent];
  const rowsOf = (v) => {
    const found = [];
    const walk = (b) => { if (!b || typeof b !== 'object') return; if (b.type === 'rows') found.push(b); for (const k of ['blocks', 'cols']) for (const x of (b[k] ?? []).flat()) walk(x); };
    walk({ blocks: v.blocks });
    return Object.fromEntries(found.map((b) => [b.key, b.items]));
  };
  const rows = rowsOf(PORT_SPECS.itemMaker.view(w));
  assert.deepEqual(rows.pow.map((r) => [r.label, r.muted, r.act === null]), [['Cast When Held', true, true], ['Improves Talents', false, false]], 'the kept row first, muted, no act; the player\'s own after it');
  assert.equal(rows.pow[0].hint, 'The piece\'s own');
  assert.deepEqual(rows.side, []);
  rows.pow[1].act();
  assert.deepEqual([w.powers, keptEnchantments(mw).length], [[], 1], 'the player\'s own row removed; the piece\'s stays');
  assert.match(src('src/scenes/worldModes.js'), /const row = itemMakerRowLayout\(w\._lists\(\)\[which === 'powers' \? 'powers' : 'sideEffects'\]\)/);
});

test('AUDIT PROF-541 J4: a Masterwork jewel\'s Rare roll is one its points hold - a first draw over them drawn again among those that fit (every draw that fit stands as its seed made it); a Cloth Amulet\'s 660 never carries Tongues\' 1,590; still the seed\'s', () => {
  const costs = RARE_FLAVOURS.Jewellery.map((f) => enchantmentRowCost(f));
  assert.ok(costs.some((c) => c > 1040) && costs.every((c) => Number.isSafeInteger(c)), 'the group holds flavours past a small piece\'s points');
  let rolled = 0;
  const seen = new Set();
  for (const recipe of ['clothamulet:linen:ruby', 'clothamulet:linen:jade', 'mark:silver:ruby', 'bracer:silver']) {
    for (let seed = 0; seed < 120; seed++) {
      const it = mintPiece({ recipe, quality: MASTERWORK, seed }, PROV);
      assert.equal(it.rarity, 'rare');
      const cost = enchantmentRowCost(it.enchantments[0]);
      assert.ok(cost <= it.enchantmentPoints && cost <= itemEnchantmentPower(it), `${recipe} seed ${seed}: ${cost} within ${it.enchantmentPoints}`);
      assert.equal(asMinted(it), true);
      assert.deepEqual(mintPiece({ recipe, quality: MASTERWORK, seed }, PROV).enchantments, it.enchantments, 'the seed\'s, again');
      if (recipe === 'clothamulet:linen:ruby') seen.add(`${it.enchantments[0].type}:${it.enchantments[0].param}`);
      rolled++;
    }
  }
  assert.equal(rolled, 480);
  assert.equal(seen.size, costs.filter((c) => c <= 660).length, 'every flavour a Cloth Amulet holds still drawn');
  // a piece every flavour fits: the seed's draw untouched (the J2 pin's Shadow Form stands)
  assert.deepEqual(mintPiece({ recipe: 'mark:platinum:diamond', quality: MASTERWORK, seed: 1 }, PROV).enchantments, [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: 45 }]);
});

test('AUDIT PROF-541 J5: a Wand made before its recipe closed rolls no Magic or Rare (no slot: lootRarity.js rarityEligible)', () => {
  const wand = mintPiece({ recipe: 'wand:ironwood:ruby', quality: MASTERWORK, seed: 1 }, PROV);
  assert.deepEqual([wand.rarity, wand.enchantments ?? []], [undefined, []]);
});

// ─── AUDIT PROF-541 ROUND 2 (2026-10-03) ─────────────────────────────

test('AUDIT PROF-541 R2-C4: a crafted piece\'s points said as the item maker reads them (craftedJewelPoints) - a ring forged with two billion says a plain Silver Ring\'s 1,800 on the tooltip and the card; the law\'s line its own where none is handed in', () => {
  const forged = { ...mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1 }, PROV), enchantmentPoints: 2_000_000_000 };
  assert.ok(scrollerToolTipText(forged).includes('1,800 enchantment points'), 'the classic tooltip');
  assert.equal(scrollerToolTipText(forged).includes('2,000,000,000'), false);
  assert.ok(itemPowerLines(forged).includes('1,800 enchantment points'), 'the Enhanced+ card');
  assert.ok(pieceLines(forged).includes('2,000,000,000 enchantment points'), 'the law alone: the item\'s own');
  assert.ok(pieceLines(forged, 1800).includes('1,800 enchantment points'));
  const honest = mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1, hand: 1 }, PROV);
  assert.ok(scrollerToolTipText(honest).includes('1,980 enchantment points'), 'a Goldsmith\'s its own');
});

test('AUDIT PROF-541 R2-C5: the item maker\'s cap counts a crafted piece\'s kept rows - DFU\'s eleven rows the most the item stores, kept and new together; a plain piece eleven of its own', () => {
  const rows = Array.from({ length: 14 }, (_, i) => enchantmentSettings('EnhancesSkill', i));
  const mw = mintPiece({ recipe: 'mark:platinum:diamond', quality: MASTERWORK, seed: 1, maker: 'X' }, PROV);
  applyEnchantments(mw, rows);
  assert.equal(mw.enchantments.length, MAX_ENCHANTMENTS + 1, 'eleven in all');
  assert.deepEqual([mw.enchantments[0].type, mw.enchantments[0].param], [ENCHANTMENT_TYPES.CastWhenHeld, 45], 'the Rare roll kept at the head');
  const plain = mintPiece({ recipe: 'ring:silver', quality: 1, seed: 1 }, PROV);
  applyEnchantments(plain, rows);
  assert.equal(plain.enchantments.length, MAX_ENCHANTMENTS + 1, 'DFU\'s own eleventh row');
});
