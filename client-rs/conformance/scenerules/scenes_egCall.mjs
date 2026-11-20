// The Elite Breach's call (elite_gates/eg_call.rs): the prompt's model and the call's portal (one replayed scenario).
import { egCallPromptModel, createEgCallPortal } from '../../../src/scenes/eliteGates/egCall.js';
import { egTimes } from '../../../src/net/eliteGates/egLaw.js';
import { setEventGround } from '../../../src/systems/eventGround.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const op = 100000;
const T = egTimes({ openedAt: op });
const nows = [op, op + 1, T.risenAt - 1, T.risenAt, T.openAt - 1, T.openAt, T.openAt + 1234, T.admitUntil - 1, T.admitUntil, T.lastWordAt, T.lastWordAt + 1];
const cos = [[['me', 1], ['you', 2]], [['you', 2]], [], null, 'nope', [[]], [['me']]];
for (const co of cos)
  for (const me of ['me', '', null])
    for (const now of nows)
      for (const [inSpire, answered, exterior, windowUp, wk] of [
        [false, false, true, false, 0],
        [false, false, false, false, 0],
        [true, false, true, false, 0],
        [false, true, true, false, 0],
        [false, false, true, true, 0],
        [false, false, true, false, op + 5],
      ]) {
        if ((co !== cos[0] || me !== 'me') && (inSpire || answered || windowUp || wk || !exterior)) continue;
        c.add('prompt', [co, op, me, now, inSpire, answered, exterior, windowUp, wk],
          egCallPromptModel({ call: co === 'nope' ? null : { co, op }, me, now, inSpire, answered, exterior, windowUp, wk }));
      }

// the portal: an event's gate's ground never closes it; a hold refuses; it runs out; clear empties it
let clock = 1000;
setEventGround('test', () => [[5, 10, 7]]);
const said = [];
let hold = null;
const p2 = createEgCallPortal({
  now: () => clock,
  onEnter: () => said.push(['entered']),
  onRefused: (h) => said.push(['refused', h]),
  hold: () => hold,
});
const ops = [];
const at = (t) => { clock = t; ops.push([['now', t], null]); };
const tick = (feet, h = null) => {
  hold = h;
  said.length = 0;
  const g = p2.tick(feet);
  ops.push([['tick', feet, h], said[0] ?? (g ? ['entered'] : null)]);
};
const open = (feet, yaw, wall, ground) => {
  const probes = { ...(wall == null ? {} : { wall: () => wall }), ...(ground == null ? {} : { ground: () => ground }) };
  ops.push([['open', feet, yaw, wall, ground], p2.open(feet, yaw, probes)]);
};
open([5, 10, 5], 0, null, 1);
open([5, 10, 5], 0, null, null);
ops.push([['standing'], p2.standing()]);
ops.push([['gates'], p2.gates.map((g) => [g.native, g.dest, g.until])]);
const inn = p2.gates[0].native, out = [inn[0] + 1.2, inn[1], inn[2]];
tick(out);
tick(inn, 'duel');
at(1100); tick(out);
at(1150); tick(inn, 'busy');
at(1200); tick(out);
at(1250); tick(inn);
at(1300); tick(out);
open([0, 0, 0], 1, 0.1, null);
open([0, 0, 0], 1, null, 4);
open([0, 0, 0], 1, 1.5, 0.5);
ops.push([['standing'], p2.standing()]);
ops.push([['clear'], null]);
p2.clear();
ops.push([['standing'], p2.standing()]);
open([1, 2, 3], -2, null, 0.25);
at(40000); tick(out);
ops.push([['standing'], p2.standing()]);
c.add('portalScenario', [ops], null);
console.log(`scenerules scenes_egCall: ${c.write('scenes_egCall.json')} cases`);
