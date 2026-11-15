// The claim book's rules (src/net/realm/claimBook.js) as one table: a book before, a claim, and what it pays and why.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  claimVerdict,
  claimsWorked,
  purseMoved,
  saleRoomed,
  CLAIM_KINDS,
  claimBookOf,
  claimValid,
  gainFrameOk,
  flagsWith,
  flagsLess,
  flagsOf,
  hourCeiling,
  keyOf,
  CLAIMS_MAX,
  PAID_MAX,
  FLAG_KINDS_MAX,
} from '../../src/net/realm/claimBook.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';

const KINDS = Object.freeze({
  pile: { cap: () => 300, life: null, soft: true },
  misc: { cap: () => 50, life: null },
  chest: { cap: (/** @type {number} */ lv) => 100 * lv, life: 600 },
  relic: { cap: () => 5000, life: 0 },
});
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const at = { level: 3, seconds: 1000 };

test('claim book: each rule, as a table', () => {
  const chestPaid = claimVerdict(null, { i: id(1), k: 'chest', key: 'a', c: 200 }, at, KINDS).book;
  const relicPaid = claimVerdict(null, { i: id(1), k: 'relic', key: 'r', c: 10 }, at, KINDS).book;
  const full = [hourCeiling(3) * 1000, 1000];
  const nearCeiling = { g: [(hourCeiling(3) - 40) * 1000, 1000] };
  /** @type {[string, any, any, any, number, string | undefined][]} name, book, claim, at, paid, why */
  const rows = [
    ['a keyless kind pays within its cap', null, { i: id(2), k: 'misc', c: 50 }, at, 50, undefined],
    ['past the cap it pays the cap', null, { i: id(2), k: 'misc', c: 51 }, at, 50, 'cap'],
    ['the cap reads the level', null, { i: id(2), k: 'chest', key: 'b', c: 300 }, at, 300, undefined],
    ['a kind nobody listed pays nothing', null, { i: id(2), k: 'nope', c: 5 }, at, 0, 'kind'],
    ['a keyed kind with no key pays nothing', null, { i: id(2), k: 'chest', c: 5 }, at, 0, 'key'],
    ['a key pays once while it lives', chestPaid, { i: id(2), k: 'chest', key: 'a', c: 5 }, { level: 3, seconds: 1599 }, 0, 'paid'],
    ['and again once its life is over', chestPaid, { i: id(2), k: 'chest', key: 'a', c: 5 }, { level: 3, seconds: 1600 }, 5, undefined],
    ['another key of the kind pays', chestPaid, { i: id(2), k: 'chest', key: 'b', c: 5 }, at, 5, undefined],
    ['the same key under another kind pays', chestPaid, { i: id(2), k: 'relic', key: 'a', c: 5 }, at, 5, undefined],
    ['a key kept for good never pays again', relicPaid, { i: id(2), k: 'relic', key: 'r', c: 5 }, { level: 3, seconds: 9e9 }, 0, 'paid'],
    ['the hour pays what is left of it', nearCeiling, { i: id(2), k: 'misc', c: 50 }, at, 40, 'hour'],
    ['and nothing when none is left', { g: full }, { i: id(2), k: 'misc', c: 50 }, at, 0, 'hour'],
    ['the hour drains with held time', { g: full }, { i: id(2), k: 'misc', c: 50 }, { level: 3, seconds: 1000 + 3600 }, 50, undefined],
    ['a second of drain is a second of room', { g: full }, { i: id(2), k: 'relic', key: 'z', c: 5000 }, { level: 3, seconds: 1001 }, Math.floor(hourCeiling(3) / 3600), 'hour'],
    ['a higher level has a higher ceiling', { g: full }, { i: id(2), k: 'misc', c: 50 }, { level: 4, seconds: 1000 }, 50, undefined],
  ];
  for (const [name, book, claim, when, paid, why] of rows) {
    const v = claimVerdict(book, claim, when, KINDS);
    assert.deepEqual([v.c, v.why], [paid, why], name);
  }
});

