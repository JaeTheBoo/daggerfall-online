// PROF12 (2026-10-02) - ALCHEMY AND THE ENCHANTING LAYER AS THE CLIENT MAKES THEM: The Alchemy Station's away word and a
// Transmuter's transmutations (its Potion Maker is test/ui/professions/mixpage.test.js); The Enchanting Station (a Mages Guild
// hall, 50 gold a piece; a home's) - the pack's crafted pieces and their Essence, disenchanted pressed twice; the potions
// an old brew still makes, as DFU's own (a Potent one named so, stacked apart, drunk at its share); the item maker's gold
// with Enchanting's share off; the Market tab's Apothecaries' counter; a mix kept as a craft; and the done-when, driven
// through the real Worker: A CRAFTED RING DISENCHANTED INTO ARCANE ESSENCE. Then the hosts' wiring.
// bible/06-Systems/Professions-Arc.md 3.3, 4.5, 9.3, 37.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ALCHEMY_RANK_XP } from '../../src/net/alchemyRanks.js';
import { readFileSync } from 'node:fs';

import { standService, T0, sessionStorageOf } from '../accountDb.mjs';
import { layRecord, freshSave } from '../realmSeat.mjs';   // INT16: the crafted ring in the seated realm character's record
import { accountProf, SESSION_KEY, accountRefusalText } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { realmGoldAct } from '../../src/systems/realmSaves.js';   // AUDIT PROF-541 R2-C1
import { xpForRank, ALCHEMY_FEE, ENCHANT_FEE, stockOf, trackOf, professionName, smeltRecipe } from '../../src/net/professionLaw.js';   // CRAFT3: trackOf, professionName
import { potionById, POTENT, enchantGold } from '../../src/net/alchemyLaw.js';
import { FORT_EFFECT_WORDS, STATION_PROFESSIONS } from '../../src/net/fortLaw.js';
import { cookXp } from '../../src/net/recipeLaw.js';
import { potionRecipeKey, potionBundle, POTION_RECIPES } from '../../src/systems/potions.js';
import { brewItems, brewedText, potionsMadeOf } from '../../src/systems/alchemyItems.js';
import { POTION_TEMPLATE_INDEX } from '../../src/systems/loot/loot.js';
import { itemLongName } from '../../src/systems/item/itemInfo.js';
import { addItem, splitStack } from '../../src/systems/inventory.js';
import { useItem } from '../../src/systems/useItem.js';
import { enchantDecision } from '../../src/systems/enchanting.js';
import { ItemMakerWindow } from '../../src/ui/item/itemMakerWindow.js';
import { ITEM_FIELDS, isDeclaredItemField } from '../../src/systems/item/itemFields.js';
import { materialLabel, materialCountLabel, mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { workStationOf } from '../../src/scenes/workStations.js';
import { MINT_VERSION } from '../../src/net/productRecord.js';
import { mintPiece } from '../../src/systems/smithItems.js';   // DISENCHANT-SAID: a crafted ring, as the jeweller's craft mints it
import '../../src/systems/professions/profTemplates.js';
import {
  setProfessionsPages, drawStoresPage, drawProfessionsPage, resetProfPages, enchantGoldPct, _alchemyForTests, ALCHEMY_AWAY_LINE, ENCHANT_AWAY_LINE,
  ESSENCE_STAYS_LINE,   // AUDIT PROF12 E1
  essenceSellsLine,
  disenchantableOf,   // DISENCHANT-SAID: the station's list, made by the page's module
  ENCHANT_FULL_LINE,   // AUDIT PROF-541 B8
  disenchantLostText,
} from '../../src/ui/professions/profPages.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { utcDay } from '../../src/net/marksLaw.js';
import { hostText } from '../hostText.mjs';   // HOST-SPLIT 2 (AUDIT, the second read): its negatives read the host whole

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const noWait = () => Promise.resolve();
const memStorage = () => { const m = new Map(); return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)) }; };
const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const el = (tag, cls, text) => { const n = document.createElement(tag); if (cls) n.className = cls; if (text != null) n.textContent = text; return n; };
const kit = { el, divider: (w) => el('h3', null, w), meter: () => el('div') };
function pageOf(draw0 = drawStoresPage, more = {}) {
  let root = null;
  const draw = () => { root?.remove?.(); root = el('div'); document.body.append(root); draw0(root, draw, { ...kit, ...more }); };
  draw();
  return {
    draw, text: () => root.textContent,
    button: (label) => [...root.querySelectorAll('button')].find((b) => b.textContent === label) ?? null,
    buttonStarting: (label) => [...root.querySelectorAll('button')].find((b) => b.textContent.startsWith(label)) ?? null,
    recipe: (prefix) => [...root.querySelectorAll('button')].find((b) => b.className.includes('prof-recipe') && b.textContent.startsWith(prefix)) ?? null,
    done() { root?.remove?.(); },
  };
}
const settle = async (state) => { for (let i = 0; i < 400 && (state.crafting || state.busy); i++) await new Promise((r) => setTimeout(r, 5)); for (let i = 0; i < 4; i++) await new Promise((r) => setImmediate(r)); };

// ─── THE DONE-WHEN ───────────────────────────────────────────────────

