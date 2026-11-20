// The captain's tree's cases (crates/dfo-sysb/src/naval/captain_tree.rs): XP, levels, the sky and its stats.
import * as T from '../../../src/systems/naval/captainTree.js';
import { GUNS } from '../../../src/systems/naval/navalShips.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const logs = [
  null, 5, 'x', [], {}, { sunk: { pirate: 3, navy: 1, legend: 1 }, taken: { merchant: 2, ether: 1 }, repelled: 4, claimed: 2 },
  { contracts: { bounty: 2, hunt: 1, x: 'y' }, sailed: 4828 * 7.9, maps: 2, islands: 3, deepest: 4, traded: 799 },
  { contracts: [1, 2, -3], sailed: -5, maps: NaN, traded: Infinity, sunk: { pirate: '3' } }, { sunk: { pirate: 1e6 }, taken: { legend: 1e3 } },
  { repelled: 0.5, claimed: 0.5, sailed: 4827.9 },
];
for (const l of logs) { c.add('captainXpOf', [l], T.captainXpOf(l)); c.add('captainOf', [l], T.captainOf(l)); }
for (const L of [-1, 0, 1, 1.5, 2, 3, 10, 20, 29, 30, 31, NaN]) c.add('xpForLevel', [L], T.xpForLevel(L));
for (const x of [-5, 0, 99, 100, 101, 3363, 11117, 21868, 21869, 1e9, NaN, Infinity]) c.add('levelOf', [x], T.levelOf(x));
for (const l of [-3, 0, 1, 2, 2.9, 30, 31, 99, NaN]) c.add('starPoints', [l], T.starPoints(l));
c.add('stars', [], T.CAPTAIN_STARS);
c.add('edges', [], T.CAPTAIN_EDGES);
for (const s of T.CAPTAIN_STARS) c.add('neighboursOf', [s.id], T.neighboursOf(s.id));
c.add('neighboursOf', ['nope'], T.neighboursOf('nope'));
const ids = T.CAPTAIN_STARS.map((s) => s.id);
const helds = [
  [], ['helm'], ['m_way1', 'm_way2'], ['m_way2', 'm_way1'], ['m_way2'], ['c_rel1', 'c_rel2', 'c_drill', 'c_long', 'c_aim2', 'c_aim1'],
  ['m_way1', 'm_way2', 'm_clean', 'm_quick', 'm_turn1', 'm_oar1'], ['c_shot1', 'c_grape', 'c_hot', 'c_irons', 'c_chain', 'x', 5, 'c_shot1'],
  ids, ['m_hold1', 'm_hold2', 'm_deep', 'm_trade1', 'm_prince', 'm_hull1', 'c_board1', 'c_ram1', 'c_irons', 'c_creed', 'c_board2'], 'm_way1', null,
];
for (const h of helds) {
  for (const p of [Infinity, 0, 1, 3, 10]) c.add('heldStars', [h, p], T.heldStars(h, p));
  c.add('starStats', [h], T.starStats(h));
  for (const id of ['helm', 'm_way1', 'm_way2', 'm_clean', 'm_quick', 'm_wind', 'c_hot', 'c_grape', 'c_creed', 'c_irons', 'm_oak', 'zzz']) {
    for (const p of [0, 2, 29]) c.add('takeable', [h, id, p], T.takeable(h, id, p));
    c.add('takesBack', [h, id], T.takesBack(h, id));
    c.add('refundable', [h, id], T.refundable(h, id));
    c.add('wayTo', [h, id], T.wayTo(h, id));
  }
}
const stats = [T.starStats(ids), T.starStats([]), T.starStats(helds[9]), T.starStats(helds[7])];
const refits = [null, { cargo: 10, speed: 1.2, hull: 1.1, guns: 1 }, { cargo: 0, speed: NaN, hull: 2, guns: 0.5 }];
for (const s of [...stats, null]) {
  for (const k of [...T.CAPTAIN_STATS, 'nope']) c.add('statScale', [s, k], T.statScale(s, k));
  for (const r of refits) c.add('captainRefit', [r, s], T.captainRefit(r, s));
  for (const w of [{ reload: 1, mend: 1, hands: 0 }, { reload: 0.4, mend: 2, hands: 3 }, { reload: 1.3, mend: 0, hands: -5 }]) c.add('captainWorth', [w, s], T.captainWorth(w, s));
  for (const gk of Object.keys(GUNS)) for (const shot of [null, 'round', 'grape', 'chain', 'heated', 'nope']) for (const t of [0, 1.2, 1.9, 2.6, 5]) {
    const g = T.struckGun(gk, GUNS[gk], shot, t, s);
    c.add('struckGun', [gk, shot, t, s], g && [g.speed, g.reload, g.radius, g.hull, g.sail, g.crew, g.fireK ?? null]);
  }
}
console.log(`sysb naval_captain: ${c.write('naval_captain.json')} cases`);
