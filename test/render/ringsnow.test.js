// The season's snow on the horizon (render/ringSnow.js): the rings past the streamed ground read the season's snowline
// where the player stands - the snow lane's window's line, or Daggerfall's whole winter off the lane - moved at each
// place by its air's difference, and whiten a vertex by the cover its height reads where its climate's ground wears snow.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { glslFunctions } from '../glsl.mjs';
import { ringSnowAir, ringSnowMap, ringSnowLine, ringSnowHere, ringSnowCoverAt, ringSnowGlsl, RING_SNOW, CLASSIC_WINTER_LINE } from '../../src/render/ringSnow.js';
import { climateAirAt, COLDEST_DAY, LAPSE_C_PER_M, setAirGround } from '../../src/systems/weather/airTemperature.js';
import { coverAtHeight, SNOWPACK, latticeKey } from '../../src/systems/weather/snowpack.js';
import { createSnowCoverHost } from '../../src/scenes/snowCoverHost.js';
import { TERRAIN_SIZE } from '../../src/world/terrain/terrainSampler.js';
import { CLIMATES } from '../../src/formats/mapsFile.js';
import { hostText } from '../hostText.mjs';

const near = (a, b, eps, msg) => assert.ok(Math.abs(a - b) <= eps, `${msg}: ${a} vs ${b}`);

test('RING-SNOW the air\'s map: each texel its climate\'s mean and swing at its own row, and whether its ground wears snow - never the sea\'s or a desert\'s (mutants: the desert snowy; the sea snowy; the row unread)', () => {
  const climateOf = (px) => (px < 100 ? CLIMATES.Desert : px < 200 ? CLIMATES.Woodlands : px < 260 ? CLIMATES.Mountain : CLIMATES.Ocean);
  const air = ringSnowAir(climateOf, 150, 150);
  assert.equal(air.side, 2 * Math.ceil(RING_SNOW.reach / RING_SNOW.step) + 1);
  assert.equal(air.x0, 150 - ((air.side - 1) / 2) * air.step);
  const texel = (px, py) => { const i = (px - air.x0) / air.step, j = (py - air.y0) / air.step, at = (j * air.side + i) * 4; return [...air.data.slice(at, at + 4)]; };
  const at = (px) => px - ((px - air.x0) % air.step);
  for (const [px, climate, snowy] of [[at(60), CLIMATES.Desert, 0], [at(150), CLIMATES.Woodlands, 1], [at(230), CLIMATES.Mountain, 1], [at(400), CLIMATES.Ocean, 0]]) {
    const t = texel(px, 150), own = climateAirAt(climate, px, 150);
    near(t[0], own.mean, 1e-4, `${px}'s mean`);
    assert.equal(t[1], own.amp);
    assert.equal(t[2], snowy, `${px} ${snowy ? 'wears' : 'never wears'} snow`);
  }
  assert.ok(texel(at(150), 150 + 8 * 20)[0] > texel(at(150), 150)[0], 'a row south a little warmer');
});

test('RING-SNOW the map lands each pixel\'s centre on its own texel, wherever the floating origin stands (mutants: the half pixel; the rows\' way)', () => {
  const air = ringSnowAir(() => CLIMATES.Woodlands, 300, 120);
  for (const origin of [[0, 0, 0], [-81920, 12, 40960]]) {
    const map = ringSnowMap(air, origin);
    for (const [i, j] of [[0, 0], [7, 3], [air.side - 1, air.side - 2]]) {
      const px = air.x0 + i * air.step, py = air.y0 + j * air.step;
      const x = origin[0] + (px - 300 + 0.5) * TERRAIN_SIZE, z = origin[2] - (py - 120 - 0.5) * TERRAIN_SIZE;
      near(x * map[0] + map[1], (i + 0.5) / air.side, 1e-6, `u of ${i}`);
      near(z * map[2] + map[3], (j + 0.5) / air.side, 1e-6, `v of ${j}`);
    }
  }
});

test('RING-SNOW the line: the lane\'s frame\'s horizon, Daggerfall\'s whole winter off the lane, none else; the player\'s air and the season\'s phase (mutants: the lane unread; the winter unread; the phase\'s day)', () => {
  assert.deepEqual([...ringSnowLine({ horizon: Float32Array.of(300, 420, 560, 1) }, false)], [300, 420, 560, 1]);
  assert.deepEqual([...ringSnowLine({ horizon: Float32Array.of(0, 0, 0, 0) }, true)], [0, 0, 0, 0], 'the lane\'s word over the calendar');
  assert.deepEqual([...ringSnowLine(null, true)], [...CLASSIC_WINTER_LINE, 1]);
  assert.deepEqual([...ringSnowLine(null, false)], [0, 0, 0, 0]);
  const cold = ringSnowHere(CLIMATES.Woodlands, 200, 100, COLDEST_DAY * 1440), warm = ringSnowHere(CLIMATES.Woodlands, 200, 100, (COLDEST_DAY + 180) * 1440);
  near(cold[2], 1, 1e-9, 'the coldest day'); near(warm[2], -1, 1e-9, 'midsummer');
  near(cold[0], climateAirAt(CLIMATES.Woodlands, 200, 100).mean, 1e-5, 'the player\'s mean');
});

