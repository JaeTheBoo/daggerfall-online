// The Unknown Gems tab of the jeweler's bench, drawn into the stand-in document over the bench's own host
// (src/scenes/refineBenchHost.js) and a stand-in book: the odds it shows, an opening chipped or cracked, and a trade.
import test from 'node:test';
import assert from 'node:assert/strict';

import { cleanBlows } from '../chipPlay.mjs';
import { hostStations, later, openPage } from '../craftStation.mjs';
import { freshRecord, specialGem, unknownGem } from '../gemRecords.mjs';
import { CHIP_TOOL_NAMES } from '../../src/net/chipStone.js';
import {
  REFINE_GOODS,
  SPECIAL_GEMS,
  rarityShares,
  specialGemOf,
  specialGemsOfType,
} from '../../src/net/specialGemLaw.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { createRefineBench } from '../../src/scenes/refineBenchHost.js';
import { setPref } from '../../src/systems/uiPrefs.js';
import { _jewelForTests, setDownProfAct } from '../../src/ui/professions/profPages.js';

const GOODS = Object.fromEntries(REFINE_GOODS.map(({ key, n }) => [key, 2 * n]));
const GEM = specialGemsOfType('weapon')[0];

/** The bench's page on its Unknown Gems tab, over a pack of `items`. Every opening finds GEM. */
function stand({ items = [unknownGem('weapon').item], rank = 80, isOpen = true, held = GOODS, refuse = '' } = {}) {
  const player = { characterId: 'c', items };
  const asked = /** @type {any[]} */ ([]);
  const answer = (/** @type {any} */ data) =>
    refuse ? { ok: false, error: refuse } : { ok: true, rid: 'rid-1', data: { stores: [], ...data } };
  const book = {
    regional: { unknownGemsOpen: () => isOpen, socketsOpen: () => true },
    settleWorks: async () => 0,
    ensureInStores: async () => ({ ok: true, moved: 0 }),
    refine: async (gem) => {
      asked.push(['refine', gem]);
      return answer({ work: 'open', type: 'weapon', gem: GEM.id, record: freshRecord(), seed: 77, rank, xp: 100 });
    },
    refineClean: async (rid, blows) => {
      asked.push(['clean', rid, blows.length]);
      return answer({});
    },
    swapGems: async (gems, type) => {
      asked.push(['swap', gems, type]);
      return answer({ work: 'swap', type, record: freshRecord(), xp: 0 });
    },
  };
  const refining = createRefineBench({
    book,
    player,
    session: { transact: async (/** @type {any} */ act) => act({ id: 'r0', lease: 'l0', seq: 1 }) },
    atBench: () => true,
    checkpoint: () => {},
    changed: () => {},
    isKept: () => false,
  });
  const shown = /** @type {any[]} */ ([]);
  const heard = /** @type {string[]} */ ([]);
  hostStations({
    held,
    ranks: { jewelcrafting: rank },
    over: {
      refining,
      showMade: (press) => shown.push(press),
      benchEar: {
        blow: (tool, isSlip) => heard.push(isSlip ? 'slip' : tool),
        freed: () => heard.push('freed'),
        set: () => heard.push('set'),
      },
    },
  });
  const page = openPage();
  page.choice('Unknown Gems').onclick();
  return { page, player, asked, shown, heard, refining };
}
const button = (page, start) => page.buttons().find((one) => one.textContent.startsWith(start));
/** Presses a button and waits for its answer to be drawn. */
async function press(page, start) {
  const one = button(page, start);
  assert.equal(one?.disabled, false, `${start} can be pressed`);
  one.onclick();
  await later(5);
}
const gemRows = (page) => page.nodes('button').filter((one) => one.className.startsWith('refine-gem'));

