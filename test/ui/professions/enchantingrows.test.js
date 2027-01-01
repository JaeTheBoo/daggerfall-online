// A press at the Enchanting Station changes its own part of the page and leaves every other row of the Reforge in it
// (src/ui/professions/profPages.js drawEnchantingStation): hundreds of pieces drawn again at each press stop the game.
// Driven in the craft's own window, over pieces crafted with gems.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later } from '../../craftStation.mjs';
import { disenchantBench, pressAnswer, runDone } from '../../disenchantStation.mjs';
import { pieceOf, recordOf, rolledWith } from '../../gemPieces.mjs';
import { ARCANE_ESSENCE, STORES_MAX } from '../../../src/net/professionLaw.js';
import { recipeById } from '../../../src/net/recipeLaw.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import { affixLine, reforgeableLines } from '../../../src/systems/loot/lootRarity.js';
import { reforgeItem } from '../../../src/systems/smithItems.js';
import { openCraftWindow } from '../../../src/ui/professions/craftWindow.js';
import { storesFullLine } from '../../../src/ui/professions/disenchant/disenchantBench.js';
import { disenchantableOf } from '../../../src/ui/professions/disenchant/disenchantPieces.js';
import { ENCHANT_AWAY_LINE, resetProfPages, setProfessionsPages } from '../../../src/ui/professions/profPages.js';

const RING = recipeById('ring:platinum:set');
const GEMS = ['gem:perfect-malachite', 'gem:perfect-diamond', 'gem:perfect-amber'];
const isPlain = ({ strength }) => ['minor', 'good', 'strong'].includes(strength);
const made = rolledWith(RING, GEMS, 2, ({ marks, affixes }) => !marks.length && affixes.every(isPlain));
const record = await recordOf(RING, 2, made);
/** Platinum rings of three gems, each a piece of its own. @param {number} count */
const ringsOf = (count) =>
  Array.from({ length: count }, (_, place) => ({
    ...structuredClone(pieceOf(record)),
    provenance: `${place}`.padStart(16, '0'),
    isIdentified: true,
  }));

/** What the service gives for a ring. */
const GAVE = Object.freeze({ essence: 9, xp: 45 });

const { body } = globalThis.document;
const craftWindow = () => body.children.find((node) => node.className?.includes('craft-win'));
const reforgeRows = () => [...craftWindow().querySelectorAll('.prof-smelt')];
const bench = disenchantBench(craftWindow);
/** Chooses the piece at a place in the list and presses twice. @param {number} place */
const takeApart = (place) => {
  bench.cards()[place].click();
  bench.pressTwice();
};
const button = (row) => row.querySelector('button');
const same = (now, before) => now.length === before.length && now.every((row, place) => row === before[place]);

/** An enchanter at a station of their own with rings in the pack. An act waits for `answer()`. */
function enchanter(t, { count = 4, rank = 60, essence = 500, onDisenchant = () => {} } = {}) {
  const pack = ringsOf(count);
  const ranks = { enchanting: rank };
  const station = { here: /** @type {any} */ ({ kind: 'home', fee: 0 }) };
  let answer = () => {};
  const waiting = () =>
    new Promise((resolve) => {
      answer = resolve;
    });
  const { held } = hostStations({
    held: { [ARCANE_ESSENCE.key]: essence },
    ranks,
    over: {
      enchanter: () => station.here,
      disenchantable: () => disenchantableOf(pack),
      disenchant: async (provenances) => {
        await waiting();
        pack.splice(0, pack.length, ...pack.filter((piece) => !provenances.includes(piece.provenance)));
        onDisenchant({ held, ranks });
        return pressAnswer(provenances, { gave: GAVE });
      },
      reforgeable: () =>
        pack.map((item) => ({
          item,
          name: item.name,
          tier: item.rarity,
          lines: reforgeableLines(item).map((index) => ({ index, text: affixLine(item, index) })),
        })),
      essenceReforge: async ({ item }, index) => {
        await waiting();
        assert.ok(reforgeItem(item, index, 5), 'the affix is another one now');
        return { ok: true, text: 'Reforged.' };
      },
    },
  });
  const view = openCraftWindow({ craft: 'enchanting', station: 'enchant', go() {}, door() {} });
  t.after(() => {
    view.close();
    resetProfPages();
    setProfessionsPages(null);
  });
  return {
    pack,
    station,
    view,
    answered: async () => {
      answer();
      await runDone();
    },
  };
}

