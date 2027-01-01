// @ts-check
// What a reroll of a gem's affix can become, shown before a player pays (src/ui/professions/gemCraft/rerollOdds.js): at
// the Mages Guild's Reforge and at the Enchanter's station.
import { byClass } from '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hostStations, openPage } from '../craftStation.mjs';
import { pieceOf, recordOf, rolledWith } from '../gemPieces.mjs';
import { recipeById } from '../../src/net/recipeLaw.js';
import { ARCANE_ESSENCE } from '../../src/net/professionLaw.js';
import { gemListsFor } from '../../src/systems/loot/gemAffixes.js';
import { affixLine, gemRerollRows, reforgeableLines } from '../../src/systems/loot/lootRarity.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { isListedAffix, rerollOdds, spentAffixes } from '../../src/ui/professions/gemCraft/rerollOdds.js';
import { mountReforgeWindow } from '../../src/ui/reforgeWindow.js';
import { BROKER_CSS } from '../../src/ui/enhanced/enhancedPlusStyle.js';

const RING = /** @type {any} */ (recipeById('ring:platinum:set'));
const PERFECT = ['gem:perfect-malachite', 'gem:perfect-diamond', 'gem:perfect-amber'];
const el = (/** @type {string} */ tag, /** @type {string | null} */ className, /** @type {string} */ words) => {
  const node = document.createElement(tag);
  if (className) node.className = className;
  if (words != null) node.textContent = words;
  return node;
};
/** A platinum ring whose affixes are what is asked. @param {(affixes: any[]) => boolean} wanted */
const ringWith = async (wanted) =>
  /** @type {any} */ (
    pieceOf(
      await recordOf(
        RING,
        2,
        rolledWith(RING, PERFECT, 2, (made) => !made.marks.length && wanted(made.affixes)),
      ),
    )
  );
const sharesOf = (/** @type {any} */ odds) =>
  byClass(odds, 'gem-share').map((/** @type {any} */ share) => parseFloat(share.textContent));

test('the panel names the gem and the strength and lists every affix left in that list, its chances a whole', async () => {
  const ring = await ringWith((affixes) => affixes[0].strength === 'good' && affixes[0].gemTable === 'malachite');
  const odds = /** @type {any} */ (rerollOdds(el, ring, 0));
  const rows = gemRerollRows(ring, 0);
  assert.match(odds.textContent, new RegExp(`^Malachite, Good: ${rows.length} affix(es)? it can become`));
  assert.equal(byClass(odds, 'gem-affixes')[0].children.length, rows.length);
  const shares = sharesOf(odds);
  assert.ok(Math.abs(shares.reduce((sum, share) => sum + share, 0) - 100) < 2, `${shares}`);
  assert.ok(!odds.textContent.includes(affixLine(ring, 0)), 'never the affix it is');
});

test('a list with nothing left is said, and no other affix has a panel', async () => {
  const ring = await ringWith((affixes) => affixes[0].strength === 'prized' && affixes[0].gemTable === 'malachite');
  // the piece holds every Prized affix of the gem
  const { prized } = gemListsFor(ring).malachite;
  ring.affixes = prized.map((/** @type {any} */ row) => ({
    ...ring.affixes[0],
    id: row.id,
    ...(row.param === undefined ? {} : { param: row.param }),
  }));
  assert.deepEqual(gemRerollRows(ring, 0), []);
  assert.deepEqual(
    spentAffixes(ring),
    prized.map((/** @type {any} */ _, /** @type {number} */ index) => index),
  );
  assert.match(String(rerollOdds(el, ring, 0)?.textContent), /^Malachite, Prized: nothing else is left in this list/);
  const found = { affixes: [{ id: 'damage', value: 9 }] };
  assert.equal(isListedAffix(found, 0), false);
  assert.equal(rerollOdds(el, found, 0), null);
  assert.deepEqual(spentAffixes(found), []);
});

test('the Reforge shows the panel under each affix it takes, and so does the Enchanter', async () => {
  const ring = await ringWith((affixes) =>
    affixes.every((affix) => ['minor', 'good', 'strong'].includes(affix.strength)),
  );
  ring.isIdentified = true;
  setPref('lootRarity', true);
  const lines = reforgeableLines(ring);
  assert.equal(lines.length, 3);
  const host = document.createElement('div');
  document.body.append(host);
  const payer = { items: [ring], goldPieces: 5000 };
  const view = mountReforgeWindow(host, {
    items: () => payer.items,
    payer: () => payer,
    gold: () => payer.goldPieces,
    picture: () => null,
    nameOf: (/** @type {any} */ item) => item.name,
    reforge: () => ({ ok: false }),
    salvage: () => ({ ok: false }),
  });
  try {
    byClass(host, 'broker-offer')[0]?.onclick?.({ stopPropagation() {} });
    assert.equal(byClass(host, 'reroll-odds').length, 3);
  } finally {
    view.unmount();
  }
  // the card's first line is its tier, dressed as a heading: the odds stand in the same list, and are none
  assert.doesNotMatch(BROKER_CSS, /ul\.rarity li:first-child/);
  hostStations({
    held: { [ARCANE_ESSENCE.key]: 30 },
    ranks: { enchanting: 60 },
    stations: { enchanter: { kind: 'home', fee: 0 } },
    over: {
      disenchant: async () => ({ ok: true, text: '' }),
      disenchantable: () => [],
      essenceReforge: async () => ({ ok: true, text: '' }),
      reforgeable: () => [
        {
          item: ring,
          name: ring.name,
          tier: ring.rarity,
          lines: lines.map((index) => ({ index, text: affixLine(ring, index) })),
        },
      ],
    },
  });
  const page = openPage();
  try {
    assert.equal(page.nodes('.reroll-odds').length, 3);
  } finally {
    page.close();
  }
});
