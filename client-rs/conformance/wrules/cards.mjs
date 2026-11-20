// The tables' small rules (cardHand.js dragBet, cardTables.js leavesSeat, cardRegulars.js regularBark, gambitMotion.js's
// piles) and witchesDecor.js's rules (the kit, the step side).
import { dragBet } from '../../../src/world/card/cardHand.js';
import { leavesSeat } from '../../../src/world/card/cardTables.js';
import { regularBark } from '../../../src/world/card/cardRegulars.js';
import { gambitPile, gambitPileStep } from '../../../src/world/gambitMotion.js';
import { witchCulture, witchStepSide, WYRD_SISTER_FLAT } from '../../../src/world/witchesDecor.js';
import { wrulesCases, mulberry32 } from './cases.mjs';

const c = wrulesCases();
const rng = mulberry32(41);
const legals = [null, { call: 20 }, { call: 0 }, { call: 0, raise: { min: 40, max: 200 } }, { call: 20, raise: { min: 40, max: 200 } },
  { call: NaN, raise: { min: 10.5, max: 99 } }, { raise: { min: 40, max: 30 } }];
for (const l of legals) for (const s of [null, 0, 55.7, 1000, 10, NaN, -5]) for (const mine of [0, 20])
  c.add('dragBet', [l, s, mine], dragBet(l, s, mine));
const moves = [null, {}, { forwards: true }, { right: 1 }, { analog: { x: 0.2, y: 0.2 } }, { analog: { x: 0.25, y: 0.2 } }, { analog: { x: NaN, y: 0.4 } }];
for (const m of moves) for (const j of [false, true]) c.add('leavesSeat', [m, j], leavesSeat(m, j));
const events = [{ t: 'act', allIn: true }, { t: 'act', type: 'raise', bet: true, to: 40 }, { t: 'act', type: 'raise', to: 125 },
  { t: 'act', type: 'call' }, { t: 'act', type: 'check' }, { t: 'act', type: 'fold' }, { t: 'act', type: 'post' }, { t: 'won' }, { t: 'leave' }, { t: 'deal' }];
for (const e of events) for (let i = 0; i < 6; i++) { const r = i === 0 ? 0 : i === 5 ? 0.9999 : rng(); c.add('regularBark', [e, r], regularBark(e, r)); }
for (const end of [false, true]) for (const side of [0, 1]) c.add('gambitPile', [end, side], [gambitPile(end, side), gambitPileStep(end, side)]);
for (const cl of [null, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232]) for (const r of [null, -1, 0, 2, 17, 43, 63, 64, 70, 1.5])
  c.add('witchCulture', [cl, r], witchCulture(cl, r));
for (let i = 0; i < 100; i++) { const m = Math.floor(rng() * 2 ** 32), k = Math.floor(rng() * 1e6); c.add('witchStepSide', [m, k], witchStepSide(m, k)); }
c.add('wyrdSister', [], [WYRD_SISTER_FLAT.archive, WYRD_SISTER_FLAT.record]);
console.log(`wrules/cards: ${c.write('cards.json')} cases`);
