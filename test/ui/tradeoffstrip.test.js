// @ts-check
// The trade-offs' lines on the pack window's figure (src/ui/tradeoffStrip.js): shown when a character wears more than may
// work at once, and a press on a sleeping one wakes it in place of the one picked longest ago.
import { byClass } from '../chargenDom.mjs';
import { beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync } from 'node:fs';
import { parseStringTableCsv } from '../../src/systems/textManager.js';
import { TRADEOFF_IDS } from '../../src/systems/loot/tradeoffPicks.js';
import { activeTradeoffs } from '../../src/systems/loot/tradeoffs.js';
import { tradeoffName, tradeoffWords } from '../../src/systems/loot/tradeoffWords.js';
import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';
import { withTradeoffLines } from '../../src/ui/tradeoffStrip.js';
import { plainPlayer, wearTradeoffs } from '../tradeoffPieces.mjs';

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});

const linesOf = (/** @type {any} */ strip) =>
  byClass(strip, 'tradeoffline').map((/** @type {any} */ line) => [line.children[0].textContent, line.disabled]);

test('no more than may work at once shows no line, and leaves the sets’ strip as it is', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'glassEdge', 'heavySet');
  assert.equal(
    withTradeoffLines(player, null, () => {}),
    null,
  );
  const sets = document.createElement('div');
  assert.equal(
    withTradeoffLines(player, sets, () => {}),
    sets,
  );
  assert.equal(sets.children.length, 0);
});

test('a third shows a line each, and a press on the sleeping one wakes it in place of the oldest pick', () => {
  const player = plainPlayer();
  wearTradeoffs(player, 'glassEdge', 'heavySet', 'gambler');
  let told = 0;
  const strip = /** @type {any} */ (withTradeoffLines(player, null, () => told++));
  assert.equal(strip.className, 'setstrip');
  const before = activeTradeoffs(player);
  const asleep = byClass(strip, 'tradeoffline').find((/** @type {any} */ line) => !line.disabled);
  assert.equal(linesOf(strip).filter(([, works]) => works).length, 2);
  asleep.onclick({ stopPropagation() {} });
  const after = activeTradeoffs(player);
  assert.equal(told, 1);
  assert.deepEqual([after[0], after.length], [before[1], 2], 'the one picked longest ago gave way');
  assert.notDeepEqual(after, before);
  assert.deepEqual(
    linesOf(withTradeoffLines(player, null, () => {}))
      .filter(([, works]) => works)
      .map(([name]) => name)
      .sort(),
    after.map(tradeoffName).sort(),
  );
});

test('each trade-off’s line starts with its name', () => {
  for (const id of TRADEOFF_IDS) {
    const name = tradeoffName(id);
    assert.ok(name.length > 3 && name.length < 24 && tradeoffWords(id).startsWith(`${name}:`), id);
  }
});

test('every language starts each trade-off’s line with a short name and a colon, which the figure shows', () => {
  const folders = readdirSync('locales', { withFileTypes: true }).filter((entry) => entry.isDirectory());
  let read = 0;
  for (const { name: language } of folders) {
    const rows = new Map(parseStringTableCsv(readFileSync(`locales/${language}/Port_Strings.csv`, 'utf8')));
    const lines = TRADEOFF_IDS.map((id) => rows.get(`loot.tradeoff.${id}`)).filter((line) => line !== undefined);
    if (!lines.length) continue; // a language still being drafted shows the English
    assert.equal(lines.length, TRADEOFF_IDS.length, `${language} has all eight`);
    const names = lines.map((line) => /^([^:：]{2,24}?)\s*[:：]/.exec(line)?.[1]);
    assert.ok(names.every(Boolean), `${language}: a line has no name: ${lines[names.indexOf(undefined)]}`);
    assert.equal(new Set(names).size, TRADEOFF_IDS.length, `${language}: two trade-offs share a name`);
    read += 1;
  }
  assert.ok(read >= 14, 'English and the thirteen full languages');
});
