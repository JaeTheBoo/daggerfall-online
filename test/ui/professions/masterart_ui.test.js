// The Master's work at the station: three Perfect gems in the sockets, one affix chosen from each, the goods and the
// catalysts held and asked, the day's one, the press through the station's own craft door, and the result's card. Built
// from the producers: the real Worker over node:sqlite, the client's door and book, and the pages drawn for real.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { T0, sessionStorageOf } from '../../accountDb.mjs';
import { standJeweler, freshRid } from '../../jewelStand.mjs';
import { drawStationPages, pickGem } from '../../craftStation.mjs';
import { accountProf, SESSION_KEY } from '../../../src/net/accountClient.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { RECIPES, recipeById } from '../../../src/net/recipeLaw.js';
import { xpForRank, PEARL, HEARTWOOD, ARCANE_ESSENCE } from '../../../src/net/professionLaw.js';
import { MASTER_CATALYSTS, MASTER_ESSENCE, masterOptions, masterRecipe, rollMasterLines } from '../../../src/net/masterLaw.js';
import { mintPieces } from '../../../src/systems/smithItems.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import { affixLabel, tierLabel } from '../../../src/systems/loot/lootRarity.js';
import { setProfessionsPages, resetProfPages } from '../../../src/ui/professions/profPages.js';
import { masterOptionWords, masterNeeds, masterGoods, masterPicks, resetMasterBoxes, drawMasterBox } from '../../../src/ui/professions/masterBox.js';
import { PROF_CSS } from '../../../src/ui/enhanced/enhancedPlusStyle.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { utcDay } from '../../../src/net/marksLaw.js';
import { hostText } from '../../hostText.mjs';

const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const el = (tag, cls, text) => { const node = document.createElement(tag); if (cls) node.className = cls; if (text != null) node.textContent = text; return node; };
const kit = { el, divider: (word) => el('h3', null, word), meter: () => el('div', 'px-meter') };
const SWORD = 'longsword:daedric';
const GEMS = ['gem:perfect-ruby', 'gem:perfect-emerald', 'gem:perfect-sapphire'];
const SWORD_LINES = ['damage', 'leech', 'stat:intelligence'];
const catalysts = () => MASTER_CATALYSTS.map(({ key, n }) => [key, n]);
const goodsOf = (id) => recipeById(id).inputs.map(({ key, n }) => [key, n]);
const oneOfEach = (keys) => keys.map((key) => [key, 1]);

/** Mac on the real Worker with a craft at a rank and the Stores given (`[key, units, origin]`), the real book, and the
 *  page's craft door as the world hands it: the maker's name laid on, the page's other asks handed on. */
async function standAt(profession, rank, stores) {
  resetProfPages();
  const service = await standJeweler({ now: () => NOON });
  const mac = await service.seated('Mac');
  service.setXp(mac, xpForRank(rank), { profession });
  for (const [key, units, origin = 'own'] of stores) service.give(mac, key, origin, units);
  const kept = new Map();
  const book = createProfBook({
    door: accountProf({ fetch: service.fetch, storage: sessionStorageOf(SESSION_KEY, mac) }),
    storage: { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) },
    character: () => mac.character,
    now: () => NOON * 1000,
    sleep: () => Promise.resolve(),
  });
  assert.equal((await book.refresh()).ok, true);
  const pack = [];
  const asked = [];
  const craft = async (recipe, { clean, heartwood = false, dye = null, ...more }) => {
    asked.push([recipe, more]);
    const answer = await book.craft(recipe, { clean, heartwood, dye, fee: 0, name: 'Mac', ...more }, (data) => pack.push(...mintPieces(data)));
    return answer.ok ? { ok: true, text: 'made' } : { ok: false, text: answer.error };
  };
  const home = () => ({ kind: 'home', fee: 0 });
  setProfessionsPages({ book, name: (key) => key, craft, smelt: craft, stock: craft, purse: () => 1e9, gemsOpen: () => true, forge: home, workbench: home, heatBand: () => 1, planeBand: () => 1 });
  const held = (key) => service.stores(mac, key).reduce((sum, [, units]) => sum + units, 0);
  const askService = (body) => service.call('/v1/prof/master', { character: mac.character, rid: freshRid(), name: 'Mac', ...body }, mac.secret);
  return { service, mac, book, pack, asked, held, askService };
}

