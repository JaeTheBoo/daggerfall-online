// The Portal Stone's pool (portal_gates.rs) as one replayed scenario, and the counter's ask (portal_counter in it).
import { createPortalGates } from '../../../src/scenes/portalGates.js';
import { setEventGround } from '../../../src/systems/eventGround.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
let clock = 1000;
let eventFeet = null;
setEventGround('test', () => eventFeet);
let last = null;
const pool = createPortalGates({
  now: () => clock,
  toScene: (p) => [p[0] - 100, p[1], p[2] + 50],
  toWire: (p) => [p[0] + 100, p[1], p[2] - 50],
  destOf: (x, y) => (x >= 0 ? { pixel: { x, y }, name: `P${x}` } : null),
  groundAt: (p) => (p[0] > 0 ? p[1] + 1 : null),
  onEnter: (g) => (last = ['entered', g.id]),
  onRefused: (h, g) => (last = ['refused', h, g.id]),
});
const ops = [];
const op = (o, out) => ops.push([o, out === undefined ? null : out]);
const gates = () => op(['gates'], pool.gates.map((g) => [g.id, g.owner, g.native, g.until, g.was, g.grounded, g.dest]));
const tick = (feet, hold = null) => {
  last = null;
  const g = pool.tick(feet, { hold: () => hold });
  op(['tick', feet, hold], last ?? (g ? ['entered', g.id] : null));
};
const at = (t) => { clock = t; op(['now', t]); };
const rec = (i, p, d, r, a) => ({ i, p, d, r, ...(a ? { a } : {}) });

op(['open', [5, 10, 5], { pixel: { x: 3, y: -4000 }, name: 'Here' }], pool.open([5, 10, 5], { pixel: { x: 3, y: -4000 }, name: 'Here' }).id);
gates();
op(['mine'], pool.mine()?.id ?? null);
op(['wire', [6, 10, 5]], pool.wireRecord([6, 10, 5]));
op(['wire', [60, 10, 5]], pool.wireRecord([60, 10, 5]));
op(['wire', null], pool.wireRecord(null));
// a peer's portals: whole, far, no place, refused, again, a new id while one stands
const from = [0, 10, 0];
for (const [owner, raw, f] of [
  ['p1', rec('abc', [110, 10, -50], [7, 8], 20000), from],
  ['p1', rec('abc', [110, 10, -50], [7, 8], 25000), from],
  ['p1', rec('abc', [110, 10, -50], [7, 8], 5000), from],
  ['p1', rec('xyz', [110, 10, -50], [7, 8], 5000), from],
  ['p2', rec('def', [500, 10, -50], [7, 8], 5000), from],
  ['p3', rec('ghi', [100, 3, -50], [-1, 8], 5000), from],
  ['p4', rec('jkl', [100, 3, -50], [2, 9], 9000, [11, 2, 3]), from],
  ['p5', rec('mno', [100, 3, -50], [2, 9], 9000), null],
  ['p6', { i: 'bad id!', p: [0, 0, 0], d: [1, 1], r: 10 }, from],
]) op(['apply', owner, raw, f], pool.applyOwner(owner, raw, f));
gates();
// steps: outside, then in (entered), held (refused), busy (nothing), a jump forgets
const out = [6.5, 10, 5], inn = [5, 10, 5];
tick([20, 10, 20]);
tick(out);
tick(inn);
at(1100); tick(out);
at(1150); tick(inn, 'duel');
at(1200); tick(out);
at(1250); tick(inn, 'busy');
at(1300); tick(out);
at(1310); tick([10, 11, 5]);
at(1320); tick(inn);
at(1330); tick(out);
at(1600); tick(inn);
at(1610); tick(out);
at(1620); tick([5, 10.5, 5.2]);
gates();
at(1400); op(['forget']); pool.forgetSteps();
tick([5, 10, 5]);
at(2000); tick(null);
gates();
// an event's gate rises beside the peers' portals: they close
op(['event', [[10, 3, 0]]]); eventFeet = [[10, 3, 0]];
at(2100); tick([20, 10, 20]);
gates();
op(['event', null]); eventFeet = null;
op(['apply', 'p7', rec('pqr', [101, 3, -48], [2, 9], 9000), from], pool.applyOwner('p7', rec('pqr', [101, 3, -48], [2, 9], 9000), from));
op(['event', [[1, 3, 2]]]); eventFeet = [[1, 3, 2]];
op(['apply', 'p8', rec('stu', [101, 3, -48], [2, 9], 9000), from], pool.applyOwner('p8', rec('stu', [101, 3, -48], [2, 9], 9000), from));
op(['event', null]); eventFeet = null;
// run out: mine at 31000, a sealing portal takes nobody
op(['open', [5, 10, 5], { pixel: { x: 3, y: 4 }, name: 'Back' }], pool.open([5, 10, 5], { pixel: { x: 3, y: 4 }, name: 'Back' }).id);
at(32000); tick(out);
at(32010); tick(inn);
at(32020); tick(out);
at(62500); tick(out);
at(62600); tick(inn);
at(63000); tick([20, 10, 20]);
gates();
op(['open', [-50, 2, 7], { pixel: { x: 1, y: 1 }, name: 'There', at: [1.234, 2, 3.456] }], pool.open([-50, 2, 7], { pixel: { x: 1, y: 1 }, name: 'There', at: [1.234, 2, 3.456] }).id);
op(['open', [-51, 2, 7], { pixel: { x: 2, y: 1 }, name: 'Again' }], pool.open([-51, 2, 7], { pixel: { x: 2, y: 1 }, name: 'Again' }).id);
op(['wire', [-50, 2, 7]], pool.wireRecord([-50, 2, 7]));
gates();
c.add('portalScenario', [ops], null);
console.log(`scenerules scenes_portal: ${c.write('scenes_portal.json')} cases`);
