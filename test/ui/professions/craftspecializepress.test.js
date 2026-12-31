// The Specialize press on the Professions page (src/ui/professions/craftSpecializePress.js): a craft at rank 50 shows it
// while a place past Journeyman is free; the first press arms it, the second asks the account service, and with both
// places taken it is gone. Driven through the real Worker over node:sqlite, the client's door and book, and the page
// drawn for real.
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { standService, T0, sessionStorageOf } from '../../accountDb.mjs';
import { accountProf, SESSION_KEY } from '../../../src/net/accountClient.js';
import { createProfBook } from '../../../src/net/profBook.js';
import { professionName, xpForRank } from '../../../src/net/professionLaw.js';
import { setProfessionsPages, resetProfPages } from '../../../src/ui/professions/profPages.js';
import { drawProfessionsPage } from '../../../src/ui/professions/professionsPage.js';
import { utcDay } from '../../../src/net/marksLaw.js';

const NOON = utcDay(T0) * 86_400 + 12 * 3600;
const memStorage = () => {
  const kept = new Map();
  return { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
};
const el = (tag, cls, text) => {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  if (text != null) node.textContent = text;
  return node;
};
const kit = { el, divider: (words) => el('h3', null, words), meter: () => el('div') };

/** Mac on the real Worker with his tracks at `ranks`, a book reading them, and the Professions page over it. */
async function stood(ranks) {
  const S = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = S.env.DB._raw;
  const mac = await S.seated('Mac');
  for (const [profession, rank] of Object.entries(ranks))
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, ?)').run(mac.id, mac.character, profession, xpForRank(rank), NOON);
  const door = accountProf({ fetch: S.fetch, storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, now: () => NOON * 1000, sleep: () => Promise.resolve() });
  assert.equal((await book.refresh()).ok, true);
  resetProfPages();
  setProfessionsPages({ book, name: (key) => key });
  let root = el('div');
  const draw = () => {
    root.remove();
    root = el('div');
    document.body.append(root);
    drawProfessionsPage(root, draw, kit);
  };
  /** Opens the page on `profession`'s row. */
  const open = (profession) => {
    draw();
    [...root.querySelectorAll('button')].find((b) => b.className.includes('prof-tile') && b.textContent.startsWith(professionName(profession))).onclick();
    draw();
  };
  const press = () => root.querySelector('.prof-specialize');
  const places = () => raw.prepare('SELECT profession FROM prof_places WHERE player = ? AND char_id = ?').all(mac.id, mac.character).map((row) => row.profession);
  const done = () => {
    setProfessionsPages(null);
    root.remove();
  };
  return { book, open, press, places, text: () => root.textContent, done };
}

test('Specialize press: a craft at rank 50 with a place free shows it; the first press arms it and asks nothing, the second specializes, and then it is gone (mutants: one press asks; the press kept once specialized)', async () => {
  const t = await stood({ smithing: 50, building: 60 });
  try {
    t.open('smithing');
    assert.equal(t.press()?.textContent, 'Specialize in Smithing');
    assert.match(t.text(), /Smithing stops at rank 50 until you specialize in it\. You can specialize in 3 crafts\./);
    assert.match(t.text(), /25,000 \/ 26,009 XP - specialize in it to pass rank 50/);
    await t.press().onclick();
    assert.equal(t.press()?.textContent, 'Press again to specialize in Smithing.');
    assert.deepEqual(t.places(), [], 'one press asks nothing');
    await t.press().onclick();
    assert.deepEqual(t.places(), ['smithing']);
    assert.equal(t.press(), null, 'specialized: the press is gone');
    assert.match(t.text(), /Crafts you specialize in: 2 of 3/);
    assert.match(t.text(), /You specialize in Smithing and Building\./);
  } finally {
    t.done();
  }
});

test('Specialize press: never shown with every place taken, below rank 50, past it, or on a gathering track (mutants: the count unread; the rank unread)', async () => {
  const t = await stood({ smithing: 60, building: 55, enchanting: 51, outfitting: 50, provisioning: 49, mining: 50 });
  try {
    for (const profession of ['outfitting', 'provisioning', 'smithing', 'mining']) {
      t.open(profession);
      assert.equal(t.press(), null, profession);
    }
  } finally {
    t.done();
  }
});

test('Specialize press: a refusal is said under it on its own craft\'s page (mutants: the refusal unsaid)', async () => {
  const t = await stood({ smithing: 50, building: 60 });
  try {
    t.open('smithing');
    t.book.specialize = async () => ({ ok: false, error: 'prof-specialize-full' });
    await t.press().onclick();
    await t.press().onclick();
    assert.match(t.text(), /You already specialize in three crafts\./);
    t.open('outfitting');
    assert.doesNotMatch(t.text(), /You already specialize in three crafts\./, 'said on its own craft alone');
  } finally {
    t.done();
  }
});
