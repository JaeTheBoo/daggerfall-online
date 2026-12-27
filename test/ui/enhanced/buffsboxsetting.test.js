// @ts-check
// The Buffs box switch (src/ui/enhanced/buffsBoxSetting.js): on until the player turns it off, kept over a visit, and its
// row beside the HUD's other settings.
import '../../modsOff.js';
import { Node_, byClass } from '../../chargenDom.mjs';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import {
  BUFFS_BOX_KEY,
  BUFFS_BOX_OPTION,
  _forgetBuffsBoxForTests,
  buffsBoxRow,
  isBuffsBoxOn,
  setBuffsBoxOn,
} from '../../../src/ui/enhanced/buffsBoxSetting.js';
import { itemChanged, portPool, restoreTabDefaults } from '../../../src/ui/enhanced/enhancedMenu.js';
import { CATEGORIES, whereIs } from '../../../src/ui/settings/settingsMap.js';

const ITEM = `port:${BUFFS_BOX_OPTION}`;
const page = /** @type {any} */ (globalThis);
const keptStorage = page.localStorage;

afterEach(() => {
  page.localStorage = keptStorage;
  _forgetBuffsBoxForTests();
  setBuffsBoxOn(true);
});

/** A store of its own for one test; `broken` throws at every touch, as a browser's does in some privacy modes. */
function useStorage({ broken = false } = {}) {
  /** @type {Map<string, string>} */
  const shelf = new Map();
  const touch = () => {
    if (broken) throw new Error('no storage');
  };
  page.localStorage = {
    getItem: (/** @type {string} */ key) => (touch(), shelf.get(key) ?? null),
    setItem: (/** @type {string} */ key, /** @type {string} */ value) => (touch(), void shelf.set(key, value)),
    removeItem: (/** @type {string} */ key) => (touch(), void shelf.delete(key)),
  };
  _forgetBuffsBoxForTests();
  return shelf;
}

test('the box is on until the player turns it off, and the choice is kept over a visit', () => {
  const shelf = useStorage();
  assert.equal(isBuffsBoxOn(), true);
  setBuffsBoxOn(false);
  assert.equal(isBuffsBoxOn(), false);
  _forgetBuffsBoxForTests();
  assert.equal(isBuffsBoxOn(), false, 'read again at the next visit');
  setBuffsBoxOn(true);
  assert.equal(shelf.has(BUFFS_BOX_KEY), false, 'On is how the game ships: nothing is kept');
  _forgetBuffsBoxForTests();
  assert.equal(isBuffsBoxOn(), true);
});

test('a store that cannot be read or written leaves a working switch', (context) => {
  const warn = context.mock.method(console, 'warn', () => {});
  useStorage({ broken: true });
  assert.equal(isBuffsBoxOn(), true);
  setBuffsBoxOn(false);
  assert.equal(isBuffsBoxOn(), false, 'for this visit');
  assert.equal(warn.mock.callCount(), 2);
});

test('the row stands with the HUD settings and says the choice; its name and its button flip it', () => {
  assert.deepEqual(whereIs(ITEM), whereIs('port:hudLock'));
  let repaints = 0;
  const row = () => /** @type {any} */ (buffsBoxRow(() => repaints++));
  const says = () => {
    const [button] = byClass(row(), 'act');
    return [button.textContent, button.attrs['aria-pressed']];
  };
  assert.equal(byClass(row(), 'row-name')[0].textContent, 'Buffs box');
  assert.deepEqual(says(), ['On', 'true']);
  byClass(row(), 'act')[0].click();
  assert.deepEqual([isBuffsBoxOn(), repaints, ...says()], [false, 1, 'Off', 'false']);
  byClass(row(), 'row-main')[0].click();
  assert.deepEqual([isBuffsBoxOn(), repaints], [true, 2]);
});

test("the settings screen: the row is on the enhanced skin's map, Off reads as changed, and the tab's restore turns it on", () => {
  assert.ok(portPool().get(BUFFS_BOX_OPTION) instanceof Node_);
  assert.equal(itemChanged(ITEM, portPool()), false);
  setBuffsBoxOn(false);
  assert.equal(itemChanged(ITEM, portPool()), true);
  assert.equal(itemChanged(ITEM, new Map()), false, 'the classic skin has no such row to count');
  restoreTabDefaults(/** @type {any} */ (CATEGORIES.find((tab) => tab.id === 'interface')));
  assert.equal(isBuffsBoxOn(), true);
});
