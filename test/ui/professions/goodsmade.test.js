// From a good that a craft takes to the page that makes it, and back (ui/professions/goodsMade.js, profPages.js showGood,
// craftWindow.js). Driven through the stand-in document, over the stand-in host of test/craftStation.mjs.
import { keydown, keyup } from '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostStations } from '../../craftStation.mjs';
import { craftWindowOpen, openCraftWindow } from '../../../src/ui/professions/craftWindow.js';
import { makersOf } from '../../../src/ui/professions/goodsMade.js';
import { profActUnderWay, setProfessionsPages } from '../../../src/ui/professions/profPages.js';
import { COMBINE_RECIPES, TRANSMUTER, WORK_RECIPES } from '../../../src/net/professionLaw.js';

const { body } = globalThis.document;
const HERE = Object.freeze({ kind: 'home', fee: 0 });
const SHOP = Object.freeze({ kind: 'shop', fee: 50 });
/** Every station that refines goods, in the player's own home. */
const ALL_STATIONS = Object.freeze({ forge: HERE, workbench: HERE, loom: HERE, mason: HERE, jeweller: HERE, alchemy: HERE });
const RANKS = Object.freeze({ smithing: 60, outfitting: 60, building: 100, jewelcrafting: 60, alchemy: 100 });

const windowNow = () => body.children.filter((node) => node.className?.includes('craft-win'))[0];
/** The window's nodes of a class, or those inside each of `outer`. */
const all = (selector, outer = null) =>
  (outer ? all(outer) : [windowNow()]).flatMap((node) => [...node.querySelectorAll(selector)]);
const button = (words) => all('button').find((node) => node.textContent.startsWith(words));
const textNow = () => windowNow().textContent;
const chip = (key) => all('.prof-input', '.prof-goods').find((node) => node.textContent.startsWith(key));
const makeButton = (key) => chip(key).querySelectorAll('button').find((node) => node.textContent === 'Make') ?? null;
const headNow = () => windowNow().querySelector('.prof-craft')?.querySelector('b').textContent;
const countNow = () => String(windowNow().querySelector('.prof-acts').querySelector('input').value);
/** The list shown at a bench that has more than one. */
const listNow = () => all('.prof-family', '.prof-families').find((node) => node.className.includes(' on')).textContent;
const tabNow = () => all('.craft-tab').find((node) => node.className.includes(' on'))?.textContent ?? null;

let clock = 0;
/** One click on a good's chip, `later` ms after the last; `detail` is the browser's own count of clicks. */
const click = (key, detail, later = 120) => {
  clock += later;
  chip(key).onclick?.({ detail, timeStamp: clock });
};
const doubleClick = (key) => {
  click(key, 1, 2_000);
  click(key, 2);
};
const escape = () => {
  keydown('Escape');
  keyup('Escape');
};

/** A craft's window at a station, with a pattern of it picked. */
function stand(t, { craft = 'smithing', station = 'anvil', pattern = 'Longsword', source = 'Steel', ...setup } = {}) {
  const host = hostStations({ stations: ALL_STATIONS, ranks: RANKS, ...setup, over: { heatBand: () => 1, chainArmourOpen: () => true, mix: async () => ({}), ...setup.over } });
  const view = openCraftWindow({ craft, station, go: () => {}, door: () => {} });
  t.after(() => {
    view.close();
    setProfessionsPages(null);
  });
  if (pattern) button(pattern).onclick();
  if (source) all('.prof-family', '.prof-made').find((node) => node.textContent.startsWith(source)).onclick();
  return { ...host, view };
}

test('a double click on a good opens the page that makes it, the good picked and its count set to what is short, and the way back leads to the craft, a page at a time (mutants: the count left at one; the count the goods allow in place of the one wanted; the craft forgotten; the page under it lost)', (t) => {
  stand(t, { held: { 'metal:iron': 40, 'wood:charcoal': 20, 'ingot:steel': 1, 'metal:copper': 5, 'leather:cured': 5 } });
  assert.equal(headNow(), 'Steel Longsword - rank 10');
  assert.equal(button('Back to'), undefined, 'nothing to go back to');
  doubleClick('ingot:steel');
  assert.deepEqual([tabNow(), headNow()], ['Forge', 'ingot:steel']);
  assert.equal(makeButton('ingot:iron') !== null, true, 'the Iron Ingot it takes is made here too');
  doubleClick('ingot:iron');
  assert.deepEqual([tabNow(), headNow(), countNow()], ['Forge', 'ingot:iron', '2'], 'an Iron Ingot for each of the two Steel still wanted');
  button('Back to ingot:steel').onclick();
  assert.deepEqual([tabNow(), headNow()], ['Forge', 'ingot:steel']);
  button('Back to Steel Longsword').onclick();
  assert.deepEqual([tabNow(), headNow()], ['Anvil', 'Steel Longsword - rank 10']);
  assert.equal(button('Back to'), undefined);
});

