// The weather's laws (crates/dfo-travel: weather_map, weather_field, air, snowpack, weather_front, ow_forecast,
// weather_sim): the real JS run over many inputs, each answer written as [name, args, answer] for tests/weather.rs to
// match bit for bit. The land is a made-up climate pattern both sides compute, out past the Bay as well; the ash zones
// over Red Mountain are the authored biome table (no ARENA2 data), written here as runs the Rust side reads back.
import { travelCases } from './travelCases.mjs';

import * as wm from '../../src/systems/weather/weatherMap.js';
import * as wf from '../../src/systems/weather/weatherField.js';
import * as air from '../../src/systems/weather/airTemperature.js';
import * as sp from '../../src/systems/weather/snowpack.js';
import * as fr from '../../src/systems/weather/weatherFront.js';
import * as ow from '../../src/systems/weather/owForecast.js';
import * as wet from '../../src/systems/weather/wetness.js';
import * as nf from '../../src/systems/weather/nightFog.js';
import * as ws from '../../src/systems/weather/weatherSim.js';
import { metresOfUnits } from '../../src/systems/weather/airGround.js';
import { setSkyCalendar } from '../../src/systems/skyCalendar.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { tamrielBiomeAt, ASH_COUNTRY } from '../../src/world/tamriel/tamrielBiomes.js';

const { add, write } = travelCases();
const N = (x) => x; // numbers go through the case writer's tags

// ---- V8's Math where the weather needs it ----
const mr = seededRng(99);
const mathIn = [0, -0, 1, -1, 0.5, 2, 1e-300, 5e-324, 1e300, NaN, Infinity, -Infinity, 0.999, 1 - 1e-12, 1 + 1e-12];
for (let i = 0; i < 300; i++) mathIn.push(mr() * 4 - 2, mr() * 1e6, mr() ** 8);
for (const x of mathIn) add('math', [x], [Math.log(x), Math.asin(x), Math.acos(x), Math.pow(Math.abs(x), 1.3), Math.pow(Math.abs(x), 1.5), Math.pow(x, 2)]);
add('const', [], [wf.NATIVE_TO_METRES * 32768, air.SEA_LEVEL_M, ASH_COUNTRY.map(([c, a]) => [c, a]), metresOfUnits(1234.5)]);

// ---- the land ----
const CL = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232];
const ASH = { x0: 3720, x1: 4000, y0: -340, y1: 60 };
const mix = (a, b) => {
  let h = Math.imul(a, 374761393) ^ Math.imul(b, 668265263);
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  return (h ^ (h >>> 16)) >>> 0;
};
function climateAt(px, py) {
  if (px >= ASH.x0 && px < ASH.x1 && py >= ASH.y0 && py < ASH.y1) return 226;
  const bay = px >= 0 && py >= 0 && px < 1000 && py < 500;
  if (!bay && px >= 1400 && px < 1800 && py >= -900 && py < -500) return -1;
  const c = CL[mix(Math.floor(px / 40), Math.floor(py / 40)) % 10];
  return !bay && c === 226 ? 230 : c;
}
// the ash zones over the box, as runs [y, x, length, ash]
const runs = [];
for (let y = ASH.y0; y < ASH.y1; y++) {
  let x = ASH.x0;
  while (x < ASH.x1) {
    const a = tamrielBiomeAt(x, y)?.ash ?? 0;
    let n = 1;
    while (x + n < ASH.x1 && (tamrielBiomeAt(x + n, y)?.ash ?? 0) === a) n++;
    if (a > 0) runs.push([y, x, n, a]);
    x += n;
  }
}
add('ashRuns', [], runs);

const TS = wf.NATIVE_TO_METRES * 32768;
const fieldOf = (px, py, dx = 400, dz = 300) => [px * TS + dx, (499 - py) * TS + dz];
const PLACES = [fieldOf(300, 250), fieldOf(120, 60, 10, 700), fieldOf(800, 420), fieldOf(500, -40), fieldOf(3860, -200), fieldOf(1600, -700), fieldOf(6000, 900), fieldOf(-200, 300)];
const MINUTES = [523530.5, 600000, 700123.25, 812345, 1000000];

