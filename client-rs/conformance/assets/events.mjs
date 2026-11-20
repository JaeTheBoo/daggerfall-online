// The live events' shows, their drawn half (src/world/newEraEvent.js, src/world/rocketEvent.js): every function swept
// over stage moments, seconds and ages. Numbers are hashed as FNV of their Float64Array (exact to the bit); names,
// indices and cue keys are kept as they are.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const N = await import('../../../src/world/newEraEvent.js');
const R = await import('../../../src/world/rocketEvent.js');

export const ATS = [0, 1700000000123, 1762345678901, -5000, 123456789];
const SECS = [NaN, -3, 0, 2.5, 6, 7.9, 12, 17.99, 18, 19.5, 21, 27, 30, 44, 48, 52, 55, 59, 61.5, 62, 70, 78, 80.3, 85, 96, 101, 106, 130];
const AGES = [NaN, -1, 0, 0.1, 0.25, 1.2, 2, 2.6, 4, 7.5, 15];
const hashed = (xs) => ({ n: xs.length, h: fnv(Float64Array.from(xs)) });
const b = (x) => (x ? 1 : 0);

function weightRun(create, kind, phaseOf, cueOf, cues, done) {
  const w = create(), out = [];
  const A = 1762345678901;
  const step = (sharedMs) => {
    const f = w.frame(sharedMs);
    out.push([f.cue, String(w.tick(0.5))]);
  };
  w.set({ kind, at: A }, { live: true });
  for (const s of [0, 0.5, 1, 7, 7.2, 21, 30, 50, 80, 96, 110]) step(A + s * 1000);
  w.set(null, { live: true });
  step(A + 120000);
  step(A + 121000);
  w.set({ kind, at: A }, { live: false });
  step(A + 5000);
  step(A + 15000);
  return out;
}

export default async function () {
  const ne = {};
  const ph = SECS.map((s) => N.newEraPhase(s));
  ne.phaseNames = ph.map((p) => p.phase);
  ne.phase = hashed(ph.flatMap((p) => [p.t, p.index, p.into, b(p.done), b(p.world), p.crack, p.screenCrack, p.peel, p.white, p.burn, ...p.caption]));
  ne.cues = SECS.map((s) => N.newEraCue(s));
  ne.bearing = hashed(ATS.map((a) => N.newEraBearing(a)));
  ne.plane = hashed(ATS.flatMap((a) => SECS.slice(1).flatMap((s) => { const p = N.newEraPlane(s, a); return [b(p.on), ...p.pos, ...p.forward, ...p.up, ...p.left, p.bank]; })));
  ne.drops = hashed(ATS.flatMap((a) => N.newEraDrops(a).flatMap((d) => [d.index, d.dropAt, d.landAt, d.boomAt, ...d.from, ...d.to, d.dist, d.seed])));
  ne.bomb = hashed([[[0, 400, 0], [100, 0, -300]], [[-50, 420, 900], [-2000, -5, 1200]]].flatMap(([s, e]) => [-0.5, 0, 0.03, 0.5, 1, 2].flatMap((k) => { const r = N.newEraBombAt(s, e, k); return [...r.pos, ...r.dir]; })));
  const drops = N.newEraDrops(ATS[2]);
  ne.flash = hashed([...AGES.map((a) => N.newEraFlashOf(a)), ...SECS.map((s) => N.newEraFlash(drops, s))]);
  ne.shake = hashed(SECS.map((s) => N.newEraShake(s, drops)));
  ne.cloud = hashed(AGES.flatMap((a) => [0, 12345, 4000000000].flatMap((seed) => { const c = N.newEraCloud(a, seed); return [c.length, ...c.flatMap((p) => [...p.at, p.size, p.heat, p.alpha])]; })));
  ne.dome = hashed(AGES.flatMap((a) => [100, 2500].flatMap((d) => { const r = N.newEraDome(a, d); return [r.radius, r.alpha]; })));
  ne.skyCracks = hashed(ATS.flatMap((a) => { const c = N.newEraSkyCracks(a); return [...c.from.flat(), ...c.offset]; }));
  const shards = [0, 1762345, -7].map((s) => N.newEraShards(s));
  ne.shards = hashed(shards.flatMap((list) => list.flatMap((s) => [s.poly.length, ...s.poly.flat(), ...s.centre, s.start, ...s.way, s.delay])));
  ne.peel = hashed(shards[1].flatMap((s) => [-0.2, 0, 0.3, 0.55, 1].map((p) => N.newEraPeelOf(s, p))));
  ne.weight = weightRun(N.createNewEra, 'newera');

  const ro = {};
  const RSECS = [NaN, -1, 0, 3, 6, 7.5, 59.9, 60, 63, 70, 72, 73, 100, 117, 120, 124.99, 125, 131, 250.5, 1000];
  const rp = RSECS.map((s) => R.rocketPhase(s));
  ro.phaseNames = rp.map((p) => p.phase);
  ro.phase = hashed(rp.flatMap((p) => [p.cycle, p.t, p.index, p.rise, p.jet, p.frenzy]));
  ro.cues = RSECS.map((s) => R.rocketCue(s));
  ro.jetScale = hashed([NaN, -1, 0, 0.4, 1, 2].flatMap((j) => [NaN, 0, 0.5, 1].map((f) => R.rocketJetScale(j, f))));
  ro.mounds = hashed([[0, 0], [1234.5, -987.25], [-40000.1, 52011.7], [NaN, 0]].flatMap(([x, z]) => { const m = R.rocketMounds(x, z); return [m.length, ...m.flatMap((q) => [q.x, q.z, q.seed, q.r, q.h, q.jetH, q.flight, q.pulse])]; }));
  const kinds = { great: 0, foal: 1, herd: 2 };
  ro.flights = hashed(ATS.flatMap((a) => [0, 1, 7].flatMap((c) => R.rocketFlights(a, c).flatMap((f) => [kinds[f.kind], f.start, f.s, f.bearing, f.sweep, f.elev, f.len, f.coat, f.seed, f.farts.length, ...f.farts]))));
  const flights = R.rocketFlights(ATS[2], 3);
  ro.horseAt = hashed(flights.flatMap((f) => [0, 0.25, 0.5, 1].flatMap((k) => { const h = R.rocketHorseAt(f, k); return [...h.dir, ...h.forward, ...h.rump]; })));
  ro.sky = hashed([0, 14, 16.2, 25, 31, 40, 80, 100, 117].flatMap((t) => { const s = R.rocketSky(flights, t, [10, 20, -30]); return [s.horses.length, s.puffs.length, ...s.horses.flatMap((h) => [...h.at, ...h.forward, h.len, h.coat, h.gallop]), ...s.puffs.flatMap((p) => [...p.at, p.size, p.fade])]; }));
  ro.weight = weightRun(R.createRocket, 'rocket');
  return { newera: ne, rocket: ro };
}
