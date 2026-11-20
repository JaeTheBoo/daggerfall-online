// Makes sd_arena_read.json from the JS (scenes/superDungeon/sdArenaRead.js): scripted fights, never game data.
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/sd_arena_read.mjs
import { writeFileSync } from 'node:fs';
import { sdPerilAt, createSdBeats } from '../../../../../../src/scenes/superDungeon/sdArenaRead.js';

const st = (o) => ({
  fi: 1, s: 0, ph: 1, h: 1000, m: 1000, op: 2000, ou: 0, ec: null, clk: null, pu: 0, pa: 0, ends: 0, ended: 0,
  cx: null, su: 0, stunAt: 0, rk: 0, n: 2, fell: null, lost: 0, heardAt: 0, mk: ['sentinel'],
  rem: { x: 0, z: 8, yw: 0.3, mv: null, atk: null },
  ...o,
});
const atk = (a, at, more = {}) => ({ b: 0, i: a * 10 + at / 1000, a, at, x: 2, z: 3, yw: 0.4, ...more });
const rem = (a) => ({ x: 0, z: 8, yw: 0.3, mv: null, atk: a });
const echo = (a, h = 50) => ({ x: 9, z: 2, yw: 0, mv: null, atk: a, h, m: 100, up: 0, dn: 0 });
const fights = [
  st({ rem: rem(atk(0, 5000)) }),
  st({ rem: rem(atk(0, 5000, { sh: { r: 9, el: 'frost' } })), ph: 2 }),
  st({ rem: rem(atk(1, 5000, { x: 0, z: 8, yw: 2.6, sw: -1 })) }),
  st({ rem: rem(atk(1, 5000, { x: -14, z: -2, yw: 1.2 })) }),
  st({ rem: rem(atk(2, 5000, { tg: [[1, 2], [-3, 4], [6, -5]] })) }),
  st({ rem: rem(atk(0, 6000)), ec: [echo(atk(2, 5000, { b: 1, tg: [[1, 2]] })), echo(atk(0, 5500, { x: -4 }), 0)] }),
  st({ rem: rem(atk(0, 3000)) }),
  st({ rem: rem(atk(0, 5000)), fell: { at: 1, top: [], n: 1 } }),
  st({ rem: rem(atk(3, 5000)) }),
];
const perils = [];
fights.forEach((s, fi) => {
  for (const t of [2900, 3200, 3900, 4000, 4900, 5100, 6500, 8000])
    for (let fx = -12; fx <= 12; fx += 3)
      for (let fz = -12; fz <= 12; fz += 4) {
        const yaw = (fx + fz) % 3 === 0 ? null : fx * 0.1;
        const over = fz === 0 && fx > 0;
        perils.push({ f: fi, t, fx, fz, yaw, over, want: sdPerilAt(s, t, fx, fz, yaw, over) });
      }
});
perils.push({ f: -1, t: 1, fx: 0, fz: 0, yaw: 0, over: false, want: null });

const b = createSdBeats();
const beats = [];
for (let t = 0; t <= 40000; t += 250) {
  const o = { ends: 70000 - (t > 20000 ? 15000 : 0) };
  if (t >= 6000) o.ph = 2;
  if (t >= 12000) o.ph = 3;
  if (t >= 30000) o.fell = { at: 30000, top: [], n: 1 };
  if (t >= 36000) o.fi = 2;
  const s = t < 250 ? null : st({ ...o, mk: t > 1000 ? ['sentinel'] : null });
  const r = b.frame(s, t);
  beats.push({ s, t, beat: r ? [r.kind, r.at, r.until, r.kicker, r.main, r.sub, r.color ?? ''].join('|') : null });
}
writeFileSync(new URL('./sd_arena_read.json', import.meta.url), JSON.stringify({ fights, perils, beats }));
