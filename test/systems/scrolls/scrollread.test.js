// A Profession Scroll read as law: the home's voucher and the service's refusal (net/scrollVoucher.js), each signed
// for one read of one character; the rules that take a scroll and give one back (systems/scrolls/scrollActs.js); the
// reads the held clock keeps (net/realm/heldClock.js `ps`); and the press the Professions page shows
// (ui/professions/profScrollPress.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  SCROLL_READ_ID_RE,
  mintScrollReadId,
  scrollRefusalSig,
  scrollRefusalTrue,
  scrollVoucherSig,
  scrollVoucherText,
  scrollVoucherTrue,
} from '../../../src/net/scrollVoucher.js';
import { SCROLL_RULES, profScrollRefusal } from '../../../src/systems/scrolls/scrollActs.js';
import { giveScroll, takeScroll } from '../../../src/systems/scrolls/scrolls.js';
import { scrollsHeld } from '../../../src/net/scrollLaw.js';
import { SCROLL_KEPT_MAX, heldOf, newHeld } from '../../../src/net/realm/heldClock.js';
import { drawScrollPress } from '../../../src/ui/professions/profScrollPress.js';

const KEY = 'vault-key-for-the-scroll-pins';
const CI = 'r0123456789abcdef0123';
const W1 = '00000000000000a1';
const W2 = '00000000000000b2';

test('scroll read, the voucher: signed for one read of one character, and never read as the refusal (mutants: voucher unbound to its character)', async () => {
  const sig = /** @type {string} */ (await scrollVoucherSig(KEY, CI, W1));
  const v = scrollVoucherText(W1, sig);
  assert.deepEqual(await scrollVoucherTrue(KEY, CI, v), { w: W1 });
  assert.equal(await scrollVoucherTrue(KEY, 'r9999999999999999999', v), null, 'another character\'s');
  assert.equal(await scrollVoucherTrue(KEY, CI, scrollVoucherText(W2, sig)), null, 'another read\'s');
  assert.equal(await scrollVoucherTrue('another-key', CI, v), null);
  assert.equal(await scrollVoucherTrue(KEY, CI, `${W1}.${sig.toUpperCase()}`), null);
  assert.equal(await scrollVoucherSig(undefined, CI, W1), null, 'no key, no voucher');
  const rs = /** @type {string} */ (await scrollRefusalSig(KEY, CI, W1));
  assert.notEqual(rs, sig, 'a refusal is never a voucher');
  assert.equal(await scrollRefusalTrue(KEY, CI, W1, rs), true);
  assert.equal(await scrollRefusalTrue(KEY, CI, W2, rs), false);
  assert.equal(await scrollRefusalTrue(KEY, CI, W1, sig), false);
  assert.equal(await scrollVoucherTrue(KEY, CI, scrollVoucherText(W1, rs)), null);
  assert.match(mintScrollReadId(), SCROLL_READ_ID_RE);
  assert.equal(mintScrollReadId((bytes) => bytes.fill(171)), 'ab'.repeat(8));
});

test('scroll read, the rules: a read takes one scroll off the stack, a give-back adds one, and a pack with none reads none (mutants: the whole stack taken)', () => {
  const e = { items: /** @type {any[]} */ ([]) };
  giveScroll(e.items, 'profession');
  giveScroll(e.items, 'profession');
  giveScroll(e.items, 'mastery');
  assert.equal(scrollsHeld(e.items, 'profession'), 2);
  assert.equal(profScrollRefusal(e), null);
  assert.equal(SCROLL_RULES.profScroll(e).ok, true);
  assert.deepEqual([scrollsHeld(e.items, 'profession'), scrollsHeld(e.items, 'mastery')], [1, 1]);
  assert.equal(SCROLL_RULES.profScroll(e).ok, true);
  assert.equal(scrollsHeld(e.items, 'profession'), 0);
  assert.equal(SCROLL_RULES.profScroll(e).ok, false, 'none left');
  assert.equal(typeof profScrollRefusal(e), 'string');
  assert.equal(scrollsHeld(e.items, 'mastery'), 1, 'a Mastery Scroll is never read as one');
  assert.equal(SCROLL_RULES.profScrollBack(e).ok, true);
  assert.equal(scrollsHeld(e.items, 'profession'), 1);
  const bare = /** @type {any} */ ({});
  assert.equal(SCROLL_RULES.profScrollBack(bare).ok, true);
  assert.equal(scrollsHeld(bare.items, 'profession'), 1, 'a pack made for it');
  assert.equal(takeScroll([], 'profession'), false);
});