/** A station of the Stores page, drawn, with a hand on its buttons, sockets and Master's work. */
function stationAt(title) {
  let root = null;
  const draw = () => { root?.remove?.(); root = el('div'); document.body.append(root); drawStationPages(root, draw, kit); };
  draw();
  const station = () => [...root.querySelectorAll('.prof-station')].find((section) => section.querySelector('h3')?.textContent === title);
  const box = () => station().querySelector('.prof-master');
  const pickers = () => [...(box()?.querySelectorAll('select') ?? [])];
  return {
    draw, station, box, pickers,
    press: (cls, word) => [...station().querySelectorAll(cls)].find((button) => button.textContent.startsWith(word)).onclick(),
    sockets: () => [...station().querySelectorAll('button')].filter((button) => button.className.includes('gem-socket')),
    choose: (at, key) => { const picker = pickers()[at]; picker.value = key; picker.onchange(); },
    go: () => box().querySelector('.prof-master-go'),
  };
}
const done = () => { setProfessionsPages(null); resetProfPages(); };
const shortOnes = (box, cls) => [...box.querySelectorAll(cls)].map((row) => [row.textContent, row.className.split(' ').includes('prof-short')]);

test('at the anvil, Smithing at Master: the box asks for three Perfect gems in the sockets, then offers each gem\'s own affixes at their Rare ranges; an affix is chosen once and one spell affix at most; three chosen, the press asks the craft door with the gems and the choices, and the card names the piece and its rolled values', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  setPref('gentleActs', false);
  const PLAIN_RUBY = 'gem:ruby';
  const stand = await standAt('smithing', 100, [...goodsOf(SWORD), ...catalysts(), ...oneOfEach([...GEMS, PLAIN_RUBY, 'gem:perfect-jade'])]);
  try {
    const anvil = stationAt('The Anvil');
    anvil.press('.prof-recipe', 'Longsword');
    anvil.press('.prof-family', 'Daedric');
    assert.equal(anvil.box().querySelector('.prof-master-head').textContent, 'Master\'s work');
    assert.match(anvil.box().textContent, /It takes three Perfect gems\. Set them in the sockets above\./);
    assert.deepEqual([anvil.pickers().length, anvil.go()], [0, null], 'nothing to press before its gems are set');
    pickGem(anvil, 0, PLAIN_RUBY);
    pickGem(anvil, 1, GEMS[1]);
    pickGem(anvil, 2, GEMS[2]);
    assert.equal(anvil.pickers().length, 0, 'a plain Ruby is no Perfect one');
    pickGem(anvil, 0, GEMS[0]);
    assert.equal(anvil.pickers().length, 3, 'one choice a gem');
    const optionsOf = (at) => [...anvil.pickers()[at].querySelectorAll('option')];
    for (const [at, gem] of GEMS.entries()) {
      assert.deepEqual(optionsOf(at).map((option) => option.value), ['', ...masterOptions(recipeById(SWORD), gem).map((option) => option.key)], gem);
    }
    assert.equal(optionsOf(0).find((option) => option.value === 'damage').textContent, '+10 to 25% damage');
    assert.match(anvil.box().textContent, /A Rare piece with one affix you choose from each gem\. Their values roll in the same range as on any other Rare piece\./);
    assert.deepEqual(shortOnes(anvil.box(), '.prof-master-cat').map(([words]) => words),
      ['wood:heartwood 2 / 2 (Logging\'s rarest find)', 'gem:pearl 3 / 3 (nets hauled at sea)', 'essence:arcane 1000 / 1000 (Enchanting)']);
    assert.match(anvil.box().textContent, /One Master's work a day\./);
    assert.equal(anvil.go().disabled, true, 'nothing chosen');
    // a second gem that shares an affix, or that has a spell affix of its own, offers it greyed
    pickGem(anvil, 1, 'gem:perfect-jade');
    anvil.choose(2, 'potency');
    assert.equal(optionsOf(1).find((option) => option.value === 'castSpeed').disabled, true, 'one spell affix a piece');
    pickGem(anvil, 1, GEMS[1]);
    assert.equal(anvil.pickers()[2].value, '', 'other gems start the choice again');
    anvil.choose(0, SWORD_LINES[0]);
    anvil.choose(1, SWORD_LINES[1]);
    assert.equal(anvil.go().disabled, true, 'two affixes');
    anvil.choose(2, SWORD_LINES[2]);
    assert.equal(anvil.go().disabled, false);
    await anvil.go().onclick();
    assert.deepEqual(stand.asked, [[SWORD, { gems: GEMS, master: SWORD_LINES }]], 'the station\'s own craft door');
    assert.equal(stand.pack.length, 1);
    const [sword] = stand.pack;
    const card = anvil.box().querySelector('.prof-master-card');
    assert.equal(card.querySelector('.prof-master-name').textContent, itemLongName(sword));
    assert.equal(card.querySelector('.prof-master-tier').textContent, tierLabel(sword), 'its tier as the pack says it');
    assert.equal(sword.rarity, 'rare');
    assert.deepEqual([...card.querySelectorAll('li')].map((line) => line.textContent), sword.affixes.map(affixLabel));
    assert.deepEqual(sword.affixes, rollMasterLines(recipeById(SWORD), GEMS, SWORD_LINES, stand.book.state.master.last.seed));
    assert.match(anvil.box().textContent, /Today's Master's work is made\. The next can be made after midnight UTC\./);
    assert.equal(anvil.go().disabled, true, 'the day\'s one is made');
  } finally {
    done();
  }
});

