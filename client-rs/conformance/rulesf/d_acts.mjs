// herbAct.js and mineAct.js against the Rust (crates/dfo-rulesf systems::herb_act, systems::mine_act): scripted
// frames, the die recorded, each frame's state and the report.
import { createHerbAct, BASKET_SPOTS } from '../../../src/systems/herbAct.js';
import { createMineAct, MINE_POINTS, aimOff } from '../../../src/systems/mineAct.js';
import { rulesfCases, mulberry32, recorder } from './cases.mjs';

const { add, write } = rulesfCases();
const rng = mulberry32(5150);
const pick = (a) => a[Math.floor(rng() * a.length)];
add('consts', [], [BASKET_SPOTS, MINE_POINTS]);
for (const aim of [null, { yaw: 0, pitch: 0 }, { yaw: 3, pitch: -4 }]) for (const p of MINE_POINTS) add('aimOff', [aim, p], aimOff(aim, p));

for (let n = 0; n < 45; n++) {
  const o = { kind: pick(['hand', 'steady', 'basket']), band: pick([0.85, 1, 1.3]), botanist: rng() < 0.3, master: rng() < 0.3,
    gentle: rng() < 0.15, wet: rng() < 0.3 };
  const rec = recorder(n + 1);
  const act = createHerbAct({ ...o, rng: rec.roll });
  const frames = [];
  const out = [];
  let yaw = 0, pitch = 0, x = 0, z = 0;
  for (let f = 0; f < 45; f++) {
    yaw += rng() < 0.1 ? 2 : 0.05; pitch += rng() < 0.05 ? -1 : 0; x += rng() < 0.05 ? 0.1 : 0;
    const input = { held: rng() < 0.97, attack: rng() < 0.2, view: { yaw: yaw % 400 - 20, pitch }, pos: { x, z } };
    const dt = pick([0.05, 0.1, 0.3, 0.016, 'x', -1]);
    if (rng() < 0.01) { act.cancel(); frames.push(['cancel']); }
    else { act.tick(dt, input); frames.push([dt, input]); }
    const s = act.state;
    out.push([s.t, s.done, s.cancelled, s.bruised, s.find, s.spot, s.showing, s.finds, s.gap, s.early, [...s.hits], act.progress]);
  }
  add('herb', [o, frames, rec.rolls], { window: act.state.window, glint: act.state.glint, length: act.state.length, out, report: act.report() });
}
for (let n = 0; n < 45; n++) {
  const o = { tier: pick([1, 2, 3, 5, 6]), band: pick([0.85, 1, 1.3]), master: rng() < 0.3, gentle: rng() < 0.15 };
  const rec = recorder(1000 + n);
  const act = createMineAct({ ...o, rng: rec.roll });
  const frames = [];
  const out = [];
  for (let f = 0; f < 50; f++) {
    const g = act.state.glint >= 0 ? MINE_POINTS[act.state.glint] : [0, 0];
    const aim = rng() < 0.1 ? null : rng() < 0.5 ? { yaw: g[0] + rng() * 2, pitch: g[1] - rng() * 2 } : { yaw: rng() * 14 - 7, pitch: rng() * 8 - 4 };
    const dt = pick([0.05, 0.1, 0.2, 0.016]);
    const attack = rng() < 0.3;
    if (rng() < 0.01) { act.cancel(); frames.push(['cancel']); }
    else { act.tick(dt, { attack, aim }); frames.push([dt, attack, aim]); }
    const s = act.state;
    out.push([s.points, s.strikes, s.glints, s.done, s.cancelled, s.glint, s.glintLeft, s.swing, s.landed, s.last, act.progress, act.swing, act.landsIn]);
  }
  add('mine', [o, frames, rec.rolls], { need: act.state.need, out, report: act.report() });
}
console.log(`rulesf d_acts: ${write('d_acts.json')} cases`);