test('the count opens at what the craft is short of, in works of the crafter\'s own yield (mutants: what is held unread; the yield unread)', (t) => {
  const held = { 'ingot:iron': 40, 'wood:charcoal': 20, 'ingot:steel': 1 };
  stand(t, { held });
  doubleClick('ingot:steel');
  assert.equal(countNow(), '2', 'three wanted, one held');
  stand(t, { held, specs: { smithing: { 50: null, 100: 'quartermaster' } } });
  doubleClick('ingot:steel');
  assert.equal(countNow(), '1', 'a Quartermaster makes two a work');
});

test('a good made at another craft turns the window to that craft, its name and its rank with it (mutants: the track left; the name left)', (t) => {
  stand(t);
  doubleClick('leather:cured');
  assert.equal(windowNow().getAttribute('aria-label'), 'Outfitting');
  assert.match(windowNow().querySelector('.prof-track-top').textContent, /^Outfitting/);
  assert.match(textNow(), /The Loom/);
  assert.equal(headNow(), 'leather:cured');
  button('Back to Steel Longsword').onclick();
  assert.equal(windowNow().getAttribute('aria-label'), 'Smithing');
  assert.equal(headNow(), 'Steel Longsword - rank 10');
});

test('one click opens nothing, nor do two slow ones, nor two on two goods; a good no station makes has no page (mutants: a click is enough; the key unread)', (t) => {
  stand(t);
  click('ingot:steel', 1, 2_000);
  click('ingot:steel', 1, 900);
  click('ingot:steel', 1, 2_000);
  click('leather:cured', 2);
  assert.equal(tabNow(), 'Anvil');
  assert.equal(chip('metal:copper').onclick ?? null, null);
  assert.equal(makeButton('metal:copper'), null);
  assert.doesNotMatch(chip('metal:copper').className, /makes/);
  assert.match(chip('ingot:steel').className, /makes/);
  assert.equal(chip('ingot:steel').title, 'Double-click to open the page that makes ingot:steel.');
});

test('a good the craft is short of has a Make button, for a key and a finger; one that is held has none (mutant: the button on every good)', (t) => {
  stand(t, { held: { 'leather:cured': 5 } });
  assert.equal(makeButton('leather:cured'), null);
  const make = makeButton('ingot:steel');
  assert.equal(make.getAttribute('aria-label'), 'Make ingot:steel');
  let isKept = false;
  make.onclick({ stopPropagation: () => (isKept = true) });
  assert.deepEqual([tabNow(), headNow(), isKept], ['Forge', 'ingot:steel', true]);
});

test('Escape goes back to the craft before it closes the window, and the cross closes it at once; a tab chosen by hand leaves the way back (mutants: closed on the first press; the trail kept past a tab)', (t) => {
  const { view } = stand(t);
  doubleClick('ingot:steel');
  escape();
  assert.deepEqual([craftWindowOpen(), tabNow()], [true, 'Anvil']);
  escape();
  assert.equal(craftWindowOpen(), false);
  view.close();
  stand(t);
  doubleClick('ingot:steel');
  all('.craft-tab').find((node) => node.textContent === 'Anvil').onclick();
  assert.equal(button('Back to'), undefined);
  doubleClick('ingot:steel');
  button('×').onclick();
  assert.equal(craftWindowOpen(), false);
});

test('no page is turned while a piece of work is under way (mutant: the heat dropped by a double click)', (t) => {
  stand(t, { held: { 'ingot:steel': 3, 'metal:copper': 1, 'leather:cured': 1 } });
  button('Heat the metal').onclick();
  assert.equal(profActUnderWay(), true);
  assert.equal(chip('ingot:steel').onclick ?? null, null);
  assert.doesNotMatch(chip('ingot:steel').className, /makes/);
});