test('claim book: a claim answered before pays nothing more, and a refused one may be asked again', () => {
  const first = claimVerdict(null, { i: id(1), k: 'misc', c: 20 }, at, KINDS);
  const again = claimVerdict(first.book, { i: id(1), k: 'misc', c: 20 }, at, KINDS);
  assert.deepEqual([first.c, again.c, again.again, again.was], [20, 0, true, 20]);
  assert.deepEqual(again.book, first.book, 'the book does not move');
  // refused for the hour: its key is not spent, so it pays once the hour has drained
  const full = { g: [hourCeiling(3) * 1000, 1000] };
  const no = claimVerdict(full, { i: id(2), k: 'chest', key: 'a', c: 30 }, at, KINDS);
  assert.deepEqual([no.c, no.why], [0, 'hour']);
  const later = claimVerdict(no.book, { i: id(2), k: 'chest', key: 'a', c: 30 }, { level: 3, seconds: 5000 }, KINDS);
  assert.equal(later.c, 30);
});

test('claim book: log pays every claim whole and says what the rules would have', () => {
  const log = { ...at, log: true };
  const paid = claimVerdict(null, { i: id(1), k: 'chest', key: 'a', c: 200 }, at, KINDS).book;
  /** @type {[any, any, number, string | undefined][]} */
  const rows = [
    [null, { i: id(2), k: 'misc', c: 900 }, 900, 'cap'],
    [null, { i: id(2), k: 'nope', c: 7 }, 7, 'kind'],
    [paid, { i: id(2), k: 'chest', key: 'a', c: 9 }, 9, 'paid'],
    [{ g: [hourCeiling(3) * 1000, 1000] }, { i: id(2), k: 'misc', c: 10 }, 10, 'hour'],
    [null, { i: id(2), k: 'misc', c: 10 }, 10, undefined],
  ];
  for (const [book, claim, c, why] of rows) {
    const v = claimVerdict(book, claim, log, KINDS);
    assert.deepEqual([v.c, v.why], [c, why], JSON.stringify(claim));
  }
  // the book moves by what the rules allow, so the hour is not spent by coin a rule would have cut
  let book = null;
  for (let n = 0; n < 40; n++) book = claimVerdict(book, { i: id(100 + n), k: 'misc', c: 1_000_000 }, log, KINDS).book;
  assert.equal(book.g[0], 40 * 50 * 1000, 'forty caps, not forty millions');
  assert.equal(claimVerdict(book, { i: id(999), k: 'misc', c: 50 }, at, KINDS).c, 50, 'and a relay that starts to hold pays an honest claim');
  // a claim paid whole under log is still paid once
  const twice = claimVerdict(book, { i: id(100), k: 'misc', c: 1_000_000 }, log, KINDS);
  assert.deepEqual([twice.c, twice.again, twice.was], [0, true, 1_000_000]);
});

test('claim book: the book stays within its bounds and reads back only what it is', () => {
  let book = null;
  for (let n = 0; n < PAID_MAX; n++) book = claimVerdict(book, { i: id(n), k: 'chest', key: `k${n}`, c: 1 }, { level: 50, seconds: 0 }, KINDS).book;
  assert.equal(book.pk.length, PAID_MAX);
  const over = claimVerdict(book, { i: id(99999), k: 'chest', key: 'one more', c: 1 }, { level: 50, seconds: 0 }, KINDS);
  assert.deepEqual([over.c, over.why], [0, 'full'], 'a full book pays no new key');
  const after = claimVerdict(book, { i: id(99999), k: 'chest', key: 'one more', c: 1 }, { level: 50, seconds: 600 }, KINDS);
  assert.deepEqual([after.c, after.book.pk.length], [1, 1], 'the keys whose life is over are let go');
  assert.equal(claimBookOf({ pk: [['zz', 5], ['BAD KEY', 5], ['ok', -1]], fv: ['a', 7], ri: [[id(1), 3], 'x'], g: [0, 5] }).g, undefined);
  assert.deepEqual(claimBookOf({ pk: [['zz', 5], ['BAD KEY', 5], ['ok', -1]], fv: ['a', 7], ri: [[id(1), 3], 'x', id(2)] }), { pk: [['zz', 5]], fv: ['a'], ri: [[id(1), 3]] });
  assert.equal(claimBookOf({}), null);
  assert.notEqual(keyOf('chest', 'a'), keyOf('relic', 'a'));
});

