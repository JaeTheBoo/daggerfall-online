// Dynamic Skies' data and pure rules (crates/dfo-travel/src/skies.rs): the real JS run over the vendored presets and
// many inputs, each answer written as [name, args, answer] for tests/skies.rs to match bit for bit. Preset texts go in
// the args; the material cases name a preset and the Rust test reads the same vendored file.
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import { travelCases } from './travelCases.mjs';

import * as ds from '../../src/systems/dynamicSkies/dynamicSkies.js';
import { dateFromClassicMinutes } from '../../src/systems/gameDate.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const { add, write } = travelCases();
const here = dirname(fileURLToPath(import.meta.url));
const VENDOR = join(here, '../../vendor/dynamic-skies');
const read = (dir, name) => readFileSync(join(VENDOR, dir, `${name}.json`), 'utf8');
const names = (dir, ext) =>
  readdirSync(join(VENDOR, dir))
    .filter((n) => n.endsWith(ext))
    .map((n) => n.slice(0, -ext.length))
    .sort();
const SKIES = names('SkyboxSettings', '.json');
const FOGS = names('FogSettings', '.json');
const fogTexts = Object.fromEntries(FOGS.map((n) => [n, read('FogSettings', n)]));
const curveText = read('LightCurveSettings', 'LightCurve');
const tryIt = (fn) => {
  try {
    return fn();
  } catch {
    return { throws: true };
  }
};
const rng = seededRng(4711);

// ---- the constants ----
add('const', [], {
  mod: ds.DYNAMIC_SKIES_MOD,
  weatherPreset: ds.WEATHER_PRESET,
  fogPresetForWeather: ds.FOG_PRESET_FOR_WEATHER,
  timescale: ds.TIMESCALE_FACTOR,
  fogModes: ds.UNITY_FOG_MODES,
  materialDefaults: ds.MATERIAL_DEFAULTS,
  textureSlots: ds.TEXTURE_SLOTS,
  textureImports: ds.TEXTURE_IMPORTS,
  slotDefaultTexel: ds.SLOT_DEFAULT_TEXEL,
  dayParts: ds.DAY_PARTS,
  lunarPhaseX: ds.LUNAR_PHASE_X,
  fogInterval: ds.FOG_COLOR_INTERVAL_SECONDS,
  maxDelta: ds.MAX_DELTA_SECONDS,
  // dynamicSkiesAssets.js builds this from Vite's glob, empty under node: the same sort over the vendored files.
  textures: names('Textures', '.png'),
});

// ---- colours ----
const hexes = ['6176DCFF', '#6176DC', '000000', 'ffffff80', ' 4C4C4CFF ', '#12345', 'GGGGGG', '1234567', '', '#', 'abcdefAB'];
for (let i = 0; i < 40; i++) hexes.push(Math.floor(rng() * 2 ** 32).toString(16).padStart(8, '0'));
for (const h of hexes) add('parseHtmlColor', [h], ds.parseHtmlColor(h));
for (const v of [null, 5, true, ['FFFFFF']]) add('parseHtmlColor', [v], ds.parseHtmlColor(v));
const cs = [0, -0, 1, -1, 0.04045, 0.0404500001, 0.0031308, 0.00313081, 2, 1e-300, NaN, Infinity, -Infinity, 0.5];
for (let i = 0; i < 200; i++) cs.push(rng(), rng() * 0.05, rng() * 3 - 1);
for (const c of cs) add('srgb', [c], [ds.srgbToLinear(c), ds.linearToSrgb(c)]);

// ---- the preset structs ----
for (const n of SKIES) add('parseSkyboxSetting', [read('SkyboxSettings', n)], ds.parseSkyboxSetting(read('SkyboxSettings', n)));
for (const n of FOGS) add('parseFogSetting', [fogTexts[n]], ds.parseFogSetting(fogTexts[n]));
add('parseLightCurve', [curveText], ds.parseLightCurve(curveText));
const odd = [
  '{}',
  '[]',
  '5',
  '"str"',
  'null',
  'not json',
  '{"SunSize":"1","SunSizeConvergence":7.9,"SkyTint":5,"TopCloudsFlat":"{\\"TilingX\\":2,\\"DayColor\\":\\"FF0000FF\\"}","MasserFlat":"{\\"OrbitAngle\\":{\\"x\\":1,\\"y\\":\\"2\\",\\"w\\":4},\\"Phase\\":[1,2]}"}',
  '{"SunSizeConvergence":-3.5,"StarsFlat":"null","SecundaFlat":"7","BottomCloudsFlat":"[1]"}',
  '{"TopCloudsFlat":"{bad"}',
  '{"TopCloudsFlat":5,"FogModeInt":2.7,"Density":0.5,"ExcludeSkybox":1,"times":[0,"0.5",null,true,[2],[],"",[1,2],{},"0x10"," 3 ","Infinity","1e2","abc"],"values":[1,2]}',
  '{"FogModeInt":-0.5,"ExcludeSkybox":true,"times":"x"}',
  '{"times":[0,1,2],"values":[5,null]}',
];
for (const t of odd) {
  add('parseSkyboxSetting', [t], tryIt(() => ds.parseSkyboxSetting(t)));
  add('parseFogSetting', [t], tryIt(() => ds.parseFogSetting(t)));
  add('parseLightCurve', [t], tryIt(() => ds.parseLightCurve(t)));
}
for (const d of [1, 2, 5, 10, 11, 12, 0, -0, -3, 3.7, NaN, Infinity, -Infinity, 1e300])
  add('fogSettingsFromPresets', [fogTexts, d], ds.fogSettingsFromPresets(fogTexts, d));