// ---- the map's law ----
const sum = (s) => [s.id, s.x, s.z, s.r, s.reach, s.env, s.d ?? null, s.bands.flat(), s.clip ? s.clip.slice(0, 3) : null];
const worn = (w) => [w.word, w.intensity, w.raw, w.system?.id ?? null, w.fall.intensity, w.fall.rain, w.fall.thunder, w.fall.snow, w.fall.cover, w.share ?? null];
const born = (b) => [b.id, b.bornX, b.bornZ, b.bornAt, b.core, b.life, [...b.shape], b.rings.flat(), b.strength ?? null, b.ox ?? null, b.oz ?? null];
const T = wm.PRIORITY;

for (const t of T) for (const u of [-0.1, 0, 0.1, 0.2, 0.5, 0.71, 0.75, 0.9, 1, NaN]) add('envelope', [t, u], wm.envelope(wm.SYSTEM_TYPES[t], u));
for (const t of T) add('typeLaw', [t], [wm.coreVolume(t), wm.maxRadius(t), wm.shapeMax(t), wm.searchReach(t, 0), wm.searchReach(t, 40250), wm.meanAreaShare(wm.SYSTEM_TYPES[t])]);
for (const t of ['thunder', 'rain', 'fog', 'cloudy']) for (const s of [0, 2, 3]) add('exposure', [t, s], wm.exposure(t, s));
for (const t of T) for (const s of [0, 2]) for (const h of [0, 4.5, 16, 23.9, -3]) add('diurnal', [t, h, s], wm.diurnal(t, h, s));
for (const c of [...CL, 222, 999]) for (const s of [0, 1, 2, 3]) for (const ash of c === 226 ? [0, 0.15, 0.3, 0.5] : [0]) {
  const law = wm.birthLaw(c, s, ash);
  add('birthLaw', [c, s, ash], law ? [T.map((t) => law.weight[t]), T.map((t) => law.rings[t].flat())] : null);
}
add('ceilings', [], [T.map((t) => wm.typeCeilings()[t]), T.map((t) => [0, 1, 2, 3].map((s) => wm.seasonCeilings()[t][s]))]);
const wr = seededRng(7);
for (let i = 0; i < 40; i++) {
  const x = (wr() - 0.3) * 5e6, z = (wr() - 0.3) * 3e6, m = 500000 + wr() * 600000;
  add('wind', [x, z, m], [wm.windAt(x, z, m), wm.windPath(x, z, m - 700, m)]);
}
for (const id of ['rain:1:2:3:0', 'ashfall:-4:7:100:2', 'snow:0:0:0:0', 'thunder:x']) for (const t of ['rain', 'ashfall', 'snow']) add('strength', [t, id], wm.systemStrength(t, id));

// births and cells in a few nodes
const nodes = [['rain', 0, 0, 400], ['rain', 1, 1, 450], ['snow', 0, 1, 380], ['sandstorm', 2, 3, 900], ['fog', 3, 5, 800], ['ashfall', 39, 13, 1000], ['overcast', -1, 2, 500], ['cloudy', 24, 7, 650], ['thunder', 0, 0, 1]];
for (const [t, gx, gz, gt] of nodes) {
  const bs = wm.birthsIn(t, gx, gz, gt, climateAt);
  add('births', [t, gx, gz, gt], bs.map(born));
  for (const b of bs.slice(0, 2)) add('cells', [t, gx, gz, gt, b.id], wm.cellsOf(b, climateAt).map(born));
}

