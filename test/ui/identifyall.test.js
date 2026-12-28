// Identify all (src/ui/identifyAll.js): which pieces the press puts on an Identify counter, and the press itself on both
// skins' counters - the whole pack staged at once, one price and one confirm, and the realm's own limits on a lot.
import '../modsOff.js';
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { withDom } from '../invdrag.mjs';
import { identifyAllLot, identifyAllText } from '../../src/ui/identifyAll.js';
import { mountEnhancedTrade } from '../../src/ui/enhanced/enhancedTrade.js';
import { NativeTradeWindow, TRADE_RECTS, IDENTIFY_ALL_KEY } from '../../src/ui/native/nativeTrade.js';
import { calculateItemIdentifyCost, itemIsIdentified } from '../../src/systems/tradeModes.js';
import { setActHome } from '../../src/systems/realmActs.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { SERVICE_PIECES_MOST } from '../../src/net/realm/actKinds.js';
import { DEED_IDENTIFY_MOST } from '../../src/net/gsDeedLaw.js';
import { setSoulHome } from '../../src/systems/soulHome.js';
import { setDeedDoor } from '../../src/systems/deedDoor.js';
import { setServedCasts } from '../../src/systems/servedCasts.js';

const uidOf = (/** @type {number} */ number) => number.toString(16).padStart(16, '0');
let made = 0;
/** An enchanted piece nobody has identified, with an id of its own. */
const unknownPiece = (more = {}) => ({
  group: 'Weapons', templateIndex: 113, material: 1, name: 'Dagger', value: 1000, stackCount: 1, currentCondition: 50, maxCondition: 100,
  enchantments: [{ type: 0, param: 0 }], uid: uidOf(++made), ...more,
});
const unknownRing = () => unknownPiece({ group: 'Jewellery', templateIndex: 133, name: 'Ring', value: 2000 });
const feeOf = (/** @type {any[]} */ pieces) => pieces.reduce((sum, piece) => sum + calculateItemIdentifyCost(piece.value), 0);

/** A counter's hooks over `pack`, and the deals it committed: each pays its price and leaves its pieces known. */
function counterHooks(pack, more = {}) {
  const deals = [];
  let gold = 100000;
  return {
    deals, mode: 'Identify', shelfItems: () => [], packItems: () => pack, entity: { items: pack }, accepts: () => true, enchanted: () => true,
    isEquipped: (item) => item.equipSlot != null,
    priceCtx: () => ({ quality: 10, skills: { mercantile: 50, personality: 50 } }), gold: () => gold,
    rows: (id) => [{ text: `#${id}`, center: true }], weight: () => ({ carriedWeightKg: 0, maxEncumbranceKg: 1e9 }),
    commit: (mode, lot, price) => {
      deals.push({ mode, lot: [...lot], price });
      gold -= price;
      for (const item of lot) item.isIdentified = true;
    },
    icons: { getTexture: async () => ({ recordCount: 0 }), uploadRecord: () => {}, textures: new Map() }, ...more,
  };
}

/** Runs `body` over a mounted enhanced counter: its hooks, its Identify all button and a press by a button's words. */
function withCounter(hooks, body) {
  return withDom((dom) => {
    const host = dom.mk('div');
    dom.body.append(host);
    const view = mountEnhancedTrade(host, hooks);
    const button = () => host.querySelectorAll('.identify-all')[0] ?? null;
    const press = (words) => host.querySelectorAll('.act').find((node) => node.textContent === words && !node.disabled)?.onclick({});
    const done = () => view.unmount();
    try {
      const out = body({ button, press, done });
      if (!out?.then) done();
      return out;
    } catch (e) { done(); throw e; }
  });
}