test('scroll read, the held clock: kept reads are read back clean, the newest SCROLL_KEPT_MAX, and a bad one dropped (mutants: kept reads unbounded)', () => {
  const ps = Array.from({ length: SCROLL_KEPT_MAX + 3 }, (_, k) => ({ i: k.toString(16).padStart(16, '0'), w: (k + 100).toString(16).padStart(16, '0') }));
  const back = heldOf({ ...newHeld(), ps: [...ps, { i: 'x', w: W1 }, { i: W1, w: W2, r: 1, extra: true }] });
  assert.equal(back?.ps?.length, SCROLL_KEPT_MAX);
  assert.deepEqual(back?.ps?.at(-1), { i: W1, w: W2, r: 1 }, 'its fields alone');
  assert.equal(back?.ps?.some((e) => e.i === 'x'), false);
  assert.equal(heldOf(newHeld())?.ps, undefined, 'none kept, none said');
});

/** A fake of the page kit's element maker: each element its tag, its class, its words and its children. */
function fakeEl(/** @type {string} */ tag, /** @type {string | null} */ className = null, /** @type {string} */ text = '') {
  /** @type {any} */
  const node = { tag, className, textContent: text, children: [], disabled: false, append: (/** @type {any[]} */ ...kids) => node.children.push(...kids) };
  return node;
}

test('scroll read, the press: shown for a craft above 50 while a scroll is held, pressed twice to read; a kept read shown on its craft and finished at once (mutants: press read at once; press on a craft at 50)', async () => {
  /** @type {string[]} */
  const reads = [];
  let kept = /** @type {string | null} */ (null);
  const scrolls = {
    scrollsHeld: () => 1,
    scrollKept: () => kept,
    readScroll: async (/** @type {string} */ profession) => {
      reads.push(profession);
      return { ok: true, text: 'done' };
    },
  };
  const draw = (/** @type {string} */ profession, /** @type {number} */ rank, pastJourneyman = false) => {
    const pane = fakeEl('div');
    drawScrollPress(pane, /** @type {any} */ (fakeEl), profession, { rank, pastJourneyman }, () => {}, scrolls);
    return pane.children;
  };
  assert.deepEqual(draw('smithing', 50), [], 'a craft at 50 not specialized in has nothing to take back');
  assert.ok(draw('smithing', 50, true).some((/** @type {any} */ n) => n.tag === 'button'), 'one specialized in at 50 gives its place up');
  assert.deepEqual(draw('mining', 90), [], 'a gathering track is never read');
  const shown = draw('smithing', 60);
  const press = shown.find((/** @type {any} */ n) => n.tag === 'button');
  assert.ok(press, 'a press');
  assert.equal(shown.filter((/** @type {any} */ n) => n.className === 'px-note').length, 2, 'what a read does, said first');
  await press.onclick();
  assert.deepEqual(reads, [], 'the first press arms it');
  const armed = draw('smithing', 60).find((/** @type {any} */ n) => n.tag === 'button');
  assert.notEqual(armed.textContent, press.textContent);
  await armed.onclick();
  assert.deepEqual(reads, ['smithing']);
  assert.equal(draw('smithing', 50).at(-1)?.textContent, 'done', 'the read\'s words stay');
  // a kept read: on its own craft alone, and one press finishes it
  kept = 'building';
  assert.equal(draw('smithing', 60).some((/** @type {any} */ n) => n.tag === 'button'), false);
  const finish = draw('building', 50).find((/** @type {any} */ n) => n.tag === 'button');
  await finish.onclick();
  assert.deepEqual(reads, ['smithing', 'building']);
  const bare = fakeEl('div');
  drawScrollPress(bare, /** @type {any} */ (fakeEl), 'smithing', { rank: 60 }, () => {}, null);
  assert.deepEqual(bare.children, [], 'a page with no reads to ask shows no press');
});
