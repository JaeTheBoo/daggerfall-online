// The status widget's two lists (ui/hud/statusLists.js): the buffs in one box but for those about to end, the debuffs
// in a list of their own, and where the open box lists what it holds.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { splitStatus, fitLists, panelPlace, ENDING_SOON_SECONDS, PANEL_FRAME } from '../../../src/ui/hud/statusLists.js';
import {
  chipSecondsLeft, statusTiles, statOverflow, statPlace, STAT_METRICS, STAT_NAME_GAP, STAT_NAME_MAX, STAT_WIDE_COLUMNS,
} from '../../../src/ui/hud/hudStatus.js';

const names = (tiles) => tiles.map((tile) => tile.name);
const spell = (name, left, buff = true) => ({ name, self: buff, left, icon: 1, rounds: 1, bundleId: 1, endable: buff });
const power = (name, text, set = 'ruhn') => ({ key: name, name, set, text, state: 'active' });
/** Tiles that only need counting and telling apart. */
const tilesOf = (kind, count) => Array.from({ length: count }, (_, i) => ({ key: `${kind}${i}`, kind, name: `${kind} ${i}`, left: null }));

test('chipSecondsLeft reads a countdown and nothing else', () => {
  assert.deepEqual(['45s', '0s', '1:05', '12:00'].map(chipSecondsLeft), [45, 0, 65, 720]);
  assert.deepEqual(['MOUSE3', '3', '5 of 5', '45', '1:5', '45s left', '', null, undefined].map(chipSecondsLeft), Array(9).fill(null));
});

test('every buff goes in the box; only those with a minute or less stand beside it too, the soonest first', () => {
  assert.equal(ENDING_SOON_SECONDS, 60);
  const tiles = statusTiles({
    spells: [spell('Shield', 61), spell('Levitate', 60), spell('Light', 5), spell('Ring of Night', null)],
    powers: [power('Wrath', '45s'), power('Ward', '1:01'), power('Charge', '3')],
    rested: { minutes: 1 },
  });
  const { buffs, beside, harms } = splitStatus(tiles);
  assert.deepEqual(names(buffs), ['Shield', 'Levitate', 'Light', 'Ring of Night', 'Wrath', 'Ward', 'Charge', 'Next night']);
  assert.deepEqual(names(beside), ['Light', 'Wrath', 'Levitate', 'Next night'], 'magic with no end, and a chip with no countdown, never stand beside it');
  assert.deepEqual(harms, []);
});

test('the debuffs, the poisons and the needs are the second list, in the order they were in, however long they last', () => {
  const tiles = statusTiles({
    spells: [spell('Shield', 600), spell('Paralysis', 5, false), spell('Silence', 6000, false), { ...spell('Heal', 600, false), ally: true }],
    afflictions: [{ key: 'poison', name: 'Poisoned', glyph: 'poison' }],
    needs: [{ key: 'food', level: 'warn', text: 'Hungry' }, { key: 'water', level: 'danger', text: 'Parched' }, { key: 'fed', level: 'boon', text: 'Well fed' }],
  });
  const { buffs, beside, harms } = splitStatus(tiles);
  assert.deepEqual(names(harms), ['Paralysis', 'Silence', 'Poisoned', 'Hungry', 'Parched']);
  assert.deepEqual([names(buffs), beside], [['Shield', 'Heal', 'Well fed'], []], 'a party mate\'s gift is a buff, and so is a boon');
});

test('the weapon technique and the mentor are always shown, first beside the box, and are never counted in it', () => {
  const technique = power('Leap Strike', 'MOUSE3', 'technique'), wrath = power('Wrath', '45s');
  const split = splitStatus([...statusTiles({ powers: [wrath, technique] }), { key: 'mentor', kind: 'buff', name: 'Mentor', left: null }]);
  assert.deepEqual([names(split.buffs), names(split.beside)], [['Wrath'], ['Leap Strike', 'Mentor', 'Wrath']]);
});

test('without the box every tile is in one list, in the order it came, and fits as one list does', () => {
  const tiles = statusTiles({
    spells: [spell('Shield', 600), spell('Paralysis', 5, false), spell('Light', 5)],
    powers: [power('Wrath', '45s')],
    needs: [{ key: 'food', level: 'warn', text: 'Hungry' }],
  });
  const lists = splitStatus(tiles, { isBoxed: false });
  assert.deepEqual(lists, { buffs: [], beside: tiles, harms: [] });
  assert.notEqual(lists.beside, tiles, 'a list of its own');
  for (const band of [{ rows: 3, columns: 2 }, { rows: 2, columns: 2 }, { rows: 1, columns: 1 }]) {
    const fitted = fitLists({ hasBox: false, ...lists }, band);
    assert.deepEqual([fitted.beside, fitted.harms], [statOverflow(tiles, band), []], JSON.stringify(band));
  }
});

test('sorting the tiles leaves the list it was handed as it was', () => {
  const tiles = statusTiles({ spells: [spell('Shield', 50), spell('Light', 5)] });
  splitStatus(tiles);
  assert.deepEqual(names(tiles), ['Shield', 'Light']);
});