/** A home that holds every skill and keeps the first `keeps` acts it hears, each answered later, as a real one's is. */
function realmHome(t, keeps = Infinity) {
  const heard = [];
  setActHome({
    act: async (kind, args, settle) => {
      const number = heard.push({ kind, args });
      await null;
      return settle(number > keeps ? { ok: false, why: 'no' } : { ok: true, set: {}, own: { n: number, c: -args.g } }, false);
    },
  }, {});
  holdAllSkills(true);
  t.after(() => { setActHome(null); holdAllSkills(false); });
  return heard;
}
/** Lets every answered act settle. */
const settled = () => new Promise((resolve) => { setTimeout(resolve, 5); });

test('the lot is every unidentified piece of the pack; a known, plain, worn, summoned or quest piece stays (mutants: each guard dropped)', () => {
  const dagger = unknownPiece(), ring = unknownRing();
  const stays = [
    unknownPiece({ isIdentified: true }),
    unknownPiece({ enchantments: [] }),
    unknownPiece({ equipSlot: 0 }),
    unknownPiece({ timeForItemToDisappear: 500 }),
    unknownPiece({ questItem: true, questUID: 7, questSymbol: { name: '_relic_' } }),
  ];
  const isEquipped = (item) => item.equipSlot != null;
  assert.deepEqual(identifyAllLot([stays[0], dagger, ...stays.slice(1), ring], [], { isEquipped }), { toStage: [dagger, ring], count: 2 });
  const already = unknownRing();
  assert.deepEqual(identifyAllLot([dagger], [already, unknownPiece({ isIdentified: true })]), { toStage: [dagger], count: 2 }, 'the unidentified piece already on the counter is one of the lot');
  assert.deepEqual(identifyAllLot(stays, [], { isEquipped }), { toStage: [], count: 0 });
});

test('where the realm identifies the lot, a piece it has no id for stays in the pack, as it would have the whole lot refused; offline it goes (mutant: the id not asked)', (t) => {
  const named = unknownPiece(), unnamed = unknownPiece({ uid: undefined });
  assert.equal(identifyAllLot([named, unnamed], []).count, 2, 'offline');
  realmHome(t);
  assert.deepEqual(identifyAllLot([named, unnamed], []).toStage, [named]);
});

test('a spell\'s pass the server rolls takes named pieces, and no more than its deed names; its own roll takes them all (mutants: the cap; the spell read as the paid service)', (t) => {
  const pack = Array.from({ length: DEED_IDENTIFY_MOST + 3 }, () => unknownPiece());
  const spell = { usingIdentifySpell: true };
  assert.equal(identifyAllLot(pack, [], spell).count, pack.length, 'rolled on the page');
  t.after(() => { setSoulHome(false); setDeedDoor(null); setServedCasts(null); });
  setSoulHome(true);
  setDeedDoor({ live: () => true, send: () => true });
  setServedCasts({});
  assert.equal(identifyAllLot(pack, [], spell).count, DEED_IDENTIFY_MOST);
  assert.equal(identifyAllLot(pack.slice(5), pack.slice(0, 5), spell).count, DEED_IDENTIFY_MOST, 'the pieces on the counter are part of the deed');
  assert.deepEqual(identifyAllLot([unknownPiece({ uid: undefined }), pack[0]], [], spell).toStage, [pack[0]]);
  assert.equal(identifyAllLot(pack, []).count, pack.length, 'the paid service goes in parts, with no such limit');
});

test('the enhanced counter: one press stages every piece and asks one price; Yes identifies them all in one deal (mutants: no confirm; the worn piece taken; the press on other counters)', () => {
  const dagger = unknownPiece(), ring = unknownRing(), known = unknownPiece({ isIdentified: true }), worn = unknownPiece({ equipSlot: 0 });
  const pack = [dagger, known, ring, worn];
  const hooks = counterHooks(pack);
  withCounter(hooks, ({ button, press }) => {
    assert.equal(button().textContent, identifyAllText(2));
    button().onclick({});
    assert.deepEqual(pack, [known, worn], 'the two are on the counter');
    assert.equal(hooks.deals.length, 0, 'nothing is paid before the Yes');
    press('No');
    assert.equal(button().textContent, identifyAllText(2), 'a No leaves them there to ask again');
    button().onclick({});
    press('Yes');
    assert.deepEqual(hooks.deals, [{ mode: 'Identify', lot: [dagger, ring], price: feeOf([dagger, ring]) }]);
    assert.equal(button(), null, 'nothing is left to identify');
  });
  assert.deepEqual(new Set(pack), new Set([dagger, ring, known, worn]), 'closed, the pack has every piece back');
  for (const mode of ['Buy', 'Sell', 'SellMagic', 'Repair']) {
    withCounter(counterHooks([unknownPiece()], { mode, otherItems: () => [] }), ({ button }) => assert.equal(button(), null, mode));
  }
});

