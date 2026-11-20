// The world's sky as the online client shows it, recorded off the real JS: the shared clock read through the relay's
// offset (net/wire.js sharedClassicMinutes, net/skyLaw.js skyClassicMinutes), the shared weather sim's classic lane
// (systems/weather/weatherSim.js tickWeather and the day's roll), the sky's season (systems/gameDate.js seasonValue)
// and the sky's WeatherStyle pick (world/weather.js skyOffsetForWeather over weatherRng(1)). The steps glue them as
// scenes/world.js does each exterior frame; crates/dfo-net/tests/net_sky.rs feeds NetWorld the same steps and must
// match each record. Writes fixtures/net/sky.json. Imported by net.fixture.mjs.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const { sharedClassicMinutes, wallMsForClassicMinutes } = await import('../../src/net/wire.js');
const { skyClassicMinutes } = await import('../../src/net/skyLaw.js');
const { setSkyCalendar } = await import('../../src/systems/skyCalendar.js');
const { seasonValue, dateFromClassicMinutes } = await import('../../src/systems/gameDate.js');
const { skyOffsetForWeather, weatherRng } = await import('../../src/world/weather.js');
const sim = await import('../../src/systems/weather/weatherSim.js');

/** One online session: the relay's offsets and the frames' wall instants and climates, in order. */
function run(steps) {
  sim.resetWeatherSim();
  sim.setSharedWeather(true);
  setSkyCalendar(true);
  // the classic lane: the field, the map, the evolution and the ground laws stand down
  sim.setWeatherFieldLaw(false); sim.setWeatherMapLaw(false); sim.setWeatherEvolution(false);
  sim.setSnowGroundLaw(false); sim.setPrecipLaw(false);
  const rng = weatherRng(1);
  let offset = 0, arrive = false;
  let weather = sim.currentWeather(), seen = sim.weatherSystemStamp();
  let style = skyOffsetForWeather(weather, rng);
  let day = null;
  const out = [];
  for (const s of steps) {
    if (s.offset !== undefined) {
      if (Math.abs(s.offset - offset) > 1000) arrive = true;
      offset = s.offset;
      continue;
    }
    const now = s.wall + offset;
    const event = Math.floor(sharedClassicMinutes(now));
    const d = Math.floor(event / 1440);
    // worldTick.js rolls the days crossed since the LAST reading (a clock set back moves its start back too)
    if (arrive || (day !== null && d > day)) sim.rollClimateWeathersForDay(event);
    arrive = false;
    day = d;
    sim.tickWeather(event, s.climate ?? null);
    if (sim.currentWeather() !== weather || sim.weatherSystemStamp() !== seen) {
      weather = sim.currentWeather();
      seen = sim.weatherSystemStamp();
      style = skyOffsetForWeather(weather, rng);
    }
    const sky = skyClassicMinutes(now);
    out.push({ minute: Math.floor(sky % 1440), season: seasonValue(dateFromClassicMinutes(sky)), weather, style });
  }
  return out;
}

// the Bay's climates, an unknown one, none, and the climates of places past the Bay (Skyrim's mountains and woods,
// Elsweyr's desert, Black Marsh's swamp and rainforest), every step a frame an hour and a quarter of real time apart
const CLIMATES = [231, 226, null, 224, 230, 227, 229, 999, 225, 228, 232, 223];
const T0 = 1_795_000_000_000;
const scenarios = [];
{
  const steps = [{ offset: 1234.5 }];
  for (let i = 0; i < 320; i++) steps.push({ wall: T0 + i * 4_500_000, climate: CLIMATES[i % CLIMATES.length] });
  scenarios.push({ name: 'a year of frames', steps, out: run(steps) });
}
{
  // a clock heard late and corrected by more than a second: the arrival rolls the day again
  const steps = [];
  for (let i = 0; i < 40; i++) {
    if (i === 10) steps.push({ offset: -86_400_000 });
    if (i === 25) steps.push({ offset: -86_400_500 });
    steps.push({ wall: T0 + 7_000_000 * i, climate: 226 });
  }
  scenarios.push({ name: 'the clock corrected', steps, out: run(steps) });
}
{
  // past the Bay alone (a Skyrim road: mountain, then woods), over the sky's midnights and the world's day turns
  const steps = [];
  for (let i = 0; i < 240; i++) steps.push({ wall: T0 + 3_590_000 * 5 + 3_200_000 + i * 60_000, climate: i < 30 ? 226 : 231 });
  scenarios.push({ name: 'past the Bay over midnight', steps, out: run(steps) });
}
{
  // the relay sets the clock back two seconds just after the world's day turned: the turn rolls again when crossed
  const turn = wallMsForClassicMinutes(1440 * Math.ceil(sharedClassicMinutes(T0) / 1440)) - 5 * 60_000;
  const steps = [];
  for (let i = 0; i < 30; i++) {
    if (i === 6) steps.push({ offset: -2_000 });
    steps.push({ wall: turn + (i < 6 ? i * 60_000 : 5 * 60_000 + 1_000 + (i - 6) * 300), climate: 229 });
  }
  scenarios.push({ name: 'set back over the day turn', steps, out: run(steps) });
}

writeFileSync(join(OUT, 'sky.json'), JSON.stringify({ scenarios }, null, 0));
sim.resetWeatherSim();
setSkyCalendar(false);
