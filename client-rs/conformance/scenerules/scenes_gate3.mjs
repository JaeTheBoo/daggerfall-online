// The Sundering's Flame on my screen (gate/gate_flame.rs): its names, its blow's gate, and one replayed scenario of its
// frames (blows judged on my feet, the kneels, the risings and the Rejoining said).
import { createGateFlame } from '../../../src/scenes/gate/gateFlame.js';
import { halfName } from '../../../src/world/gate/gateBoss.js';
import { profileOf, COURT_CENTRE } from '../../../src/net/gate/gateBrain.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();

for (const md of [null, ['rime'], ['storm'], ['venom'], ['burning'], ['nonsense']])
  for (const name of ['Lord Ruhn', '', '  Dagon  the  Red ', null, 'Mehrunes' + String.fromCharCode(0xa0) + 'Dagon', 'Lord' + String.fromCharCode(0xfeff) + 'Ruhn', 'Lord' + String.fromCharCode(0x85) + 'Dagon', 'Dagon' + String.fromCharCode(0x2003)])
    for (const b of [0, 1]) {
      const P = profileOf({ md, half: 1, sd: {} });
      c.add('halfName', [b, P.aspect.id, name ?? ''], halfName(b, P, name));
    }

// hit's gate, through a stand-in court: the Flame at the court's centre, my feet inside it or far away
for (const [d, r] of [[5, 0], [0.4, 1], [0.6, 2], [3, 3], [3, 1.5], [3, -1], [NaN, 0], [-2, 0], [1e9, 2]])
  for (const [sh, su] of [[0, 0], [6000, 0], [0, 6000]])
    for (const inCourt of [true, false])
      for (const watching of [false, true])
        for (const over of [false, true]) {
          let sent = null;
          const fl = createGateFlame({
            feet: () => (inCourt ? [COURT_CENTRE[0] + 1, 0, COURT_CENTRE[2] + 1] : [COURT_CENTRE[0] + 400, 0, COURT_CENTRE[2] + 400]),
            send: (h) => ((sent = h.d), true),
            watching: () => watching,
          });
          const s = { md: null, phase: 1, fell: over, wrath: null, sd: { fl: { x: 0, z: 0, yaw: 0, move: null, atk: null, sh, su, sa: 0 }, h: [100, 100], m: 100, kn: [0, 0], rj: 0 } };
          const went = fl.hit(s, { d, r }, 5000);
          c.add('flameBlow', [d, r, 5000, sh, su, inCourt, watching, over], went ? sent : null);
        }

// the frames
const ops = [];
let feet = null,
  hp = 100,
  said = [],
  landed = false;
const fl = createGateFlame({
  feet: () => feet,
  player: () => ({ health: hp }),
  say: (t) => said.push(t),
  land: () => (landed = true),
  bossName: () => 'Lord Ruhn',
});
const frame = (sd, now, { md = null, over = false, f = null, standing = true } = {}) => {
  feet = f;
  hp = standing ? 100 : 0;
  said = [];
  landed = false;
  const s = { md, phase: 1, fell: over, wrath: null, sd: sd && { fl: { x: 0, z: 0, yaw: 0, move: null, atk: sd.atk ?? null, sh: 0, su: 0, sa: 0 }, h: [100, 100], m: 100, kn: sd.kn, rj: sd.rj } };
  fl.frame(s, now);
  ops.push([['frame', sd && { md, atk: sd.atk ?? null, kn: sd.kn, rj: sd.rj }, over, now, f, standing], [said, landed]]);
};
const near = [COURT_CENTRE[0], 0, COURT_CENTRE[2] + 3],
  far = [COURT_CENTRE[0] + 20, 0, COURT_CENTRE[2] - 20];
const atk = (i, a, at, tg = [[0, 3]]) => ({ i, a, at, x: 0, z: 0, yw: 0, tg });
frame(null, 500);
frame({ kn: [0, 0], rj: 0 }, 1000);
frame({ kn: [0, 1500], rj: 0 }, 2000);
frame({ kn: [0, 1500], rj: 0 }, 2100);
frame({ kn: [0, 0], rj: 0 }, 3000);
frame({ kn: [500, 0], rj: 0 }, 4000, { md: ['rime'] });
frame({ kn: [3900, 0], rj: 0 }, 4000, { md: ['storm'] });
frame({ kn: [3900.7, 2.5e9], rj: 0 }, 4100, { md: ['venom'] });
frame({ kn: [0, 0], rj: 5000 }, 5500);
frame({ kn: [0, 0], rj: 5000 }, 5600);
frame({ kn: [0, 0], rj: 1000 }, 9000);
frame({ kn: [7000, 7000], rj: 0 }, 7000, { over: true });
frame({ kn: [7000, 7000], rj: 0 }, 7100);
frame({ kn: [0, 0], rj: 0 }, 7200, { over: true });
frame({ kn: [0, 0], rj: 0 }, 7300);
frame(null, 7400);
frame({ kn: [7000, 0], rj: 0 }, 7500);
// its blows: wait, then judged once; far feet miss; a downed body is not judged; a new blow is judged again
for (const [a, at] of [[0, 9000], [1, 9000], [7, 9000], [4, 9000]]) {
  for (const now of [8000, 8990, 9000, 9100, 9500, 12000]) frame({ kn: [0, 0], rj: 0, atk: atk(at + a, a, at) }, now, { f: near });
  for (const now of [8000, 9000, 9400]) frame({ kn: [0, 0], rj: 0, atk: atk(at + a + 1, a, at) }, now, { f: far });
  frame({ kn: [0, 0], rj: 0, atk: atk(at + a + 2, a, at) }, 9000, { f: near, standing: false });
  frame({ kn: [0, 0], rj: 0, atk: atk(at + a + 2, a, at) }, 9050, { f: null });
  frame({ kn: [0, 0], rj: 0, atk: atk(at + a + 2, a, at) }, 9100, { f: near });
}
fl.reset();
ops.push([['reset'], null]);
frame({ kn: [0, 0], rj: 0, atk: atk(9000, 0, 9000) }, 9200, { f: near, md: ['burning'] });
c.add('flameScenario', [ops], null);
console.log(`scenerules scenes_gate3: ${c.write('scenes_gate3.json')} cases`);