test('PROF12 DONE WHEN: a crafted Gold Ring disenchanted at a Mages Guild hall - pressed twice, its 1,980 points 19 Arcane Essence into the Stores, 285 Enchanting experience, the piece gone from the pack and its record (mutants: the Essence; the XP; the piece kept)', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  resetProfPages();
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  const give = (m, qty) => raw.prepare(`INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', ?)
    ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty`).run(mac.id, mac.character, m, qty);
  const track = (prof, xp) => raw.prepare(`INSERT INTO prof_tracks (player, char_id, profession, xp, spec50, spec100, updated_at) VALUES (?, ?, ?, ?, NULL, NULL, ?)
    ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp`).run(mac.id, mac.character, prof, xp, NOON);
  const door = accountProf({ fetch: s.fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, now: () => NOON * 1000, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  const player = { items: [], gold: 500 };
  setProfessionsPages({
    book, name: (k) => materialLabel(k), withdraw: async () => ({ ok: true, text: '' }), purse: () => player.gold,
    enchanter: () => ({ kind: 'shop', fee: ENCHANT_FEE }),
    disenchantable: () => player.items.filter((it) => it.provenance).map((it) => ({ provenance: it.provenance, name: itemLongName(it), points: 1980, essence: 19, recipe: it.recipe })),
    // PIN MOVED (INT16, Integrity-Arc section 7): a disenchant is a progression claim, asked of the account's SEATED realm
    // character - and a realm character's disenchant names where its record stands, as world.js's realmGoldAct hands it
    // (AUDIT PROF-541 B2), the piece taken out of that record in the disenchant's own batch
    disenchant: async (pv) => {
      const r = await book.disenchant(pv, mac.at());
      if (r.ok) player.items = player.items.filter((it) => it.provenance !== pv);
      return r.ok ? { ok: true, text: `Into ${r.data.essence} Arcane Essence (+${r.data.xp} Enchanting experience).` } : { ok: false, text: accountRefusalText(r.error) };
    },
  });
  const page = pageOf();
  try {
    // A RING DISENCHANTED: pressed twice, the Essence the Stores', the piece gone
    track('jewelcrafting', xpForRank(25));
    give('metal:gold', 1);
    const made = await s.call('/v1/prof/craft', { character: mac.character, recipe: 'ring:gold:set', clean: false, mint: MINT_VERSION, name: 'Mac', rid: 'ring-for-essence-1' }, mac.secret);
    player.items.push({ group: 'Jewellery', templateIndex: 135, provenance: made.body.pieces[0].provenance, recipe: 'ring:gold:set', name: 'Gold Ring', enchantmentPoints: 1980 });
    layRecord(s.env, mac.character, freshSave({ name: 'Mac', items: [{ ...player.items.at(-1), stackCount: 1 }] }));   // INT16: the ring in the realm character's record, as its checkpoint would hold it
    page.draw();
    assert.match(page.text(), /The Enchanting StationEnchantingNovice 0[^]*?The guild's enchanter - 50 gold a piece\./);   // PIN MOVED (CRAFT-HALL): the rank is the station header's bar, not the station's sentence
    assert.match(page.text(), /1,980 points: 19 Arcane Essence, \+285 Enchanting experience/);   // AUDIT PROF12 E2: 5 x the Gold ring's tier 3 x 19
    page.button('Disenchant').onclick();
    assert.ok(page.button('Press again to destroy it'), 'pressed once: armed, nothing asked');
    page.button('Press again to destroy it').onclick();
    for (let i = 0; i < 40 && book.held('essence:arcane') === 0; i++) await new Promise((r) => setTimeout(r, 5));
    assert.deepEqual([book.held('essence:arcane'), book.track('enchanting').xp, player.items.some((it) => it.provenance)], [19, 285, false]);
  } finally { page.done(); setProfessionsPages(null); }
});

// ─── THE PAGES ───────────────────────────────────────────────────────

/** The stub book's professions shut (the switch, a guest): the pages are not shown. */
let _stubBook = null;
const _shutForTests = () => { _stubBook.state.open = false; };
function stubPages({ alchemy = null, enchanter = null, alchemyTrack = { rank: 0, specs: { 50: null, 100: null } }, enchantingTrack = { rank: 0, specs: { 50: null, 100: null } }, held: heldIn = {}, over = {} } = {}) {
  resetProfPages();
  const held = new Map(Object.entries(heldIn));
  // the stub book as profBook's - its tracks keyed by track, a discipline asked its craft's
  const tracks = new Map([['alchemy', { profession: 'alchemy', xp: ALCHEMY_RANK_XP[alchemyTrack.rank], ...alchemyTrack }], ['enchanting', { profession: 'enchanting', xp: xpForRank(enchantingTrack.rank), ...enchantingTrack }]]);
  const book = {
    state: { open: true, day: 1, character: 'c', account: 'a', readAt: Date.now(), stores: new Map(), tracks, today: {}, caps: {}, hunt: { hides: 0, high: 0 } }, stale: () => false, refresh: async () => ({ ok: true }),
    held: (k) => held.get(k) ?? 0, track: (p) => tracks.get(trackOf(p)) ?? { profession: trackOf(p), xp: 0, rank: 0, specs: { 50: null, 100: null } }, pendingWithdrawals: 0, pendingCrafts: 0, choose: async () => ({ ok: true }),
  };
  const calls = [];
  _stubBook = book;
  setProfessionsPages({
    book, name: (k) => k, withdraw: async () => ({ ok: true, text: '' }), purse: () => 1000,
    alchemy: () => alchemy, mix: async (k, n, name) => { calls.push(['mix', k, n, name]); return { ok: true, text: 'mixed' }; },
    smelt: async (id, n) => { calls.push(['smelt', id, n]); return { ok: true, text: 'turned' }; },
    enchanter: () => enchanter, disenchantable: () => [{ provenance: 'aaaaaaaaaaaaaaaa', name: 'Iron Longsword', points: 600, essence: 6, recipe: 'longsword:iron' }],
    disenchant: async (pv) => { calls.push(['disenchant', pv]); return { ok: true, text: 'apart' }; },
    ...over,
  });
  return { calls, held };
}

test('PROF12 pages: The Alchemy Station - away, the word; at a home\'s, no fee and the Potion Maker\'s button, which opens it through the menu\'s door; a Transmuter\'s transmutations at an Alchemist\'s, Tin to Copper asked by the smelt; one without the choice told of it (mutants: the away word; the transmute rows; the button gone)', async () => {
  stubPages();
  let page = pageOf();
  assert.ok(page.text().includes(ALCHEMY_AWAY_LINE));
  page.done();
  stubPages({ over: { apparatus: () => [704, 708] } });
  page = pageOf();
  assert.ok(page.text().includes(ALCHEMY_AWAY_LINE), 'an Alembic and a Retort mix nothing alone');
  page.done();
  stubPages({ over: { apparatus: () => [701] } });
  page = pageOf();
  assert.ok(page.text().includes('Your own Mortar and Pestle. No fee.') && !page.text().includes(ALCHEMY_AWAY_LINE), "away, the pack's own Mortar");
  page.done();
  const opened = [];
  stubPages({ alchemy: { kind: 'home', fee: 0 }, alchemyTrack: { rank: 50, specs: { 50: 'brewer', 100: null } }, over: { openMixer: () => opened.push('mixer') } });
  page = pageOf(drawStoresPage, { door: (fn) => fn() });
  assert.match(page.text(), /Your alchemy station\./);
  page.button('Open the Potion Maker').onclick();
  assert.deepEqual(opened, ['mixer'], 'the window opened through the door');
  page.done();
  page = pageOf();
  assert.equal(page.button('Open the Potion Maker'), null, 'no door, no button');
  assert.match(page.text(), /A Transmuter \(an Alchemy choice at 100\) turns two of a metal and a Mercury/);
  assert.equal(page.button('Transmute'), null);
  page.done();
  const { calls: calls2 } = stubPages({ alchemy: { kind: 'shop', fee: ALCHEMY_FEE }, alchemyTrack: { rank: 100, specs: { 50: 'distiller', 100: 'transmuter' } }, held: { 'metal:tin': 3, 'metal:mercury': 1 } });
  page = pageOf();
  assert.match(page.text(), /The alchemist's station - \d+ gold a mix\./);
  assert.match(page.text(), /metal:copper2 metal:tin \(3\) \+ 1 metal:mercury \(1\)/, 'Tin to Copper, its inputs as the Stores hold them');
  assert.match(page.text(), /metal:silver2 metal:copper \(0\) \+ 1 metal:mercury \(1\)/);
  const go = page.button('Transmute');
  assert.equal(go.disabled, false);
  go.onclick();
  await settle(_alchemyForTests());
  assert.deepEqual(calls2.at(-1), ['smelt', 'transmute:tin', 1]);
  page.done();
});

test('PROF12 pages: The Enchanting Station - away, the word; at a Mages Guild hall its fee, the rank\'s share off the item maker said; a piece\'s Essence and XP; Disenchant pressed twice asks it once; the share the item maker reads (none offline)', async () => {
  stubPages();
  let page = pageOf();
  assert.ok(page.text().includes(ENCHANT_AWAY_LINE));
  assert.equal(enchantGoldPct(), 0, 'Novice: no share');
  page.done();
  const { calls } = stubPages({ enchanter: { kind: 'shop', fee: ENCHANT_FEE }, enchantingTrack: { rank: 100, specs: { 50: 'efficient', 100: null } } });
  page = pageOf();
  assert.match(page.text(), /EnchantingMaster 100[^]*?The guild's enchanter - 50 gold a piece\. The item maker costs you 25% less\./);   // PIN MOVED (CRAFT-HALL): the rank is the station header's bar, not the station's sentence
  // PIN MOVED (FIELD BUGS 2026-10-18f CRAFT-LIMIT-SAID): a Master's track takes no more XP - the service credits
  // MIN(earned, PROF_XP_MAX - held), none - so the piece says +0 and the station why (it said +7, which the Worker never
  // paid); AUDIT PROF12 E2's quarter is pinned at an Expert's 90 below, where it is paid
  assert.match(page.text(), /No Enchanting experience: Enchanting is at Master\.Iron Longsword600 points: 6 Arcane Essence, \+0 Enchanting experience/);   // PIN MOVED (VOICE2): experience, not XP; no dash aside (the craft-limit lines in the voice)
  assert.equal(enchantGoldPct(), 25, 'a Master\'s 20 and an Efficient\'s 5');
  // the item maker's window reads the share: its gold label and the gold it asks
  const player = { items: [], gold: 0, goldPieces: 0 };
  const win = new ItemMakerWindow({ packItems: () => [], player, entity: player, icons: null, goldDiscountPct: () => enchantGoldPct() });
  win.selected = { group: 'Jewellery', templateIndex: 135 };
  win.powers = [{ enchantCost: 50, parentEnchantment: 0 }];
  assert.equal(win.labels().goldCost, '375', 'DFU\'s 500, a quarter off');
  assert.equal(new ItemMakerWindow({ packItems: () => [], player, entity: player, icons: null, goldDiscountPct: () => 150 }).goldDiscountPct(), 0, 'a share past the whole none');
  page.button('Disenchant').onclick();
  assert.deepEqual(calls, [], 'once: armed');
  page.button('Press again to destroy it').onclick();
  await new Promise((r) => setTimeout(r, 10));
  assert.deepEqual(calls, [['disenchant', 'aaaaaaaaaaaaaaaa']]);
  page.done();
  stubPages({ enchantingTrack: { rank: 100, specs: { 50: 'efficient', 100: null } } });
  _shutForTests();
  assert.equal(enchantGoldPct(), 0, 'the professions not this account\'s: DFU\'s own price');
  setProfessionsPages(null);
  assert.equal(enchantGoldPct(), 0, 'no pages (offline): DFU\'s own price');
  // the item maker's ladder with the share off: the gold asked, the gold charged
  const powers = [{ enchantCost: 50, parentEnchantment: 0 }];
  assert.deepEqual(enchantDecision({ templateIndex: 135, group: 'Jewellery' }, powers, [], { gold: 375, discountPct: 25 }), { kind: 'enchant', text: 'The item has been enchanted.', goldCost: 375, cost: 50, power: 1800 });
  assert.equal(enchantDecision({ templateIndex: 135, group: 'Jewellery' }, powers, [], { gold: 375 }).kind, 'noGold', 'offline: DFU\'s 500');
  assert.equal(enchantGold(501, 10), 451, 'rounded up');
});

test('PROF12 pages: Alchemy and Enchanting practised on the Professions page - their cards chosen at their ranks, Alchemy\'s unlocks by the effects its rank shows, how each is practised said', () => {
  stubPages({ alchemyTrack: { rank: 100, specs: { 50: null, 100: null } } });
  const src0 = src('src/ui/professions/profPages.js');
  // PRACTISED is the twelve tracks - Alchemy practised as a craft of its own, beside Enchanting
  assert.match(src0, /const PRACTISED = Object\.freeze\(\['herbalism', 'mining', 'hunting', 'fishing', 'logging', 'smithing', 'jewelcrafting', 'building', 'outfitting', 'provisioning', 'alchemy', 'enchanting'\]\);/);
  const page = pageOf(drawProfessionsPage);
  try {
    page.buttonStarting('Alchemy').onclick();   // Alchemy's own pane
    page.draw();
    assert.match(page.text(), /BrewerEach potion has a 15% chance to come out twice\./);
    // one discipline: its own cards, two at 50 and three at 100 in one row, none named for a discipline
    const cards = [...document.body.querySelectorAll('.prof-specs')].map((c) => [c.className, [...c.querySelectorAll('.prof-spec')].map((b) => [b.querySelector('b').textContent, b.querySelector('.prof-of')?.textContent ?? null, b.disabled])]);
    assert.deepEqual(cards, [
      ['prof-specs', [['Brewer', null, false], ['Distiller', null, false]]],
      ['prof-specs three', [['Master Alchemist', null, false], ['Transmuter', null, false], ['Frugal', null, false]]],
    ]);
    assert.match(page.text(), /FrugalEach ingredient has a 20% chance not to be spent\./);
    assert.doesNotMatch(page.text(), /Comes with potion mixing/);
    // the Unlocks' rows, not the What raises rows beside them (prof-raise), by the rank each opens at (unlocksOf)
    assert.deepEqual([...document.body.querySelector('.prof-pane').querySelectorAll('.px-stat')].filter((r) => !r.className.includes('prof-raise')).map((r) => r.textContent), [
      'Mixing potions; the first effect of each ingredientrank 0', 'The second effect of each ingredientrank 50',
      'The third effect of each ingredientrank 75', 'The fourth effect of each ingredientrank 90',
    ]);
    assert.doesNotMatch(page.text(), /Cook at any lit fire/, 'cooking is Provisioning\'s word');
    assert.match(page.text(), /Mix potions in the Potion Maker at an alchemy station/);   // VOICE1 (PIN MOVED): the same law in plain words; PIN MOVED (PLAIN-TEXT)
    assert.doesNotMatch(page.text(), /not practiced yet/);   // PIN MOVED (AUDIT TAMRIEL-WIDE D6): the line names no place
    page.buttonStarting('Enchanting').onclick();
    page.draw();
    assert.match(page.text(), /Enchanting rises as you break crafted pieces into Arcane Essence at an enchanting station/);   // VOICE1 (PIN MOVED): the same law in plain words; PIN MOVED (PLAIN-TEXT)
    assert.match(page.text(), /From Journeyman on, the item maker costs you less\./);   // VOICE1 (PIN MOVED); PIN MOVED (PLAIN-TEXT)
    assert.doesNotMatch(page.text(), /not practiced yet/);   // PIN MOVED (AUDIT TAMRIEL-WIDE D6): the line names no place
  } finally { page.done(); setProfessionsPages(null); }
});

// ─── THE POTIONS AND THE GOODS ───────────────────────────────────────

test('PROF12 items: a brew\'s potions are DFU\'s own (createPotion - its key, price and bottle); a Potent one carries its share, is named so, worth its share more, stacks only with its own and splits with it; drunk, its magnitudes raised by its share (the bundle\'s only); the useItem door hands the share on', () => {
  const healing = potionById('healing');
  const [plain] = brewItems({ potion: 'healing', count: 1, potent: 0 });
  const potent = brewItems({ potion: 'healing', count: 2, potent: 25 });
  assert.deepEqual([plain.group, plain.templateIndex, plain.potionRecipeKey, plain.value, 'potent' in plain], ['UselessItems1', POTION_TEMPLATE_INDEX, healing.key, 50, false]);
  assert.deepEqual([potent.length, potent[0].potent, potent[0].value, itemLongName(potent[0])], [2, 25, 63, 'Potent Potion of Healing']);
  assert.deepEqual(brewItems({ potion: 'healing', count: 1, potent: 30 })[0].potent, undefined, 'a share no brew makes is none');
  assert.deepEqual(brewItems({ potion: 'nope', count: 1 }), []);
  const items = [];
  addItem(items, plain, 'back');
  for (const it of potent) addItem(items, it, 'back');
  assert.deepEqual(items.map((it) => [it.potent ?? 0, it.stackCount ?? 1]), [[0, 1], [25, 2]], 'two stacks');
  const one = splitStack(items, items[1], 1);
  assert.equal(one?.potent, 25, 'the split keeps its share');
  // drunk: the bundle's magnitudes raised, nothing else
  const bundle = potionBundle(healing.key);
  const e = bundle.effects[0];
  assert.deepEqual([e.magnitudeBaseLow, e.magnitudeLevelBase], [5, 9]);
  const src0 = src('src/scenes/hostMagic.js');
  assert.match(src0, /drinkPotion\(recipeKey, potent = 0, mix = null\) \{\n\s*const plain = bottleBundle\(recipeKey, mix\);\n\s*if \(!plain\) return null;\n\s*const level = castingLevel\(playerEntity\);\n(?:\s*\/\/[^\n]*\n)+\s*const bundle = potent \? \{ \.\.\.plain, effects: plain\.effects\.map\(\(e\) => potentEffect\(e, potent, level\)\) \} : plain;/);
  const drunk = [];
  const bag = [{ ...potent[0], stackCount: 1 }];
  useItem(bag[0], bag, { drinkPotion: (key, share) => { drunk.push([key, share]); return 'Healing'; } });
  assert.deepEqual(drunk, [[healing.key, 25]]);
  for (const f of ['src/scenes/world.js', 'src/scenes/exterior.js', 'src/scenes/dungeonContext.js']) assert.match(src(f), /drinkPotion: \(key, potent, mix\) => magic\.drinkPotion\(key, potent, mix\),/, f);
  assert.equal(POTION_RECIPES.length, 20);
  assert.ok(isDeclaredItemField('potent'), 'the share a declared item field');
  assert.deepEqual([ITEM_FIELDS.potent.kind, ITEM_FIELDS.potent.min, ITEM_FIELDS.potent.max], ['int', 25, 40]);
  assert.equal(potionRecipeKey([16, 42, 62, 65]), healing.key);
});

test('PROF12 goods: the Apothecaries\' sixteen withdraw as DFU\'s own ingredients (their groups, their names, counted as mass); Arcane Essence its registered template (680, Ectoplasm\'s picture), withdrawn and named; the Market tab\'s Apothecaries\' counter beside the Weavers\'', () => {
  const ichor = mintMaterialItem('reagent:ichor');
  assert.deepEqual([ichor.group, ichor.templateIndex, materialLabel('reagent:ichor'), materialCountLabel('reagent:ichor', 3)], ['MiscellaneousIngredients1', 64, 'Ichor', 'Ichor']);
  assert.deepEqual([materialLabel('reagent:unicorn-horn'), materialCountLabel('reagent:unicorn-horn', 2), materialCountLabel('reagent:small-tooth', 2)], ['Unicorn Horn', 'Unicorn Horns', 'Small Teeth']);
  const t = templateByIndex(680);
  assert.deepEqual([t?.name, t?.worldTextureArchive, t?.worldTextureRecord, t?.stackable], ['Arcane Essence', 254, 39, true]);
  assert.deepEqual([mintMaterialItem('essence:arcane')?.templateIndex, materialCountLabel('essence:arcane', 4)], [680, 'Arcane Essence']);
  assert.deepEqual(stockOf('reagent:ichor'), { key: 'reagent:ichor', marks: 4, counter: 'apothecaries' });
  const m = src('src/ui/marketTab.js');
  // BOARD-UI (PIN MOVED): the counters folded under the suppliers' line, which the Materials view hangs
  assert.match(m, /if \(\(m\.apothecaries \?\? \[\]\)\.length\) box\.append\(apothecariesNode\(\)\);/);
  assert.match(m, /if \(st\.view === 'materials'\) box\.append\(suppliersNode\(\)\);/);
  assert.match(m, /box\.append\(el\('h4', null, "The Apothecaries' counter"\)\);/);
  assert.match(hostText('src/scenes/world.js'), /apothecaries: APOTHECARY_STOCK,/);
});

// ─── THE BOOK ────────────────────────────────────────────────────────

test('PROF12 book: a mix is kept as a craft - a lost answer asked again with the same id is the same mix, its potions bottled once on the answer; a disenchant\'s id the piece\'s until an answer comes', async () => {
  const asked = [];
  let lose = 1;
  const record = { e: [['restoreHealth', 41, 0]] };
  const door = {
    account: () => 'acct-1',
    mix: async (c, keys, tries, name, rid) => {
      asked.push([keys, tries, name, rid]);
      if (lose-- > 0) return { ok: false, error: 'offline' };
      return { ok: true, data: { keys, tries, record, made: 2, failed: 0, spent: [2, 2], worth: 9, xp: 20, found: 0, track: null, stores: [] } };
    },
    disenchant: async (c, pv, rid) => { asked.push(['disenchant', pv, rid]); return asked.filter((a) => a[0] === 'disenchant').length === 1 ? { ok: false, error: 'offline' } : { ok: true, data: { essence: 6, xp: 5, store: { material: 'essence:arcane', own: 6, bought: 0, gold: 0 }, track: null } }; },
  };
  const storage = memStorage();
  const book = createProfBook({ door, storage, character: () => 'c1', now: () => 0, sleep: noWait });
  const minted = [];
  const r = await book.mix([], 2, 'Second Wind', { fee: 50 }, (data, kept) => minted.push(...potionsMadeOf(data).map((it) => [it.mix, kept.fee])));
  assert.equal(r.ok, true, JSON.stringify(r));
  assert.equal(asked[0][3], asked[1][3], 'the same id');
  assert.deepEqual(asked[1].slice(0, 3), [[], 2, 'Second Wind']);
  assert.deepEqual(minted, [[record, 50], [record, 50]], 'two potions, the fee with them - once');
  assert.equal(book.pendingCrafts, 0);
  const d1 = await book.disenchant('aaaaaaaaaaaaaaaa');
  assert.equal(d1.ok, true, 'the book\'s own retry');
  const ds = asked.filter((a) => a[0] === 'disenchant');
  assert.equal(ds[0][2], ds[1][2], 'the same id');
  assert.equal(book.held('essence:arcane'), 6);
  assert.match(src('src/net/accountClient.js'), /mix: \(character, keys, tries, name, rid, st = null, away = false, use = null\) =>\s+post\('\/v1\/prof\/mix', \{ character, keys, tries, rid, \.\.\.\(name \? \{ name \} : \{\}\), \.\.\.\(away \? \{ away: true \} : \{\}\), \.\.\.\(use \? \{ use \} : \{\}\), \.\.\.stationWord\(st\) \}\),/);
  assert.match(accountRefusalText('prof-transmuter'), /Only a Transmuter/);
  assert.match(accountRefusalText('prof-no-essence'), /Arcane Essence/);
  assert.match(accountRefusalText('prof-brew-retired'), /Mix your potions in the Potion Maker\./);
});

// ─── THE WIRING ──────────────────────────────────────────────────────

test('PROF12 wiring: the alchemy station an Alchemist\'s (open for trade) or a home\'s; the enchanting station a Mages Guild hall or a home\'s; the world mixes there through the book (its fee), transmutes at it by the smelt, mints a brew\'s potions, disenchants the pack\'s pieces; the item maker reads Enchanting\'s share; the service\'s routes stand', () => {
  const m = src('src/scenes/worldModes.js');
  assert.match(m, /if \(interiorBuilding\.buildingType === BUILDING_TYPES\.Alchemist\) return interiorBuilding\.insideOpenShop === false \? null : \{ kind: 'shop', fee: ALCHEMY_FEE \};/);
  assert.match(m, /if \(stationOwnerHere\(\) && interiorDecor\.list\(\)\.some\(\(p\) => p\?\.station === 'alchemy'\)\) return \{ kind: 'home', fee: 0 \};/);   // PIN MOVED (FB1018D HOME-BENCH, test/scenes/fb1018d_homebench.test.js): a home's stations serve its owner's account
  assert.match(m, /guildGroupOfFaction\(townTalk\?\.factionDict \?\? null, interiorBuilding\.factionId\) === GUILD_GROUPS\.MagesGuild\) return \{ kind: 'shop', fee: ENCHANT_FEE \};/);
  assert.match(m, /if \(stationOwnerHere\(\) && interiorDecor\.list\(\)\.some\(\(p\) => p\?\.station === 'enchant'\)\) return \{ kind: 'home', fee: 0 \};/);   // PIN MOVED (FB1018D HOME-BENCH, test/scenes/fb1018d_homebench.test.js): a home's stations serve its owner's account
  assert.match(m, /goldDiscountPct: \(\) => enchantGoldPct\(\),/);
  assert.match(src('src/ui/item/itemMakerWindow.js'), /enchantDecision\(this\.selected, this\.powers, this\.sideEffects, \{\n\s*gold: this\.gold\(\),\n\s*discountPct: this\.goldDiscountPct\(\),\n\s*souls: this\._souls,\n\s*\}\)/);   // PIN MOVED (RPT1026-PROGRESS SOUL-HELD, test/ui/rpt1026_progress_ui.test.js): and the souls the pack holds now
  const w = hostText('src/scenes/world.js');
  assert.match(w, /alchemy: \(\) => host\.modes\?\.alchemyHere\?\.\(\) \?\? null,/);
  assert.match(w, /const r = await profBook\.mix\(keys, tries, name, \{ fee: press && !press\.home \? fee : 0, pay: press\?\.pay \?\? null, away: !f, land, use \}, profMintCraft\);/);
  assert.match(w, /openMixer: \(\) => openPotionMixer\(\),/, 'the Crafting page\'s button opens the Potion Maker');
  assert.match(w, /const tools = use \? mixToolsChosen\(mixApparatusOf\(playerEntity\.items\), use, !!f\) : packTools\(playerEntity\.items, !!f\);/, 'the apparatus chosen, read as the service reads it');
  assert.match(w, /const land = \(\) => recordLacks\(playerEntity\.items, use\);/, 'a save first where the record lacks one chosen');   // away from a station, the pack's own Mortar, at no fee
  assert.match(w, /mixer: \(\) => \(\{ intelligence: playerEntity\.stats\?\.intelligence \?\? 0, luck: playerEntity\.stats\?\.luck \?\? 0 \}\),/, 'the base stats the service reads');
  assert.doesNotMatch(w, /alchemyHall|alchemySteps|profBook\.brew\(/, 'no brew, and no hall step for a mix');
  assert.match(w, /const potions = potionsMadeOf\(data\);\n\s*if \(potions\) \{/);
  assert.equal(workStationOf(smeltRecipe('transmute:tin')).here, 'alchemyHere', 'a transmutation asks the alchemy station');
  assert.match(w, /r = await profBook\.disenchant\(provenance, null, \{ pay: press\.pay \}\);\n\s*if \(r\?\.ok && here\(\) && !r\.elsewhere\) takeOut\(\);/);
  assert.match(w, /if \(at >= 0\) out = \{ piece: playerEntity\.items\.splice\(at, 1\)\[0\], at \};/);
  const idx = src('server-account/src/index.js');
  assert.match(idx, /'\/v1\/prof\/brew': \(\) => stationWork\(ctx, who\.player, env, 'brew', body, \(c\) => brewAtStation\(ctx, who\.player, env, body, c\)\),/);
  assert.match(idx, /'\/v1\/prof\/disenchant': \(\) => stationWork\(ctx, who\.player, env, 'disenchant', body, \(c\) => disenchantPiece\(\{ \.\.\.ctx, bucket: env\.SAVES \}, who\.player, env, body, c\)\),/);
  assert.match(src('server-account/src/service.js'), /'\/v1\/prof\/brew',\n\s*'\/v1\/prof\/disenchant',/);
  assert.match(src('src/ui/professions/profPages.js'), /\['jeweller', \(d\) => drawJewellerBench\(d, rerender, kit\)\],   \/\/ PROF10\n\s*\['alchemy', \(d\) => drawAlchemyStation\(d, rerender, kit\)\],   \/\/ PROF12\n\s*\['enchant', \(d\) => drawEnchantingStation\(d, rerender, kit\)\],   \/\/ PROF12/);   // PIN MOVED (MENU-ORDER)
  assert.equal(POTENT.pct, 25);
});

// ─── AUDIT PROF12 (2026-10-03): E1, E2, A2, A3 ───────────────────────

test('AUDIT PROF12 E1 client: the Stores page offers no Withdraw for Arcane Essence - its line says it stays and how much of it sells, never the loose, and the service\'s refusal is worded; a reagent beside it in the Essences still withdraws (mutants: the loose counted as sold; a sale said of none)', () => {
  stubPages();
  _stubBook.state.stores.set('essence:arcane', { material: 'essence:arcane', own: 18, bought: 0, gold: 2, loose: 40 });
  _stubBook.state.stores.set('reagent:ichor', { material: 'reagent:ichor', own: 0, bought: 2 });
  const page = pageOf();
  const card = (k) => page.buttonStarting(k);
  try {
    card('essence:arcane').onclick();
    assert.equal(page.button('Withdraw to pack'), null, 'no Withdraw at all');
    assert.ok(page.text().includes(ESSENCE_STAYS_LINE));
    assert.ok(page.text().includes(essenceSellsLine(20)), 'the own and the gold\'s sell, the loose do not');
    assert.doesNotMatch(page.text(), /A withdrawn material becomes an item in your pack/);
    card('reagent:ichor').onclick();
    assert.ok(page.button('Withdraw to pack'), 'a reagent goes to the pack');
    assert.equal(page.button('Withdraw to pack').disabled, false);
    assert.equal(page.text().includes(ESSENCE_STAYS_LINE), false);
  } finally { page.done(); }
  stubPages();
  _stubBook.state.stores.set('essence:arcane', { material: 'essence:arcane', own: 0, bought: 0, loose: 5_000 });
  const looseOnly = pageOf();
  try {
    looseOnly.buttonStarting('essence:arcane').onclick();
    assert.ok(looseOnly.text().includes(ESSENCE_STAYS_LINE));
    assert.doesNotMatch(looseOnly.text(), /You can sell/, 'Essence made from pack goods is never said to sell');
  } finally { looseOnly.done(); setProfessionsPages(null); }
  assert.match(accountRefusalText('prof-no-pack-form'), /stays in the Stores/);
});

test('AUDIT PROF12 E2 client: the Enchanting Station says a piece\'s XP by its recipe\'s tier (a Gold ring\'s 3, an Expert\'s Iron sword quartered, a garment of cloth an own piece\'s figure and its rule - CLOTH-GEMS), and the streaming world hands each piece its recipe', async () => {
  const pieces = [
    { provenance: 'aaaaaaaaaaaaaaaa', name: 'Gold Ring', points: 1980, essence: 19, recipe: 'ring:gold:set' },
    { provenance: 'bbbbbbbbbbbbbbbb', name: 'Linen Plain Robes', points: 700, essence: 7, recipe: 'garment-163:linen' },
    { provenance: 'cccccccccccccccc', name: 'Iron Longsword', points: 600, essence: 6, recipe: 'longsword:iron' },
  ];
  stubPages({ enchanter: { kind: 'home', fee: 0 }, enchantingTrack: { rank: 0, specs: { 50: null, 100: null } }, over: { disenchantable: () => pieces } });
  let page = pageOf();
  assert.match(page.text(), /Gold Ring1,980 points: 19 Arcane Essence, \+285 Enchanting experience/);
  // PIN MOVED (CLOTH-GEMS, Professions-Arc 50): a piece wholly of cloth gives its XP where its maker's own cloth made it and
  // it was never sold - the station says that figure (tier 1: 35), and the rule once
  assert.match(page.text(), /Linen Plain Robes700 points: 7 Arcane Essence, \+35 Enchanting experience/);
  // PIN MOVED (WOVEN-PAYS, FIELD BUGS 2026-10-26b; AUDIT WOVEN-PAYS B6): the rule as the disenchant keeps it - nothing bought
  // or looted gone into the piece (`products.bought_with` none: a loose temper walls it too), never sold (a looted Root
  // Tendril's Linen pays a first-time bonus now, never an Enchanting XP that comes again with every piece)
  assert.ok(page.text().includes('A piece made only of cloth gives Enchanting experience only if nothing bought or looted went into it and it was never sold.'));
  assert.match(page.text(), /Iron Longsword600 points: 6 Arcane Essence, \+30 Enchanting experience/);
  page.done();
  // PIN MOVED (FIELD BUGS 2026-10-18f CRAFT-LIMIT-SAID): the quarter at an Expert's 90 - the same top tier, 7, as a Master's,
  // with room left to take it (a Master's track takes none: the service credits MIN(earned, PROF_XP_MAX - held))
  stubPages({ enchanter: { kind: 'home', fee: 0 }, enchantingTrack: { rank: 90, specs: { 50: null, 100: null } }, over: { disenchantable: () => pieces } });
  page = pageOf();
  assert.match(page.text(), /Gold Ring1,980 points: 19 Arcane Essence, \+71 Enchanting experience/, 'tier 3 at an Expert\'s 7: quartered');
  assert.match(page.text(), /Iron Longsword600 points: 6 Arcane Essence, \+7 Enchanting experience/, 'AUDIT PROF12 E2: the Iron sword\'s tier 1, quartered at 7 - 30 / 4');   // PIN MOVED (VOICE2): no dash aside, no "XP" in a sentence (Voice.md rules 3, 5)
  page.done();
  setProfessionsPages(null);
  // PIN MOVED (FIELD BUGS 2026-10-19f DISENCHANT-SAID): the list is made by the page's module (profPages.js
  // disenchantableOf) and the host wires it - each piece its recipe, a Disenchanter's twice, from the real producer
  const ring = mintPiece({ recipe: 'ring:gold:set', quality: 1, seed: 1, maker: 'Mac' }, 'dddddddddddddddd');
  assert.deepEqual(disenchantableOf([ring]), [{ provenance: 'dddddddddddddddd', name: 'Gold Ring', points: 1980, essence: 19, recipe: 'ring:gold:set' }]);
  assert.equal(disenchantableOf([ring], { book: { track: () => ({ specs: { 50: 'disenchanter', 100: null } }) } })[0].essence, 38, 'a Disenchanter\'s twice');
  assert.match(hostText('src/scenes/world.js'), /disenchantable: \(\) => disenchantableOf\(playerEntity\.items, \{ kept: pieceKept, book: profBook \}\),/);
});

test('AUDIT PROF12 A2 client: a quick slot keeps a Potent potion and a plain one of the same recipe apart - two kinds, and the HUD\'s count each its own', async () => {
  const { quickslotKey, assignQuickslot, resolveConsumable, clearQuickslots } = await import('../../src/systems/quickslots.js');
  clearQuickslots();
  const [plain] = brewItems({ potion: 'resistFire', count: 1, potent: 0 });
  const [potent] = brewItems({ potion: 'resistFire', count: 1, potent: 25 });
  const [master] = brewItems({ potion: 'resistFire', count: 1, potent: 40 });
  assert.notEqual(quickslotKey(plain), quickslotKey(potent));
  assert.notEqual(quickslotKey(potent), quickslotKey(master));
  assert.equal(quickslotKey(potent), quickslotKey(brewItems({ potion: 'resistFire', count: 1, potent: 25 })[0]), 'two Potent of one share: one kind');
  assert.equal(quickslotKey(plain).split('|').length, 9, 'AUDIT PROF-541 Q1: a plain potion keys as on main - a save\'s slot still resolves');
  const pack = [{ ...plain, stackCount: 3 }, { ...potent, stackCount: 2 }];
  const entity = { items: pack };
  assignQuickslot('c1', pack[1]);
  assignQuickslot('c2', pack[0]);
  assert.deepEqual([resolveConsumable(entity, 'c1').count, resolveConsumable(entity, 'c1').item.potent], [2, 25], 'the Potent slot counts the Potent');
  assert.deepEqual([resolveConsumable(entity, 'c2').count, resolveConsumable(entity, 'c2').item.potent], [3, undefined], 'the plain slot the plain');
  clearQuickslots();
});

test('AUDIT PROF12 A3 client (Mac: "Potent lasts longer"): a Potent potion whose magnitude is DFU\'s default says it lasts longer - the brew\'s word, which an old brew asked again still says; one with a magnitude its share of magnitude; the station\'s line before a potion is picked both', () => {
  assert.equal(brewedText({ potion: 'resistFire', count: 1, potent: 25 }), 'You brewed a Potent Potion of Resist Fire (lasts 25% longer)');
  assert.equal(brewedText({ potion: 'invisibility', count: 3, potent: 40 }), 'You brewed 3 Potent Potions of Invisibility (lasts 40% longer)');
  assert.equal(brewedText({ potion: 'healing', count: 1, potent: 25 }), 'You brewed a Potent Potion of Healing (+25% magnitude)');
  assert.equal(brewedText({ potion: 'resistFire', count: 1, potent: 0 }), 'You brewed a Potion of Resist Fire');
});


// ─── AUDIT PROF12 (2026-10-03) ───────────────────────────────────────

test('AUDIT PROF12 P1: the Apothecary\'s words say each profession\'s step as the law gives it - a piece of jewellery a quality step a tier, a dish half again the XP (twice at tier 2: recipeLaw cookXp); an alchemist none, the brew retired (mutants: a word unread; Alchemy listed)', () => {
  assert.equal(FORT_EFFECT_WORDS.apothecary(1), 'members\' jewelry here a quality step better, their dishes half again the XP');
  assert.equal(FORT_EFFECT_WORDS.apothecary(2), 'members\' jewelry here 2 quality steps better, their dishes twice the XP');
  assert.deepEqual([1, 2].map((t) => cookXp(50, { steps: t }) / cookXp(50)), [1.5, 2], 'the XP the words say');
  assert.deepEqual(STATION_PROFESSIONS.apothecary, ['cooking', 'jewelcrafting']);
});

// ─── AUDIT PROF-541 (2026-10-03): B2, B8 ─────────────────────


test('AUDIT PROF-541 B8 client: past the Stores\' room the Disenchant button stays open and says what will be lost - every origin counted, as the service counts it; the answer says what was lost (mutants: the line unsaid; the press shut; the loss unsaid)', () => {
  stubPages({ enchanter: { kind: 'home', fee: 0 }, held: { 'essence:arcane': 4996 } });
  let page = pageOf();
  try {
    assert.equal(page.button('Disenchant').disabled, false, 'pressed: the rest is lost, the XP comes');
    assert.ok(page.text().includes(ENCHANT_FULL_LINE(4)));
  } finally { page.done(); }
  assert.equal(disenchantLostText({ essence: 21, kept: 4 }), ' Your Stores were full, so 17 of it was lost.');
  assert.equal(disenchantLostText({ essence: 21, kept: 21 }), '', 'all of it kept');
  assert.equal(disenchantLostText({ essence: 21 }), '', 'an older service names no kept');
  stubPages({ enchanter: { kind: 'home', fee: 0 }, held: { 'essence:arcane': 4994 } });
  page = pageOf();
  try {
    assert.equal(page.button('Disenchant').disabled, false, 'room for its six');
    assert.equal(page.text().includes('room for'), false);
  } finally { page.done(); setProfessionsPages(null); }
});

test('AUDIT PROF-541 B2 client: a realm character\'s disenchant names where its record stands and is asked once (the realm act asks again); an offline one\'s still asks again itself; the record\'s refusal is worded', async () => {
  const asked = [];
  const door = {
    account: () => 'acc',
    disenchant: async (c, pv, rid, realm) => { asked.push([pv, realm]); return { ok: false, error: 'offline' }; },
  };
  const book = createProfBook({ door, storage: memStorage(), character: () => 'char-1', now: () => NOON * 1000, sleep: noWait });
  const at = { id: 'r0123456789abcdef0123', lease: 'f'.repeat(32), seq: 4 };
  await book.disenchant('aaaaaaaaaaaaaaaa', at);
  assert.deepEqual(asked, [['aaaaaaaaaaaaaaaa', at]], 'once, with the record');
  asked.length = 0;
  await book.disenchant('bbbbbbbbbbbbbbbb');
  assert.ok(asked.length > 1 && asked.every(([, r]) => r === null), 'offline: the book asks again');
  assert.match(accountRefusalText('prof-piece-gone'), /^That piece is not loose in your pack, so it cannot be disenchanted\.$/);
  const bodies = [];
  const wire = accountProf({ fetch: async (u, i) => { bodies.push(JSON.parse(i.body)); return new Response('{}', { status: 200 }); }, storage: sessionStorageOf(SESSION_KEY, { secret: 's'.repeat(43), id: 'acc' }) });
  await wire.disenchant('char-1', 'aaaaaaaaaaaaaaaa', 'rid-1', at);
  await wire.disenchant('char-1', 'aaaaaaaaaaaaaaaa', 'rid-2');
  assert.deepEqual(bodies.map((b) => b.realm ?? null), [at, null], 'the record where it stands, on the wire - and none for another character');
  const w = hostText('src/scenes/world.js');
  assert.match(w, /call: \(at\) => \{ if \(!here\(\)\) return Promise\.resolve\(\{ ok: false, error: 'elsewhere', elsewhere: true \}\); if \(!asked\) \{ asked = true; takeOut\(\); \} return out \? profBook\.disenchant\(provenance, at, \{ pay: press\.pay \}\) : Promise\.resolve\(\{ ok: false, error: 'prof-piece-gone' \}\); \},/);
  assert.match(w, /if \(r\?\.error === 'prof-no-piece' && r\?\.why === 'disenchanted' && takeOut\(\)\)/);
});

test("a realm disenchant's station fee is paid before the hold, under the disenchant's own id: the disenchant carries that voucher, asks the fee of nobody again, and a refused fee is the fee's words (mutants: the fee asked inside the hold; paid twice)", async () => {
  const doorAsked = [];
  const door = {
    account: () => 'acc',
    disenchant: async (character, provenance, requestId, realm, station) => {
      doorAsked.push({ provenance, requestId, station });
      return doorAsked.length === 1 ? { ok: false, error: 'offline' } : { ok: true, data: { essence: 6, xp: 5 } };
    },
  };
  const book = createProfBook({ door, storage: memStorage(), character: () => 'r0123456789abcdef0123', now: () => NOON * 1000, sleep: noWait });
  const record = { id: 'r0123456789abcdef0123', lease: 'f'.repeat(32), seq: 4 };
  let feesPaid = 0;
  const pay = async () => { feesPaid++; return { ok: true, st: { v: `voucher-${feesPaid}` } }; };
  assert.deepEqual(await book.payDisenchantFee('aaaaaaaaaaaaaaaa', pay), { ok: true });
  assert.equal(feesPaid, 1);
  // the first answer lost: the press after it pays nothing, and both asks are the same disenchant with the same voucher
  const lost = await book.disenchant('aaaaaaaaaaaaaaaa', record, { pay: () => assert.fail('no fee inside the hold') });
  assert.equal(lost.ok, false);
  assert.deepEqual(await book.payDisenchantFee('aaaaaaaaaaaaaaaa', pay), { ok: true });
  const made = await book.disenchant('aaaaaaaaaaaaaaaa', record, { pay: () => assert.fail('no fee inside the hold') });
  assert.equal(made.ok, true, JSON.stringify(made));
  assert.equal(feesPaid, 1, 'paid once');
  assert.deepEqual(doorAsked.map((ask) => ask.station), [{ v: 'voucher-1' }, { v: 'voucher-1' }]);
  assert.equal(doorAsked[0].requestId, doorAsked[1].requestId);
  // a fee the home refuses: its words, nothing asked of the service, and the next press asks the fee again
  const refused = await book.payDisenchantFee('bbbbbbbbbbbbbbbb', async () => ({ ok: false, text: 'You do not have enough gold for the fee.' }));
  assert.deepEqual(refused, { ok: false, error: 'station-fee', text: 'You do not have enough gold for the fee.' });
  assert.equal(doorAsked.length, 2);
  assert.deepEqual(await book.payDisenchantFee('bbbbbbbbbbbbbbbb', pay), { ok: true });
  assert.equal(feesPaid, 2);
  // a station that asks no fee of the home: nothing kept, so the disenchant's own `pay` answers as before
  assert.deepEqual(await book.payDisenchantFee('cccccccccccccccc', null), { ok: true });
});

// ─── AUDIT PROF-541 ROUND 2 (2026-10-03) ─────────────────────────────

test('AUDIT PROF-541 R2-C1/N1: a realm disenchant that LANDED (its first answer lost, the record one on) answers no Stores and no track - the world reads the state again; a press that finds the piece disenchanted already reads it again too, and pays the enchanter the fee the lost press owed', async () => {
  // the landed act: the record one on, no data - the book's Stores untouched by it
  let seq = 5, n = 0;
  const door = { account: () => 'acc', disenchant: async () => { n++; if (n === 1) { seq++; return { ok: false, error: 'offline' }; } return { ok: false, error: 'seq', seq }; } };
  const book = createProfBook({ door, storage: memStorage(), character: () => 'r0123456789abcdef0123', now: () => NOON * 1000, sleep: noWait });
  const session = { async transact(call) { const r = await call({ id: 'r0123456789abcdef0123', lease: 'f'.repeat(32), seq: 5 }); return r; } };
  const r = await realmGoldAct({ session, checkpoint: () => {}, wait: noWait, call: (at) => book.disenchant('aaaaaaaaaaaaaaaa', at) });
  assert.deepEqual([r.ok, r.landed, r.data], [true, true, undefined], 'landed, its Essence and XP unsaid');
  const w = hostText('src/scenes/world.js');
  assert.match(w, /if \(paid && !press\.home\) deductGold\(playerEntity, Math\.min\(f\.fee, totalGoldAmount\(playerEntity\)\)\);\n(?:\s*\/\/[^\n]*\n)*\s*if \(!r\.data\) profBook\.refresh\(\{ force: true \}\)\.catch\(\(\) => \{\}\);/, 'a landed act: the state read again');
  assert.match(w, /if \(r\?\.error === 'prof-no-piece' && r\?\.why === 'disenchanted' && takeOut\(\)\) \{\n\s*const owed = f\.fee > 0 && !press\.home \? Math\.min\(f\.fee, totalGoldAmount\(playerEntity\)\) : 0;\n\s*if \(owed > 0\) deductGold\(playerEntity, owed\);\n\s*profBook\.refresh\(\{ force: true \}\)\.catch\(\(\) => \{\}\);/, 'disenchanted already: the fee paid, the state read again');
  assert.match(w, /and it leaves your pack\$\{owed > 0 \? `; you paid the enchanter \$\{owed\} gold` : ''\}\./);
});

test('AUDIT PROF-541 R2-C2: one latch holds every craft and mix (profBook _craftBusy), so the busy word names no station - not the anvil at the fire, nor the fire at the loom', async () => {
  assert.equal(accountRefusalText('prof-busy'), 'Your hands are busy with another craft.');
  const w = hostText('src/scenes/world.js');
  assert.doesNotMatch(w, /'The anvil is still ringing|'Your last (?:work|dish|piece) is still on the/);
  assert.match(w, /if \(!r\?\.ok\) return \{ ok: false, text: r\?\.kept \? `\$\{st\.kept\}\$\{chain \? ` \$\{chain\}` : ''\}` : `\$\{workRefusalText\(r\)\}\$\{movedFirstText\(r\)\}\$\{chain \? ` \$\{chain\}` : ''\}` \};/);   // PIN MOVED (AUDIT2 BAG1 K8): and what went into the Stores first; (CRAFT1) and what the chain refined first - kept or refused (AUDIT CRAFT1 F3)
  // the latch is one: a mix under way refuses a dish
  let release;
  const door = { account: () => 'acc', mix: () => new Promise((r) => { release = r; }), craft: async () => ({ ok: true, data: {} }) };
  const book = createProfBook({ door, storage: memStorage(), character: () => 'char-1', now: () => NOON * 1000, sleep: noWait });
  const mixing = book.mix([], 1, null, {}, () => {});
  for (let i = 0; i < 10 && !release; i++) await new Promise((r) => setImmediate(r));
  assert.deepEqual(await book.craft('dish:bread', {}, () => {}), { ok: false, error: 'prof-busy' });
  release({ ok: false, error: 'bad-mix' });
  await mixing;
});