test('a craft and the refining of one bench share its page: the way back shows the piece again (mutants: the list left on Refining; the bench\'s picks lost)', (t) => {
  stand(t, { craft: 'building', station: 'workbench', pattern: null, source: null });
  button('Staves').onclick();
  button('Staff').onclick();
  const piece = headNow();
  const plank = all('.prof-input', '.prof-goods').map((node) => node.textContent.split(' ')[0]).find((key) => key.startsWith('plank:'));
  doubleClick(plank);
  assert.equal(headNow(), plank);
  assert.equal(listNow(), 'Refining');
  button('Back to').onclick();
  assert.equal(headNow(), piece);
  assert.equal(listNow(), 'Staves');
});

test('a good that takes another of the same list leads back to itself (mutant: the list\'s picks lost)', (t) => {
  stand(t, { craft: 'outfitting', station: 'loom', pattern: null, source: null });
  button('Refining').onclick();
  button('leather:reinforced').onclick();
  doubleClick('leather:hardened');
  assert.equal(headNow(), 'leather:hardened');
  button('Back to leather:reinforced').onclick();
  assert.deepEqual([listNow(), headNow()], ['Refining', 'leather:reinforced']);
});

test('away from the station that makes it, its page says where one stands', (t) => {
  stand(t, { stations: { ...ALL_STATIONS, loom: null }, source: 'Steel' });
  doubleClick('leather:cured');
  assert.match(textNow(), /Outfitting, and the tanning of hides, is done at a loom/);
  assert.ok(button('Back to Steel Longsword'));
});

test('every good that a station makes opens a page that shows it, each from a craft that takes it or on its own (mutant: a station, or a source, the page has not)', async () => {
  const { showGood, drawStation, resetProfPages } = await import('../../../src/ui/professions/profPages.js');
  const { element } = await import('../../../src/ui/domElement.js');
  const transmuter = { alchemy: { 50: null, 100: TRANSMUTER.id } };
  hostStations({ stations: ALL_STATIONS, ranks: RANKS, specs: transmuter, over: { chainArmourOpen: () => true, mix: async () => ({}) } });
  const kit = { el: element, divider: () => element('div'), meter: () => element('div'), openGood: () => {} };
  try {
    for (const out of new Set(WORK_RECIPES.map((work) => work.out))) {
      const shown = showGood(out, 4);
      assert.ok(shown, out);
      const page = element('div');
      drawStation(shown.station, page, () => {}, kit);
      const isCombined = COMBINE_RECIPES.some((work) => work.out === out);
      const box = page.querySelector(isCombined ? '.gem-trade' : '.prof-craft');
      assert.ok(box?.textContent.includes(out), `${out} at the ${shown.station}`);
      shown.putBack();
    }
  } finally {
    resetProfPages();
    setProfessionsPages(null);
  }
});

test('what the player cannot make has no page: a transmuted metal without the choice, a gem while gems are shut, a mail\'s leather while mail is, a station the host has not (mutants: each unread)', async () => {
  const { showGood } = await import('../../../src/ui/professions/profPages.js');
  const gem = COMBINE_RECIPES[0].out;
  const track = (specs) => () => ({ specs });
  assert.equal(makersOf('metal:platinum', track({ 100: null })), null);
  assert.equal(makersOf('metal:platinum', track({ 100: TRANSMUTER.id }))?.station, 'alchemy');
  assert.equal(makersOf('metal:iron', track({})), null, 'an ore is only mined');
  const shut = { stations: { forge: HERE, loom: HERE, jeweller: HERE }, gemsOpen: false, over: { chainArmourOpen: () => false } };
  try {
    hostStations(shut);
    assert.deepEqual([gem, 'leather:reinforced', 'plank:oak'].map((key) => showGood(key, 1)), [null, null, null]);
    hostStations({ ...shut, gemsOpen: true, over: { chainArmourOpen: () => true } });
    assert.deepEqual([gem, 'leather:reinforced', 'plank:oak'].map((key) => showGood(key, 1)?.station ?? null), ['jeweller', 'loom', null]);
  } finally {
    setProfessionsPages(null);
  }
});

test('a shop\'s page offers both: the counter\'s stock and the page that makes it', (t) => {
  stand(t, { stations: { ...ALL_STATIONS, forge: SHOP }, over: { stock: async () => ({ ok: true, text: '' }) } });
  const words = chip('ingot:steel').querySelectorAll('button').map((node) => node.textContent);
  assert.equal(words[0], 'Make');
});
