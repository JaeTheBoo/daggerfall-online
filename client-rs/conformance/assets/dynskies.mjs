// Dynamic Skies against the JS: src/systems/dynamicSkies/dynamicSkiesRuntime.js (and dynamicSkies.js under it) over a
// scripted day: the weather changing (Thunder through a door and back, a word the mod does not know, jumps), the
// minutes and the classic clock advancing, ambient effects rolling the lightning, and the moons. Reads the vendored
// presets, not ARENA2. Read by crates/dfo-render/tests/dynskies.rs.
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const R = await import('../../../src/systems/dynamicSkies/dynamicSkiesRuntime.js');
const D = await import('../../../src/systems/dynamicSkies/dynamicSkies.js');

const vendor = join(dirname(fileURLToPath(import.meta.url)), '../../../vendor/dynamic-skies');

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function readDir(sub) {
  const out = {};
  for (const f of readdirSync(join(vendor, sub))) {
    if (f.endsWith('.json')) out[f.slice(0, -5)] = readFileSync(join(vendor, sub, f), 'utf8');
  }
  return out;
}

const assets = {
  presets: readDir('SkyboxSettings'),
  fogPresets: readDir('FogSettings'),
  lightCurve: readFileSync(join(vendor, 'LightCurveSettings/LightCurve.json'), 'utf8'),
};

// the frame's weather word by frame index; 'blizzard' is a word the mod has no preset for
function weatherAt(i) {
  if (i < 20) return 'sunny';
  if (i < 40) return 'cloudy';
  if (i < 90) return 'thunder';
  if (i < 110) return 'rainy';
  if (i < 125) return 'snow';
  if (i < 140) return 'fog';
  if (i < 155) return 'sandstorm';
  if (i < 165) return 'blizzard';
  if (i < 175) return 'ashfall';
  return 'overcast';
}

const BASE_CLASSIC = 209433600 + 400 * 518400 + 17 * 1440;

function day() {
  const sky = new R.DynamicSkies(assets, {}, rng(20261120), { classicMinutes: BASE_CLASSIC });
  const init = { mat: { ...sky.mat }, phases: sky.phases, fog: sky.fogSettings, pendingWindDirection: sky.pendingWindDirection };
  const frames = [];
  let seconds = 3;
  for (let i = 0; i < 200; i++) {
    const ev = {};
    // the doors, jumps and effects, before the frame
    if (i === 60 || i === 100) sky.setInside(true), (ev.inside = true);
    if (i === 66 || i === 104) sky.setInside(false), (ev.inside = false);
    if (i === 150) sky.weatherJump(undefined), (ev.jump = null);
    if (i === 180) sky.weatherJump('rainy'), (ev.jump = 'rainy');
    const pos = i % 9 === 4 ? null : [i * 1.5 - 40, 3 + (i % 5), 200 - i * 0.75];
    if (i % 3 === 0 && pos) {
      ev.ambient = { pos, storm: i % 6 !== 3, hit: sky.onAmbientEffect(pos, i % 6 !== 3) ?? false };
    }
    const dt = i % 23 === 7 ? 1.4 : 0.05 + (i % 4) * 0.07;
    seconds += i === 62 || i === 102 ? 4.5 : dt;
    const minuteOfDay = 200 + i * 7.3 + (i > 120 ? -1440 : 0);
    const frame = {
      minuteOfDay,
      classicMinutes: BASE_CLASSIC + Math.floor(minuteOfDay) + (i > 120 ? 1440 : 0),
      weather: weatherAt(i),
      seconds,
      dt,
      weatherScale: 0.5 + (i % 7) * 0.1,
      playerPos: pos,
    };
    const out = sky.tick(frame);
    frames.push({
      frame,
      ev,
      mat: { ...out.mat },
      sunDir: out.sunDir,
      lightColor: out.lightColor,
      clearColor: out.clearColor,
      fogColor: out.fogColor,
      weather: out.weather,
      phases: out.phases,
      lightning: sky.lightningLight,
      subscriptions: sky.lightningSubscriptions,
      dayPart: sky.currentDayPart,
      dayTime: sky.dayTime,
      hour: sky.hour,
      minutes: sky.minutes,
      pendingWindDirection: sky.pendingWindDirection,
      fogRow: sky.fogSettingsFor(out.weather),
      masser: sky.moonDirection('Moon'),
      secunda: sky.moonDirection('Secunda'),
    });
  }
  return { init, frames };
}

// a second sky with the sliders moved and no clock at Init
function settings() {
  const s = { densitySetting: 3.7, ActivatePixelSnow: true, MinParticleSize: 150, MaxParticleSize: 420, MaxParticles: 7.5 };
  const sky = new R.DynamicSkies(assets, s, rng(7), {});
  return { settings: s, fog: sky.fogSettings, pixelSnow: sky.pixelSnow, mat: { ...sky.mat }, phases: sky.phases };
}

function pure() {
  const hours = [];
  for (let h = -1; h <= 25; h += 0.5) hours.push({ h, part: D.dayPartOfHour(h) });
  const sun = [-30, 0, 359.9, 360, 361.5, 720, 1079, 1080, 1439.99, 1500, 2000].map((m) => ({
    m,
    dir: D.sunLightDirection(m),
    t: D.sunCurveTime(m),
    world: D.worldTimeSeconds(m),
  }));
  const smooth = [
    [0, 1, -0.5],
    [0.2, 0, 0.3],
    [1, 0, 0.75],
    [3, 0, 1.4],
  ].map(([a, b, t]) => ({ a, b, t, v: D.mathfSmoothStep(a, b, t) }));
  const colors = ['#FFAA00', '#ffaa0080', 'FFAA00', '#abc', '#12345', null, '#GG0000'].map((s) => ({ s, c: D.parseHtmlColor(s) ?? null }));
  return { hours, sun, smooth, colors };
}

export default async function () {
  return { day: day(), settings: settings(), pure: pure() };
}