test('no box below Master, nor for a piece whose material holds fewer than three gems; a catalyst short is marked and holds the press', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  try {
    await standAt('smithing', 99, [...goodsOf(SWORD), ...catalysts(), ...oneOfEach(GEMS)]);
    const low = stationAt('The Anvil');
    low.press('.prof-recipe', 'Longsword');
    low.press('.prof-family', 'Daedric');
    assert.equal(low.box(), null, 'Smithing 99');
    const poor = await standAt('smithing', 100, [...goodsOf(SWORD), ...oneOfEach(GEMS)]);
    const anvil = stationAt('The Anvil');
    anvil.press('.prof-recipe', 'Longsword');
    anvil.press('.prof-family', 'Daedric');
    GEMS.forEach((gem, place) => pickGem(anvil, place, gem));
    assert.equal(shortOnes(anvil.box(), '.prof-master-cat').filter(([, isShort]) => isShort).length, 3);
    SWORD_LINES.forEach((key, at) => anvil.choose(at, key));
    assert.equal(anvil.go().disabled, true, 'held back by the catalysts');
    for (const id of ['kit:iron', 'longsword:steel', 'ring:gold:set']) {
      const box = el('div');
      assert.equal(drawMasterBox(box, kit, recipeById(id), { station: 'anvil', book: poor.book, state: {}, gems: [], free: true, rerender: () => {}, name: (key) => key, go: async () => null }), null, id);
      assert.equal(box.children.length, 0);
    }
  } finally {
    done();
  }
  // a catalyst is asked of what a station may work, any origin; no Master's work spends one as its goods
  assert.deepEqual(masterNeeds(() => 3).find((need) => need.key === PEARL.key), { key: PEARL.key, need: 3, have: 3, pursuit: 'sea' });
  const catalystKeys = new Set(MASTER_CATALYSTS.map(({ key }) => key));
  for (const recipe of RECIPES.filter(masterRecipe)) assert.ok(!recipe.inputs.some(({ key }) => catalystKeys.has(key)), recipe.id);
  assert.equal(masterOptionWords({ id: 'focus' }), '-4 to 7% spell cost');
  resetMasterBoxes();
  masterPicks('anvil', recipeById(SWORD), GEMS)[0] = 'damage';
  assert.equal(masterPicks('anvil', recipeById(SWORD), GEMS)[0], 'damage', 'kept for its recipe and its gems');
  assert.deepEqual(masterPicks('anvil', recipeById('dagger:daedric'), GEMS), ['', '', ''], 'a new recipe starts plain');
});

