// The sun baby's sky law (dfo_scene::sunbaby) against src/world/sunbabySky.js: the phases over two cycles, the
// fireballs' slots on the shared clock (now's, the epoch's, before it), their falls, a client's rain and its event
// weight, the sun's rise and the land's light under it. Procedural: reads no ARENA2 bytes. Matched by
// crates/dfo-scene/tests/sunbaby.rs.
import { f64s } from './_mesh.mjs';

const W = [-0.5, 0, 0.1, 0.25, 0.5, 0.77, 1, 1.5, NaN];
const EVIL = [0, 0.3, 1];
const ground = (x, z) => (x > 0 ? 3 + 0.01 * x - 0.02 * z : NaN);

export default async function () {
  const S = await import('../../../src/world/sunbabySky.js');
  const phases = [];
  for (let t = -3; t < 340; t += 0.37) {
    const p = S.sunbabyPhase(t);
    phases.push([p.index, p.face, p.evil, p.todd, p.fire]);
  }
  phases.push(['nan', S.sunbabyPhase(NaN).face]);
  const fire = (a, b) => S.sunbabyFireballs(a, b).map((s) => [s.seed, f64s([s.atMs, s.bearing, s.distance, s.az, s.elev])]);
  const windows = [
    [0, 2000],
    [1763600000000, 1763600005000],
    [-3000, -1000],
    [5000, 5000],
    [12345.5, 12999.25],
    [1e15, 1e15 + 3000],
  ].map(([a, b]) => fire(a, b));
  const falls = S.sunbabyFireballs(1763600000000, 1763600009000).flatMap((s) => [
    f64s([...Object.values(S.sunbabyFireball(s, [10, 2, -4])).flat().slice(0, 6)]),
    f64s([...Object.values(S.sunbabyFireball(s, [10, 2, -4], ground)).flat().slice(0, 6)]),
  ]);
  const rain = S.createSunbabyRain();
  const drops = [
    [1000, true],
    [3000, true],
    [3000, true],
    [6000, false],
    [7500, true],
    [2000, true],
    [4500, true],
  ].map(([ms, f]) => f64s(rain.tick({ sharedMs: ms, eye: [0, 1, 0], fire: f }).flatMap((b) => [...b.from, ...b.to, b.seed])));
  const sb = S.createSunbaby();
  const script = [];
  const step = (word, live, ms, dt) => {
    if (word !== undefined) sb.set(word, { live });
    const f = sb.frame(ms);
    script.push([f.face, f.line, sb.tick(dt), sb.on]);
  };
  step(null, false, 0, 1);
  step({ kind: 'sunbaby', at: 1000 }, true, 2000, 1);
  step(undefined, false, 30000, 2.5);
  step(undefined, false, 61500, 3);
  step(undefined, false, 62500, 3);
  step(undefined, false, 107000, 0.5);
  step({ kind: 'dread', at: 5 }, true, 108000, 2);
  step(undefined, false, 140000, 20);
  step({ kind: 'sunbaby', at: 0 }, false, 200000, -1);
  step(undefined, false, 200100, NaN);
  const sun = f64s(W.flatMap((w) => S.sunbabySunDir(w)));
  const rgb = [0.3, 0.95, 0.5];
  const light = W.flatMap((w) =>
    EVIL.map((e) => [
      f64s(S.sunbabyHaze(rgb, w, e)),
      f64s([...S.sunbabyLight(rgb, w, e)]),
      f64s([...S.sunbabyKey(rgb, w, e)]),
      (() => {
        const ws = S.sunbabyWaterSky({ zenith: [0.1, 0.2, 0.3], horizon: [0.6, 0.5, 0.4] }, w, e);
        return f64s([...ws.zenith, ...ws.horizon]);
      })(),
    ]),
  );
  return { cycle: S.SUNBABY_CYCLE_S, phases, windows, falls, drops, script, sun, light };
}
