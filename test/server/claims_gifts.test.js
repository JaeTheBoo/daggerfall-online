// The load gifts under `claims on` (src/net/realm/giftBook.js, server/src/homeGifts.js). A character whose save is from
// before a gift is given it once as the save is restored (save.js restorePlayer); the page asks its home for each
// piece under the kind `gift`, by the gift's name, and the home takes it in while the save it checked out owed it. The
// honest old character keeps its wallet, binder and starter deck, Portal Book and Portal Stones. A second gift, a gift
// a newborn's save never owed, a piece no gift gives, more stones than the gift, and picks for a class without
// Lockpicking are refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standHome } from '../homeHarness.mjs';
import { restorePlayer, SAVE_VERSION } from '../../src/systems/save/save.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { proofsCleared } from '../../src/systems/proofTold.js';
import { mintWallet, WALLET_TEMPLATE, WALLET_GIFT } from '../../src/systems/walletItem.js';
import { portalStones, PORTAL_STONE_TEMPLATE, PORTAL_BOOK_TEMPLATE, PORTAL_GIFT_STONES, PORTAL_GIFT, PORTAL_BOOK_GIFT, mintPortalBook } from '../../src/systems/gate/gateSpoils.js';
import { lockpicks, LOCKPICK_TEMPLATE, LOCKPICK_KIT, LOCKPICK_GIFT } from '../../src/systems/lockpick/lockpickItem.js';
import { CARD_BINDER_TEMPLATE, BINDER_GIFT } from '../../src/systems/iliac/iliacItems.js';
import { ILIAC_CARD_TEMPLATE } from '../../src/net/card/cardWorthLaw.js';
import { SKILLS } from '../../src/systems/skills.js';
import { GIFTS, GIFT_TEMPLATES, GIFT_STONES, GIFT_PICKS, GIFT_LOCKPICKING, giftsOwedOf, giftPieceOf } from '../../src/net/realm/giftBook.js';
import { giftsStamped } from '../../server/src/homeGifts.js';

const hex = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};
/** Every gift's mark set, as a newborn's first save carries them (save.js snapshotPlayer). */
const MARKED = Object.freeze({ walletGift: 1, binderGift: 1, lockpickGift: 1, portalGift: 1, portalBookGift: 1 });

test('gift table: its templates, counts, marks and Lockpicking are the page\'s own', () => {
  assert.deepEqual(
    [GIFT_TEMPLATES.wallet, GIFT_TEMPLATES.binder, GIFT_TEMPLATES.card, GIFT_TEMPLATES.picks, GIFT_TEMPLATES.stones, GIFT_TEMPLATES.book],
    [WALLET_TEMPLATE, CARD_BINDER_TEMPLATE, ILIAC_CARD_TEMPLATE, LOCKPICK_TEMPLATE, PORTAL_STONE_TEMPLATE, PORTAL_BOOK_TEMPLATE],
  );
  assert.deepEqual([GIFT_STONES, GIFT_PICKS, GIFT_LOCKPICKING], [PORTAL_GIFT_STONES, LOCKPICK_KIT, SKILLS.Lockpicking]);
  assert.deepEqual(
    [GIFTS.wallet.at, GIFTS.binder.at, GIFTS.picks.at, GIFTS.stones.at, GIFTS.book.at],
    [WALLET_GIFT, BINDER_GIFT, LOCKPICK_GIFT, PORTAL_GIFT, PORTAL_BOOK_GIFT],
  );
  assert.deepEqual(giftsOwedOf(MARKED), []);
  assert.deepEqual(giftsOwedOf({ ...MARKED, walletGift: 0, portalGift: undefined }), ['wallet', 'stones']);
  const picker = { career: { primarySkills: [], majorSkills: [], minorSkills: [SKILLS.Lockpicking] } };
  assert.deepEqual(giftPieceOf('picks', lockpicks(LOCKPICK_KIT), picker), { id: 'gift:picks', n: LOCKPICK_KIT });
  assert.equal(giftPieceOf('picks', lockpicks(LOCKPICK_KIT), { career: { primarySkills: [1], majorSkills: [], minorSkills: [] } }), null);
  assert.equal(giftPieceOf('wallet', mintPortalBook(), {}), null, 'a book is no wallet');
  // a gift stamped once stays owed, whatever the marks of a later checkout say
  const held = giftsStamped({ seconds: 1 }, { ...MARKED, walletGift: 0 });
  assert.deepEqual(held.pv.gift.b.o, ['wallet']);
  assert.equal(giftsStamped(held, MARKED), held);
});