// the systems, the worn word, the sky, at places and minutes
const groundOff = () => {
  ws.resetWeatherSim();
  ws.setSnowGroundLaw(true);
  ws.setPrecipLaw(false);
  return ws.mapGround(climateAt);
};
for (const sky of [false, true]) {
  setSkyCalendar(sky);
  for (const [x, z] of PLACES) for (const m of sky ? MINUTES.slice(1, 3) : MINUTES) {
    const near = wm.systemsNear(x, z, m, climateAt, 40250);
    const w = wm.weatherAt(x, z, m, climateAt);
    const g = wm.weatherAt(x, z, m, climateAt, { ground: groundOff() });
    const cells = wm.skyCells(near, x, z).sort((a, b) => b.imp - a.imp).slice(0, 6);
    add('near', [sky, x, z, m], [near.length, near.slice(0, 8).map(sum), worn(w), worn(g), wm.approachAt(near, x, z),
      Object.values(wm.fallAmong(near, x, z)), cells.map((c) => [c.id, c.word, c.r, c.imp, c.d, c.near ?? null, c.fall ?? null])]);
  }
  for (const [x, z] of PLACES.slice(0, 5)) {
    const m = MINUTES[2];
    const span = wm.weatherSpan(x, z, m, m + 360, climateAt);
    const f = wm.forecastAt(x, z, m, climateAt, { hours: 6, step: 15, span });
    const g = wm.forecastAt(x, z, m + 7, climateAt, { hours: 3, step: 20, ground: groundOff() });
    add('forecast', [sky, x, z, m], [worn(f.now), f.steps.map((s) => [s.at, s.word, s.intensity]), f.next, worn(g.now), g.steps.map((s) => [s.at, s.word, s.intensity]), g.next,
      worn(wm.weatherAmong(span, m + 100.5)), ow.hereLine(f), ow.hereLine(g, 3)]);
  }
  setSkyCalendar(false);
}
for (const [x, z] of PLACES.slice(0, 2)) for (const dx of [0, 12345.6]) for (const dz of [0, -40000]) {
  add('shape', [x, z, dx, dz], [wm.shapeFactor([0.9, 0.1, -0.2, 0.05, 0.03, -0.04, 0.02], x + dx, z + dz), wm.shapeBound([0.9, 0.1, -0.2, 0.05, 0.03, -0.04, 0.02]), wm.shapeFactor(null, dx, dz)]);
}

// ---- the field ----
const ZW = ['sunny', 'cloudy', 'overcast', 'fog', 'rain', 'thunder', 'snow', 'sandstorm', 'ashfall'];
const zoneWord = (c) => ZW[((c ?? 0) >= 0 ? (c ?? 0) : 0) % 9];
for (const [x, z] of [...PLACES, fieldOf(3860, -150), fieldOf(3800, -260)]) for (const day of [0, 363, 364.5, -2, 10000]) for (const mod of [0, 700.5, 1439]) {
  const f = wf.fieldAt({ day, minuteOfDay: mod, at: [x, z], climateAt, wordOfClimate: zoneWord });
  add('field', [x, z, day, mod], [f.word, f.zoneWord, f.inside ? [f.inside.word, f.inside.d] : null, f.cells.length, f.cells.slice(0, 6).map((c) => [c.x, c.z, c.r, c.word, c.d])]);
}
for (const [x, z] of [[0, 0], [-1, -1], [819.2, 409599], [1e7, -1e7]]) add('pixelOfField', [x, z], [wf.pixelOfField(x, z), wf.fieldOfPixelLocal(3, 4, x, z), wf.pixelLocalOfField(3, 4, x, z), wf.fieldFromNative(x, z), wf.nativeFromField(x, z)]);
for (const day of [0, 1, -1, 365, 1e6, 2.5]) add('drift', [day, 600], wf.driftOfDay(day, 600));
for (const w of ['rain', 'thunder', 'snow', 'sandstorm', 'ashfall', 'fog']) for (const g of [0, -3, 17]) add('candidate', [w, 412, g, -g], wf.cellCandidate(w, 412, g, -g));
for (const w of ['sandstorm', 'ashfall', 'rain']) for (const c of [224, 226, 231]) for (const zw of ['cloudy', 'sunny', 'rain']) add('seats', [w, c, zw], [wf.cellSeats(w, c, zw, 0.3, 0.5), wf.cellSeats(w, c, zw, 0.1, 0.5)]);