test('the wiring: the world\'s craft door hands the page\'s other asks to the book, and every craft station draws the box through its own craft door, in its dye and with its gems; Enhanced Plus gives its pickers and its press 40px', () => {
  const world = hostText('src/scenes/world.js');
  assert.match(world, /craft: async \(recipe, \{ clean, heartwood = false, dye = null, \.\.\.more \}\) => \{/);
  assert.match(world, /const r = await profBook\.craft\(recipe, \{ clean, heartwood, dye, fee: press\.home \? 0 : fee, name: [^\n]*, seat, \.\.\.more, pay: press\.pay, payAt \}, profMintCraft\);/);
  const pages = readFileSync(new URL('../../../src/ui/professions/profPages.js', import.meta.url), 'utf8');
  assert.match(pages, /drawMasterBox\(box, kit, r, \{\n\s*station: id, book, state, gems, free, rerender, name: p\.name,\n\s*go: async \(lines\) => p\.craft\?\.\(r\.id, \{ clean: false, dye, gems, master: lines \}\),/, 'one page for every craft station');
  assert.match(PROF_CSS, /\.prof-master-pick \{ min-height: 40px;/);
  assert.match(PROF_CSS, /\.prof-master-go \{ min-height: 40px;/);
});

test('the box lists its own goods: a Mahogany Staff at the workbench with the Heartwood option ticked lists the recipe\'s own three Planks and its gems; with two held it marks them short and holds its press, and a Mahogany Log the chain saws makes it', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const STAFF = recipeById('staff:mahogany');
  const stand = await standAt('building', 100, [['plank:mahogany', 2], [HEARTWOOD.key, 3], [PEARL.key, 3], [ARCANE_ESSENCE.key, MASTER_ESSENCE], ...oneOfEach(GEMS)]);
  setPref('gentleActs', true);
  try {
    const bench = stationAt('The Workbench');
    bench.press('.prof-family', 'Staves');
    bench.press('.prof-recipe', 'Staff');
    bench.press('.prof-family', 'Mahogany');
    GEMS.forEach((gem, place) => pickGem(bench, place, gem));
    const heartwood = bench.station().querySelector('.prof-craft').querySelector('input');
    heartwood.checked = true;
    heartwood.onchange();
    const planks = ([words]) => words.startsWith('plank:');
    assert.deepEqual(shortOnes(bench.box(), '.prof-master-good').filter(planks), [['plank:mahogany 2 / 3 (2 stored)', true]], 'the recipe\'s own goods, no Heartwood in a Plank\'s place');
    assert.deepEqual(masterGoods(STAFF, stand.book, GEMS).map(({ key, n }) => [key, n]), [...goodsOf(STAFF.id), ...oneOfEach(GEMS)]);
    ['damage', 'leech', 'stat:intelligence'].forEach((key, at) => bench.choose(at, key));
    assert.equal(bench.go().disabled, true, 'two Planks: the service would refuse');
    stand.service.give(stand.mac, 'log:mahogany', 'own', 1);
    assert.equal((await stand.book.refresh({ force: true })).ok, true);
    bench.draw();
    assert.equal(bench.go().disabled, false, 'the chain saws the third');
    await bench.go().onclick();
    assert.equal(stand.pack.length, 1, 'made');
    assert.deepEqual([stand.pack[0].rarity, stand.held('log:mahogany'), stand.held(HEARTWOOD.key)], ['rare', 0, 1], 'the log sawn, two Heartwood the catalysts');
  } finally {
    setPref('gentleActs', false);
    done();
  }
});

test('a catalyst and a gem of any origin count, in the box and at the service: loose Heartwood, Black Pearls bought with gold, a looted Perfect gem; one Pearl short holds both back', async (t) => {
  t.mock.method(Date, 'now', () => NOON * 1000);
  const RING = recipeById('ring:platinum:set');
  const lines = ['resist:fire', 'wellspring', 'stat:intelligence'];
  const boxOf = (book) => {
    resetMasterBoxes();
    masterPicks('jeweller', RING, GEMS).splice(0, 3, ...lines);
    return drawMasterBox(el('div'), kit, RING, { station: 'jeweller', book, state: {}, gems: GEMS, free: true, rerender: () => {}, name: (key) => key, go: async () => null });
  };
  try {
    const goods = [['metal:platinum', 1], [ARCANE_ESSENCE.key, MASTER_ESSENCE], [GEMS[0], 1, 'loose'], [GEMS[1], 1, 'gold'], [GEMS[2], 1]];
    const mixed = await standAt('jewelcrafting', 100, [...goods, [HEARTWOOD.key, 2, 'loose'], [PEARL.key, 1], [PEARL.key, 2, 'gold']]);
    const box = boxOf(mixed.book);
    assert.deepEqual([...shortOnes(box, '.prof-master-good'), ...shortOnes(box, '.prof-master-cat')].filter(([, isShort]) => isShort), [], 'none short');
    assert.equal(box.querySelector('.prof-master-go').disabled, false);
    const made = await mixed.askService({ recipe: RING.id, gems: GEMS, lines });
    assert.equal(made.body.ok, true, JSON.stringify(made.body));
    const short = await standAt('jewelcrafting', 100, [...goods, [HEARTWOOD.key, 2], [PEARL.key, 2]]);
    const held = boxOf(short.book);
    assert.deepEqual(shortOnes(held, '.prof-master-cat').filter(([, isShort]) => isShort).map(([words]) => words), ['gem:pearl 2 / 3 (nets hauled at sea)']);
    assert.equal(held.querySelector('.prof-master-go').disabled, true);
    assert.equal((await short.askService({ recipe: RING.id, gems: GEMS, lines })).body.error, 'stores-short', 'as the service decides');
  } finally {
    done();
  }
});
