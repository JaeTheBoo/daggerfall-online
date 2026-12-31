// A craft's own window (ui/professions/craftWindow.js): its stations as tabs, its way back a step at a time, the page it
// stands over, and the same window over the game (craftOverlay.js). Driven through the stand-in document, over the
// stand-in host of test/craftStation.mjs.
import { keydown, keyup } from '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { later, hostStations } from '../../craftStation.mjs';
import { element } from '../../../src/ui/domElement.js';
import { craftOverlay } from '../../../src/ui/professions/craftOverlay.js';
import { craftWindowOpen, openCraftWindow } from '../../../src/ui/professions/craftWindow.js';
import { openMadeBox } from '../../../src/ui/professions/madeBox.js';
import { profActUnderWay, setProfessionsPages } from '../../../src/ui/professions/profPages.js';
import { stationWindowOpen } from '../../../src/ui/professions/stationWindow.js';
import { recipeById } from '../../../src/net/recipeLaw.js';
import { createBindings, setBinding } from '../../../src/systems/inputActions.js';
import { bindings, setBindings } from '../../../src/ui/input.js';

const { body } = globalThis.document;
const HERE = Object.freeze({ kind: 'home', fee: 0 });
/** The goods of three Iron Daggers. */
const DAGGERS = Object.fromEntries(recipeById('dagger:iron').inputs.map(({ key, n }) => [key, n * 3]));

const windowsNow = () => body.children.filter((node) => node.className?.includes('craft-win'));
const tabsNow = () => [...windowsNow()[0].querySelectorAll('.craft-tab')];
const tab = (words) => tabsNow().find((node) => node.textContent === words);
const textNow = () => windowsNow()[0].textContent;
const button = (words) =>
  [...windowsNow()[0].querySelectorAll('button')].find((node) => node.textContent.startsWith(words));
/** Presses Escape and lets it go. */
function escape() {
  keydown('Escape');
  keyup('Escape');
}
const pressBeside = (from = windowsNow()[0]) => {
  const box = windowsNow()[0];
  box.dispatch('pointerdown', { target: from });
  box.dispatch('click', { target: box });
};

/** A smith at their own forge with the goods of a few daggers, and the window of a craft opened over a page. */
function stand(t, { craft = 'smithing', station = null, stations = { forge: HERE, loom: HERE }, over = {} } = {}) {
  hostStations({
    held: { ...DAGGERS },
    ranks: { smithing: 10, outfitting: 10 },
    stations,
    over: { heatBand: () => 1, ...over },
  });
  const page = element('div');
  const opener = element('button');
  page.append(opener);
  body.append(page);
  opener.focus();
  const told = [];
  const ways = {
    craft,
    station,
    under: page,
    go: (where) => told.push(['go', where]),
    door: () => told.push(['door']),
    onClosed: (isBack) => told.push(['closed', isBack]),
  };
  const view = openCraftWindow(ways);
  t.after(() => {
    view.close();
    page.remove();
    setProfessionsPages(null);
  });
  return { page, opener, told, view, ways };
}
/** Starts the heat for an Iron Dagger, the anvil's piece of work. */
function heatDagger() {
  tab('Anvil')?.onclick();
  button('Dagger').onclick();
  button('Heat the metal').onclick();
  assert.equal(profActUnderWay(), true, 'the metal is in the fire');
}

test("the window has the craft's rank, and a tab for each of its stations: it opens where the player stands, or at the station asked for, and a craft of one station has no tabs (mutants: the station unread; a tab of another craft)", (t) => {
  const { view, ways } = stand(t, { stations: { forge: HERE, loom: null } });
  assert.equal(windowsNow()[0].querySelector('.prof-track-top').textContent, 'SmithingNovice 10');
  assert.deepEqual(
    tabsNow().map((node) => [node.textContent, node.className]),
    [
      ['Forge', 'craft-tab'],
      ['Anvil', 'craft-tab on'],
    ],
  );
  assert.match(textNow(), /The Anvil/);
  tab('Forge').onclick();
  assert.deepEqual(
    tabsNow().map((node) => node.getAttribute('aria-selected')),
    ['true', 'false'],
  );
  assert.match(textNow(), /The Forge/);
  assert.doesNotMatch(textNow(), /The Anvil/);
  view.close();
  openCraftWindow({ ...ways, station: 'forge' });
  assert.equal(tab('Forge').className, 'craft-tab on');
  openCraftWindow({ ...ways, craft: 'outfitting' });
  assert.deepEqual([windowsNow().length, tabsNow().length], [1, 0], 'in place of the one that stood');
  assert.match(textNow(), /The Loom/);
});

