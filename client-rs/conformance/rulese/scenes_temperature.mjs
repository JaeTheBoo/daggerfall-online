// systems/survival/temperature.js temperatureBreakdown and hourBand (the pack's temperature card's rows) against the
// Rust: real felt readings and made-up ones that move every part.
import { temperatureBreakdown, hourBand, feltTemperature } from '../../../src/systems/survival/temperature.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rng = mulberry32(21);
for (const h of [undefined, 0, 3.9, 4, 7.99, 8, 15.5, 16, 19.9, 20, 23, 24, -1, -25, 36, NaN, 1e9]) add('hourBand', [h ?? null], hourBand(h));
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const CLIMATES = [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 0, 300];
const WEATHERS = ['sunny', 'cloudy', 'overcast', 'fog', 'rain', 'thunder', 'snow', 'sandstorm', 'ashfall', 'hail'];
const FIELDS = ['dungeon', 'worldResist', 'race', 'clothes', 'clothesDry', 'wet', 'armour', 'metal', 'fire', 'water', 'naked', 'waterCools', 'degrees'];
for (let i = 0; i < 300; i++) {
  const env = {
    climateIndex: pick(CLIMATES),
    month: pick([0, 3, 6, 11, 12, -1, 2.5, 25]),
    hour: pick([0, 5, 9, 13, 17, 21, 23.5, undefined]),
    weather: pick(WEATHERS),
    insideBuilding: rng() < 0.2,
    insideDungeon: rng() < 0.2,
    castle: rng() < 0.3,
  };
  if (env.hour === undefined) delete env.hour;
  let temp;
  if (i % 3 === 0) {
    // a real reading: feltTemperature's whole answer
    temp = feltTemperature(env, null, { wet: Math.floor(rng() * 200), byFire: rng() < 0.3 });
  } else {
    temp = {};
    for (const k of FIELDS) temp[k] = rng() < 0.4 ? 0 : Math.round((rng() - 0.5) * 40 * 10) / 10;
  }
  const t = {};
  for (const k of FIELDS) t[k] = temp[k] ?? 0;
  add('temperatureBreakdown', [env, t], temperatureBreakdown(env, t));
}
add('temperatureBreakdown', [{ climateIndex: 231, weather: 'rain' }, null], temperatureBreakdown({ climateIndex: 231, weather: 'rain' }, null));
console.log(`rulese scenes_temperature: ${write('scenes_temperature.json')} cases`);