// ---- the air ----
const ground = {
  climateAt,
  groundAt: (x, z) => ((Math.floor(x / 4000) * 7 + Math.floor(z / 3000) * 13) % 40) * 45 - 200,
  heatAt: (x) => (x > 3800 * TS && x < 3900 * TS ? 2.5 : 0),
  topAt: (px, py) => 200 + (Math.abs(px * 31 + py * 17) % 50) * 40,
};
air.setAirGround(ground);
air.setAirBiome('jungle', (x) => Math.max(0, 1 - Math.abs(x - 300000) / 50000), air.CLIMATE_AIR[227]);
for (const c of [-50, -1, 0, 1, 2.4, 2.5, 3, NaN, Infinity, -Infinity, 1.25]) add('snowShareOf', [c], air.snowShareOf(c));
for (const [x, z] of PLACES) {
  for (const m of MINUTES) add('spell', [x, z, m], air.spellAt(x, z, m));
  const p = air.airParamsAt(x, z);
  add('airParams', [x, z], [p.mean, p.amp, p.day, p.spell, p.ground, p.row]);
  for (const m of MINUTES.slice(0, 3)) for (const alt of [null, -50, 0, 1500, NaN]) for (const fall of [null, { intensity: 0.7, snow: 0.3, cover: 0.5 }, { intensity: 0.4, snow: true }, { intensity: NaN, snow: 'x', cover: null }]) {
    add('airT', [x, z, alt, m, fall], [air.airTemperature(x, z, alt, m, m + 37, fall), ws.snowShareAt(x, z, m, alt, fall)]);
  }
}
for (const [px, py] of [[0, 0], [100, 100], [-13, 7], [999, 499], [1599, -701], [1600, -700], [1620, -650], [3860, -200], [5000, -3000], [200, -7000]]) {
  const m = air.maritimeAt(px, py), a = air.pixelAir(px, py);
  add('pixelAir', [px, py], [m.share, m.land, a.mean, a.amp, a.day, a.spell, a.row]);
}
for (const s of [-1, 0, 100.5, 1439.9, 518400, 1e6, -7]) add('dayAndHour', [s], air.dayAndHourOf(s));
for (const f of [null, { intensity: 2, snow: -1, cover: 3 }, { intensity: 0.5, snow: true }, { intensity: 0, cover: null }]) add('airFall', [f], air.airFall(f));
for (const t of [0, 1, 5000]) for (const h of [3, 15, 22.5]) for (const cl of [-1, 0, 0.5, 2]) add('seasonDayAir', [t, h, cl], [air.seasonAir(air.CLIMATE_AIR[231], t), air.dayAir(air.CLIMATE_AIR[226], h, cl)]);

