// The wallet (crates/dfo-sysb/src/sw/wallet_item.rs): walletItem.js's contents, weights, ledger and lines, the
// letter's worth, the silver read and the wallet given once.
import * as w from '../../../src/systems/walletItem.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const L = (value, extra = {}) => ({ group: 'UselessItems2', templateIndex: 275, value, ...extra });
const E = (n, extra = {}) => ({ group: 'UselessItems2', templateIndex: 570, stackCount: n, ...extra });
const S = (n, extra = {}) => ({ group: 'UselessItems2', templateIndex: 571, stackCount: n, ...extra });
const packs = [
  [],
  null,
  [L(12500), L('3000'), L(-5), L(1.9), E(3), E(undefined), S(12), S(0), S('2.7'), { group: 'Weapons', templateIndex: 118 }],
  [L(1000, { equipSlot: 3 }), E(1, { equipSlot: null }), S(-4)],
  [{ group: 'UselessItems2', templateIndex: 580 }, L(250000)],
];
const golds = [0, 1234567, -5, '42', NaN, undefined, 99.9];
const silvers = [5, null, false, -3, 1.5, 123456789];
packs.forEach((p, i) =>
  golds.forEach((g, j) =>
    silvers.forEach((s, k) => {
      if ((i + j + k) % 3 && j > 1) return;
      for (const here of [true, false]) {
        const cn = w.walletContents(p, { goldPieces: g }, { silver: s, here });
        c.add('contents', [p, g ?? null, s, here], [{ ...cn, held: cn.held }, w.walletLedger(cn), w.walletLines(cn)]);
      }
    }),
  ),
);
for (const it of [L(12500), L('7'), L(null), E(2), null, {}, L(-9)]) c.add('letter', [it], [w.letterWorthGold(it), w.letterWorthLine(it)]);
for (const kg of [0, 30.9, 1.005, NaN, -2.5, 1e21]) c.add('kg', [kg], w.walletKg(kg));
for (const v of [5, 0, -1, 1.5, null, false, true, '3', 2 ** 53]) {
  w.setWalletSilver(() => v);
  c.add('silver', [v], w.walletSilver());
}
w._resetWalletForTests();
for (const e of [{}, { items: [] }, { items: [{ group: 'UselessItems2', templateIndex: 580 }] }, { items: 'x' }, { walletGift: 1 }, { walletGift: 0.5 }, { walletGift: 2, items: [] }]) {
  const a = structuredClone(e), b = structuredClone(e);
  const n1 = w.giveWallet(a), n2 = w.giveWalletGift(b);
  c.add('give', [e], [n1, a.items.length, n2, b.walletGift ?? null, (b.items ?? []).length]);
}
c.add('card', [], w.WALLET_CARD_LINES);
console.log(`sysb sw_wallet: ${c.write('sw_wallet.json')} cases`);
