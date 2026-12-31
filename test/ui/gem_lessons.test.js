// @ts-check
// The tutorial pages of jewelcrafting, sockets, the special gems and the gathering tools: each is asked for where a
// player first meets its system, on both skins, and waits while a station's window would stand over it.
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { hostStations, openPage } from '../craftStation.mjs';
import { freshRecord } from '../gemRecords.mjs';
import { lessonsAsked } from '../lessons.mjs';
import { GATHERING_SLOT_BY_NAME } from '../../src/characters/gatheringSlots.js';
import { UNKNOWN_GEM_TYPES } from '../../src/net/gemVeins.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import { gemVeinKind } from '../../src/scenes/gemHost.js';
import '../../src/scenes/specialGemHost.js';
import { mintGem, mintSpecialGem, mintUnknownGem } from '../../src/systems/gems.js';
import { takeOneInto } from '../../src/systems/inventory.js';
import { unknownGemHand } from '../../src/systems/professions/unknownGemHand.js';
import { gemChooser } from '../../src/ui/enhanced/packGems.js';
import { openGatheringWindow } from '../../src/ui/gathering/gatheringWindow.js';
import { openGatheringPicker } from '../../src/ui/native/gatheringPickers.js';
import { stationWindowOpen } from '../../src/ui/professions/stationWindow.js';
import {
  RETRY_MS,
  SHOW_DELAY_MS,
  _setTutorialDepsForTests,
  clearTutorialLine,
  tutorialFirstUse,
  tutorialLine,
} from '../../src/ui/tutorialPopup.js';

/** Presses the button of the document that says `word`. @param {string} word */
const pressButton = (word) =>
  /** @type {any} */ (
    [...document.body.querySelectorAll('button')].find((button) => button.textContent === word)
  ).onclick({});

test('a gem taken from a body or a pile asks for its own page, and an ordinary gem for none', async () => {
  const take = (/** @type {any} */ item) => lessonsAsked(() => takeOneInto({ items: [] }, [item], item));
  for (const type of UNKNOWN_GEM_TYPES)
    assert.deepEqual(await take(mintUnknownGem(type, freshRecord())), ['unknown-gems'], type);
  for (const { id } of SPECIAL_GEMS)
    assert.deepEqual(await take(mintSpecialGem(id, freshRecord())), ['special-gems'], id);
  assert.deepEqual(await take(mintGem('perfect-ruby')), []);
});

test('a gem vein mined asks for Jewelcrafting, and the Unknown Gem found in it for its own page', async () => {
  const kind = gemVeinKind(/** @type {any} */ ({ book: {} }));
  assert.deepEqual(await lessonsAsked(() => kind.answered?.({}, () => {})), ['jewelcrafting']);
  const put = unknownGemHand({ items: [] }, () => {});
  const found = { ok: true, unknownGem: { type: 'armour', id: freshRecord() }, mw: 'word' };
  assert.deepEqual(await lessonsAsked(() => put(found)), ['unknown-gems']);
  assert.deepEqual(await lessonsAsked(() => put({ ok: true })), []);
});

test("a jeweler's bench asks for Jewelcrafting, and a gem's place on it for Crafting with Gems", async () => {
  hostStations({ held: { 'metal:gold': 3 }, ranks: { jewelcrafting: 30 } });
  /** @type {ReturnType<typeof openPage> | null} */
  let page = null;
  assert.deepEqual(await lessonsAsked(() => (page = openPage())), ['jewelcrafting']);
  const bench = /** @type {ReturnType<typeof openPage>} */ (/** @type {unknown} */ (page));
  try {
    const asked = await lessonsAsked(() => {
      bench.pattern('Ring')?.onclick?.(/** @type {any} */ ({}));
      bench.choice('Gold')?.onclick?.(/** @type {any} */ ({}));
      bench.sockets()[0].onclick?.(/** @type {any} */ ({}));
    });
    assert.equal(asked.at(-1), 'gem-crafting');
    pressButton('Close');
  } finally {
    bench.close();
  }
});

test("a piece's open socket asks for Sockets, with a gem for it or with none", async () => {
  const pack = /** @type {any} */ ({ items: () => [] });
  assert.deepEqual(await lessonsAsked(() => gemChooser(pack, { group: 'Weapons' }, { takesImprint: false })), [
    'gem-sockets',
  ]);
});

test('the gathering tools ask for their page in both packs, and a page waits while a station window stands', async () => {
  const entity = { items: [], equip: { slots: [] } };
  const items = () => entity.items;
  assert.deepEqual(await lessonsAsked(() => openGatheringPicker(/** @type {any} */ ({ entity, items, push() {} }))), [
    'gathering-tools',
  ]);
  const deps = /** @type {any} */ ({ entity, items, said: () => null, equip: () => {}, page: null });
  const openAxes = () => openGatheringWindow(deps, GATHERING_SLOT_BY_NAME.GatheringAxe);
  assert.deepEqual(await lessonsAsked(openAxes), ['gathering-tools']);
  assert.ok(stationWindowOpen());

  let now = 0;
  /** @type {any[]} */
  const shown = [];
  /** @type {{ run: () => void, at: number }[]} */
  let timers = [];
  const pass = (/** @type {number} */ ms) => {
    now += ms;
    const due = timers.filter(({ at }) => at <= now);
    timers = timers.filter(({ at }) => at > now);
    for (const { run } of due) run();
  };
  _setTutorialDepsForTests({
    mount: (/** @type {any} */ box) => shown.push(box) > 0,
    setTimeout: (/** @type {() => void} */ run, /** @type {number} */ ms) => {
      const timer = { run, at: now + ms };
      timers.push(timer);
      return timer;
    },
    clearTimeout: (/** @type {any} */ timer) => (timers = timers.filter((one) => one !== timer)),
    now: () => now,
    doc: () => null,
    win: () => null,
    isHeld: () => null,
  });
  tutorialFirstUse('gathering-tools');
  pass(SHOW_DELAY_MS);
  pass(RETRY_MS);
  assert.deepEqual([shown.length, tutorialLine().waiting], [0, [['gathering-tools']]], 'never under the window');
  pressButton('Close');
  assert.equal(stationWindowOpen(), false);
  pass(RETRY_MS);
  assert.deepEqual([shown.length, tutorialLine().showing], [1, ['gathering-tools']]);
  clearTutorialLine();
});