// ---- the snowpack ----
for (const s of [-1, 0, 1, 5, 10, 12, NaN]) add('coverOf', [s], sp.coverOf(s));
for (const c of [0.1, 0.5, 0.9, 0.01]) add('sweOfCover', [c], sp.sweOfCover(c));
for (const h of [-1000, -600, 0, 123, 5000, 9000]) add('levels', [h], [sp.levelIndexAbove(h), sp.levelAbove(h), sp.levelAltitude(3)]);
const swes = [[0, 0, 0, 0, 0], [0, 1, 5, 9, 20, 40], [30, 40, 50], [0, 0.5, 2, 4, 6, 8, 9.5, 12]];
for (const s of swes) for (const n of [s.length, 2]) add('snowline', [s, n], sp.snowlineOf(s, [0, 0, 0], n));
for (const line of [[100, 300, 700], [0, 0, 0], [-800, 500, 500]]) for (const h of [-900, 0, 150, 400, 650, 2000]) add('coverAtHeight', [line, h], sp.coverAtHeight(line, h));
for (const f of [null, { rain: 0.5, thunder: 0.2, snow: 0.9 }, { rain: NaN, thunder: 2, snow: -1 }]) add('fallRate', [f], sp.fallRateOf(f));
for (const [A, D, a, b] of [[1, 2, 0, 10], [3, 2, 0, 1], [-3, 2, 0, 1], [0, 2, -5, 20], [1, 0, 0, 2], [-1, -1, 0, 2], [0.5, 3, 2, 2], [1.2, 4, 7.5, 50]]) add('posCos', [A, D, a, b], [sp.positiveCosIntegral(A, D, a, b), sp.cosMinOver(a, b)]);
for (const sky of [false, true]) {
  setSkyCalendar(sky);
  for (const t of [523530, 600000.5, 777777, 288000, 1e6]) add('yearOrigin', [sky, t], sp.yearOriginOf(t));
  const p = air.airParamsAt(...PLACES[0]);
  for (const [t0, t1] of [[600000, 600180], [777600, 777780], [0, 0]]) {
    const a = sp.stepAir(p, ...PLACES[0], t0, t1, { intensity: 0.6, snow: 0.2, cover: 0.8 });
    const floor = sp.stepAirFloor(p, ...PLACES[0], t0, t1);
    const swe = [0, 1, 2, 3, 4, 5].map((k) => k * 3.5);
    const any = sp.stepPack(swe, { ...a, base: a.base - 12 }, 1.1, 3, 6);
    add('stepAir', [sky, t0, t1], [[a.base, a.day, a.th0, a.th1], floor, swe, any]);
  }
  setSkyCalendar(false);
}
for (const [cx, cy] of [[0, 0], [10, 20]]) add('corner', [cx, cy], [sp.cornerField(cx, cy), sp.latticeKey(cx, cy)]);
{
  const lat = new sp.SnowpackLattice({ climateAt, spacing: 2 });
  const t = 700123.25;
  const keys = [[60, 40], [61, 40], [60, 41]];
  const pts = keys.map(([i, j]) => lat.point(i, j, t));
  lat.advance(pts, t);
  add('lattice', [keys, t, lat.indexOf(121.3, 80.9)], [pts.map((p) => [p.i, p.j, p.x, p.z, p.ceil, p.top, p.n, p.step, p.origin, p.empty, [...p.swe], [...p.prev], [...lat.packNow(p, t)]]), lat.stepsRun, lat.stepsSkipped, lat.spinsRun]);
}

