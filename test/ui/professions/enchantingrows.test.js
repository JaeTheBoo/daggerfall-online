// A press at the Enchanting Station changes the rows it moves and leaves every other row of both lists in the page
// (src/ui/professions/profPages.js drawEnchantingStation): hundreds of pieces drawn again at each press stop the game.
// Driven in the craft's own window, over pieces crafted with gems.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, later } from '../../craftStation.mjs';
import { pieceOf, recordOf, rolledWith } from '../../gemPieces.mjs';
import { ARCANE_ESSENCE, STORES_MAX } from '../../../src/net/professionLaw.js';
import { recipeById } from '../../../src/net/recipeLaw.js';
import { itemLongName } from '../../../src/systems/item/itemInfo.js';
import { affixLine, reforgeableLines } from '../../../src/systems/loot/lootRarity.js';
import { reforgeItem } from '../../../src/systems/smithItems.js';
import { openCraftWindow } from '../../../src/ui/professions/craftWindow.js';
import {
  disenchantableOf,
  ENCHANT_AWAY_LINE,
  ENCHANT_FULL_LINE,
  setProfessionsPages,
} from '../../../src/ui/professions/profPages.js';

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

const { body } = globalThis.document;
const craftWindow = () => body.children.find((node) => node.className?.includes('craft-win'));
const rows = () => [...craftWindow().querySelectorAll('.prof-smelt')];
const isReforge = (row) => row.querySelector('.prof-lines') !== null;
const apartRows = () => rows().filter((row) => !isReforge(row));
const reforgeRows = () => rows().filter(isReforge);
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
      disenchant: async (provenance) => {
        await waiting();
        pack.splice(
          pack.findIndex((piece) => piece.provenance === provenance),
          1,
        );
        onDisenchant({ held, ranks });
        return { ok: true, text: 'It comes apart.' };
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
    setProfessionsPages(null);
  });
  return {
    pack,
    station,
    view,
    answered: async () => {
      answer();
      await later();
    },
  };
}

test('a disenchant takes its piece out of both lists and leaves every other row in the page, at each of its presses', async (t) => {
  const { answered } = enchanter(t);
  const [apart, reforge] = [apartRows(), reforgeRows()];
  assert.deepEqual([apart.length, reforge.length], [4, 4]);
  const words = () => apartRows().map((row) => button(row).textContent);

  button(apart[2]).onclick();
  assert.deepEqual(words(), ['Disenchant', 'Disenchant', 'Press again to destroy it', 'Disenchant']);
  button(apart[1]).onclick();
  assert.deepEqual(words(), ['Disenchant', 'Press again to destroy it', 'Disenchant', 'Disenchant'], 'one at a time');
  button(apart[1]).onclick();
  assert.deepEqual(words(), ['Disenchant', 'Taking it apart...', 'Disenchant', 'Disenchant']);
  assert.ok(apart.every((row) => button(row).disabled));
  assert.ok(same(apartRows(), apart) && same(reforgeRows(), reforge), 'no row is drawn again before the answer');

  await answered();
  const but = (list) => list.filter((_, place) => place !== 1);
  assert.ok(same(apartRows(), but(apart)) && same(reforgeRows(), but(reforge)), 'nor after it');
  assert.ok(apartRows().every((row) => button(row).textContent === 'Disenchant' && !button(row).disabled));
  assert.equal(craftWindow().querySelector('.prof-word').textContent, 'It comes apart.');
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
  button(apartRows()[0]).onclick();
  button(apartRows()[0]).onclick();
  await answered();
  assert.match(craftWindow().querySelector('.prof-track-top').textContent, / 61$/);
  for (const row of reforgeRows()) {
    assert.match(row.textContent, /Needs 5 Arcane Essence; your Stores hold 1\./);
    assert.ok([...row.querySelectorAll('button')].every((press) => press.disabled));
  }
});

test('Stores that fill up are said on every piece whose Essence they have no room for', async (t) => {
  const { answered } = enchanter(t, { onDisenchant: ({ held }) => held.set(ARCANE_ESSENCE.key, STORES_MAX - 1) });
  button(apartRows()[0]).onclick();
  button(apartRows()[0]).onclick();
  await answered();
  assert.equal(apartRows().length, 3);
  for (const row of apartRows()) assert.ok(row.textContent.includes(ENCHANT_FULL_LINE(1)));
});

test('a reforge draws the rows of its piece again, with the new affix, price and name, and no other', async (t) => {
  const { answered, pack } = enchanter(t);
  const [apart, reforge] = [apartRows(), reforgeRows()];
  const before = affixLine(pack[1], 0);
  button(reforge[1]).onclick();
  assert.ok(same(reforgeRows(), reforge));
  assert.ok(reforge.every((row) => [...row.querySelectorAll('button')].every((press) => press.disabled)));
  assert.equal(button(reforge[1]).textContent, 'Reforging...');
  assert.match(button(reforge[0]).textContent, /^Reforge: /);
  await answered();
  const now = reforgeRows();
  const isKept = (list, before) => list.map((row, place) => row === before[place]);
  assert.deepEqual(isKept(now, reforge), [true, false, true, true]);
  assert.notEqual(affixLine(pack[1], 0), before);
  assert.equal(button(now[1]).textContent, `Reforge: ${affixLine(pack[1], 0)}`);
  assert.match(now[1].textContent, /10 Arcane Essence a line/);
  assert.deepEqual(isKept(apartRows(), apart), [true, false, true, true], 'a piece is named for its affixes');
  assert.ok(apartRows()[1].textContent.startsWith(itemLongName(pack[1])));
});

test('the focus stays on a press that is open, and goes to the window when the press shuts', async (t) => {
  const { answered } = enchanter(t);
  const press = button(apartRows()[0]);
  press.focus();
  press.onclick();
  assert.ok(document.activeElement === press);
  press.onclick();
  const card = craftWindow().querySelector('.px-sys');
  assert.ok(document.activeElement === card, 'a shut button hears no key');
  await answered();
  assert.ok(document.activeElement === card);
});

test('an answer that comes with the station behind the player says so, and one that comes with the window closed draws nothing', async (t) => {
  const { answered, station, view } = enchanter(t);
  button(apartRows()[0]).onclick();
  button(apartRows()[0]).onclick();
  station.here = null;
  await answered();
  assert.ok(craftWindow().textContent.includes(ENCHANT_AWAY_LINE));
  assert.equal(rows().length, 0);

  station.here = { kind: 'home', fee: 0 };
  view.close();
  const again = enchanter(t);
  button(apartRows()[0]).onclick();
  button(apartRows()[0]).onclick();
  again.view.close();
  await again.answered();
  assert.equal(craftWindow(), undefined);
});
