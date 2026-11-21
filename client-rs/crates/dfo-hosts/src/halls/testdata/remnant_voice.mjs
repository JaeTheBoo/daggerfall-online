// Makes remnant_voice.json from the JS (scenes/superDungeon/sdRemnantVoice.js): a scripted fight, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/remnant_voice.mjs
import { writeFileSync } from 'node:fs';
import { createSdRemnantVoice } from '../../../../../../src/scenes/superDungeon/sdRemnantVoice.js';

const plays = [];
const audio = { play3d: (clip, at, volume, o) => plays.push([clip, o.pitch, volume, o.maxDistance, ...at]) };
let s = null,
  now = 0,
  feet = null;
const voice = createSdRemnantVoice({ audio, link: { state: () => s, now: () => now }, feet: () => feet });
const st = (o) => ({
  fi: 1, s: 0, ph: 1, h: 1000, m: 1000, op: 2000, ou: 0, ec: null, clk: null, pu: 0, pa: 0, ends: 0, ended: 0,
  cx: null, su: 0, stunAt: 0, rk: 0, n: 2, fell: null, lost: 0, heardAt: 0, mk: null,
  rem: { x: 0, z: 8, yw: 0, mv: { x: 0, z: 8, tx: 0, tz: -12, v: 2.6, at: 2500 }, atk: null },
  ...o,
});
// [t, state changes, feet]
const steps = [];
for (let t = 1000; t <= 40000; t += 250) {
  const o = {};
  if (t >= 6000) o.h = 990;
  if (t >= 7000) o.h = 950;
  if (t >= 9000) o.rem = { ...st({}).rem, atk: { b: 0, i: 5, a: 2, at: 11000, x: 0, z: 8, yw: 0, tg: [[0.5, 1]] } };
  if (t >= 12000) o.rem = { ...st({}).rem, atk: { b: 0, i: 6, a: 0, at: 13500, x: 0, z: 8, yw: 0 } };
  if (t >= 15000) o.su = 21000;
  if (t >= 22000) o.ph = 2;
  if (t >= 22000)
    o.ec = [
      { x: -9, z: 2, yw: 0, mv: { x: -9, z: 2, tx: 9, tz: 2, v: 3, at: 22000 }, atk: null, h: t < 30000 ? 100 - (t - 22000) / 100 : 0, m: 100, up: 22000, dn: 30000 },
    ];
  if (t >= 26000) o.ou = 33000;
  if (t >= 32000) o.ph = 3;
  if (t >= 34000) o.h = 150;
  if (t >= 35000) o.clk = { b: 3, i: 9, a: 5, at: 36500 };
  if (t >= 38000) o.fell = { at: 38000, top: [], n: 1 };
  steps.push([t, o]);
}
const frames = [];
for (const [t, o] of steps) {
  now = t;
  s = st(o);
  feet = [25.6, 0, 25.6 + 246 + 1];
  plays.length = 0;
  voice.frame();
  frames.push({ t, s, feet, plays: plays.slice() });
}
writeFileSync(new URL('remnant_voice.json', import.meta.url), JSON.stringify(frames));
