// Makes sd_fx.json from the JS (scenes/superDungeon/sdFx.js): a scripted fight, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/sd_fx.mjs
import { writeFileSync } from 'node:fs';
import { createSdFx } from '../../../../../../src/scenes/superDungeon/sdFx.js';
import { SD_COURSE } from '../../../../../../src/world/superDungeon/sdSteps.js';

let s = null,
  now = 0,
  feet = null,
  shakes = [],
  arrived = false;
const fx = createSdFx({
  link: { state: () => s, now: () => now },
  feet: () => feet,
  shake: (k) => shakes.push(k),
  arrived: () => (arrived = true),
});
const st = (o) => ({
  fi: 1, s: 0, ph: 1, h: 1000, m: 1000, op: 2000, ou: 0, ec: null, clk: null, pu: 0, pa: 0, ends: 0, ended: 0,
  cx: null, su: 0, stunAt: 0, rk: 0, n: 2, fell: null, lost: 0, heardAt: 0, mk: ['sentinel'],
  rem: { x: 0, z: 8, yw: 0.3, mv: null, atk: null },
  ...o,
});
const atk = (a, at, more = {}) => ({ b: 0, i: a * 10 + at / 1000, a, at, x: 2, z: 3, yw: 0.4, ...more });
const C = SD_COURSE.checkpoints[1];
const frames = [];
for (let t = 0; t <= 30000; t += 250) {
  const o = {};
  if (t >= 3000) o.rem = { x: 0, z: 8, yw: 0.3, mv: null, atk: atk(0, 4000) };
  if (t >= 5000) o.rem = { x: 0, z: 8, yw: 0.3, mv: null, atk: atk(1, 6000) };
  if (t >= 7000) o.rem = { x: 0, z: 8, yw: 0.3, mv: null, atk: atk(2, 8000, { tg: [[1, 2], [-3, 4]] }) };
  if (t >= 9000) o.clk = atk(3, 10000);
  if (t >= 11000) o.clk = atk(4, 12000);
  if (t >= 12500) o.su = 18000;
  if (t >= 13000) o.cx = { i: 1, m: 50, c: [[1, 1, 50], [-1, 2, t >= 14000 ? 0 : 50], [2, -2, 50]] };
  if (t >= 15000) o.cx = null;
  if (t >= 16000) o.h = 150;
  if (t >= 16000)
    o.ec = [
      { x: -9, z: 2, yw: 0, mv: null, atk: null, h: t < 19000 ? 50 : 0, m: 100, up: 16000, dn: 19000 },
      { x: 9, z: 2, yw: 0, mv: null, atk: t >= 17000 ? atk(0, 18000, { b: 2, x: 9, z: 2 }) : null, h: 50, m: 100, up: 16000, dn: 0 },
    ];
  if (t >= 20000) o.clk = atk(5, 21000);
  if (t >= 22000) o.fell = { at: 22000, top: [], n: 1 };
  s = t < 500 ? null : st(o);
  now = t;
  // my feet: on the Threshold at first, then in the arena; once over the void and then on checkpoint B
  if (t < 1000) feet = null;
  else if (t < 2000) feet = [25.6, 0, 25.6 + 2];
  else if (t === 26000) feet = [25.6, -29, 25.6 + 60];
  else if (t === 26250) feet = [25.6 + C.x, C.y, 25.6 + C.z];
  else feet = [25.6 + 3, 0, 25.6 + 246 + 2];
  shakes = [];
  arrived = false;
  fx.frame();
  const got = [
    ...fx.bursts(t).flatMap((b) => [...b.at, b.at0, b.t, b.kind.share, ...b.color, b.floor, ...b.edge]),
    ...fx.lights(t).flatMap((l) => [l.x, l.y, l.z, l.range, ...l.color]),
    ...shakes,
  ];
  frames.push({ t, s, feet, got, arrived });
}
writeFileSync(new URL('sd_fx.json', import.meta.url), JSON.stringify(frames));
