// The Unmoored Steps' frame (src/scenes/superDungeon/sdSteps.js createSdSteps ride, sdBreathBand) against the Rust
// (crates/dfo-rulesi sd_steps_ride). The real host runs with no renderer and no audio: its collider's buckets (each
// step's place getter) and the body's carry and move are recorded each frame.
import { createSdSteps, sdBreathBand, sdStepKey } from '../../../src/scenes/superDungeon/sdSteps.js';
import { SD_COURSE } from '../../../src/world/superDungeon/sdSteps.js';
import { rulesiCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesiCases();
const rng = mulberry32(33);
const snap = (v) => JSON.parse(JSON.stringify(v));

for (const [ci, course] of [SD_COURSE, snap(SD_COURSE)].entries()) {
  const hour = ci === 0;
  add('band', [snap(course), hour], sdBreathBand(course));
  for (let run = 0; run < 6; run++) {
    const host = createSdSteps({ renderer: null, audio: null, course });
    const getters = new Map();
    host.stand({ dynamicDraws: [], collider: { addMesh: (key, _p, _i, _m, get) => { if (get) getters.set(key, get); } } });
    const frames = [];
    const out = [];
    let t = 100 + rng() * 50;
    let stand = Math.floor(rng() * course.steps.length);
    for (let f = 0; f < 90; f++) {
      const dt = [1 / 30, 1 / 60, 0.25, 0][Math.floor(rng() * 4)];
      t += dt;
      if (rng() < 0.08) stand = Math.floor(rng() * course.steps.length);
      const s = course.steps[stand];
      const T = getters.get(sdStepKey(s.i))();
      const mode = rng();
      const grounded = mode < 0.75;
      const key = mode < 0.6 ? sdStepKey(s.i) : mode < 0.7 ? 'other' : null;
      const pos = mode > 0.95 ? [25.6 + (rng() - 0.5) * 8, -31, 25.6 + s.z] : [T[0] + (rng() - 0.5), Math.max(T[1], 0), 25.6 + s.z + (rng() - 0.5)];
      const live = rng() < 0.9;
      const body = { grounded, jumping: rng() < 0.1, groundKey: key, pos, height: 1.8 };
      const rec = { carry: null, move: null };
      body.carryBy = (dx, dy, dz) => { rec.carry = [dx, dy, dz]; };
      body.collider = { move: (_p, dx, dy, dz, _h, up) => { rec.move = [dx, dy, dz, up]; } };
      const none = rng() < 0.03;
      const frame = { t, dt, live, body: none ? null : { grounded, jumping: body.jumping, groundKey: key, pos } };
      const ret = host.ride(t, dt, none ? null : body, live);
      if (ret === undefined) throw new Error('ride');
      frames.push(frame);
      out.push(snap({ ret, ...rec, T: f % 15 === 0 ? course.steps.map((x) => getters.get(sdStepKey(x.i))()) : null }));
    }
    add('ride', [snap(course), hour, frames], out);
  }
}
for (const i of [0, 7, 22.5]) add('stepKey', [i], sdStepKey(i));
console.log(`c_steps: ${write('c_steps.json')} cases`);
