// Every grade of every gem at the crafting stations, as the page holds and draws it. A graded gem looted into the pack is
// its material (systems/materialsBag.js materialKeyOfItem) and counts as held, so a station may set it, and the shortfall
// puts it in by the loose door. It stays a pack piece that the market lists from the pack (net/marketLaw.js storesForm).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { mintGem } from '../../src/systems/gems.js';
import { materialKeyOfItem, heldOf } from '../../src/systems/materialsBag.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { storesForm } from '../../src/net/marketLaw.js';
import { GRADED_GEMS } from '../../src/net/professionLaw.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { crafted, hostStations, openPage, pickGem } from '../craftStation.mjs';

test('CLOTH-GEMS a graded gem in the pack IS its material - minted and read back on its own row, counted as held, a pack piece the market still lists from the pack; DFU\'s own gem as it was (mutants: the graded keys left out of the bag\'s map)', () => {
  for (const g of GRADED_GEMS) {
    const it = mintGem(g.key.slice('gem:'.length));
    assert.deepEqual([it.group, it.templateIndex, materialKeyOfItem(it)], ['Gems', g.templateIndex, g.key], g.key);
    assert.deepEqual([mintMaterialItem(g.key).group, mintMaterialItem(g.key).templateIndex], ['Gems', g.templateIndex], `${g.key}: withdrawn, the gem it came in as`);
    assert.equal(storesForm(it), false, `${g.key}: lists from the pack`);
  }
  const ruby = mintGem('ruby');
  assert.deepEqual([materialKeyOfItem(ruby), storesForm(ruby)], ['gem:ruby', true], 'DFU\'s Ruby, the veins\' material');
  const player = { items: [mintGem('flawless-ruby'), { ...mintGem('flawless-ruby'), stackCount: 2 }, mintGem('perfect-ruby')] };
  assert.deepEqual([heldOf(player, 'gem:flawless-ruby'), heldOf(player, 'gem:perfect-ruby'), heldOf(player, 'gem:ruby')], [3, 1, 0]);
});

test('the window of a socket shows every kind and grade, and how many can still be set; a graded gem held in the pack is set, spent by the craft, and not offered twice', async () => {
  const pack = { items: [mintGem('flawless-ruby')] };
  const { calls } = hostStations({ held: { 'metal:gold': 3 }, ranks: { jewelcrafting: 30 } });
  const page = openPage();
  try {
    page.pattern('Ring').onclick();
    page.choice('Gold').onclick();
    page.sockets()[0].onclick();
    const tiles = () => [...document.body.querySelectorAll('button')].filter((button) => button.className.includes('gem-tile'));
    assert.equal(tiles().length, 40, 'eight kinds in five grades');
    assert.ok(tiles().every((tile) => tile.disabled), 'none is held');
    [...document.body.querySelectorAll('button')].find((button) => button.textContent === 'Close').onclick();
  } finally {
    page.close();
  }
  assert.deepEqual(calls, []);

  const held = { 'metal:gold': 3 };
  const packed = hostStations({ held, ranks: { jewelcrafting: 30 } });
  packed.book.workable = (key) => (held[key] ?? 0) + heldOf(pack, key);
  setPref('gentleActs', true);
  const again = openPage();
  try {
    again.pattern('Ring').onclick();
    again.choice('Gold').onclick();
    pickGem(again, 0, 'gem:flawless-ruby');
    again.sockets()[1].onclick();
    const ruby = [...document.body.querySelectorAll('button')].find((button) => button.getAttribute?.('aria-label')?.startsWith('gem:flawless-ruby,'));
    assert.deepEqual([ruby.disabled, ruby.getAttribute('aria-label')], [true, 'gem:flawless-ruby, 0 left'], 'the one held is in the first socket');
    [...document.body.querySelectorAll('button')].find((button) => button.textContent === 'Close').onclick();
    again.button('Make the piece').onclick();
    await crafted();
    assert.deepEqual(packed.calls.map(({ kind, id, asked }) => [kind, id, asked.gems]), [['craft', 'ring:gold:set', ['gem:flawless-ruby']]]);
  } finally {
    again.close();
    setPref('gentleActs', false);
  }
});