test('what does not fit: a buff stays in the box, a debuff is counted, and the debuffs have the columns first', () => {
  const beside = tilesOf('buff', 5), harms = tilesOf('debuff', 5);
  const fit = (band, lists = { hasBox: true, beside, harms }) => {
    const fitted = fitLists(lists, band);
    return [names(fitted.beside), names(fitted.harms)];
  };
  assert.deepEqual(fit({ rows: 6, columns: 2 }), [names(beside), names(harms)], 'a column each, the box in the first');
  assert.deepEqual(fit({ rows: 3, columns: 4 }), [names(beside), names(harms)], 'two columns each');
  assert.deepEqual(fit({ rows: 3, columns: 3 }), [['buff 0', 'buff 1'], names(harms)], 'one column left for the buffs: the box and two');
  assert.deepEqual(fit({ rows: 3, columns: 2 }), [['buff 0', 'buff 1'], ['debuff 0', 'debuff 1', '3 more']]);
  assert.deepEqual(fit({ rows: 1, columns: 2 }), [[], ['5 more']], 'one row: the box alone, and the count');
  assert.deepEqual(fit({ rows: 3, columns: 2 }, { hasBox: false, beside: [], harms }), [[], names(harms)], 'no buffs: every column is the debuffs\'');
  assert.deepEqual(fit({ rows: 3, columns: 2 }, { hasBox: true, beside, harms: [] }), [names(beside), []], 'no debuffs: the buffs have two');
});

test('statPlace counts a column for each list, and the wider space between them', () => {
  const m = STAT_METRICS.full;
  const place = (counts, aboveWidth = Infinity) => statPlace({ room: 10 * (m.tile + m.gap), counts, aboveWidth });
  assert.equal(place([3, 3]).columns, 2, 'six tiles in ten rows, but two lists');
  assert.equal(place([3, 0]).columns, 1, 'an empty list takes none');
  assert.equal(place([0, 0]).columns, 1);
  assert.equal(place([11, 3]).tight, true, 'three columns are past the most that have names');
  const named = STAT_WIDE_COLUMNS * (m.tile + STAT_NAME_GAP + STAT_NAME_MAX) + m.listGap;
  assert.deepEqual([place([3, 3], named).tight, place([3, 3], named - 1).tight], [false, true], 'the names stand where both columns and the space between fit');
  const bare = 2 * m.tile + m.listGap;
  assert.deepEqual([place([3, 3], bare).columns, place([3, 3], bare - 1).columns], [2, 1]);
});

const m = STAT_METRICS.full, row = m.tile + m.gap;
const EVERYWHERE = { width: Infinity, height: Infinity };
/** The open box's place for ten buffs, in twelve rows of a wide screen but for what `band` says. */
const open = (band) => panelPlace({ count: 10, rows: 12, side: false, reach: EVERYWHERE, metrics: m, ...band });
/** The height of a list of `rows`, in its frame. */
const tall = (rows) => rows * row - m.gap + PANEL_FRAME;

test('the open box lists over the box, or to its right where the rows are few or it stands beside the diamond', () => {
  assert.deepEqual(open({}), { aside: false, columns: 1, height: tall(10) }, 'one column holds all ten');
  assert.deepEqual([open({ rows: 3 }).aside, open({ rows: 2 }).aside, open({ side: true }).aside], [false, true, true]);
});

test('the open box wraps into a next column before it leaves the widget\'s rows', () => {
  assert.deepEqual([open({ rows: 11 }).columns, open({ rows: 7 }).columns], [2, 2], 'the box itself takes a row, and the frame the most of one');
  assert.equal(open({ rows: 7 }).height, tall(5), 'and is as tall as its rows');
  assert.equal(open({ rows: 7, side: true }).columns, 2);
  assert.equal(open({ rows: 11, side: true }).columns, 1, 'to the right of the box every row is the list\'s');
});

test('the open box keeps to the screen: the columns its width holds, then rows to its edge, then a scroll', () => {
  const named = m.tile + STAT_NAME_GAP + STAT_NAME_MAX;
  const width = 2 * named + m.colGap + PANEL_FRAME;
  const columns = (reachWidth, more = {}) => open({ count: 40, rows: 5, reach: { width: reachWidth, height: Infinity }, ...more }).columns;
  assert.deepEqual([columns(width), columns(width - 1), columns(0)], [2, 1, 1]);
  assert.deepEqual([columns(width + row, { side: true }), columns(width + row - 1, { side: true })], [2, 1], 'to the right of the box: less the box');
  const shown = (height) => open({ rows: 1, reach: { width, height } }).height;
  assert.equal(shown(Infinity), tall(10), 'one column, one row of the widget\'s: the list grows past it');
  assert.deepEqual([shown(tall(4)), shown(tall(4) - 1), shown(0)], [tall(4), tall(3), tall(1)], 'as far as the screen\'s edge, and scrolls there');
});
