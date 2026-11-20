// The town watch (systems/town/townWatch.js) against the Rust port: threats, and a frame script with a recorded die.
import * as W from '../../../src/systems/town/townWatch.js';
import { PLAYER_TARGET } from '../../../src/characters/enemy/enemyTargets.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();
const foe = (o = {}, ai = {}, entity = {}) => ({ ai: { isHostile: true, target: { isPlayer: true }, ...ai }, entity: { team: 'Monsters', ...entity }, x: 1, ...o });
const FOES = [
  null, {}, foe(), foe({ dead: true }), foe({ puppet: true }), foe({ ai: null }), foe({ isQuestFoe: true }), foe({}, { isHostile: false }),
  foe({}, {}, { team: 'PlayerAlly' }), foe({}, { target: null }), foe({}, { target: { defender: true } }), foe({}, { target: { defender: true, dead: true } }),
  foe({}, { target: { companion: 0 } }), foe({}, { target: { companion: null } }), foe({}, { target: { civilian: true, entity: { health: 5 } } }),
  foe({}, { target: { civilian: true, entity: { health: 0 } } }), foe({}, { target: { civilian: true } }), foe({ x: -1 }), foe({}, { target: { isPlayer: 1 } }),
];
const rect = (f) => f.x > 0;
for (const f of FOES) {
  add('isTownThreat', [f, true], W.isTownThreat(f, { inTownRect: rect }));
  add('isTownThreat', [f, false], W.isTownThreat(f, {}));
}
add('isTownThreat', [{ ai: { isHostile: true, target: '#player' }, entity: {}, x: 1 }, true], W.isTownThreat({ ai: { isHostile: true, target: PLAYER_TARGET }, entity: {}, x: 1 }, { inTownRect: rect }));

const SCRIPTS = [];
for (let s = 0; s < 12; s++) {
  const steps = [];
  let x = s * 7919 + 1;
  const nx = () => (x = (x * 48271) % 2147483647) / 2147483647;
  for (let k = 0; k < 120; k++) {
    steps.push({
      dt: [0.5, 1, 2, 0.1][Math.floor(nx() * 4)],
      enabled: nx() > 0.1, playerInTown: nx() > 0.15, crime: nx() > 0.95,
      threats: nx() > 0.4 ? Math.floor(nx() * 3) : 0, defenders: nx() > 0.6 ? 1 : 0,
      locationKey: nx() > 0.9 ? 'b' : 'a',
    });
  }
  SCRIPTS.push(steps);
}
SCRIPTS.forEach((steps, i) => {
  const r = recorder(100 + i);
  const w = W.createTownWatch({ rand: r.roll });
  const out = steps.map(({ dt, ...o }) => [w.tick(dt, o), w.countdown, w.waves]);
  add('tick', [r.rolls, steps], out);
});
{
  const r = recorder(7);
  const w = W.createTownWatch({ rand: r.roll });
  const calls = [];
  const guards = { defenderCount: () => 0, summonDefenders: (o) => { calls.push(['summon', o.threats.map((t) => t.x)]); return Promise.resolve(); }, dismissDefenders: () => calls.push(['dismiss']) };
  const foes = [foe({ x: 3 }), foe({ x: -2 }), foe({ x: 4 }, { isHostile: false }), foe({ x: 5 })];
  const out = [];
  for (let k = 0; k < 20; k++) out.push(W.runTownWatchFrame(w, 1, { enabled: true, inTown: k < 15, crime: false, locationKey: 'a', foes, inTownRect: rect, guards, playerFeet: [0, 0, 0], playerFwd: [0, 0, 1] }));
  add('runTownWatchFrame', [r.rolls], [out, calls]);
}
console.log('b_town_watch', write('b_town_watch.json'));