test('a disenchant takes its piece out of both lists and leaves every other row of the Reforge in the page, at each of its presses', async (t) => {
  const { answered } = enchanter(t);
  const reforge = reforgeRows();
  assert.deepEqual([bench.cards().length, reforge.length], [4, 4]);
  const cards = bench.cards();

  cards[1].click();
  bench.press('go');
  assert.equal(bench.button('go').textContent, 'Press again to destroy 1 piece');
  assert.ok(same(bench.cards(), cards) && same(reforgeRows(), reforge), 'the first press draws no piece again');
  bench.pressTwice();
  assert.equal(bench.said()[0], 'Taking apart 1 piece...');
  assert.ok(same(reforgeRows(), reforge), 'nor the second, before the answer');
  assert.ok(reforge.every((row) => [...row.querySelectorAll('button')].every((press) => press.disabled)));

  await answered();
  const left = reforge.filter((_, place) => place !== 1);
  assert.ok(same(reforgeRows(), left), 'nor the answer');
  assert.ok(left.every((row) => [...row.querySelectorAll('button')].every((press) => !press.disabled)));
  assert.equal(bench.cards().length, 3);
  assert.match(bench.words()[0], / came apart into 9 Arcane Essence and \+45 Enchanting experience\.$/);
});

test('the answer moves the rank over the page, and a row whose words it changes says them', async (t) => {
  const { answered } = enchanter(t, {
    onDisenchant: ({ held, ranks }) => {
      ranks.enchanting = 61;
      held.set(ARCANE_ESSENCE.key, 1);
    },
  });
  assert.match(craftWindow().querySelector('.prof-track-top').textContent, / 60$/);
  assert.doesNotMatch(craftWindow().textContent, /your Stores hold/);
  takeApart(0);
  await answered();
  assert.match(craftWindow().querySelector('.prof-track-top').textContent, / 61$/);
  for (const row of reforgeRows()) {
    assert.match(row.textContent, /Needs 5 Arcane Essence; your Stores hold 1\./);
    assert.ok([...row.querySelectorAll('button')].every((press) => press.disabled));
  }
});

test('Stores that fill up are said of the next pieces chosen, with the Essence they have no room for', async (t) => {
  const { answered, pack } = enchanter(t, { onDisenchant: ({ held }) => held.set(ARCANE_ESSENCE.key, STORES_MAX - 1) });
  takeApart(0);
  await answered();
  assert.equal(bench.cards().length, 3);
  const [{ essence }] = disenchantableOf(pack);
  bench.press('all');
  assert.ok(bench.said().includes(storesFullLine(1, 3 * essence - 1)));
});

test('a reforge draws the row of its piece again, with the new affix and price, and no other, and names its card anew', async (t) => {
  const { answered, pack } = enchanter(t);
  const reforge = reforgeRows();
  const before = affixLine(pack[1], 0);
  button(reforge[1]).onclick();
  assert.ok(same(reforgeRows(), reforge));
  assert.ok(reforge.every((row) => [...row.querySelectorAll('button')].every((press) => press.disabled)));
  assert.equal(button(reforge[1]).textContent, 'Reforging...');
  assert.match(button(reforge[0]).textContent, /^Reforge: /);
  await answered();
  const now = reforgeRows();
  assert.deepEqual(
    now.map((row, place) => row === reforge[place]),
    [true, false, true, true],
  );
  assert.notEqual(affixLine(pack[1], 0), before);
  assert.equal(button(now[1]).textContent, `Reforge: ${affixLine(pack[1], 0)}`);
  assert.match(now[1].textContent, /10 Arcane Essence a line/);
  assert.equal(bench.names()[1], itemLongName(pack[1]), 'a piece is named for its affixes');
  assert.ok(bench.cards()[1].textContent.includes(affixLine(pack[1], 0)));
});

test('a reforge keeps the pieces chosen to be taken apart', async (t) => {
  const { answered } = enchanter(t);
  bench.cards()[2].click();
  button(reforgeRows()[0]).onclick();
  await answered();
  assert.match(bench.said()[0], /^1 piece chosen: /);
  assert.equal(bench.cards()[2].getAttribute('aria-pressed'), 'true');
});

test('the focus stays on a press that is open, and goes to the window when the press shuts', async (t) => {
  const { answered } = enchanter(t);
  bench.cards()[0].click();
  const go = bench.button('go');
  go.focus();
  go.click();
  assert.ok(document.activeElement === go);
  const press = button(reforgeRows()[0]);
  press.focus();
  press.onclick();
  const card = craftWindow().querySelector('.px-sys');
  assert.ok(document.activeElement === card, 'a shut button hears no key');
  await answered();
  assert.ok(document.activeElement === card);
});

test('an answer that comes with the station behind the player says so, and one that comes with the window closed draws nothing', async (t) => {
  const { answered, station, view } = enchanter(t);
  takeApart(0);
  station.here = null;
  await answered();
  assert.ok(craftWindow().textContent.includes(ENCHANT_AWAY_LINE));
  assert.equal(reforgeRows().length + bench.cards().length, 0);

  station.here = { kind: 'home', fee: 0 };
  view.close();
  const again = enchanter(t);
  takeApart(0);
  again.view.close();
  await again.answered();
  assert.equal(craftWindow(), undefined);
});
