// A Profession Scroll read on the page (src/scenes/profScrollHost.js): where a home holds the character and the
// service reads scroll vouchers, the home takes one scroll and signs the read's voucher, and the service takes the
// craft back to rank 50 on it. A refused read's scroll comes back on the service's signed refusal. The read is kept
// on the device until it ends, so a lost answer, a late one or a reload never costs a scroll or takes a second. The
// home is a fake that runs the real rules and the home's own scroll module; the service is the real Worker, or a
// scripted book where an answer must go missing.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { playerEntity } from '../../src/characters/playerEntity.js';
import { craftMoved, craftRead } from '../../src/net/realm/craftBook.js';
import { setActHome, actWaiting } from '../../src/systems/realmActs.js';
import { KEPT_TRIES_MOST, createProfScrolls, keptReadKey } from '../../src/scenes/profScrollHost.js';
import { scrollActRefusal, scrollAnswered, scrollKeptVoucher, scrollReadKept } from '../../server/src/scrollActs.js';
import { SCROLL_RULES } from '../../src/systems/scrolls/scrollActs.js';
import { giveScroll } from '../../src/systems/scrolls/scrolls.js';
import { scrollsHeld } from '../../src/net/scrollLaw.js';
import { scrollRefusalSig, scrollVoucherTrue } from '../../src/net/scrollVoucher.js';
import { JOURNEYMAN_RANK, xpForRank } from '../../src/net/professionLaw.js';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { standService, sessionStorageOf } from '../accountDb.mjs';
import { _resetVaultKey } from '../../server-account/src/vault.js';

const KEY = 'vault-key-for-the-scroll-pins';
const CI = 'r0123456789abcdef0123';
const noWait = () => Promise.resolve();
const memStorage = () => {
  const m = new Map();
  return { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k), m };
};
const ticks = async (n = 30) => {
  for (let i = 0; i < n; i++) await new Promise((r) => setImmediate(r));
};
const held = (/** @type {any} */ entity) => scrollsHeld(entity.items, 'profession');

/** A realm character's page entity with `scrolls` Profession Scrolls in the pack. */
function entityOf({ scrolls = 1, id = CI } = {}) {
  const e = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  /** @type {any[]} */
  const items = [];
  for (let k = 0; k < scrolls; k++) giveScroll(items, 'profession');
  Object.assign(e, { characterId: id, items });
  return e;
}

/**
 * A home that runs the scroll acts as the real one does: its own copy of the pack, the judge's rule on it, the moved
 * pieces read off it, and the home's scroll module for the refusals, the kept reads and the vouchers. `late` holds the
 * next answer back as a timeout and keeps it in `deliver`, to be told late.
 */
function scrollHome(entity, ci = CI) {
  const env = { VAULT_KEY: KEY };
  const own = { items: structuredClone(entity.items) };
  /** @type {unknown} */
  let clock = null;
  /** @type {Set<string>} */
  const ids = new Set();
  const home = {
    lost: null,
    ca: 0,
    own,
    /** @type {[string, any][]} */ asked: [],
    late: false,
    /** @type {null | (() => Promise<any>)} */ deliver: null,
    async act(/** @type {string} */ k, /** @type {any} */ a, settle = (/** @type {any} */ r) => r) {
      home.asked.push([k, a]);
      if (!home.late) return settle(await answer(k, a), false);
      home.late = false;
      home.deliver = async () => settle(await answer(k, a), true);
      return settle({ ok: false, why: 'timeout' }, false);
    },
  };
  async function answer(/** @type {string} */ k, /** @type {any} */ a) {
    if (ids.has(a.i) || scrollReadKept(clock, k, a.i)) return { ok: true, set: {}, ...(await scrollKeptVoucher(env, ci, clock, k, a.i)) };
    const why = await scrollActRefusal(env, ci, k, a, clock);
    if (why) return { ok: false, why };
    const before = craftRead(own);
    const ruled = SCROLL_RULES[/** @type {'profScroll'} */ (k)](own);
    if (!ruled.ok) return { ok: false, why: ruled.text };
    const pc = craftMoved(before, own);
    const told = /** @type {{ held: any, v?: string }} */ (await scrollAnswered(env, ci, k, a, clock));
    clock = told.held;
    ids.add(a.i);
    return { ok: true, set: {}, pc, ...(told.v ? { v: told.v } : {}) };
  }
  return home;
}

