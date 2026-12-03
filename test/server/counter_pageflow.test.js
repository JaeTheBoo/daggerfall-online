// A sale as a page plays it, over the page's own gold and pack code (src/systems/gainGate.js, packWatch.js) and a real
// home with a real stock beside it: the trade window writes the price, tells the sold piece and claims the gold in one
// tick, as scenes/worldModes.js does. The home pays the counter's price as it takes the piece, the page's own count
// comes off, and the purse ends at the price with nothing left waiting. Each purse the player could see is kept, so
// the test says how the gold stood between the frames. A piece sold where no counter ever stood is not sold: the
// home keeps it, the page puts it back in the pack, and no gold is left on the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const SMITH = `interior:m233992630.${266 + 3 * 0x1000000}`;
const tick = () => new Promise((r) => setTimeout(r, 0));

test('a sale played through the page: paid at once at the counter\'s price, the page\'s count off, and no claim left waiting, in the shop and a step outside it; with no counter the piece comes back', { skip, timeout: 120_000 }, async () => {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const red = await import('../../tools/lib/redHome.mjs');
  const { counterPriceOf, COUNTER_QUALITY_MID, COUNTER_INDEX_MID } = await import('../../src/systems/counterPrice.js');
  const { stacks } = await import('../../src/net/realm/pieceBook.js');
  const { placeChange, countGold } = await import('../../src/net/realm/homeChange.js');
  const { SKILLS } = await import('../../src/systems/skills.js');
  const { addGold } = await import('../../src/systems/court.js');
  const { setGainHome, gainPending, goldPlaced } = await import('../../src/systems/gainGate.js');
  const { setPackHome, packSold, packTold } = await import('../../src/systems/packWatch.js');
  const realm = await red.openRealm({ arena2: /** @type {string} */ (ARENA2), settings: { ...red.PTR, stockLaw: 'buys,sales' } });
  try {
    for (const where of ['shop', 'outside', 'nowhere']) {
      const outside = where === 'outside';
      const x = await realm.character({ gold: 1000 });
      await x.seat(where === 'nowhere' ? 'world:6,9' : SMITH);
      const H = x.H;
      const entity = /** @type {any} */ (x.save());
      const total = () => countGold(entity).c + countGold(entity).p;
      /** @type {number[]} every purse the player could see, in order */
      const seen = [total()];
      const look = () => {
        if (seen.at(-1) !== total()) seen.push(total());
      };
      // the page's session: each frame the home sends is read in order, a told change placed as realmHome.js does
      let ca = Math.max(0, ...H.ws.all('own').map((/** @type {any} */ f) => f.n), H.ws.last('ready')?.tn ?? 0);
      /** @type {Map<number, (f: any) => void>} */
      const waits = new Map();
      const push = H.ws.send;
      H.ws.send = (/** @type {string} */ s) => {
        push(s);
        const f = JSON.parse(s);
        const own = f.t === 'own' ? f : f.own;
        if (own && Number.isSafeInteger(own.n) && own.n > ca) {
          placeChange(entity, own);
          goldPlaced((own.c ?? 0) + (own.p ?? 0));
          packTold();
          ca = own.n;
          look();
        }
        if (Number.isSafeInteger(f.q)) waits.get(f.q)?.(f);
      };
      let q = 9000;
      const asked = (/** @type {any} */ frame) =>
        new Promise((resolve) => {
          waits.set(frame.q, resolve);
          void H.send(frame);
        });
      /** @type {string[]} the frames the page sent, in order */
      const sent = [];
      const session = {
        gain: async (/** @type {any[]} */ cs, sp = 0) => {
          sent.push('gain');
          const f = /** @type {any} */ (await asked({ t: 'gain', q: ++q, cs, ...(sp > 0 ? { sp } : {}) }));
          return f.ok ? { ok: true, rs: f.rs } : { ok: false, why: f.why };
        },
        pack: async (/** @type {any} */ asks) => {
          sent.push('pack');
          const f = /** @type {any} */ (await asked({ t: 'pack', q: ++q, n: 0, ...asks }));
          return f.ok === true ? { ok: true, rs: f.rs ?? [], us: f.us ?? [], ws: f.ws ?? [], un: f.un ?? [] } : { ok: false, why: f.why ?? 'refused' };
        },
      };
      /** @type {(() => void)[]} what the gold's gate set aside to ask again */
      const again = [];
      setGainHome(session, entity, { later: (/** @type {() => void} */ fn) => again.push(fn) });
      setPackHome(session, entity, { later: () => {} });
      try {
        const it = entity.items.find((/** @type {any} */ p) => p.group === 'Weapons' && !stacks(p));
        const price = counterPriceOf('Sell', it, { quality: COUNTER_QUALITY_MID, priceAdjustment: COUNTER_INDEX_MID, mercantile: entity.skills?.[SKILLS.Mercantile] ?? 0, personality: entity.stats?.personality ?? 50 });
        assert.ok(price > 0, 'a counter pays for the piece (guard)');
        const before = { page: total(), home: x.held().gold };
        const lines = x.lines();
        // the seller is out of the door before the home hears of the sale
        if (outside) await x.seat(SMITH, false);
        if (outside) await x.seat('world:6,9');
        // the trade window's own three steps, in one tick
        addGold(entity, price, 'sale');
        entity.items.splice(entity.items.indexOf(it), 1);
        packSold(it, 1);
        look();
        assert.equal(total(), before.page + price, 'the gold shows at once');
        for (let n = 0; n < 200 && (gainPending(entity) > 0 || sent.length < 2 || waits.size < 2); n++) await tick();
        for (let n = 0; n < 20; n++) await tick();
        look();
        if (where === 'nowhere') {
          assert.equal(total(), before.page, 'no counter: the page keeps no gold of its own');
          assert.equal(x.held().gold, before.home, 'and the home paid none');
          assert.ok(entity.items.includes(it), 'the piece is back in the pack');
          assert.ok(x.save().items.some((/** @type {any} */ p) => p.uid === it.uid), 'as the home still holds it');
          assert.deepEqual(x.gains(lines).filter((/** @type {string} */ l) => l.includes('sale:')), ['gains: on sale: 1 sold piece not taken, no counter where it stood']);
          assert.equal(gainPending(entity), 0, 'no claim waits');
          assert.equal(again.length, 0, 'and none is asked again later');
          console.log(`sale page flow (no counter): sent ${sent.join(', ')}; the purse stood at ${seen.map((g) => g - before.page).join(' -> ')} over its start, the piece back in the pack`);
          continue;
        }
        assert.equal(total(), before.page + price, 'the purse ends at the counter\'s price');
        assert.equal(x.held().gold, before.home + price, 'and the home holds the same');
        assert.equal(gainPending(entity), 0, 'no claim waits');
        assert.equal(again.length, 0, 'and none is asked again later');
        assert.ok(!x.save().items.some((/** @type {any} */ p) => p.uid === it.uid), 'the piece is the counter\'s');
        assert.deepEqual(x.gains(lines).filter((/** @type {string} */ l) => /wait|not taken/.test(l)), [], 'the home said no wait and left no piece');
        // what the player could see between the frames: never less than before the sale, never more than twice the price
        assert.ok(seen.every((g) => g >= before.page && g <= before.page + 2 * price), JSON.stringify(seen));
        console.log(`sale page flow${outside ? ' (outside)' : ''}: sent ${sent.join(', ')}; the purse stood at ${seen.map((g) => g - before.page).join(' -> ')} over its start, the price ${price}`);
      } finally {
        setGainHome(null);
        setPackHome(null);
        H.ws.send = push;
      }
    }
  } finally {
    realm.release();
  }
});