// ---- the front, the ground's soak, the fog's light ----
for (const m of ['rain', 'storm', 'snow', 'sand', 'ash', 'none']) for (const u of [-1, 0, 0.3, 0.5, 1, 2, NaN]) add('rollPeak', [m, u], fr.rollPeak(m, u));
for (const t of [0, 13.7, 240, 1e5]) for (const ph of [0, 1.3]) add('wander', [t, ph], fr.wander(t, ph));
const fogA = { mode: 'exp', density: 0.003, start: 0, end: 1000, excludeSky: false }, fogB = { mode: 'exp', density: 0.005, start: 10, end: 800, excludeSky: true }, fogL = { mode: 'linear', density: 0, start: 100, end: 3000, excludeSky: false };
for (const [f, g] of [[fogA, fogB], [fogA, fogL], [null, fogB]]) for (const t of [-1, 0, 0.3, 0.5, 0.7, 1, 2]) add('blendFog', [f, g, t], fr.blendFog(f, g, t));
const rowA = { sun: 1, dim: 1, fog: fogL }, rowB = { sun: 0.45, dim: 0.6, fog: fogA }, rowC = { sun: 0.3, fog: fogB };
for (const [f, g] of [[rowA, rowB], [rowC, rowA], [null, rowB]]) for (const t of [0, 0.4, 1]) add('blendTerms', [f, g, t], fr.blendTerms(f, g, t));
for (const w of ['rain', 'thunder', 'snow', 'ashfall', 'sandstorm', 'fog']) for (const i of [0, 0.05, 0.2, 0.6, 1]) for (const r of [rowB, rowC]) add('fallTerms', [r, i, w], fr.fallTerms(r, i, w, { sun: 0.7, dim: 0.8 }));
for (const [rain, shown] of [[null, 'storm'], [null, 'rain'], [null, 'sand'], [null, null], [0.5, 'rain'], [0.5, 'storm'], [0.001, 'rain'], [0.5, 'ash'], [0, null]]) for (const w of ['rain', 'sunny', 'ashfall']) add('sound', [rain, shown, w], fr.soundWeather({ rain, shown }, w));
for (const s of [null, 0.3]) for (const [w, sys] of [['snow', 'thunder'], ['rain', 'rain'], ['fog', 'fog'], ['snow', 'snow']]) for (const law of [false, true]) {
  ws.setPrecipLaw(law);
  ws.setWeather(sys);
  const rowOf = (x) => ({ rain: rowB, thunder: rowC, snow: { sun: 0.5, dim: 0.7, fog: fogB } }[x] ?? rowA);
  add('phaseTerms', [w, sys, s, law], fr.phaseTerms(rowA, w, rowOf, s));
}
ws.resetWeatherSim();
{
  const script = [
    { weather: 'sunny', arrival: 1, nowMinutes: 1000, tsec: 0, dt: 0 },
    { weather: 'rain', arrival: 0.1, nowMinutes: 1010, tsec: 5, dt: 0.5 },
    { weather: 'rain', arrival: 0.6, nowMinutes: 1050, tsec: 30, dt: 2 },
    { weather: 'rain', arrival: 0.97, nowMinutes: 1100, tsec: 60, dt: 3, peak: 0.8 },
    { weather: 'thunder', arrival: 0.2, nowMinutes: 1200, tsec: 90, dt: 1 },
    { weather: 'thunder', arrival: 0.7, nowMinutes: 1210, tsec: 95, dt: 1 },
    { weather: 'snow', arrival: 0.1, nowMinutes: 1300, tsec: 120, dt: 1 },
    { weather: 'snow', arrival: 0.3, nowMinutes: 1310, tsec: 130, dt: 1 },
    { weather: 'snow', arrival: 0.9, nowMinutes: 1320, tsec: 140, dt: 20 },
    { weather: 'sunny', arrival: 0.3, nowMinutes: 1400, tsec: 150, dt: 1 },
    { weather: 'sunny', arrival: 0.8, nowMinutes: 1450, tsec: 160, dt: 100 },
    { weather: 'sandstorm', arrival: 0.5, nowMinutes: 1500, tsec: 170, dt: 1, jump: true },
    { weather: 'ashfall', arrival: 0.7, nowMinutes: 1600, tsec: 180, dt: 1 },
    { weather: 'rain', arrival: NaN, nowMinutes: NaN, tsec: 190, dt: -1 },
  ];
  for (const law of [false, true]) {
    ws.resetWeatherSim();
    ws.setPrecipLaw(law);
    const front = fr.createWeatherFront({ seed: law ? 11 : 7 });
    for (const step of script) {
      ws.setWeather(step.weather);
      const share = ws.currentSnowShare();
      const s = front.tick(step);
      add('front', [law, law ? 11 : 7, step, ws.systemWordOf(step.weather), share], [s.changed, s.from, s.to, s.t, s.shown, s.kind, s.intensity, s.peak, s.snow, s.rain, s.flakes]);
    }
  }
  ws.resetWeatherSim();
}
for (const [shown, i, s] of [['rain', 0.5, 0.2], ['storm', 2, null], ['snow', 1, 0], ['rain', NaN, NaN], [null, 1, 0]]) add('rainOf', [shown, i, s], wet.rainOf(shown, i, s));
for (const st of [null, { wet: 0.5, puddle: 0.2 }]) for (const [r, dt] of [[0.6, 5], [0, 30], [0.2, -1], [1, NaN], [0.9, 1000]]) add('wetStep', [st, r, dt], wet.wetStep(st, r, dt));
{
  const w = wet.createWetness({ on: () => true });
  for (const f of [{ minutes: 10, shown: 'rain', intensity: 0.6, snow: null, tsec: 1001.5 }, { minutes: 15, shown: 'rain', intensity: 0.6, snow: 0.2, tsec: 3 }, { minutes: 40, shown: null, intensity: 0, tsec: 4 }, { minutes: 20, shown: 'storm', intensity: 1, tsec: 5 }]) add('wetness', [f], [...w.tick(f)]);
}
for (const l of [[0.25, 0.25, 0.25], [1, 1, 1], [0, 0, 0], [0.1, 0.2, 0.5]]) {
  const a = nf.airColor(l);
  add('airColor', [l], [...a]);
  for (const fog of [[0, 0, 0], [0.5, 0.5, 0.5], [0.05, 0.04, 0.09]]) {
    const o = nf.litFog(fog, a);
    add('litFog', [fog, [...a]], o === fog ? null : [...o]);
  }
}