test('a station the player is away from has its tab dimmed, and a temper no tab at all (mutant: the temper offered away)', (t) => {
  const temper = { temperable: () => [], temper: async () => ({ ok: true, text: '' }) };
  stand(t, { stations: { forge: null }, over: temper });
  assert.deepEqual(
    tabsNow().map((node) => [node.textContent, node.className]),
    [
      ['Forge', 'craft-tab away'],
      ['Anvil', 'craft-tab on away'],
    ],
  );
  hostStations({ stations: { forge: HERE }, over: temper });
  tab('Forge').onclick();
  assert.deepEqual(
    tabsNow().map((node) => node.textContent),
    ['Forge', 'Anvil', 'Temper'],
  );
});

test('Escape closes the window as it is let go: never by a key held from before, nor by its repeats (mutants: the release alone; the press at once)', (t) => {
  const { told } = stand(t);
  keyup('Escape');
  assert.equal(craftWindowOpen(), true, 'a release whose press was not heard');
  keydown('Escape', undefined, { repeat: true });
  keyup('Escape');
  assert.equal(craftWindowOpen(), true, 'a held key');
  keydown('Escape');
  assert.equal(craftWindowOpen(), true, 'the press arms');
  keyup('Escape');
  assert.deepEqual([craftWindowOpen(), told], [false, [['closed', true]]]);
});

test("Escape in a field leaves the field, and any other key there is the field's (mutant: the window closed from a field)", (t) => {
  stand(t);
  const field = element('input');
  assert.equal(keydown('w', field).stopped, false);
  assert.equal(keydown('Escape', field).stopped, true);
  keyup('Escape', field);
  assert.equal(craftWindowOpen(), true);
});

test('a piece of work under way is set down first, by Escape and by another tab; a press beside the window waits for it (mutants: the window closed on the work; the work kept under another tab)', (t) => {
  stand(t);
  heatDagger();
  pressBeside();
  assert.deepEqual([craftWindowOpen(), profActUnderWay()], [true, true]);
  escape();
  assert.deepEqual([craftWindowOpen(), profActUnderWay()], [true, false], 'the first step back');
  heatDagger();
  tab('Forge').onclick();
  assert.equal(profActUnderWay(), false);
  escape();
  assert.equal(craftWindowOpen(), false);
});

test("a press beside the window closes it, one that began inside it does not, and its button does (mutant: the press's own place unread)", (t) => {
  const { told, ways } = stand(t);
  pressBeside(tab('Anvil'));
  assert.equal(craftWindowOpen(), true);
  pressBeside();
  assert.equal(craftWindowOpen(), false);
  openCraftWindow(ways);
  windowsNow()[0].querySelector('.craft-close').onclick();
  assert.deepEqual(
    [craftWindowOpen(), told],
    [
      false,
      [
        ['closed', true],
        ['closed', true],
      ],
    ],
  );
});

test('the page under the window is held still, and the focus goes back to what opened it; a door closes the window and is no way back (mutants: the page left live; the focus lost; a door told as back)', (t) => {
  const { page, opener, told, ways } = stand(t);
  assert.equal(page.hasAttribute('inert'), true);
  assert.equal(windowsNow()[0].contains(globalThis.document.activeElement), true);
  escape();
  assert.deepEqual([page.hasAttribute('inert'), globalThis.document.activeElement === opener], [false, true]);
  opener.setAttribute('data-focus', 'profession-smithing');
  openCraftWindow(ways);
  const drawnAgain = element('button');
  page.querySelector = (selector) => (selector === '[data-focus="profession-smithing"]' ? drawnAgain : null);
  opener.remove();
  page.append(drawnAgain);
  escape();
  assert.equal(globalThis.document.activeElement === drawnAgain, true, 'the same tile, drawn again since');
  const again = stand(t);
  button('Your Stores').onclick();
  assert.deepEqual(
    [craftWindowOpen(), again.told, told],
    [
      false,
      [
        ['closed', false],
        ['go', 'stores'],
      ],
      [
        ['closed', true],
        ['closed', true],
      ],
    ],
  );
});

