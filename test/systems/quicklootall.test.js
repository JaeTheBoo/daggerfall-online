// @ts-check
// The plaque's Loot All row (quickLoot.js withLootAllRow): a list of two pieces or more leads with it, it is lit first,
// and a press on it takes everything the pack can carry. The wheel steps past it onto the pieces, and a press there
// takes the lit piece alone. Driven through the real fold, take and carry gate.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { hoverLines } from '../../src/systems/worldHover.js';
import {
  foldQuickLoot, quickLootRow, quickLootWheel, quickLootTake, quickLootStats, resetQuickLoot, withLootAllRow,
  LOOT_ALL_ROW_ID, LOOT_ALL_FROM, lootAllText,
} from '../../src/systems/quickLoot.js';
import { CANNOT_CARRY_TEXT } from '../../src/systems/item/itemTransfer.js';
import { PREF_DEFAULTS, setPref } from '../../src/systems/uiPrefs.js';

/** A weapon on a pile. @param {string} name */
const weapon = (name) => ({ name, group: 'Weapons', templateIndex: 121 });
/** A character whose strength sets its carry limit (75 kg at 50). */
const looter = (strength = 50) => ({ items: [], goldPieces: 0, stats: { strength } });
/** A frame as resolveHover mints one, led by the Loot All row where it earns one. @param {string} key @param {any[]} items */
const frameOf = (key, items, extra = {}) => {
  const { shown, rest, empty } = hoverLines(items, Infinity);
  return withLootAllRow({ key, kind: 'items', title: 'Loot Pile', subs: [], rows: shown, rest, empty, ...extra });
};
/** The container door a host hands the take. @param {any[]} items */
const doorOf = (items) => ({ items: () => items });

/** Runs `body` with quick loot switched as `on` and its state clean, restored after. @param {() => void} body */
function withQuickLoot(body, on = true) {
  setPref('quickLoot', on);
  resetQuickLoot();
  try {
    body();
  } finally {
    resetQuickLoot();
    setPref('quickLoot', PREF_DEFAULTS.quickLoot);
  }
}

test('LOOT-ALL: a list of two pieces or more leads with the row; one piece, a glance, a list of verbs and quick loot off keep their frame', () =>
  withQuickLoot(() => {
    const pile = [weapon('Ruby'), weapon('Longsword')];
    const led = frameOf('pile:1', pile);
    assert.equal(LOOT_ALL_FROM, 2);
    assert.deepEqual(led.rows.map((row) => row.name), [lootAllText(), 'Ruby', 'Longsword']);
    assert.equal(led.rows[0].id, LOOT_ALL_ROW_ID);
    assert.equal(led.rows[0].all, true);
    assert.equal(led.rows[0].item, null, 'it is no piece');
    const bare = { key: 'pile:1', kind: 'items', rows: hoverLines(pile, Infinity).shown };
    const before = bare.rows.slice();
    withLootAllRow(bare);
    assert.deepEqual(bare.rows, before, 'the frame it was handed is not changed');
    assert.equal(frameOf('pile:2', [weapon('Ruby')]).rows.length, 1, 'a single piece is its own row');
    const glance = { key: 'cupboard', kind: 'items', preview: true, rows: before };
    assert.equal(withLootAllRow(glance), glance, 'a glance takes nothing');
    const verbs = { key: 'npc:1', kind: 'actions', rows: [{ name: 'Talk', id: 'talk' }, { name: 'Trade', id: 'trade' }] };
    assert.equal(withLootAllRow(verbs), verbs);
    assert.equal(withLootAllRow(null), null);
  }));

test('LOOT-ALL: off, the plaque is a readout and earns no row', () =>
  withQuickLoot(() => {
    const frame = frameOf('pile:1', [weapon('Ruby'), weapon('Longsword')]);
    assert.deepEqual(frame.rows.map((row) => row.name), ['Ruby', 'Longsword']);
  }, false));

test('LOOT-ALL: the row is lit first, shows no stats, and a press on it takes the lot with no key armed', () =>
  withQuickLoot(() => {
    const character = looter();
    const pile = [weapon('Ruby'), weapon('Longsword'), weapon('Shield')];
    const frame = frameOf('pile:1', pile);
    foldQuickLoot(frame);
    assert.equal(quickLootRow(frame), 0);
    assert.deepEqual(quickLootStats(frame), [], 'the row is no piece');
    const said = [];
    assert.ok(quickLootTake('pile:1', doorOf(pile), character, (line) => said.push(line)));
    assert.deepEqual(pile, []);
    assert.deepEqual(character.items.map((piece) => piece.name), ['Ruby', 'Longsword', 'Shield']);
    assert.deepEqual(said, ['You take 3 items.']);
  }));

test('LOOT-ALL: a press on the row takes what the pack can carry and leaves the rest, saying why', () =>
  withQuickLoot(() => {
    const character = looter(2);
    const pile = [weapon('Katana'), weapon('Katana'), weapon('Katana')];
    foldQuickLoot(frameOf('pile:1', pile));
    const said = [];
    assert.ok(quickLootTake('pile:1', doorOf(pile), character, (line) => said.push(line)));
    assert.equal(character.items.length, 1);
    assert.equal(pile.length, 2, 'two stay on the pile');
    assert.deepEqual(said, [`You take 1 item. ${CANNOT_CARRY_TEXT}`]);
  }));

test('LOOT-ALL: the wheel steps onto the pieces, and a press takes the lit piece alone', () =>
  withQuickLoot(() => {
    const character = looter();
    const pile = [weapon('Ruby'), weapon('Longsword'), weapon('Shield')];
    foldQuickLoot(frameOf('pile:1', pile));
    assert.equal(quickLootWheel(120), true);
    assert.equal(quickLootWheel(120), true);
    const frame = frameOf('pile:1', pile);
    foldQuickLoot(frame);
    assert.equal(quickLootRow(frame), 2, 'the second piece, under the row');
    assert.equal(quickLootTake('pile:1', doorOf(pile), character)?.name, 'Longsword');
    assert.deepEqual(pile.map((piece) => piece.name), ['Ruby', 'Shield']);
    // the row stays lit when the list changes under it, and a list down to one piece loses it
    resetQuickLoot();
    const trio = [weapon('Dagger'), weapon('Mace'), weapon('Axe')];
    foldQuickLoot(frameOf('pile:2', trio));
    trio.pop();
    const shorter = frameOf('pile:2', trio);
    foldQuickLoot(shorter);
    assert.equal(quickLootRow(shorter), 0);
    quickLootWheel(120);
    foldQuickLoot(frameOf('pile:2', trio));
    assert.equal(quickLootTake('pile:2', doorOf(trio), character)?.name, 'Dagger');
    const single = frameOf('pile:2', trio);
    foldQuickLoot(single);
    assert.deepEqual(single.rows.map((row) => row.name), ['Mace']);
    assert.equal(quickLootTake('pile:2', doorOf(trio), character)?.name, 'Mace');
  }));