test('the enhanced counter: a purse short of the price is told so and pays nothing (mutant: the lot committed at the press)', () => {
  const pack = [unknownPiece(), unknownRing()];
  const hooks = counterHooks(pack, { gold: () => feeOf(pack) - 1 });
  withCounter(hooks, ({ button, press }) => {
    button().onclick({});
    press('Yes');
    assert.equal(hooks.deals.length, 0);
    press('OK');
    press('Clear');
    assert.equal(pack.length, 2, 'Clear puts the lot back');
  });
});

test('online, a lot past one act goes in parts; a part refused leaves the parts before it done, and the counter shows what is left (mutant: a refusal not painted)', async (t) => {
  const heard = realmHome(t, 1);
  const pack = Array.from({ length: SERVICE_PIECES_MOST + 4 }, () => unknownPiece());
  const lot = [...pack];
  const hooks = counterHooks(pack, { say: () => {} });
  await withCounter(hooks, async ({ button, press, done }) => {
    button().onclick({});
    press('Yes');
    await settled();
    assert.deepEqual(heard.map((act) => [act.kind, act.args.u.length]), [['identify', SERVICE_PIECES_MOST], ['identify', 4]]);
    assert.equal(lot.filter(itemIsIdentified).length, SERVICE_PIECES_MOST);
    assert.equal(button().textContent, identifyAllText(4));
    done();
  });
});

test('the Identify spell\'s counter casts on the whole pack at the press, with no price and no confirm', () => {
  const pack = [unknownPiece(), unknownRing()];
  const lot = [...pack];
  const hooks = counterHooks(pack, { usingIdentifySpell: true });
  withCounter(hooks, ({ button }) => {
    button().onclick({});
    assert.deepEqual(hooks.deals, [{ mode: 'Identify', lot, price: 0 }]);
    assert.deepEqual(new Set(pack), new Set(lot), 'the pieces are back in the pack');
  });
});

test('the classic counter: its button over IDENTIFY and its key do the same, and neither does a thing in another mode (mutants: the mode not asked; the lot left in the pack)', () => {
  const [x, y, w, h] = TRADE_RECTS.identifyAll;
  const middle = /** @type {const} */ ([x + w / 2, y + h / 2]);
  const presses = [(window) => window.click(...middle), (window) => window.input(IDENTIFY_ALL_KEY)];
  for (const press of presses) {
    const dagger = unknownPiece(), ring = unknownRing(), known = unknownPiece({ isIdentified: true });
    const pack = [dagger, known, ring];
    const hooks = counterHooks(pack);
    const window = new NativeTradeWindow(hooks);
    press(window);
    assert.deepEqual(window.staged, [dagger, ring]);
    assert.equal(window.box?.buttons, 'YesNo');
    window.input('KeyY');
    assert.deepEqual(hooks.deals, [{ mode: 'Identify', lot: [dagger, ring], price: feeOf([dagger, ring]) }]);
    press(window);
    assert.equal(window.box, null, 'nothing is left to ask for');
    window.dispose();
    assert.equal(pack.length, 3);
    for (const mode of ['Sell', 'Repair']) {
      const otherPack = [unknownPiece()];
      const other = new NativeTradeWindow(counterHooks(otherPack, { mode, otherItems: () => [] }));
      press(other);
      assert.equal(other.box, null, mode);
      assert.equal(otherPack.length, 1, mode);
    }
  }
});