test('claim book: the held clock carries the book, and a frame of claims is answered in order', () => {
  const held = { ...newHeld(), seconds: 1000 };
  const w = claimsWorked(held, null, [
    { i: id(1), k: 'chest', key: 'a', c: 100 },
    { i: id(2), k: 'chest', key: 'a', c: 100 },
    { i: id(3), k: 'misc', c: 70 },
  ], { level: 3 }, KINDS);
  assert.deepEqual(w.rs, [{ i: id(1), c: 100 }, { i: id(2), c: 0, why: 'paid' }, { i: id(3), c: 50, why: 'cap' }]);
  assert.deepEqual([w.c, w.flags], [150, { paid: 1, cap: 1 }]);
  assert.deepEqual(heldOf(w.held).cb, w.held.cb, 'the clock reads its book back');
  assert.equal(heldOf({ ...w.held, cb: 'junk' }).cb, undefined);
  const logged = claimsWorked(held, { cap: 2 }, [{ i: id(1), k: 'misc', c: 70 }], { level: 3, log: true }, KINDS);
  assert.deepEqual([logged.c, logged.flags], [70, { cap: 2, 'log-cap': 1 }]);
});

test('claim book: a soft kind gives the purse room and pays no coin, and the purse\'s room is spent by a rise and made by a fall', () => {
  const held = { ...newHeld(), seconds: 1000 };
  const w = claimsWorked(held, null, [{ i: id(1), k: 'pile', c: 500 }, { i: id(2), k: 'misc', c: 20 }, { i: id(1), k: 'pile', c: 500 }], { level: 3 }, KINDS);
  assert.deepEqual([w.c, w.al, w.held.cb.rf], [20, 300, 300], 'the cap holds a soft kind too, and a claim asked twice gives room once');
  assert.deepEqual(w.rs.map((r) => [r.c, r.why, r.again]), [[300, 'cap', undefined], [20, undefined, undefined], [0, undefined, true]]);
  /** @type {[number | undefined, number, number | undefined, number][]} room before, the purse's move, room after, the rise left over */
  const rows = [
    [undefined, -60, 60, 0],
    [60, -40, 100, 0],
    [100, 30, 70, 0],
    [70, 70, undefined, 0],
    [70, 71, undefined, 1],
    [undefined, 5000, undefined, 5000],
    [50, 0, 50, 0],
  ];
  for (const [room, d, after, over] of rows) {
    const m = purseMoved(room ? { rf: room } : null, d);
    assert.deepEqual([m.book?.rf, m.over], [after, over], `${room} moved ${d}`);
  }
  assert.equal(purseMoved({ rf: 10, fv: ['a'] }, 10).book.fv[0], 'a', 'the rest of the book stands');
  // the kinds the game names: each has a cap for a new character, and the soft ones are the ones own gold can come back through
  for (const [k, rule] of Object.entries(CLAIM_KINDS)) if (k !== 'quest' && k !== 'misc' && k !== 'start' && k !== 'cache') assert.ok(rule.cap(1, {}) > 0, k);
  // creation's gold is the first save's: a start asked of a home pays nothing
  assert.equal(CLAIM_KINDS.start.cap(99, { c: 5 }), 0);
  // a chart's cache pays its chart's own sum, and nothing for a key that names no chart
  assert.deepEqual([CLAIM_KINDS.cache.cap(1, {}), CLAIM_KINDS.cache.cap(1, { key: 'chart:x' }), CLAIM_KINDS.cache.cap(1, { key: 'chart:7' }) > 0], [0, 0, true]);
  // a source nobody named is the page's word alone, and pays nothing where the rules are held
  assert.equal(CLAIM_KINDS.misc.cap(99, { c: 5 }), 0);
  // a quest's gold is its take's (questBook.js): what the home's own book says is left, and nothing with no take
  assert.deepEqual([CLAIM_KINDS.quest.cap(1, {}), CLAIM_KINDS.quest.cap(1, { left: 700 })], [0, 700]);
  assert.deepEqual(Object.keys(CLAIM_KINDS).filter((k) => CLAIM_KINDS[k].soft).sort(), ['cache', 'prize', 'sale', 'sea', 'start', 'take', 'trade', 'wager']);
  // a start pays nothing where the rules are held, whatever key the page names; where the home only watches it is paid
  const began = claimVerdict(null, { i: id(40), k: 'start', c: 100 }, { level: 1, seconds: 5 });
  const twice = claimVerdict(began.book, { i: id(41), k: 'start', key: 'another', c: 100 }, { level: 1, seconds: 9_000_000 });
  const watched = claimVerdict(null, { i: id(42), k: 'start', c: 100 }, { level: 1, seconds: 5, log: true });
  assert.deepEqual([began.c, began.why, twice.c, twice.why, watched.c, watched.why], [0, 'cap', 0, 'cap', 100, 'cap']);
  // a sale is paid out of the room its sold pieces gave, for a short while: with none it waits, and the book stands
  const sold = saleRoomed(null, 400, 1000);
  const at = { level: 3, seconds: 1010 };
  const ask = (/** @type {any} */ book, /** @type {number} */ n, /** @type {number} */ c, /** @type {any} */ o = at) => claimVerdict(book, { i: id(n), k: 'sale', c }, o);
  assert.deepEqual([ask(null, 5, 300).why, ask(null, 5, 300).c, ask(null, 5, 300).book], ['wait', 0, null]);
  const first = ask(sold, 5, 300);
  assert.deepEqual([first.c, first.why, first.book.sr], [300, undefined, [100, 1060]]);
  assert.deepEqual([ask(first.book, 6, 101).why, ask(first.book, 6, 100).c, ask(first.book, 6, 100).book.sr], ['wait', 100, undefined]);
  assert.equal(ask(sold, 7, 300, { level: 3, seconds: 1060 }).why, 'wait', 'room that lapsed is gone');
  // where the home only watches: the first ask waits, the next is paid whole and counted
  assert.deepEqual([ask(null, 8, 300, { ...at, log: true }).why, ask(null, 8, 300, { ...at, log: true, waited: new Set([id(8)]) })].map((v) => (typeof v === 'string' ? v : [v.c, v.why])), ['wait', [300, 'room']]);
  const worked = claimsWorked({ ...newHeld(), seconds: 1010 }, null, [{ i: id(9), k: 'sale', c: 50 }], { level: 3 });
  assert.deepEqual([worked.rs, worked.flags, worked.al], [[{ i: id(9), c: 0, why: 'wait' }], null, 0], 'a wait is no finding and gives no room');
});