test('RING-SNOW the cover: the player\'s own place reads the line as the ground does; a warmer place\'s line stands higher by the lapse rate; a desert none; Daggerfall\'s winter whole at the sea (mutants: the shift\'s sign; the swing unread; the ground\'s word unread)', () => {
  const line = [300, 420, 560, 1], here = [11.4, 11, 1];
  for (const h of [100, 350, 420, 500, 900]) near(ringSnowCoverAt([11.4, 11, 1, 1], here, line, h), coverAtHeight(line, h), 1e-9, `at ${h} m`);
  // a place two degrees warmer in this season: its line 2 / LAPSE higher
  const warmer = [13.4, 11, 1, 1], lift = 2 / LAPSE_C_PER_M;
  near(ringSnowCoverAt(warmer, here, line, 420 + lift), 0.5, 1e-9, 'the warmer place\'s half way up');
  // the swing: a sea-mild place (a smaller swing) is warmer than its mean says in winter
  assert.ok(ringSnowCoverAt([11.4, 6, 1, 1], here, line, 420) < 0.5, 'a smaller swing a milder winter');
  assert.equal(ringSnowCoverAt([11.4, 11, 0, 1], here, line, 900), 0, 'a desert\'s ground wears none');
  assert.equal(ringSnowCoverAt([11.4, 11, 1, 1], here, [0, 0, 0, 0], 900), 0, 'no line, no snow');
  assert.equal(ringSnowCoverAt([26, 2, 1, 1], here, [...CLASSIC_WINTER_LINE, 1], 0), 1, 'Daggerfall\'s winter whole, the warm south\'s too');
});

test('RING-SNOW the shader reads what the pins read: ringSnowAt is ringSnowCoverAt term for term, the texel the map\'s (mutants: the height\'s sea; the texel\'s coordinates)', () => {
  const seaY = 42.5, air = [11.9, 10, 0.5, 1], here = [11.4, 11, 0.8], line = [300, 420, 560, 1];   // the place's line 200 m up, its ground half snowy
  let asked = null;
  const fns = glslFunctions(ringSnowGlsl(seaY), { uSnowAirMap: [0.001, 0.25, -0.002, 0.5], uSnowLine: line, uSnowHere: here, textureLod: (smp, uv) => { asked = uv; return air; } });
  let between = 0;
  for (const h of [450, 560, 620, 700, 800]) {
    const originY = 17, cover = ringSnowCoverAt(air, here, line, h);
    near(fns.ringSnowAt([100, originY + seaY + h, 50], originY), cover, 1e-6, `at ${h} m`);
    if (cover > 0.02 && cover < 0.48) between++;
  }
  assert.ok(between >= 3, `read between bare and whole (${between})`);
  near(asked[0], 100 * 0.001 + 0.25, 1e-9, 'u');
  near(asked[1], 50 * -0.002 + 0.5, 1e-9, 'v');
  for (const h of [100, 400, 520, 900]) near(fns.ringSnowCover(line.slice(0, 3), h), coverAtHeight(line, h), 1e-6, `the cover law at ${h}`);
});

test('RING-SNOW the snow lane\'s horizon: the window\'s middle line while its pack laid cover within its held levels, none while its crossings stand over its highest ground (mutants: the held levels unread)', async () => {
  setAirGround({ climateAt: () => CLIMATES.Woodlands, groundAt: () => 0, topAt: () => 900 });
  try {
    const t = (406 * 360 + 15) * 1440;
    const state = { compensation: [0, 40, 0], pixelTranslation: (px, py, out = [0, 0, 0]) => { out[0] = (px - 200) * 819.2; out[1] = 40; out[2] = -(py - 100) * 819.2; return out; } };
    const host = createSnowCoverHost({ renderer: { tileArrays: new Map() }, climateAt: () => CLIMATES.Woodlands, mapHeight: 500, stateOf: () => state, builtOf: () => new Map(), owns: () => true, markReskin: () => {}, now: () => t, place: () => ({ px: 200, py: 100 }) });
    await host.settle({ left: () => Infinity, breathe: async () => {} });
    const mid = host._window[(host._window.length - 1) >> 1], held = SNOWPACK.levels.from + SNOWPACK.levels.step * Math.min(mid.n, SNOWPACK.levels.count);
    const shown = host._lines.get(latticeKey(mid.i, mid.j)).shown;
    shown.set([200, 330, 480]);
    assert.deepEqual([...host.frame().horizon], [200, 330, 480, 1], 'its line');
    shown.set([held, held, held]);
    assert.deepEqual([...host.frame().horizon], [0, 0, 0, 0], 'no cover within its levels: nothing said of the hills past it');
    assert.equal(host.frame().minute, t, 'the clock\'s minute it was read at');
  } finally { setAirGround(null); }
});

test('RING-SNOW the wiring: the ring\'s program whitens its ground and its canopy by the reading, its pass binds the air and the line, its build makes the air, and the world hands it Daggerfall\'s winter off the lane (mutants: the canopy unwhitened; the line unbound; the air unbuilt; the winter unhanded)', () => {
  const ring = hostText('src/render/farRing.js'), world = hostText('src/scenes/world.js');
  assert.match(ring, /float snow = ringSnowAt\(world, uOrigin\.y\);\n\s+vColor = mix\(aColor, RING_SNOW_RGB, snow \* \$\{RING_SNOW\.ground\}\);\n\s+vCanopy = mix\(aCanopy\.yzw, RING_SNOW_RGB, snow \* \$\{RING_SNOW\.canopy\}\);/);
  assert.match(ring, /const snowFrame = this\.renderer\?\._snowFrame \?\? null, line = ringSnowLine\(snowFrame, winter, this\._snowLine\);/);
  assert.match(ring, /gl\.uniform4fv\(this\.u\.uSnowLine, this\._snowTex \? line : line\.fill\(0\)\);/);
  assert.match(ring, /this\._snowAir = ringSnowAir\(ringReaders\(gridInputs\)\.climateOf, gridInputs\.baseX, gridInputs\.baseY\);/);
  assert.match(world, /winter: season === SEASON\.Winter && !snowCover\.on,/);
});
