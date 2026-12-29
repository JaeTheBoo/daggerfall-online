// A commission that names its gems (src/ui/workTab.js): the form asks a gem for each place of the piece, the ask names
// the lowest grade that answers it, and the board's card says so.
import { byClass } from '../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { gemPlaces, recipeById } from '../../src/net/recipeLaw.js';
import { materialCountLabel } from '../../src/systems/professions/profItems.js';
import { mountNoticeBoard } from '../../src/ui/noticeWindow.js';

const REGION = 17;
const NOW = 1_800_000_000;
const ticks = async (count = 4) => {
  for (let turn = 0; turn < count; turn += 1) await new Promise((resolve) => setTimeout(resolve, 0));
};
const commission = (more) => ({
  id: 'K1',
  kind: 'commission',
  region: REGION,
  recipe: 'ring:platinum:set',
  quality: 2,
  pay: 900,
  poster: 'Silas',
  crafter: 'Me',
  at: 0,
  expiresAt: NOW + 5 * 86_400,
  state: 'open',
  mine: false,
  forMe: true,
  returned: false,
  ...more,
});

/** The Work tab over a stand-in service that holds `commissions`. @param {any[]} [commissions] */
async function openWork(commissions = []) {
  const asked = [];
  const data = {
    writs: [],
    today: { filled: 0, max: 3 },
    guildWrits: [],
    commissions,
    yours: { commissions: [], guildWrits: [] },
    guild: null,
    balance: 5000,
    writsOpen: true,
    me: 'Merra',
  };
  const host = document.createElement('div');
  document.body.append(host);
  const board = mountNoticeBoard(host, {
    town: { name: 'Daggerfall', mapId: 5 },
    book: {
      seenAt: () => null,
      read: async () => ({ board: { notes: [], notices: [], me: { canPin: true } } }),
      markSeen() {},
      cached: () => null,
      draft: () => ({ subject: '', body: '', days: 7, button: '' }),
      noticeDraft: () => ({ subject: '', body: '', days: 3 }),
    },
    answer: () => ({ ok: true }),
    work: {
      book: {
        state: { open: true, writs: { today: 0, max: 3 } },
        held: () => 0,
        writs: async () => ({ data, error: null, stale: false }),
        forgetWrits() {},
      },
      region: REGION,
      regionName: 'Daggerfall',
      regionNameOf: () => 'Daggerfall',
      countName: (key, count) => materialCountLabel(key, count),
      writs: {
        busy: false,
        state: { workDrafts: null },
        commission: async (request) => {
          asked.push(request);
          return { ok: true, data: {} };
        },
        settle: async () => ({ ok: true, settled: 0 }),
      },
      pieces: () => [],
      settle: async () => ({ ok: true, settled: 0 }),
    },
    nowS: () => NOW,
    onExit() {},
  });
  await ticks();
  byClass(host, 'notice-tab')[1].click();
  await ticks();
  const selects = () => [...host.querySelectorAll('select')];
  const labelled = (word) => selects().find((field) => field.getAttribute('aria-label').startsWith(word));
  /** Chooses in the field whose label starts with `word`. */
  const choose = (word, value) => {
    const field = labelled(word);
    assert.ok(field, word);
    field.value = value;
    field.onchange();
  };
  return {
    host,
    asked,
    choose,
    gemFields: () => selects().filter((field) => field.getAttribute('aria-label').includes('is made with')),
    openForm: () => byClass(host, 'work-open').at(-1).click(),
    /** Names the crafter and posts the form. */
    async post() {
      const who = [...host.querySelectorAll('input')].find(
        (field) => field.getAttribute('data-focus') === 'comm|crafter',
      );
      who.value = 'Joiner';
      who.oninput();
      byClass(host, 'work-post')[0].click();
      await ticks();
    },
    close: () => {
      board.unmount();
      host.remove();
    },
  };
}

test('the form asks a gem for each place of the piece, sends the ones chosen, and keeps them through a change of piece', async () => {
  const work = await openWork();
  work.openForm();
  work.choose('The family', 'jewellery');
  work.choose('The piece', 'ring:platinum:set');
  assert.equal(work.gemFields().length, gemPlaces(recipeById('ring:platinum:set')));
  assert.match(work.gemFields()[0].textContent, /Any or none/);
  assert.match(work.gemFields()[0].textContent, /Flawless Ruby or better/);
  const [first, , third] = work.gemFields();
  first.value = 'flawless-ruby';
  first.onchange();
  third.value = 'jade';
  third.onchange();
  work.choose('The piece', 'ring:silver:set');
  assert.equal(work.gemFields().length, gemPlaces(recipeById('ring:silver:set')), 'fewer places, fewer fields');
  work.choose('The piece', 'ring:platinum:set');
  await work.post();
  assert.deepEqual(
    work.asked.map(({ recipe, gems }) => [recipe, gems]),
    [['ring:platinum:set', ['flawless-ruby', 'jade']]],
  );
  work.close();
});

test('a piece that takes no gem asks none and sends no word of them, and the card of a commission with gems names each', async () => {
  const work = await openWork([
    commission({ gems: ['flawless-ruby', 'jade'] }),
    commission({ id: 'K2', recipe: 'longsword:iron' }),
  ]);
  const said = byClass(work.host, 'writ-gems').map((line) => line.textContent);
  assert.equal(said.length, 1, 'one that asks none says nothing');
  assert.match(said[0], /Flawless Ruby.*Jade/);
  work.openForm();
  work.choose('The family', 'furniture');
  assert.equal(work.gemFields().length, 0);
  await work.post();
  assert.equal(work.asked.length, 1);
  assert.equal('gems' in work.asked[0], false);
  work.close();
});