/** An old character (its save from before every gift) held by a home under `claims on`, and the page's pack watch. */
async function oldCharacter(/** @type {any} */ t, /** @type {Record<string, unknown>} */ save = {}) {
  const H = await standHome('on', { goldPieces: 100, items: [], ...save });
  const entity = { items: [], wagonItems: [], bagItems: [], goldPieces: 100 };
  let q = 0;
  const session = {
    pack: async (/** @type {any} */ f) => {
      const n = ++q;
      await H.send({ t: 'pack', q: n, ...f });
      const g = H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
      return g?.ok ? { ok: true, rs: g.rs ?? [], us: g.us ?? [], ws: g.ws ?? [] } : { ok: false, why: g?.why ?? 'timeout' };
    },
  };
  proofsCleared();
  setPackHome(session, entity, { later: () => {} });
  t.after(() => {
    setPackHome(null);
    proofsCleared();
  });
  let f = 5000;
  const frame = async (/** @type {any} */ fr) => {
    const n = ++f;
    await H.send({ t: 'pack', q: n, ...fr });
    return H.ws.frames.find((/** @type {any} */ x) => x.t === 'packed' && x.q === n);
  };
  const count = (/** @type {number} */ template) =>
    (H.kept().items ?? []).filter((/** @type {any} */ it) => it.templateIndex === template).reduce((s, it) => s + (it.stackCount ?? 1), 0);
  return { H, entity, frame, count };
}

test('gifts, an honest old character under claims on: the restore gives each gift once and the home keeps every piece (mutants: no gift prover; nothing owed at checkout)', async (t) => {
  const c = await oldCharacter(t);
  // the page restores the save the home handed it, as the boot does: the gifts go in, their marks set
  const snap = structuredClone(c.H.kept());
  restorePlayer(c.entity, { ...snap, v: SAVE_VERSION, characterId: snap.characterId ?? c.H.a.character }, null);
  assert.equal(c.entity.walletGift, 1);
  await packRead();
  await settle();
  const answers = c.H.ws.all('packed').flatMap((/** @type {any} */ x) => x.rs ?? []);
  assert.ok(answers.length >= 4, JSON.stringify(answers));
  assert.deepEqual(answers.filter((/** @type {any} */ r) => r.no), [], 'nothing refused');
  assert.deepEqual(
    [WALLET_TEMPLATE, CARD_BINDER_TEMPLATE, PORTAL_BOOK_TEMPLATE, PORTAL_STONE_TEMPLATE].map(c.count),
    [1, 1, 1, PORTAL_GIFT_STONES],
  );
  assert.ok(c.count(ILIAC_CARD_TEMPLATE) > 0, 'the starter deck kept');
  // the next checkpoint raises the marks, and the home keeps what it took in
  const after = await c.H.checkpoint({ ...c.H.kept(), ...MARKED });
  assert.equal(after.walletGift, 1);
  assert.equal(c.count(WALLET_TEMPLATE), 1);
});

test('gifts, a cheating page under claims on: a second wallet, a gift a newborn never owed, a sword as a wallet, fifty stones and picks for a class without Lockpicking are refused (mutants: a gift spent twice; the piece not the gift\'s; the stones\' count the page\'s)', async (t) => {
  const c = await oldCharacter(t);
  let r = await c.frame({ as: [{ i: hex(1), k: 'gift', pf: 'wallet', it: mintWallet() }] });
  assert.equal(r.rs[0].no, undefined, JSON.stringify(r));
  r = await c.frame({ as: [{ i: hex(2), k: 'gift', pf: 'wallet', it: mintWallet() }] });
  assert.equal(r.rs[0].no, 'spent', 'one wallet a character');
  r = await c.frame({ as: [{ i: hex(3), k: 'gift', pf: 'book', it: { ...mintWallet() } }] });
  assert.equal(r.rs[0].no, 'gift', 'a wallet is no book');
  r = await c.frame({ as: [{ i: hex(4), k: 'gift', pf: 'stones', it: { ...portalStones(1), stackCount: 1 }, n: 50 }] });
  assert.equal(r.rs[0].no, 'source', 'the gift is ten stones');
  assert.equal(r.rs[0].most, PORTAL_GIFT_STONES);
  r = await c.frame({ as: [{ i: hex(5), k: 'gift', pf: 'picks', it: { ...lockpicks(1), stackCount: 1 }, n: LOCKPICK_KIT }] });
  assert.equal(r.rs[0].no, 'gift', 'this class holds no Lockpicking');
  r = await c.frame({ as: [{ i: hex(6), k: 'gift', pf: 'crown', it: mintWallet() }] });
  assert.equal(r.rs[0].no, 'gift', 'no such gift');
  assert.equal(c.count(WALLET_TEMPLATE), 1);
  // the page held to the gift's ten, its stones are given once: asked again they are spent
  r = await c.frame({ as: [{ i: hex(9), k: 'gift', pf: 'stones', it: { ...portalStones(1), stackCount: 1 }, n: 2 * PORTAL_GIFT_STONES }] });
  assert.equal(r.rs[0].no, 'spent');
  // a newborn's save carries every mark: it is owed nothing
  const n = await oldCharacter(t, { ...MARKED });
  r = await n.frame({ as: [{ i: hex(7), k: 'gift', pf: 'wallet', it: mintWallet() }] });
  assert.equal(r.rs[0].no, 'gift', 'a newborn has had its wallet');
  r = await n.frame({ as: [{ i: hex(8), k: 'find', it: mintWallet() }] });
  assert.equal(r.rs[0].no, 'source');
  assert.equal(n.count(WALLET_TEMPLATE), 0);
});