test('the tab shows every gem of the type with its chance, and the shares add up to a hundred', () => {
  const { page } = stand();
  for (const type of UNKNOWN_GEM_TYPES) {
    page.choice({ weapon: 'Weapon', technique: 'Technique', armour: 'Armor', accessory: 'Accessory' }[type]).onclick();
    const gems = specialGemsOfType(type);
    const rows = gemRows(page);
    assert.equal(rows.length, gems.length);
    assert.ok(page.text().includes(`one of ${gems.length} gems`));
    const odds = rows.map((row) => Number.parseFloat(row.textContent.match(/([\d.]+)%$/)[1]));
    assert.ok(Math.abs(odds.reduce((sum, chance) => sum + chance, 0) - 100) < 0.1, `${type}: ${odds}`);
    assert.ok(page.text().includes(`Very rare, ${rarityShares(type).veryRare}%`));
  }
  page.close();
});

test('a press on a gem says what it does, and another press hides it again', () => {
  const { page } = stand();
  gemRows(page)[0].onclick();
  assert.match(gemRows(page)[0].textContent, /slows the enemy for/);
  assert.equal(gemRows(page)[0].getAttribute('aria-pressed'), 'true');
  gemRows(page)[0].onclick();
  assert.doesNotMatch(gemRows(page)[0].textContent, /slows the enemy for/);
  page.close();
});

test('a stone cracked open: the gem is shown at once, the Essence is not claimed, and the next one can be pressed', async () => {
  const { page, player, asked, shown, heard } = stand();
  await press(page, 'Crack it open');
  assert.deepEqual(
    asked.map(([kind]) => kind),
    ['refine'],
  );
  assert.equal(specialGemOf(player.items[0])?.id, GEM.id);
  assert.equal(shown.length, 1);
  assert.deepEqual(shown[0].answers[0].made.items, player.items);
  assert.match(shown[0].word, /^You cracked the stone open\. \(\+100 Jewelcrafting experience\)$/);
  assert.equal(shown[0].again.words(), 'Crack it open');
  assert.equal(shown[0].again.canRun(), false, 'the pack holds no other');
  assert.deepEqual(heard, ['freed']);
  page.close();
});

test('a stone chipped clean: the game stands in the place of the tab, its blows are sent, and the Essence comes back', async () => {
  const { page, player, asked, shown, heard } = stand();
  await press(page, 'Chip it open');
  const { act } = _jewelForTests();
  assert.ok(act, 'the stone is on the bench');
  assert.equal(button(page, 'Chip it open'), undefined);
  assert.equal(player.items.length, 1, 'the gem is in the pack before the first blow');
  assert.ok(page.choice('Combine').disabled, 'the tabs wait for the stone');
  assert.match(page.text(), new RegExp(`${act.blowsMost} blows left`));
  act.tick(1);
  const blows = cleanBlows(GEM.id, 77, 80);
  for (const [x, y, tool] of blows) {
    act.useTool(CHIP_TOOL_NAMES[tool]);
    act.pointAt(x, y);
    act.strike();
  }
  assert.match(page.text(), new RegExp(`${act.blowsMost - blows.length} blows? left`));
  act.tick(2);
  await later(60);
  assert.deepEqual(asked.at(-1), ['clean', 'rid-1', blows.length]);
  assert.match(shown[0].word, /^Not one slip: 50 Arcane Essence came back to your Stores\./);
  assert.equal(_jewelForTests().act, null);
  assert.equal(heard.at(-1), 'freed');
  assert.ok(button(page, 'Chip it open'));
  page.close();
});

test('a slip is told, and the opening after it claims nothing', async () => {
  const { page, asked, shown } = stand();
  await press(page, 'Chip it open');
  const { act } = _jewelForTests();
  act.tick(1);
  act.state.slips = 1;
  for (const [x, y, tool] of cleanBlows(GEM.id, 77, 80)) {
    act.useTool(CHIP_TOOL_NAMES[tool]);
    act.pointAt(x, y);
    act.strike();
  }
  act.tick(2);
  await later(60);
  assert.deepEqual(
    asked.map(([kind]) => kind),
    ['refine'],
  );
  assert.match(shown[0].word, /^1 slip, so the Essence is spent\./);
  page.close();
});

