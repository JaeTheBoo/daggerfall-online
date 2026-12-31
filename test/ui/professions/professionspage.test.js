// The Professions page (ui/professions/professionsPage.js): its tiles, the page one click shows under them, and
// the second click that opens a craft. Driven through the stand-in document, over the stand-in host of
// test/craftStation.mjs.
import { hostStations, later } from '../../craftStation.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { CRAFTS_ABOVE_JOURNEYMAN, PROFESSIONS, professionName } from '../../../src/net/professionLaw.js';
import { DOUBLE_CLICK_MS } from '../../../src/ui/clickPairs.js';
import { element } from '../../../src/ui/domElement.js';
import { CRAFT_WINDOW_CSS } from '../../../src/ui/professions/craftWindowStyle.js';
import { professionIcon, setProfessionsPages } from '../../../src/ui/professions/profPages.js';
import {
  drawProfessionsPage,
  resetProfessionsPage,
  selectProfession,
} from '../../../src/ui/professions/professionsPage.js';

/** A click of the pointer. @param {number} timeStamp @param {number} [detail] the click's count, as the browser gives it */
const click = (timeStamp, detail = 1) => ({ timeStamp, detail });

/** The page in a box. `shown` keeps each time the chosen profession's page was brought into view. */
function stand(t, { ranks = {}, isMenuWithCrafts = true } = {}) {
  hostStations({ ranks });
  resetProfessionsPage();
  selectProfession('herbalism');
  const box = element('div');
  document.body.append(box);
  const opened = [];
  const kit = {
    el: element,
    divider: (words) => element('h3', null, words),
    meter: () => element('div', 'px-meter'),
    ...(isMenuWithCrafts ? { openCraft: (craft) => opened.push(craft) } : {}),
  };
  const shown = [];
  const pane = () => box.querySelector('.prof-pane');
  const title = () => box.querySelector('.prof-track-top').querySelector('b').textContent;
  const draw = () => {
    box.replaceChildren();
    drawProfessionsPage(box, draw, kit);
    pane().scrollIntoView = (how) => shown.push([title(), how.block]);
  };
  draw();
  t.after(() => {
    resetProfessionsPage();
    box.remove();
    setProfessionsPages(null);
  });
  const tiles = () => [...box.querySelectorAll('.prof-tile')];
  return {
    box,
    opened,
    shown,
    pane,
    tiles,
    tile: (profession) => tiles().find((tile) => tile.getAttribute('data-focus') === `profession-${profession}`),
    title,
    headings: () => [...pane().querySelectorAll('h3')].map((node) => node.textContent),
  };
}

test('every profession has a tile with its picture, its name and its rank of 100, the gathering ones apart from the crafts (mutants: the groups run together; a rank read off another)', (t) => {
  const { box, tiles, tile } = stand(t, { ranks: { mining: 37, smithing: 100 } });
  const groups = [...box.querySelectorAll('.prof-tiles')].map((group) =>
    group.children.map((one) => one.getAttribute('data-focus').slice(11)),
  );
  const named = (kind) => PROFESSIONS.filter((one) => one.kind === kind).map((one) => one.id);
  assert.deepEqual(groups, [named('gathering'), named('crafting')]);
  assert.deepEqual(
    [...box.querySelector('.prof-list').querySelectorAll('h3')].map((node) => node.textContent),
    ['Gathering', 'Crafting'],
  );
  const words = (id) =>
    ['prof-tile-name', 'prof-tile-rank'].map((name) => tile(id).querySelector(`.${name}`).textContent);
  assert.deepEqual(
    [words('mining'), words('smithing'), words('fishing')],
    [
      ['Mining', '37 / 100'],
      ['Smithing', '100 / 100'],
      ['Fishing', '0 / 100'],
    ],
  );
  for (const { id } of PROFESSIONS) assert.equal(tile(id).getAttribute('data-dficon'), professionIcon(id), id);
  assert.equal(
    new Set(tiles().map((one) => one.getAttribute('data-dficon'))).size,
    PROFESSIONS.length,
    'a picture each',
  );
});