/** A book whose reads answer `answers` in turn (each a function of the read's craft and voucher), or a lost answer. */
function scriptedBook(/** @type {((profession: string, v: string) => any)[]} */ answers = []) {
  const book = {
    state: { scrolls: true },
    /** @type {[string, string][]} */ asked: [],
    async readScroll(/** @type {string} */ profession, /** @type {string} */ v) {
      book.asked.push([profession, v]);
      const next = answers.shift();
      return next ? next(profession, v) : { ok: false, error: 'offline' };
    },
  };
  return book;
}
const readOf = (/** @type {string} */ v) => v.split('.')[0];
const made = () => ({ ok: true, data: { track: { rank: JOURNEYMAN_RANK } } });

/** A page, its home and its scrolls, on `book`. */
function stand({ scrolls = 1, book = scriptedBook([made]), storage = memStorage() } = {}) {
  const e = entityOf({ scrolls });
  const home = scrollHome(e);
  setActHome(home, e);
  /** @type {string[]} */
  const said = [];
  const presses = createProfScrolls({ book, storage, say: (text) => said.push(text) });
  const kept = () => {
    const raw = storage.getItem(keptReadKey(CI));
    return raw ? JSON.parse(raw) : null;
  };
  return { e, home, book, storage, presses, said, kept };
}

test('prof scroll host: offline, or against a service that reads no vouchers, nothing is asked and no press shows (mutants: read offline)', async () => {
  setActHome(null);
  const offline = createProfScrolls({ book: scriptedBook(), storage: memStorage() });
  assert.deepEqual([offline.scrollsHeld(), offline.scrollKept()], [0, null]);
  assert.equal((await offline.readScroll('smithing')).ok, false);
  const old = stand();
  old.book.state.scrolls = false;
  assert.equal(old.presses.scrollsHeld(), 0);
  const r = await old.presses.readScroll('smithing');
  assert.equal(r.ok, false);
  assert.deepEqual([old.home.asked, old.book.asked, held(old.e)], [[], [], 1]);
  setActHome(null);
});

test('prof scroll host: a read takes one scroll, carries its voucher to the service, and ends (mutants: voucher not carried)', async () => {
  const t = stand({ scrolls: 2 });
  assert.equal(t.presses.scrollsHeld(), 2);
  const r = await t.presses.readScroll('smithing');
  assert.equal(r.ok, true, r.text);
  assert.match(r.text, /Smithing is back to rank 50/);
  assert.deepEqual(t.home.asked.map(([k]) => k), ['profScroll']);
  const [[profession, v]] = t.book.asked;
  assert.equal(profession, 'smithing');
  assert.deepEqual(await scrollVoucherTrue(KEY, CI, v), { w: readOf(v) });
  assert.deepEqual([held(t.e), scrollsHeld(t.home.own.items, 'profession')], [1, 1], 'the page lays the home\'s taking');
  assert.equal(t.kept(), null, 'nothing is kept once it ends');
  setActHome(null);
});

test('prof scroll host: a read the service refused gives the scroll back on its signed refusal, once (mutants: scroll not given back)', async () => {
  const book = scriptedBook([async (_profession, v) => ({ ok: false, error: 'prof-scroll-rank', rs: await scrollRefusalSig(KEY, CI, readOf(v)) })]);
  const t = stand({ book });
  const r = await t.presses.readScroll('building');
  assert.equal(r.ok, false);
  assert.match(r.text, /was given back/);
  assert.deepEqual(t.home.asked.map(([k]) => k), ['profScroll', 'profScrollBack']);
  assert.deepEqual([held(t.e), scrollsHeld(t.home.own.items, 'profession')], [1, 1]);
  assert.equal(t.kept(), null);
  setActHome(null);
});

test('prof scroll host: a lost service answer keeps the read with its voucher; the next press asks the service again and takes no second scroll (mutants: kept read dropped; a second scroll taken)', async () => {
  const book = scriptedBook([() => ({ ok: false, error: 'offline' }), made]);
  const t = stand({ scrolls: 2, book });
  const first = await t.presses.readScroll('smithing');
  assert.equal(first.ok, false);
  assert.equal(typeof t.kept()?.v, 'string', 'kept with its voucher');
  assert.equal(t.presses.scrollKept(), 'smithing', 'the press shows the kept read on its craft');
  // a press on another craft finishes the kept read, for the craft it was asked for
  const second = await t.presses.readScroll('building');
  assert.equal(second.ok, true, second.text);
  assert.deepEqual(t.book.asked.map(([p]) => p), ['smithing', 'smithing']);
  assert.equal(t.book.asked[0][1], t.book.asked[1][1], 'the same voucher');
  assert.deepEqual([t.home.asked.length, held(t.e)], [1, 1]);
  assert.equal(t.kept(), null);
  setActHome(null);
});

