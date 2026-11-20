// The dread as dreadSky.js draws it: its grade (colours over weights), its GLSL, its weight's fade, the red storm's
// strike schedule and a storm ticked over a minute (strikes and thunder, round the eye and round a centre).
import './_worldpins.mjs';
import { f64s } from './_mesh.mjs';

const D = await import('../../../src/world/dreadSky.js');
const { thunderOf } = await import('../../../src/systems/distantStorms.js');

const COLOURS = [[0, 0, 0], [1, 1, 1], [0.2, 0.5, 0.9], [0.9, 0.3, 0.1], [0.4, 0.4, 0.4], [0.05, 0.1, 0.02]];
const WEIGHTS = [0, 0.25, 0.5, 1, 1.5, -1, NaN];

export default async function () {
  const grade = COLOURS.flatMap((c) => WEIGHTS.flatMap((w) => D.dreadGrade(c, w)));
  const ramp = [-1, 0, 0.1, 0.35, 0.5, 0.8, 2, NaN].flatMap((l) => D.dreadRamp(l));
  const fade = [];
  const d = D.createDread();
  d.set({ kind: 'dread' }, { live: true });
  for (let i = 0; i < 20; i++) fade.push(d.tick(1));
  d.set(null, { live: true });
  for (let i = 0; i < 5; i++) fade.push(d.tick(2.5));
  d.set({ kind: 'dread' });
  fade.push(d.weight, d.on ? 1 : 0);
  const strikeRows = (list) => list.flatMap((s) => [s.atMs, s.seed, s.bearing, s.distance, s.kind === 'cg' ? 1 : 0, s.strength]);
  const strikes = [
    strikeRows(D.dreadStrikes(1.7e12, 1.7e12 + 6000, 1)),
    strikeRows(D.dreadStrikes(1.7e12, 1.7e12 + 6e5, 0.6)),
    strikeRows(D.dreadStrikes(5000, 50000, 1, { salt: 0x51ab, near: 100, split: 300, far: 900, nearShare: 0.5 })),
  ].map(f64s);
  const storm = (ring, centre) => {
    const s = D.createDreadStorm(ring);
    const rows = [];
    for (let t = 0; t <= 60000; t += 250) {
      const { strikes, sounds } = s.tick({ sharedMs: 1.7e12 + t, eye: [10, 2, -30], weight: 1, centre });
      for (const b of strikes) rows.push(1, b.x, b.z, b.seed, b.kind === 'cg' ? 1 : 0, b.strength);
      for (const u of sounds) rows.push(2, u.clip, u.volume, u.x, u.z);
    }
    return f64s(rows);
  };
  return {
    grade: f64s(grade),
    ramp: f64s(ramp),
    glsl: D.DREAD_GLSL,
    fade: f64s(fade),
    slots: f64s([0, 1, 2, 1888888888, -5].map(D.slotHash)),
    strikes,
    storm: storm(undefined, null),
    stormRing: storm({ salt: 7, near: 50, split: 200, far: 600 }, [500, 0, 500]),
    thunder: f64s([0, 3999, 4000, 24999, 25000, -5].flatMap((d) => { const t = thunderOf(d); return t ? [t.delay, t.volume, t.clip] : [-1]; })),
    glow: f64s([D.dreadCloudGlow([{ color: D.DREAD_BOLT_COLOR, bright: 0.4 }, { color: [1, 1, 1], bright: 3 }, { color: D.DREAD_BOLT_COLOR, bright: 1.6 }]), D.dreadCloudGlow([])]),
  };
}