test('the stone can be cracked open halfway, and leaving it says that the gem is in the pack', async () => {
  const { page, shown } = stand({ items: [unknownGem('weapon').item, unknownGem('weapon').item] });
  await press(page, 'Chip it open');
  await press(page, 'Crack it open now');
  assert.match(shown[0].word, /^You cracked the stone open\./);
  await press(page, 'Chip it open');
  assert.equal(setDownProfAct(), true);
  page.draw();
  assert.match(page.text(), /You leave the stone, and it splits by itself\. The gem is in your pack\./);
  page.close();
});

test('with Gentle acts on there is no game to press', async () => {
  const { page, shown } = stand();
  setPref('gentleActs', true);
  page.draw();
  assert.equal(button(page, 'Chip it open'), undefined);
  await press(page, 'Crack it open');
  assert.equal(shown.length, 1);
  setPref('gentleActs', false);
  page.close();
});

test('an opening waits for the rank, the goods and a gem of the type, and is closed with its switch', () => {
  const cases = [
    [{ rank: 24 }, /needs Jewelcrafting rank 25/],
    [{ held: { ...GOODS, 'essence:arcane': 49 } }, /essence:arcane 49 \/ 50|essence:arcane 50 \/ 49/],
    [{ items: [unknownGem('armour').item] }, /0 held/],
  ];
  for (const [setup, says] of cases) {
    const { page } = stand(setup);
    assert.equal(button(page, 'Chip it open').disabled, true, String(says));
    assert.equal(button(page, 'Crack it open').disabled, true);
    assert.match(page.text(), says);
    page.close();
  }
  const { page } = stand({ isOpen: false });
  assert.match(page.text(), /Nobody can open Unknown Gems or trade gems in right now/);
  assert.equal(button(page, 'Chip it open'), undefined);
  page.close();
});

test('a trade: three gems are put in, one can be taken out, and the Unknown Gem of the type on top comes back', async () => {
  const items = SPECIAL_GEMS.slice(0, 4).map((gem) => specialGem(gem).item);
  const { page, player, asked, shown, heard } = stand({ items });
  const offers = () => page.nodes('button').filter((one) => one.getAttribute('aria-label')?.startsWith('Put in '));
  const wells = () => page.nodes('button').filter((one) => one.getAttribute('aria-label')?.startsWith('Take out '));
  assert.equal(button(page, 'Make the Unknown Gem').disabled, true);
  for (let put = 0; put < 3; put++) offers()[0].onclick();
  assert.deepEqual([wells().length, offers().length, offers()[0].disabled], [3, 1, true]);
  wells()[0].onclick();
  assert.deepEqual([wells().length, button(page, 'Make the Unknown Gem').disabled], [2, true]);
  offers()[0].onclick();
  page.choice('Accessory').onclick();
  await press(page, 'Make the Unknown Gem');
  assert.equal(asked[0][2], 'accessory');
  assert.equal(new Set(asked[0][1]).size, 3);
  assert.equal(player.items.length, 2);
  assert.match(page.text(), /Three gems became one/);
  assert.equal(shown.length, 1);
  assert.deepEqual(heard, ['set']);
  page.close();
});

test('a refused opening and a refused trade say why, show nothing, and leave the gems', async () => {
  const items = [unknownGem('weapon').item, ...SPECIAL_GEMS.slice(0, 3).map((gem) => specialGem(gem).item)];
  const { page, player, shown } = stand({ items, refuse: 'prof-gem-new' });
  await press(page, 'Crack it open');
  assert.match(page.text(), /found a moment ago/);
  for (let put = 0; put < 3; put++)
    page
      .nodes('button')
      .find((one) => one.getAttribute('aria-label')?.startsWith('Put in '))
      .onclick();
  await press(page, 'Make the Unknown Gem');
  assert.match(page.text(), /found a moment ago/);
  assert.equal(player.items.length, 4);
  assert.ok(shown.every(({ answers }) => !answers[0].made));
  page.close();
});