test('prof scroll host: a read the service never answers is let go after its tries, and one it refuses for good at once (mutants: kept for ever)', async () => {
  const t = stand({ book: scriptedBook([]) });
  for (let k = 1; k < KEPT_TRIES_MOST; k++) await t.presses.readScroll('smithing');
  assert.equal(t.kept()?.n, KEPT_TRIES_MOST - 1, 'kept while it has tries left');
  await t.presses.readScroll('smithing');
  assert.equal(t.kept(), null, `let go after ${KEPT_TRIES_MOST}`);
  assert.deepEqual([t.book.asked.length, t.home.asked.length], [KEPT_TRIES_MOST, 1], 'the service asked each time, the home once');
  const final = stand({ book: scriptedBook([() => ({ ok: false, error: 'prof-scroll-voucher' })]) });
  await final.presses.readScroll('smithing');
  assert.equal(final.kept(), null);
  setActHome(null);
});

test('prof scroll host: a read whose page reloaded before the home answered is asked again under its own id, and the home\'s kept voucher finishes it (mutants: kept read with no voucher dropped)', async () => {
  const t = stand();
  // the home took the scroll, and the page reloaded before its answer: the page holds what the home's save holds
  const i = '00000000000000d4';
  const w = '00000000000000e5';
  await t.home.act('profScroll', { w, i });
  t.e.items = structuredClone(t.home.own.items);
  t.storage.setItem(keptReadKey(CI), JSON.stringify({ i, w, profession: 'outfitting', n: 0 }));
  assert.equal(t.presses.scrollKept(), 'outfitting', 'no scroll left to read: the press shows the kept read');
  const r = await t.presses.readScroll('outfitting');
  assert.equal(r.ok, true, r.text);
  assert.deepEqual(t.book.asked.map(([p, v]) => [p, readOf(v)]), [['outfitting', w]]);
  assert.equal(scrollsHeld(t.home.own.items, 'profession'), 0, 'one scroll taken in all');
  setActHome(null);
});

test('prof scroll host: a read whose answer came late finishes when it comes, and says so on the HUD (mutants: late answer unheard)', async () => {
  const t = stand();
  t.home.late = true;
  const r = await t.presses.readScroll('smithing');
  assert.equal(r.ok, false);
  assert.equal(actWaiting(), true);
  assert.ok(t.kept(), 'kept while the answer waits');
  await t.home.deliver?.();
  await ticks();
  assert.equal(t.book.asked.length, 1);
  assert.match(t.said.join(' '), /Smithing is back to rank 50/);
  assert.equal(t.kept(), null);
  setActHome(null);
});

test('prof scroll host: a kept read with no voucher and no scroll, which the home never took, is let go (mutants: kept for ever)', async () => {
  const t = stand({ scrolls: 0 });
  t.storage.setItem(keptReadKey(CI), JSON.stringify({ i: '00000000000000d4', w: '00000000000000e5', profession: 'smithing', n: 0 }));
  const r = await t.presses.readScroll('smithing');
  assert.equal(r.ok, false);
  assert.equal(t.kept(), null);
  assert.deepEqual(t.book.asked, []);
  setActHome(null);
});

test('prof scroll host: the real book and service take the craft back on the home\'s voucher (mutants: route unrouted)', async () => {
  _resetVaultKey();
  const s = await standService({ VAULT_KEY: KEY, PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on' });
  const raw = s.env.DB._raw;
  const mac = await s.seated('Mac');
  for (const [profession, rank] of [['smithing', 100], ['building', 60]])
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, profession, xpForRank(/** @type {number} */ (rank)));
  const door = accountProf({ fetch: (u, i) => s.fetch(u, i), storage: sessionStorageOf(SESSION_KEY, mac) });
  const book = createProfBook({ door, storage: memStorage(), character: () => mac.character, sleep: noWait });
  assert.equal((await book.refresh()).ok, true);
  assert.equal(book.state.scrolls, true);
  const e = entityOf({ id: mac.character });
  const home = scrollHome(e, mac.character);
  setActHome(home, e);
  const presses = createProfScrolls({ book, storage: memStorage() });
  const r = await presses.readScroll('smithing');
  assert.equal(r.ok, true, r.text);
  assert.equal(book.track('smithing').rank, JOURNEYMAN_RANK, 'the answer\'s track laid on the book');
  assert.equal(Number(raw.prepare("SELECT xp FROM prof_tracks WHERE player = ? AND profession = 'smithing'").get(mac.id).xp), xpForRank(JOURNEYMAN_RANK));
  // a second read on a craft at 50 is refused, and its scroll comes back
  const e2 = home.own;
  giveScroll(e.items, 'profession');
  giveScroll(e2.items, 'profession');
  const refused = await presses.readScroll('smithing');
  assert.equal(refused.ok, false);
  assert.match(refused.text, /was given back/);
  assert.equal(held(e), 1);
  setActHome(null);
});