test('claim book: a frame and its claims are held to their shapes, and flags to their bounds', () => {
  const ok = { i: id(1), k: 'misc', c: 1 };
  assert.equal(gainFrameOk({ q: 1, cs: [ok] }), true);
  /** @type {any[]} */
  const bad = [
    { q: 1, cs: [] },
    { q: -1, cs: [ok] },
    { q: 1, cs: [ok, ok] },
    { q: 1, cs: Array.from({ length: CLAIMS_MAX + 1 }, (_, n) => ({ ...ok, i: id(n) })) },
    { q: 1, cs: [{ ...ok, c: 0 }] },
    { q: 1, cs: [{ ...ok, c: 1.5 }] },
    { q: 1, cs: [{ ...ok, c: 1e10 }] },
    { q: 1, cs: [{ ...ok, i: 'short' }] },
    { q: 1, cs: [{ ...ok, k: 'Not A Kind' }] },
    { q: 1, cs: [{ ...ok, key: 'x'.repeat(65) }] },
    { q: 1, cs: [{ ...ok, key: '' }] },
  ];
  for (const m of bad) assert.equal(gainFrameOk(m), false, JSON.stringify(m).slice(0, 80));
  assert.equal(claimValid({ ...ok, key: 'x'.repeat(64) }), true);
  let flags = null;
  for (let n = 0; n < FLAG_KINDS_MAX + 3; n++) flags = flagsWith(flags, `f-${String.fromCharCode(97 + n)}`);
  assert.equal(Object.keys(flags).length, FLAG_KINDS_MAX);
  assert.deepEqual(flagsLess({ cap: 3, paid: 1 }, { cap: 2, paid: 1 }), { cap: 1 });
  assert.equal(flagsLess({ cap: 1 }, { cap: 1 }), null);
  assert.equal(flagsOf({ 'BAD NAME': 1, cap: 0 }), null);
});
