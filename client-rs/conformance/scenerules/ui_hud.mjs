// The HUD's rules (crates/dfo-scenerules src/ui/hud): the hurt flicker, the renown bar and the foe bar's clock.
import { HudFlickerController, playerCondition } from '../../../src/ui/hud/hudFlicker.js';
import { renownHudView } from '../../../src/ui/hud/hudRenown.js';
import { markFoeStruck, markFoeThreat, tickFoeTarget, foeTarget, foeTargetRef, clearFoeTarget } from '../../../src/ui/hud/hudFoeTarget.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const [h, m] of [[0, 100], [-1, 100], [10, 100], [19.9, 100], [20, 100], [39, 100], [40, 100], [5, 0], [5, -3], [NaN, 10], [10, NaN]])
  c.add('playerCondition', [h, m], playerCondition(h, m));

// The flicker over a scripted fight, its rolls from a fixed sequence the Rust test replays.
let seed = 12345;
const rolls = [];
const roll = () => {
  seed = (seed * 1103515245 + 12345) % 2147483648;
  const r = seed / 2147483648;
  rolls.push(r);
  return r;
};
const ctl = new HudFlickerController();
const frames = [];
for (let i = 0; i < 400; i++) {
  const health = i < 60 ? 80 : i < 160 ? 30 : i < 300 ? 10 : i < 330 ? 0 : 50;
  const f = { health, maxHealth: 100, healthLost: i % 37 === 0 ? 5 : i % 53 === 0 ? -4 : 0, dt: 0.016 + (i % 5) * 0.004, enabled: i % 97 !== 5, fadeInProgress: i === 200, parentAlpha: i === 250 ? 0.95 : 0 };
  const out = ctl.nextCycle({ ...f, rolls: roll });
  frames.push([f, out && [...out]]);
}
c.add('flicker', [rolls, frames.map((x) => x[0])], frames.map((x) => x[1]));

for (const [l, x, p] of [[1, 0, 0], [1, 5, 0], [2, 0, 0], [2, 40, 30], [3, 100, 1e9], [0, 0, 0], [51, 0, 0], [1.5, 0, 0], [50, 1e9, 0], [5, 3, 0], [5, -1, 0], [5, 1.5, 0], [10, 5000, -3], [10, 5000, NaN], [10, 5000, 7.9]]) {
  c.add('renownHudView', [l, x, p], renownHudView(l, x, p));
}

// The foe bar's clock: a script of struck, threat and tick steps; after each the foe it names and its fade.
const foe = (id, o = {}) => ({ id, entity: { name: `F${id}`, health: 50, maxHealth: 100, ...(o.bout ? { bout: o.bout } : {}) }, dead: false, duel: !!o.duel, ...(o.noEntity ? { entity: null } : {}) });
const foes = [foe(1), foe(2), foe(3, { duel: true }), foe(4, { bout: { chained: false } }), foe(5, { bout: { chained: true } }), foe(6, { noEntity: true })];
const steps = [
  ['threat', 1], ['tick', 1], ['threat', 2], ['tick', 1.5], ['threat', 2], ['struck', 1], ['tick', 0.5], ['threat', 2],
  ['tick', 2.5], ['threat', 2], ['struck', 4], ['threat', 4], ['struck', 6], ['struck', 5], ['tick', 5.9], ['tick', 0.2],
  ['struckOther', 1], ['struck', 3], ['tick', 3], ['threat', 1], ['die', 3], ['threat', 1], ['tick', 0], ['die', 1], ['tick', 0.1],
  ['struck', 2], ['tick', 1], ['clear', 0], ['threat', 5], ['tick', 5.5], ['tick', 1],
];
const seen = [];
for (const [op, a] of steps) {
  const f = foes.find((x) => x.id === a);
  if (op === 'threat') markFoeThreat(f);
  else if (op === 'struck') markFoeStruck(f);
  else if (op === 'struckOther') markFoeStruck(f, { fromPlayer: false });
  else if (op === 'tick') tickFoeTarget(a);
  else if (op === 'die') f.dead = true;
  else clearFoeTarget();
  const ref = foeTargetRef();
  const view = foeTarget();
  seen.push([ref ? foes.find((x) => x.entity === ref).id : null, view && view.fade]);
}
c.add('foeClock', [steps], seen);
for (const args of [[false, null, 30, 100], [false, null, -5, 100], [false, null, 30, 0], [false, null, 0, 0], [true, 0.5, 30, 100], [true, 0, 30, 100], [true, 1.7, 30, 100], [true, NaN, 30, 100], [true, -0.2, 30, 100], [true, 0.25, 0, 0], [false, null, null, 40]]) {
  const [rh, share, health, maxHealth] = args;
  const e = { name: 'X', health: health ?? undefined, maxHealth, relayHealth: rh, relayShare: () => share };
  const f = { entity: e, dead: false };
  clearFoeTarget();
  markFoeThreat(f);
  const v = foeTarget();
  c.add('foeBarHealth', args, v && [v.health, v.maxHealth]);
}
console.log(`scenerules ui_hud: ${c.write('ui_hud.json')} cases`);