// ---- the overworld's forecast ----
for (const m of [-1, 0, 0.1, 2.5, 7.4, 57.4, 57.5, 89, 150, NaN]) add('eta', [m], ow.etaWords(m));
for (const m of [0, 49, 50, 2400, 9949, 9950, 12345, 1234567, -300, NaN]) add('km', [m], ow.kmWords(m));
const line = [[0, 0], [1000, 0], [1000, 2500], [1000, 2500], [-3000, 9000]];
for (const [step, ahead, max, whole] of [[400, 40000, 101, true], [700, 3000, 5, false], [400, 40000, 3, true], [1000, 2000, 101, true]]) add('samplesAlong', [line, step, ahead, max, whole], ow.samplesAlong(line, step, ahead, max, whole));
add('samplesAlong', [[[0, 0]], 400, 40000, 101, true], ow.samplesAlong([[0, 0]]));
for (const d of [-5, 0, 500, 1000, 3500, 9000, 20000]) add('wayMinute', [line, [0.1, 0.2, 0, 0.05], d], ow.wayMinuteAt(line, [0.1, 0.2, 0, 0.05])(d));
{
  const wordAt = (x, z, at) => ['sunny', 'cloudy', 'rain', 'fog', 'snow', 'thunder'][Math.abs(Math.floor(x / 700) + Math.floor(z / 900) + Math.floor(at / 13)) % 6];
  for (const nowWord of ['sunny', 'rain', 'cloudy']) for (const [step, end] of [[400, true], [2600, false]]) {
    const samples = ow.samplesAlong(line, step, 40000, 101, end);
    const f = ow.routeForecast(samples, { nowWord, now: 100, minuteAt: (d) => 100 + d * 0.01, wordAt });
    const f2 = ow.routeForecast(samples.slice(0, 1).map((s) => ({ ...s, w: nowWord })), { nowWord, now: 100, minuteAt: (d) => 100 + d * 0.01, wordAt });
    add('route', [nowWord, step, end], [f, ow.routeLine(f, 'Daggerfall'), ow.routeLine(f), f2, ow.routeLine(f2, 'Wayrest'), ow.routeLine(f2)]);
  }
}
{
  const p = ow.paceMeter();
  const steps = [[0, 0, 0, 100], [0.5, 10, 0, 100.1], [1, 20, 5, 100.2], [1.2, 25, 5, 100.3], [3, 30, 5, 100.4], [3.5, 40, 5, 100.5], [4, 100000, 5, 100.6], [4.5, 100010, 5, 100.7], [5, 100020, 5, 99], [5.5, 100030, 5, 99.1], [6, 100040, 5, 99.2], [6.5, 100050, 5, 99.3], [7, 100060, 5, 120]];
  for (const s of steps) {
    p.step(...s);
    add('pace', [s], [p.v, p.r, p.minutesFor(1000)]);
  }
}