test("one click shows a profession: its rank and bar, how it works, what raises it, its unlocks and its perks, and a craft's place among those specialized in; no first-time bonuses (mutants: a section gone; the old one back)", (t) => {
  const { box, tile, title, headings, opened } = stand(t, { ranks: { mining: 12, smithing: 60 } });
  tile('mining').onclick(click(100));
  assert.deepEqual(
    [title(), tile('mining').getAttribute('aria-pressed'), tile('herbalism').getAttribute('aria-pressed')],
    ['Mining', 'true', 'false'],
  );
  assert.deepEqual(headings(), [
    'How it works',
    'What raises Mining',
    'Unlocks',
    'Perks at rank 50',
    'Perks at rank 100',
  ]);
  assert.ok(box.querySelector('.px-meter'));
  tile('smithing').onclick(click(5000));
  assert.deepEqual(headings(), [
    'Specialization',
    'How it works',
    'What raises Smithing',
    'Unlocks',
    'Perks at rank 50',
    'Perks at rank 100',
  ]);
  assert.match(box.querySelector('.prof-limit').textContent, new RegExp(`of ${CRAFTS_ABOVE_JOURNEYMAN}$`));
  for (const { id } of PROFESSIONS) {
    tile(id).onclick(click(10_000));
    assert.equal(title(), professionName(id));
    assert.ok(!headings().includes('First-time bonuses'), id);
    for (const perks of box.querySelectorAll('.prof-specs'))
      assert.ok(
        perks.children.every((card) => card.classList.contains('prof-spec')),
        `${id}: the heading says the rank, the cards alone stand under it`,
      );
  }
  assert.deepEqual(opened, []);
});

test('a second click on a craft opens it; a slow one, one on another tile, one on a gathering profession and a key held on a tile do not (mutants: the time unread; the kind unread; a key paired)', (t) => {
  const { tile, title, opened } = stand(t);
  tile('smithing').onclick(click(1000));
  tile('smithing').onclick(click(1200, 2));
  assert.deepEqual(opened, ['smithing']);
  tile('smithing').onclick(click(3000));
  tile('smithing').onclick(click(3000 + DOUBLE_CLICK_MS + 1));
  tile('outfitting').onclick(click(3000 + DOUBLE_CLICK_MS + 50, 2));
  tile('mining').onclick(click(6000));
  tile('mining').onclick(click(6100, 2));
  tile('smithing').onclick(click(9000, 0));
  tile('smithing').onclick(click(9030, 0));
  assert.deepEqual([opened, title()], [['smithing'], 'Smithing']);
});

test("a craft's page has a button that opens it, for a finger, a key and a pad; a gathering profession's has none, nor a menu that opens no crafts (mutants: the button on every page; the door dead)", (t) => {
  const { box, tile, opened } = stand(t);
  assert.equal(box.querySelector('.prof-open'), null);
  tile('alchemy').onclick(click(100));
  box.querySelector('.prof-open').onclick();
  assert.deepEqual(opened, ['alchemy']);
  const bare = stand(t, { isMenuWithCrafts: false });
  bare.tile('alchemy').onclick(click(100));
  bare.tile('alchemy').onclick(click(200, 2));
  assert.deepEqual([bare.box.querySelector('.prof-open'), bare.title()], [null, 'Alchemy']);
});

test('the page of the tile just chosen is brought into view once a second click can no longer come, and not at all if one opened the craft (mutants: the tile moved from under the finger; the page left below)', async (t) => {
  const { tile, opened, shown } = stand(t);
  tile('mining').onclick(click(1000));
  await later(DOUBLE_CLICK_MS / 5);
  assert.deepEqual(shown, [], 'the tile stays under the finger');
  await later(DOUBLE_CLICK_MS + 60);
  assert.deepEqual(shown, [['Mining', 'nearest']]);
  tile('smithing').onclick(click(9000));
  tile('smithing').onclick(click(9200, 2));
  await later(DOUBLE_CLICK_MS + 60);
  assert.deepEqual([opened, shown.length], [['smithing'], 1]);
});

test("the page scrolls by itself under the tiles: a redraw keeps its place, and another profession's page starts at its top (mutants: the page scrolled with the tiles; every page at the last one's place)", (t) => {
  const { box, pane, tile } = stand(t);
  const [list, page] = box.querySelector('.prof-page').children;
  assert.deepEqual([list.className, page], ['prof-list', pane()], 'the page stands under the tiles');
  assert.match(CRAFT_WINDOW_CSS, /\.prof-page > \.prof-pane \{ contain: size; overflow-y: auto;/);
  const key = () => pane().getAttribute('data-scroll-key');
  assert.equal(key(), 'herbalism');
  tile('mining').onclick(click(1000));
  assert.equal(key(), 'mining');
});