test("a window over the craft's has the keys: Escape closes that one alone (mutant: both closed by one key)", (t) => {
  let now = 1000;
  t.mock.method(globalThis.performance, 'now', () => now);
  stand(t);
  openMadeBox({ title: 'Your new piece', cards: [element('li')], notes: [], again: null, page: windowsNow()[0] });
  now += 10_000;
  keydown('Escape', undefined, {
    stopImmediatePropagation() {
      this.stopped = true;
    },
  });
  keyup('Escape');
  assert.deepEqual([stationWindowOpen(), craftWindowOpen()], [false, true]);
  escape();
  assert.equal(craftWindowOpen(), false);
});

test('of a craft with more than one bench, the window opens on the one the player stands at (mutant: the first bench whatever is near)', (t) => {
  stand(t, { craft: 'building', stations: { workbench: null, mason: HERE } });
  assert.deepEqual(
    tabsNow().map((node) => [node.textContent, node.className]),
    [
      ['Workbench', 'craft-tab away'],
      ["Mason's bench", 'craft-tab on'],
    ],
  );
});

test("a key that also means Escape steps back, and types in a field as any other key (mutant: the field's key taken)", (t) => {
  const worn = bindings();
  const store = createBindings();
  setBinding(store, 'KeyB', 'Escape', false);
  setBindings(store);
  t.after(() => setBindings(worn));
  stand(t);
  const field = element('input');
  assert.equal(keydown('KeyB', field).stopped, false);
  keyup('KeyB', field);
  assert.equal(craftWindowOpen(), true);
  keydown('KeyB');
  keyup('KeyB');
  assert.equal(craftWindowOpen(), false);
});

test('a window that closes sets its piece of work down with it (mutant: the metal left in the fire behind it)', (t) => {
  const { view } = stand(t);
  heatDagger();
  view.close();
  assert.equal(profActUnderWay(), false);
});

// ─── OVER THE GAME ───────────────────────────────────────────────────

/** A station pressed in the world: the overlay, what the scene and the pause door were told, and the window once it is loaded. */
async function pressStation(t, station = 'anvil', stations = { forge: HERE }) {
  hostStations({ held: { ...DAGGERS }, ranks: { smithing: 10 }, stations });
  const told = [];
  const overlay = craftOverlay((shown) => told.push(['shown', typeof shown.input]), station, {
    actWith: (close) => (action) => {
      told.push([action]);
      close();
    },
    openPage: (page) => told.push(['page', page]),
  });
  t.after(() => {
    overlay.dispose();
    setProfessionsPages(null);
  });
  for (let tries = 0; tries < 100 && !craftWindowOpen(); tries += 1) await later(5);
  return { overlay, told };
}

test("a station pressed in the world opens its craft over the game: Escape gives the game back, and a door hands over to the pause window's page (mutants: the slot kept; the game given back under a page)", async (t) => {
  const { overlay, told } = await pressStation(t);
  assert.equal(tab('Anvil').className, 'craft-tab on');
  escape();
  assert.deepEqual([overlay.done, craftWindowOpen(), told], [true, false, [['shown', 'function'], ['resume']]]);
  const again = await pressStation(t);
  button('Professions').onclick();
  assert.deepEqual(
    [again.overlay.done, craftWindowOpen(), again.told.slice(1)],
    [true, false, [['handoff'], ['page', 'professions']]],
  );
});

test('of a craft with more than one bench, the overlay opens on the one that was pressed (mutant: the station unsaid)', async (t) => {
  await pressStation(t, 'mason', { workbench: HERE, mason: HERE });
  assert.equal(tab("Mason's bench").className, 'craft-tab on');
});

test('an overlay that the scene lets go of takes its window with it, and opens none if it goes before the window has loaded (mutants: the window left standing; opened over nothing)', async (t) => {
  const { overlay } = await pressStation(t);
  overlay.dispose();
  assert.deepEqual([overlay.done, craftWindowOpen()], [true, false]);
  hostStations({ stations: { forge: HERE } });
  const early = craftOverlay(() => {}, 'anvil', { actWith: () => () => {}, openPage: () => {} });
  early.dispose();
  await later(50);
  assert.equal(craftWindowOpen(), false);
});
