// src/ai/tactics.js's shown parts: the poise track, the glint, the meter's fill (driven through windupStruck on a
// brain state), the cowardice table and the clock. tests/tactics.rs replays them.
import { setPref } from '../../../src/systems/uiPrefs.js';
import * as T from '../../../src/ai/tactics.js';
import { part, rng } from './enc.mjs';

const P = part('tactics');
const R = rng(99);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
for (let id = -1; id < 200; id++) P.put('coward', [id], T.isCoward(id));
P.put('tact', [], T.TACT);

let now = 100;
T.setTacticsClock(() => now);
const STATES = ['windup', 'staggered', 'overreach', 'wait', 'ring'];
for (let i = 0; i < 1500; i++) {
  const on = R() < 0.85;
  setPref('enhancedAI', on);
  now = 100 + R() * 10;
  const s = R() < 0.05 ? null : { state: R() < 0.5 ? 'windup' : pick(STATES), seen: R() < 0.3 ? null : now - pick([0, 0.1, 0.3, 0.31, 2]) };
  if (s && R() < 0.85) {
    const start = now - R() * 2;
    s.blow = { start, land: start + pick([0.5, 1, 2]), guard: pick(['poise', 'iron']), feint: R() < 0.15,
      color: R() < 0.5 ? [0.1, 0.2, 0.3] : null };
    if (R() < 0.5) s.blow.poise = pick([0, 10, 40, NaN]);
    if (R() < 0.5) s.blow.taken = pick([0, 5, 50]);
  }
  const ai = s ? { _tac: s } : {};
  const reduced = R() < 0.2;
  P.put('show', [on, now, s, reduced], { track: T.poiseTrack(ai), glint: T.foeGlint(ai, now, reduced) ? [...T.foeGlint(ai, now, reduced)] : null });
}
setPref('enhancedAI', true);
// the meter: a wind-up struck by blows until it breaks (the brain then shatters it; the Rust side answers 'full')
for (let i = 0; i < 400; i++) {
  now = 200 + i;
  const ent = { maxHealth: pick([20, 74, 300]), eliteFoe: R() < 0.2 };
  const weight = pick([100, 300, 800, 2000]);
  const guard = R() < 0.15 ? 'iron' : 'poise';
  const ai = { canAct: true, _tac: { state: 'windup', seen: now, blow: { start: now, land: now + 1, guard } } };
  const blows = [];
  for (let k = 0; k < 6; k++) {
    const v = pick([0, -1, 3, 10, 25]);
    const r = T.windupStruck(ai, ent, weight, v);
    blows.push({ v, r });
    if (r !== 'hold') break;
  }
  P.put('meter', [ent, weight, guard], blows);
}
console.log(`actors/tactics: ${P.done()} cases`);
