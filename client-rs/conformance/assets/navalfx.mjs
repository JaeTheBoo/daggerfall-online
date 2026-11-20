// A sea fight's particles (dfo_hosts::naval_fx) against src/systems/naval/navalEffects.js: a scripted fight on a
// seeded random source and a turning wind - every event kind and load, steps past the budget, a shift - with the
// draw list hashed each step and written whole now and then. Read by crates/dfo-hosts/tests/naval_fx.rs.
import { createNavalEffects } from '../../../src/systems/naval/navalEffects.js';

function mulberry32(a) {
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function script(fx, i) {
  const p = [i * 0.5, 1 + (i % 3), -i * 0.25];
  const d = [Math.cos(i * 0.3), 0.1, Math.sin(i * 0.3)];
  const shots = [null, 'grape', 'chain', 'heated'];
  const s = shots[i % 4];
  switch (i % 13) {
    case 0: fx.shotMuzzle(p, d, 1 + (i % 2), s); break;
    case 1: fx.shotSplash(p, i % 2 === 0, s, [0, 1, 2.5, NaN][i % 4]); break;
    case 2: fx.shotHit(p, d, i % 2 === 1, [1, 3, 0][i % 3], s); break;
    case 3: fx.shotTear(p, d, s); break;
    case 4: fx.burn(p, 0.05 + (i % 3) * 0.04); break;
    case 5: fx.glint(p, (i % 5) / 4, 0.05); break;
    case 6: fx.timber(p, 1 + (i % 3)); break;
    case 7: fx.smolder(p, [p[0] + 10, p[1], p[2] + 3], 0.08, 0.9); break;
    case 8: fx.founder(p, 0.1, 6); break;
    case 9: fx.drench(p, [p[0] + 3, p[1], p[2] - 4], (i % 4) / 3); break;
    case 10: fx.blast(p); break;
    case 11: fx.spout(p, true, 2); break;
    default: fx.muzzle(p, [0, 0, 0], 1.5); break;
  }
}

export default function navalfx() {
  const fx = createNavalEffects({ random: mulberry32(7), wind: (() => { let k = 0; return () => [Math.cos(k * 0.1), 0, Math.sin(k++ * 0.1)]; })() });
  const steps = [];
  for (let i = 0; i < 400; i++) {
    for (let e = 0; e < 1 + (i % 4); e++) script(fx, i * 4 + e);
    if (i === 250) fx.offsetAll([5, -1, 2]);
    fx.step([0.016, 0.05, 0.1, 0][i % 4]);
    const list = fx.drawList();
    let sum = 0;
    list.forEach((q, j) => {
      const w = (j % 11) + 1;
      sum += w * (q.pos[0] + 2 * q.pos[1] + 3 * q.pos[2] + q.size + q.color[3] + q.rot + q.aspect);
    });
    steps.push({ i, count: fx.count, sum, kinds: list.map((q) => q.kind[0] + (q.blend === 'add' ? '+' : '') + (q.flat ? '_' : '') + (q.solid ? '#' : '')).join(''), whole: i % 50 === 0 ? JSON.parse(JSON.stringify(list)) : null });
  }
  return { steps };
}