add('fogSettingsFromPresets', [{ ...fogTexts, FogRainy: '{"FogModeInt":9,"Density":2}' }, 4], ds.fogSettingsFromPresets({ ...fogTexts, FogRainy: '{"FogModeInt":9,"Density":2}' }, 4));
add('fogSettingsFromPresets', [{ FogSunny: '{}' }, 1], tryIt(() => ds.fogSettingsFromPresets({ FogSunny: '{}' }, 1)));
for (const w of [...Object.keys(ds.FOG_PRESET_FOR_WEATHER), 'none', '', 'constructor', 'toString', 'Sunny'])
  add('fogPresetKey', [w], ds.fogPresetKey(w));

// ---- the material ----
for (const w of [0, 123.25, 359.99, -0, NaN]) add('initMaterial', [w], ds.initMaterial(w));
const SPARSE = '{"SunSize":0.3,"SkyTint":"zz","FogDayColor":"FF000080","MasserFlat":"{\\"SpinSpeed\\":{\\"x\\":12}}"}';
for (const n of [...SKIES, 'sparse']) {
  const s = ds.parseSkyboxSetting(n === 'sparse' ? SPARSE : read('SkyboxSettings', n));
  add('applySkyboxSettings', [n, 77.5], ds.applySkyboxSettings(ds.initMaterial(77.5), s));
}
add('sparse', [SPARSE], null);

// ---- the day parts ----
const hours = [-1, -0, 0, 3, 3.5, 4, 5.99, 6, 6.5, 7, 11.9, 12, 15, 16, 17.5, 18, 18.5, 19, 23, 24, 100, NaN, Infinity, -Infinity];
for (const h of hours) add('dayPartOfHour', [h], ds.dayPartOfHour(h));
for (let p = 0; p <= 8; p++) add('dayPart', [p], [ds.weatherIndexOf(p), ds.dayTimeOf(p)]);

// ---- the moons ----
for (let p = -1; p <= 7; p++) add('lunarPhase', [p], [ds.lunarPhaseLength(p), ds.nextLunarPhase(p)]);
for (const r of [-1, 0, 1, 5, 6, 10, 11, 15, 16, 17, 22, 23, 28, 29, 31, 32, 2.5, NaN, -0]) add('phaseDayOffset', [r], ds.phaseDayOffset(r));
const angles = [0, 180, -180, 135, -135, 90, 45, -45, 359, -359, 181, -181, NaN, Infinity];
for (let i = 0; i < 60; i++) {
  const a = angles[i % angles.length];
  const b = i < angles.length ? angles[(i * 5) % angles.length] : rng() * 720 - 360;
  const t = i % 3 === 0 ? rng() : i % 3 === 1 ? 1 : rng() * 3 - 1;
  add('interpolateAngle', [a, b, t], ds.interpolateAngle(a, b, t));
}
const dates = [];
for (let i = 0; i < 70; i++) {
  const d = dateFromClassicMinutes(523530 + Math.floor(rng() * 400000) + rng());
  dates.push(d);
}
dates.push({ year: -1, month: 0, day: 0, hour: 0, minute: 0, second: 0 });
dates.push({ year: 0, month: 0, day: 0, hour: 0, minute: 0, second: 0 });
dates.push({ year: 405, month: 11, day: 29, hour: 23, minute: 59, second: 59.9 });
dates.push({ year: 405, month: 2, day: 4, hour: 7, minute: 30, second: -2.5 });
const mats = [];
for (const d of dates) {
  const m = ds.lunarPhaseState(d, true);
  const s = ds.lunarPhaseState(d, false);
  add('lunarPhaseState', [d], [m, s, ds.orbitParameters(m, s)]);
  const mat = ds.initMaterial(0);
  const r = ds.applyLunarPhases(mat, d);
  add('applyLunarPhases', [d], [r, mat]);
  mats.push([d, mat]);
}
const v3 = () => [rng() * 4 - 2, rng() * 4 - 2, rng() * 4 - 2];
for (let i = 0; i < 60; i++) {
  const p = v3();
  const rot = i === 0 ? [NaN, 0, 0] : v3().map((x) => x * 4);
  add('rotateWorldPosition', [p, rot], ds.rotateWorldPosition(p, rot));
  const mm = i === 1 ? [0, 0] : [rng() * 2, rng() * 2];
  const a = rng() * 20 - 10;
  add('ellipsePosition', [mm, a], ds.ellipsePosition(mm, a));
  const off = [rng() * 360, rng() * 360, rng() * 60 - 30];
  add('orbitPosition', [off, mm, a], ds.orbitPosition(off, mm, a));
  const ax = i === 2 ? [0, 0, 0] : v3();
  add('rotateArbitraryAxis', [p, a * 40, ax], ds.rotateArbitraryAxis(p, a * 40, ax));
}
for (const [i, [d, mat]] of mats.entries()) {
  if (i % 3) continue;
  for (const which of ['Moon', 'Secunda']) {
    const wt = i === 0 ? undefined : rng() * 86400;
    add('moonDirection', [d, which, wt ?? null], ds.moonDirection(mat, which, wt));
  }
}
const dflt = ds.initMaterial(0);
add('moonDirection', [null, 'Moon', null], ds.moonDirection(dflt, 'Moon'));
add('moonDirection', [null, 'Secunda', 1e6], ds.moonDirection(dflt, 'Secunda', 1e6));

