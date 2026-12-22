// Alchemy where it is worked and where its bottles are sold. The Crafting page's Alchemy tile says Here when the pack's
// Mortar and Pestle works it away from a station (ui/professions/profPages.js worksWithOwnKit). The market's card shows
// a bottle's effects in the pack card's boxes, read at the reader's Alchemy rank (ui/packPicker.js packCardNode). Online
// an Alchemist buys potions; offline no shop does, as in Daggerfall Unity (systems/shopStock.js shopBuysItem).
import '../../chargenDom.mjs';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { withDom } from '../../invdrag.mjs';
import { setProfessionsPages, drawStoresPage, STATION_TILE_WORDS, worksWithOwnKit } from '../../../src/ui/professions/profPages.js';
import { trackOf } from '../../../src/net/professionLaw.js';
import { MIX_APPARATUS } from '../../../src/net/mixTables.js';
import { mixGoodOf } from '../../../src/net/mixLaw.js';
import { isPotion } from '../../../src/systems/item/itemKinds.js';
import { mixedPotionOf } from '../../../src/systems/alchemyItems.js';
import { setMixRank } from '../../../src/systems/mixShown.js';
import { packCardNode } from '../../../src/ui/packPicker.js';
import { shopBuysItem } from '../../../src/systems/shopStock.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';

afterEach(() => {
  setProfessionsPages(null);
  setMixRank(null);
  globalThis.location = { search: '' };
});

const MORTAR = MIX_APPARATUS.find((tool) => tool.kind === 'mortar' && tool.tier === 'apprentice').template;
const ALEMBIC = MIX_APPARATUS.find((tool) => tool.kind === 'alembic' && tool.tier === 'apprentice').template;
const find = (root, selector) => root.querySelectorAll(selector)[0] ?? null;

/** The Crafting page drawn with no alchemy station near and `apparatus` in the pack. */
function stationTiles(apparatus) {
  const book = {
    state: { open: true, day: 1, character: 'c', account: 'a', readAt: Date.now(), stores: new Map(), tracks: new Map(), today: {}, caps: null },
    stale: () => false, refresh: async () => ({ ok: true }), held: () => 0, store: (key) => ({ material: key, own: 0, bought: 0 }),
    track: (profession) => ({ profession: trackOf(profession), xp: 0, rank: 0, specs: { 50: null, 100: null } }),
    materials: () => [], pendingWithdrawals: 0, pendingCrafts: 0, choose: async () => ({ ok: true }),
  };
  setProfessionsPages({ book, name: (key) => key, alchemy: () => null, mix: async () => ({ ok: true, text: '' }), apparatus: () => apparatus, openMixer: () => null });
  const el = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  };
  const root = el('div');
  drawStoresPage(root, () => {}, { el, divider: (words) => el('h3', null, words), meter: () => el('div'), door: (open) => open() });
  const tile = root.querySelectorAll('.prof-stile').find((node) => node.attrs['data-station'] === 'alchemy');
  return { tile, state: find(tile, '.prof-stile-state').textContent };
}

test('ALCHEMY KIT: away from a station, a Mortar and Pestle in the pack lights the Alchemy tile Here, as its section works; without one the tile says Away (mutants: the kit never read; any apparatus read as a Mortar)', () => {
  withDom(() => {
    const kit = stationTiles([MORTAR]);
    assert.deepEqual([kit.tile.className.includes('here'), kit.state], [true, STATION_TILE_WORDS.here]);
    assert.equal(worksWithOwnKit('alchemy'), true);
    assert.equal(worksWithOwnKit('forge'), false, 'no other station is worked from the pack');
    const bare = stationTiles([ALEMBIC]);
    assert.deepEqual([bare.tile.className.includes('here'), bare.state], [false, STATION_TILE_WORDS.away], 'an Alembic alone mixes nothing');
  });
});

test('ALCHEMY MARKET CARD: the market\'s card shows a bottle\'s effects in the pack card\'s boxes, read at the reader\'s rank - "?" where Alchemy is not read - and nothing for a piece with no alchemy (mutants: the boxes never drawn; the rank ignored)', () => {
  withDom(() => {
    const bottle = mixedPotionOf(mixGoodOf({ e: [['restoreHealth', 41, 0]] }, 1, 5));
    const card = (item) => packCardNode({ key: 'k', item, name: 'A bottle', sub: '' }, { none: '' });
    setMixRank(() => 0);
    const read = find(card(bottle), '.alch-boxes');
    assert.ok(read, 'the boxes');
    assert.equal(read.querySelectorAll('.alch-box.good').length, 1, 'the effect, read and green');
    setMixRank(null);
    assert.equal(find(card(bottle), '.alch-boxes').querySelectorAll('.alch-box.hid').length, 1, 'unread where the rank reads nothing');
    assert.equal(find(card({ group: 'Weapons', templateIndex: 0, name: 'Dagger' }), '.alch'), null);
  });
});

test('ALCHEMIST BUYS POTIONS: online an Alchemist buys a potion and no other shop does; offline none does, as in Daggerfall Unity (mutants: every shop buying; the online gate dropped)', () => {
  const potion = mixedPotionOf(mixGoodOf({ e: [['restoreHealth', 41, 0]] }, 1, 5));
  assert.equal(isPotion(potion), true);
  globalThis.location = { search: '?online' };
  assert.equal(shopBuysItem(BUILDING_TYPES.Alchemist, potion), true);
  assert.equal(shopBuysItem(BUILDING_TYPES.GeneralStore, potion), false);
  assert.equal(shopBuysItem(BUILDING_TYPES.PawnShop, potion), false);
  globalThis.location = { search: '' };
  assert.equal(shopBuysItem(BUILDING_TYPES.Alchemist, potion), false);
});