// ---- the sim's lanes ----
const snap = () => {
  const cells = ws.currentFieldCells();
  const inside = ws.currentFieldCell();
  return [ws.currentWeather(), ws.currentWeatherRaw(), ws.weatherJumpStamp(), ws.weatherCrossingStamp(), ws.weatherArrivalStamp(), ws.weatherSystemStamp(), ws.weatherPhaseFlip(), ws.currentSnowShare(), ws.currentWeatherIntensity(), ws.currentWindApproach(),
    cells.length, cells.slice(0, 4).map((c) => [c.word, c.d, c.r, c.imp ?? null, c.snow ?? null, c.id ?? null]), inside ? [inside.word, inside.d] : null, ws.heardWeather(), ws.heardRainGain(), ws.fallingWeather()];
};
const SCEN = [
  { name: 'classic', shared: false, snowGround: false, field: false, map: false, precip: false, evolve: true },
  { name: 'shared', shared: true, snowGround: true, field: false, map: false, precip: false, evolve: true },
  { name: 'field', shared: true, snowGround: true, field: true, map: false, precip: false, evolve: false },
  { name: 'map', shared: true, snowGround: true, field: true, map: true, precip: false, evolve: true },
  { name: 'law', shared: true, snowGround: true, field: true, map: true, precip: true, evolve: false },
];
for (const sc of SCEN) {
  ws.resetWeatherSim();
  ws.setSharedWeather(sc.shared);
  ws.setSnowGroundLaw(sc.snowGround);
  ws.setWeatherFieldLaw(sc.field);
  ws.setWeatherMapLaw(sc.map);
  ws.setPrecipLaw(sc.precip);
  ws.setWeatherEvolution(sc.evolve);
  const rolls = seededRng(4242);
  const at = (i, alt) => [...PLACES[i], ...(alt == null ? [] : [alt])];
  const ops = [
    ['tick', 523530, 231], ['evolve', 523530], ['field', 523531, 231, at(0), 'live'], ['tick', 523600, 231], ['evolve', 523800], ['tick', 523801, 231],
    ['day', 525000], ['tick', 525100, 226], ['field', 525101, 226, at(0, 350), 'live'], ['field', 525101.5, 226, [PLACES[0][0] + 100, PLACES[0][1]], 'live'],
    ['field', 525140, 226, [PLACES[0][0] + 1500, PLACES[0][1] - 300], 'live'], ['heard', 'rain', 0.4, { intensity: 0.7, snow: 0.2 }], ['indoors', 525200, 231, at(1)],
    ['apply', 230, 526000, at(2)], ['respawn', 527000, 224, at(3)], ['respawn', 527100, 224, at(3)], ['respawn', 527200, 231, null], ['heard', 'snow', 2, null],
    ['apply', 228, 600000, at(4)], ['field', 600000, 226, at(4, 1200), 'live'], ['evolve', 600300], ['tick', 600310, 226], ['respawn', 700000, 226, at(5)],
    ['restore', 'fog'], ['tick', 700100, 226], ['evolve', 700200], ['import', [4, 5, 6, 1, 2, 0]], ['tick', 700300, 229], ['evolve', 700900], ['tick', 700901, 229],
    ['field', 812345, 231, at(6), 'jump'], ['field', 812346, 231, at(6), 'live'], ['apply', 999, 812400, null], ['setWeather', 'thunder'], ['field', 812500, 231, at(7), 'drain'], ['day', 1000000], ['tick', 1000001, 227],
  ];
  for (const op of ops) {
    const [k, ...a] = op;
    let r = null;
    if (k === 'tick') r = ws.tickWeather(a[0], a[1], rolls);
    else if (k === 'evolve') r = ws.evolveClimateWeathers(a[0]);
    else if (k === 'day') r = ws.rollClimateWeathersForDay(a[0], rolls) ?? null;
    else if (k === 'field') r = ws.sampleWeatherField(a[0], a[1], a[2], climateAt, a[3]);
    else if (k === 'indoors') r = ws.sampleWeatherIndoors(a[0], a[1], a[2], climateAt);
    else if (k === 'apply') r = ws.applyClimateWeather(a[0], a[1], a[2], a[2] ? climateAt : null);
    else if (k === 'respawn') r = ws.weatherRespawn(a[0], a[1], rolls, a[2], a[2] ? climateAt : null);
    else if (k === 'restore') r = ws.restoreWeather(a[0]) ?? null;
    else if (k === 'import') r = ws.importClimateWeathers(a[0]);
    else if (k === 'setWeather') r = ws.setWeather(a[0]);
    else if (k === 'heard') r = ws.setHeardWeather(a[0], a[1], a[2]) ?? null;
    add('sim', [sc, op], [r, snap()]);
  }
}
ws.resetWeatherSim();
air.setAirGround(null);
air.setAirBiome('jungle', null);

const n = write('weather.json');
console.log(`travel weather: ${n} cases`);
