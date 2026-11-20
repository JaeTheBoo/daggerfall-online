// A home's transfer (crates/dfo-scenerules src/ui/top/home_transfer_window.rs), driven through the real windows:
// each window's lines, and the body each path sends.
import { openHomeTransfer, answerHomeTransfer } from '../../../src/ui/homeTransferWindow.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const run = async (start, steps, answer = { ok: true }) => {
  const wins = [], said = [], sent = [];
  const host = { onlineHomes: { transfer: async (b) => (sent.push(b), answer) } };
  start(host, (s) => said.push(s), (w) => wins.push(w));
  for (const s of steps) {
    const w = wins[wins.length - 1];
    if (w.onSubmit) w.onSubmit(s);
    else await w.options.find((o) => o.code === s).action();
    await new Promise((r) => setTimeout(r, 0));
  }
  return { lines: wins.map((w) => w.lines), said, sent };
};
const word = (code) => `refused:${code}`;
const offerPaths = [
  ['ab', 'Bob12', '500', 'KeyY', 'KeyY', 'KeyY'], [' Carol ', '-5', 'KeyY', 'KeyN', 'KeyY'], ['Dave', 'abc', 'KeyN', 'KeyY'],
  ['Eve', '1e12', 'KeyN', 'KeyY'], ['Frank', '12.9', 'KeyY', 'KeyY', 'Escape'], ['Name-With', 'Gwen', '0', 'KeyN', 'KeyY'],
];
for (const p of offerPaths) c.add('offerPath', [p], await run((h, say, show) => openHomeTransfer(3, 9, h, say, word, null, show), p));
c.add('withdraw', [], await run((h, say, show) => openHomeTransfer(3, 9, h, say, word, 'off1', show), ['KeyW']));
const homes = [{ offer: { id: 'o1', price: 250, keepDecor: true, keepItems: true } }, { offer: { id: 'o2', price: 0 } }, { offer: { id: 'o3', price: '99.7', keepItems: true } }];
for (const home of homes) for (const accept of [true, false]) for (const gold of [null, 100, 1000]) {
  c.add('answer', [home, accept, gold], await run((h, say, show) => answerHomeTransfer(3, 9, home, accept, h, say, word, show, gold == null ? null : { gold }), ['KeyY']));
}
c.add('answer', [{}, true, null], await run((h, say, show) => answerHomeTransfer(3, 9, {}, true, h, say, word, show), []));
c.add('refused', [], await run((h, say, show) => openHomeTransfer(3, 9, h, say, word, 'x', show), ['KeyW'], { ok: false, error: 'not-owner' }));
console.log(`scenerules ui_top_home: ${c.write('ui_top_home.json')} cases`);