// ---- time, sun, fog colour ----
const curve = ds.parseLightCurve(curveText);
const mins = [0, -0, 1, 359, 360, 361, 720, 1079, 1080, 1439, 1440, 1441, -1, -1440.5, 2879.75, 360.9, NaN, Infinity, 1e15];
for (let i = 0; i < 150; i++) mins.push(rng() * 1440, rng() * 10000 - 5000);
for (const m of mins) {
  const sc = [1, 0.5, 0, NaN][Math.floor(rng() * 4)];
  add('sun', [m, sc], [ds.worldTimeSeconds(m), ds.sunLightDirection(m), ds.sunCurveTime(m), ds.sunLightColor(m, curve, sc)]);
}
for (let i = 0; i < 120; i++) {
  const args = i < 8 ? [[0, 1, 0.5], [0.66, 0, -1], [0, 1, NaN], [1, 0, 2], [0, 0, -0], [2, 5, 0.3], [0, 1, Infinity], [0.66, 0, 0.2]][i] : [rng() * 2, rng() * 2 - 1, rng() * 3 - 1];
  add('mathfSmoothStep', args, ds.mathfSmoothStep(...args));
  const hex = ['778AB7FF', '000000', 'bad', null, 'FFFFFF'][i % 5];
  const sunY = i < 5 ? [0, -1, 1, NaN, -0][i] : rng() * 2 - 1;
  const ald = i % 7 === 0 ? 0 : rng();
  add('fogColorNow', [hex, ald, sunY], ds.fogColorNow({ FogDayColor: hex }, ald, sunY));
}

// ---- lightning ----
for (let seed = 1; seed <= 30; seed++) {
  const r = seededRng(seed * 7919);
  const o = seededRng(seed); // the script's own draws, apart from the light's
  const ops = [];
  const lf = new ds.LightningFlash(r, seed % 5 === 0 ? { flashDuration: 0.5, timeScale: 2 } : {});
  const out = [];
  const pos = () => [o() * 100, o() * 10, o() * 100];
  for (let k = 0; k < 40; k++) {
    const roll = o();
    let op;
    if (roll < 0.25) op = ['start', roll < 0.02 ? null : pos()];
    else if (roll < 0.27) op = ['stop'];
    else op = ['tick', [0.016, 0.05, 0.1, 0.2, 0.34, 0][Math.floor(o() * 6)], roll < 0.6 ? pos() : null];
    ops.push(op);
    if (op[0] === 'start') out.push(lf.startFlash(op[1]));
    else if (op[0] === 'stop') out.push(lf.stopAll() ?? null);
    else out.push(lf.tick(op[1], op[2]));
  }
  add('lightning', [seed * 7919, seed % 5 === 0, ops], out);
}

// ---- the rolls and the snow ----
for (const s of [1, 2, 3]) {
  const r = seededRng(s);
  add('windDirectionRoll', [s], [ds.windDirectionRoll(r), ds.windDirectionRoll(r)]);
}
const snow = [{}, { MinParticleSize: 50 }, { MaxParticleSize: 7, MaxParticles: 2.5 }, { MinParticleSize: NaN, MaxParticles: -1.0005 }, { MaxParticles: 1e300 }];
for (const o of snow) add('pixelSnowSettings', [o], ds.pixelSnowSettings(o));

console.log(`travel skies: ${write('skies.json')} cases`);
