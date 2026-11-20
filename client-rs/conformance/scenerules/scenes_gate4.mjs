// The court's ledgers (gate/court_ledger.rs) against createGateCourt: one replayed scenario - heals owed and sent,
// my blows' sequence and their gates, my soul trap and its roll at his fall, and the spoils' burst with no receipt.
import { createGateCourt } from '../../../src/scenes/gate/gateCourt.js';
import { COURT_CENTRE } from '../../../src/net/gate/gateBrain.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
let s = null,
  clock = 1000,
  feet = null,
  watching = false,
  receipt = null;
const out = [];
const base = { hp: 100, max: 100, shieldUntil: 0, stunUntil: 0, x: 0, z: 0, yaw: 0, atk: null, md: null, phase: 1, boss: 0 };
const gc = createGateCourt({
  link: { state: () => s, watching: () => watching, receipt: () => receipt },
  spoils: { spew: (o) => (out.push(['spew', o.day, o.seed]), true), frame() {}, gather() {}, take() {} },
  now: () => clock,
  feet: () => feet,
  player: () => ({ health: 50, maxHealth: 100, level: 10 }),
  say: (t) => out.push(['say', t]),
  send: (h) => (out.push(['send', h]), true),
  sendHeal: (h) => (out.push(['heal', h.h]), true),
  soulTrap: (t) => out.push(['trap', t.chance]),
  takeSpoil: () => { if (!out.some((o) => o[0] === 'take')) out.push(['take']); },
});
const ops = [];
const op = (o, f) => {
  out.length = 0;
  const r = f();
  ops.push([o, [r === undefined ? null : r, [...out]]]);
};
const state = (o) => {
  s = o && { ...base, ...o };
  ops.push([['state', o && { day: s.day, shieldUntil: s.shieldUntil, stunUntil: s.stunUntil, sd: !!s.sd, fell: s.fell?.at ?? null, wrath: s.wrath ?? null, tithe: s.tithe?.c ?? null }], null]);
};
const at = (t) => { clock = t; ops.push([['now', t], null]); };
const stand = (f) => { feet = f; ops.push([['feet', f], null]); };
const watch = (w) => { watching = w; ops.push([['watch', w], null]); };
const frame = () => op(['frame'], () => gc.frame());
const heal = (id, n) => op(['healedBy', id, n], () => gc.healedBy(id, n));
const hit = (d, r) => op(['hit', d, r], () => gc.hit({ d, r }));
const trapped = (chance, rounds) => op(['trapped', chance, rounds], () => gc.trapped({ chance, rounds }));
const trapNow = () => op(['trapNow'], () => gc.trapNow()?.chance ?? null);

const inn = [COURT_CENTRE[0], 0, COURT_CENTRE[2] + 3];
heal('a', 5);
state({ day: 7 });
frame();
heal('a', 2.5); heal('b', 0.5); heal('', 3); heal('c', -1); heal('c', NaN); heal(5, 1);
for (let i = 0; i < 10; i++) heal(`p${i}`, 1.5);
frame();
at(1500); frame();
at(2100); frame();
at(3200); frame();
heal('b', 0.6);
at(4300); frame();
watch(true); heal('z', 3); watch(false);
// blows: no feet, in the court, the ward, the kind, a watcher, two in a frame, the next frame
hit(5, 0);
stand(inn);
hit(5, 0); hit(3.4, 1); hit(0.4, 2); hit(2, 3); hit(2, 1.5); hit(NaN, 0); hit(-3, 0);
frame();
hit(7.5, 0);
state({ day: 7, shieldUntil: 9000 });
hit(7, 0);
state({ day: 7, sd: { fl: { x: 0, z: 0, yaw: 0, move: null, atk: null, sh: 0, su: 0, sa: 0 }, h: [100, 100], m: 100, kn: [0, 0], rj: 0 }, stunUntil: 9000 });
hit(7, 0);
state({ day: 7, stunUntil: 9000 });
hit(7, 0);
watch(true); hit(7, 0); watch(false);
stand([COURT_CENTRE[0] + 300, 0, COURT_CENTRE[2]]);
hit(7, 0);
stand(inn);
// the soul trap
trapNow();
trapped(0.4, 2); trapNow();
trapped(0.9, 5); trapNow();
trapped(NaN, 2); trapped(0.5, 0);
at(4300 + 2 * 5000 + 1); trapNow();
trapped(0.7, 1); trapNow();
// his fall: the trap rolled once, the burst waits for a receipt that never comes
state({ day: 7, fell: { at: 14400 } });
hit(5, 0); trapped(0.5, 3); heal('a', 4);
frame();
at(16200); frame();
at(18500); frame();
at(19000); frame();
// a Tithe-Imp's tithe: taken once a seed, never by a watcher, again for a new seed
state({ day: 7, tithe: { c: 11, at: 19000 } });
frame(); frame();
state({ day: 7, tithe: { c: 12, at: 19000 } });
watch(true); frame(); watch(false);
frame(); frame();
// a new fight: the trap forgotten, a receipt that will not read
state({ day: 8 });
frame();
trapNow();
receipt = 'not.a.receipt';
ops.push([['receipt', receipt], null]);
state({ day: 8, fell: { at: 20000 } });
at(26000); frame();
heal('a', 3);
state(null);
op(['frame'], () => gc.frame());
c.add('courtScenario', [ops], null);
console.log(`scenerules scenes_gate4: ${c.write('scenes_gate4.json')} cases`);
