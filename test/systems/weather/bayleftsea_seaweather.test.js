// BAY-LEFT-SEA (2026-10-26; the audit "no system left behind in the Bay", item 22 - D4): WEATHER BORN AT SEA PAST THE BAY
// IS THE SEA'S - systems/weather/weatherMap.js climateOfField takes the composed map's Ocean past the Bay's edge, where it
// had read the nearest Bay edge's climate (the Mountain's: a third of a winter's births at sea snowed). On the lore land's
// composed maps: a winter's weather at the Sea of Ghosts, the Topal Bay and the Padomaic, the old law beside the new
// (bible/07-Rendering/Weather-Arc.md BAY-LEFT-SEA).
import test from 'node:test';
import assert from 'node:assert/strict';
import { weatherAt } from '../../../src/systems/weather/weatherMap.js';
import { fieldOfPixelLocal } from '../../../src/systems/weather/weatherField.js';
import { CLIMATES, MAX_MAP_PIXEL_X, MAX_MAP_PIXEL_Y } from '../../../src/formats/mapsFile.js';
import { setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { pictureToBay, setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { SEAS } from '../../../src/world/tamriel/tamrielGeography.js';
import { installLoreWorld, arena2Bytes as bytes, NO_ARENA2 } from '../../loreWorld.mjs';

const YEAR = 405 * 360 * 1440;
const off = (x, y) => x < 0 || y < 0 || x >= MAX_MAP_PIXEL_X || y >= MAX_MAP_PIXEL_Y;
/** A winter's 400 words at a sea pixel: twenty by twenty points 40 m apart, the first month and a half of ten years. */
function winterAt(px, py, climateAt) {
  const words = {};
  for (let d = 0; d < 400; d++) {
    const [x, z] = fieldOfPixelLocal(px, py, (d % 20) * 40, Math.floor(d / 20) * 40);
    const w = weatherAt(x, z, YEAR + (d % 10) * 360 * 1440 + (15 + (d % 30)) * 1440 + ((d * 37) % 1440), climateAt).word;
    words[w] = (words[w] ?? 0) + 1;
  }
  return Object.fromEntries(Object.entries(words).sort());
}

test('BAY-LEFT-SEA (ARENA2): a winter at sea past the Bay is the sea\'s - the Ocean\'s fog where the nearest Bay edge\'s Mountain had snowed (mutant: the Ocean past the map read as the edge again)', { skip: NO_ARENA2 }, async () => {
  globalThis.atob ??= (s) => Buffer.from(s, 'base64').toString('binary');
  const { MapsFile } = await import('../../../src/formats/mapsFile.js');
  const { groundMaps } = await import('../../../src/world/tamriel/tamrielGround.js');
  await installLoreWorld();
  try {
    const maps = new MapsFile(); maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
    groundMaps(maps);
    const climateAt = (x, y) => maps.getClimateIndex(x, y);   // the host's composed map (world.js's weather reads it)
    // the law before: the Ocean past the map read as its nearest edge (a map answering -1 there reads the edge, as it does)
    const before = (x, y) => { const c = climateAt(x, y); return off(x, y) && c === CLIMATES.Ocean ? -1 : c; };
    // each sea where the lore land writes its name
    const seaAt = (name) => pictureToBay(.../** @type {[number, number]} */ (SEAS.find((s) => s.name === name)?.at)).map(Math.floor);
    const seas = { 'Sea of Ghosts': seaAt('Sea of Ghosts'), 'Topal Bay': seaAt('Topal Bay'), Padomaic: seaAt('Padomaic Ocean') };
    for (const [, [x, y]] of Object.entries(seas)) assert.equal(climateAt(x, y), CLIMATES.Ocean);
    assert.deepEqual(Object.fromEntries(Object.entries(seas).map(([n, [x, y]]) => [n, [winterAt(x, y, before), winterAt(x, y, climateAt)]])), {
      'Sea of Ghosts': [{ cloudy: 69, fog: 10, overcast: 97, snow: 160, sunny: 64 }, { cloudy: 54, fog: 95, overcast: 108, snow: 95, sunny: 48 }],
      'Topal Bay': [{ cloudy: 87, fog: 7, overcast: 120, snow: 145, sunny: 41 }, { cloudy: 63, fog: 122, overcast: 99, snow: 56, sunny: 60 }],
      Padomaic: [{ cloudy: 69, fog: 8, overcast: 115, snow: 143, sunny: 65 }, { cloudy: 74, fog: 96, overcast: 113, snow: 57, sunny: 60 }],
    });
  } finally { setTamrielTrace(null); setTamrielFit(null); }
});
