// Windfall's wind model (dfo_hosts::windfall_model) against src/systems/windfall.js: the response tables, the
// planner, the settings reader, and a long scripted trace of createWindfall's frames (weather, days, indoors, the
// heading, a settings change, the save record and the console's modes, gust and status). Read by
// crates/dfo-hosts/tests/windfall_model.rs.
import * as W from '../../../src/systems/windfall.js';

const WEATHERS = ['sunny', 'cloudy', 'overcast', 'fog', 'rain', 'thunder', 'snow', 'sandstorm', 'ashfall'];

function settingsFrom(map) {
  return W.windfallSettings((k) => map[k]);
}

export default function windfall() {
  const response = [];
  for (let a = 498; a <= 513; a++)
    for (let r = -1; r <= 33; r++) {
      response.push([a, r, W.responseByte(a, r), W.windfallResponse(a, r), W.windfallResponse(a, r, 'I'), W.windfallResponse(a, r, 'H'), W.windfallResponse(a, r, 'Z')]);
    }
  const atlas = [['SeasonHelper B TEXTURE.508', 508, 3], ['SeasonHelper B TEXTURE.509', 508, 3], ['SeasonHelper b TEXTURE.508', 508, 0], ['junk', 504, 2], ['SeasonHelper K TEXTURE.505', 505, 40]]
    .map(([n, a, r]) => [n, a, r, W.responseByteForAtlas(a, r, n)]);
  const hashes = [[1], [1, 2, 3], [-5, 7, 2147483647], [2026, 11, 20, -3, 50, 231]].map((v) => [v, W.plannerStableHash(...v)]);
  const plans = [];
  for (const key of [0, 1, -1, 123456789, -2147483648, 987654321])
    for (const fq of [0, 1, 2, 7.5]) plans.push([key, fq, { ...W.buildNaturalPlan(key, fq, 1440) }]);
  const chances = [[0.16, 1, 1, 1, 1, 1], [0.35, 2, 2, 2, 2, 2], [0.11, 0.5, 1.5, 0.3, 1, 0.5], [-1, 1, 1, 1, 1, 1]].map((a) => [a, W.effectiveChance(...a)]);
  const cooldowns = [[5, 1, -1, 0], [5, 1, 5, 1], [5, 1, 5, 2], [6, 1, 5, 1], [7, 1, 5, 1], [9, 1, 5, 1], [3, 1, 5, 1]].map((a) => [a, W.cooldownMultiplier(...a)]);
  const settingMap = {
    Enabled: true,
    'General.WindDirectionDegrees': 70,
    'General.OverallWindyPeriodFrequency': 250,
    'General.NaturalWindstormFrequency': 180,
    'General.GustFrequency': 140,
    'General.GustStrength': 90,
    'Normal.Strength': 0.3,
    'Normal.SwayAmountPercent': 2.5,
    'Normal.SwaySpeed': 0.01,
    'Normal.ShiverAmountPercent': 0.7,
    'Normal.ShiverSpeed': 9,
    'Windy Day.Strength': 0.5,
    'Windy Day.SwayAmountPercent': 3,
    'Windy Day.SwaySpeed': 0.7,
    'Windy Day.ShiverAmountPercent': 1.5,
    'Windy Day.ShiverSpeed': 1.4,
    'Gust.Strength': 2,
    'Gust.SwayAmountPercent': 5,
    'Gust.SwaySpeed': 0.9,
    'Gust.ShiverAmountPercent': 2,
    'Gust.ShiverSpeed': 2,
    'Storm.Strength': 0.9,
    'Storm.SwayAmountPercent': 6,
    'Storm.SwaySpeed': 1,
    'Storm.ShiverAmountPercent': 2.5,
    'Storm.ShiverSpeed': 3,
    'Season Frequency.FallFrequency': 120,
    'Season Frequency.SpringFrequency': 80,
    'Season Frequency.SummerFrequency': 300,
    'Season Frequency.WinterFrequency': 150,
    'Regional Frequency.WoodlandsFrequency': 160,
    'Weather Frequency.RainFrequency': 200,
    'Presentation.AudioVolume': 0.7,
    'Presentation.LeafAmount': 4,
    'Presentation.LeavesEnabled': true,
  };
  const custom = settingsFrom(settingMap);
  const trace = [];
  const wf = W.createWindfall();
  const out = (o) => ({ ...o, profile: { ...o.profile }, events: o.events.map((e) => ({ ...e })) });
  let step = 0;
  const frame = (i) => {
    const day = 1 + Math.floor(i / 400);
    const weather = WEATHERS[Math.floor(i / 97) % WEATHERS.length];
    const outside = Math.floor(i / 61) % 5 !== 3;
    const heading = i % 300 < 150 ? null : [Math.cos(i * 0.01), Math.sin(i * 0.01)];
    return {
      dt: [1 / 60, 0.25, 0.5, 1.7, 0][i % 5],
      outside,
      weather,
      date: { year: 3E2 + 105, month: 2 + (day % 3), day },
      minuteOfDay: (i * 7) % 1440,
      absoluteDay: 1000 + day,
      season: Math.floor(i / 200) % 4,
      climate: 223 + (Math.floor(i / 150) % 11),
      mapPixel: { x: 100 + Math.floor(i / 500) * 9, y: -7 + Math.floor(i / 700) * 8 },
      heading,
      settings: i >= 1500 && i < 2100 ? custom : W.WINDFALL_BUILT_IN,
    };
  };
  const ops = [];
  for (let i = 0; i < 2600; i++) {
    const op = i === 800 ? 'save' : i === 900 ? 'restore' : i === 1100 ? 'debug2' : i === 1200 ? 'gust' : i === 1300 ? 'debug3' : i === 1400 ? 'debug0' : i === 2200 ? 'badrestore' : null;
    let extra = null;
    if (op === 'save') extra = wf.getSaveData();
    if (op === 'restore') wf.restoreSaveData({ version: 1, lastNaturalWindAbsoluteDay: 1002, lastNaturalWindContextKey: 12345 });
    if (op === 'badrestore') wf.restoreSaveData({ version: 1, lastNaturalWindAbsoluteDay: 4, lastNaturalWindContextKey: -2147483648 });
    if (op && op.startsWith('debug')) wf.setDebugMode(Number(op.slice(5)));
    if (op === 'gust') extra = { ...wf.triggerGust(), events: wf.takeEvents() };
    const o = wf.tick(frame(i));
    const p = wf._peek();
    const row = { i, op, extra, o: out(o), peek: { ...p, current: undefined, plan: undefined } };
    if (i % 50 === 0) row.status = W.windfallStatusText(wf.status());
    trace.push(row);
    step++;
  }
  return { response, atlas, hashes, plans, chances, cooldowns, custom, settingMap, trace, newSave: wf.newSaveData(), builtIn: W.WINDFALL_BUILT_IN };
}
