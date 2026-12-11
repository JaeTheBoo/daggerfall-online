// AUDIT TESA II G3 (AUDIT TESA-BIOME Z5, its fix whole): the air's map and the snowpack are the land's as it stood - when the
// zones' stamp moves (the trace and the relief landing after the boot, a fit) the air's ground drops its kept fields and
// tops (systems/weather/airGround.js lawAirGround) and the snowpack its points and systems (snowpack.js SnowpackLattice
// fresh), as the air's tiles already did. A summit read before the relief landed had kept the authored ground's 255 m for
// its 1,785 for the session. bible/07-Rendering/Biome-Precipitation.md, bible/01-Overview/audits/Audit-Tesa-Biome.md.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { loreWorld, arena2Bytes, NO_ARENA2 } from '../../loreWorld.mjs';
import { SnowpackLattice } from '../../../src/systems/weather/snowpack.js';
import { setAirGround } from '../../../src/systems/weather/airTemperature.js';

test('AUDIT TESA II G3: the snowpack forgets its points and its systems when the air\'s ground moves, and keeps them while it stands (mutants: the version unread; the points kept)', () => {
  let v = 1;
  const ground = { climateAt: () => 228, groundAt: () => 100, topAt: () => 900, version: () => v };
  setAirGround(ground);
  try {
    const lat = new SnowpackLattice({ climateAt: () => 228 });
    const t = 600000;
    const p = lat.point(10, 10, t);
    assert.equal(lat.point(10, 10, t), p, 'kept while the ground stands');
    lat._systems.set(1, []);
    const births = lat._births;
    v = 2;
    const q = lat.point(10, 10, t);
    assert.notEqual(q, p, 'made again on the moved ground');
    assert.equal(lat._systems.size, 0, 'the systems born on the old climates let go');
    assert.notEqual(lat._births, births, 'the births read afresh (the weather map\'s memo keys them by the read)');
    assert.equal(lat.point(10, 10, t), q, 'and kept again');
  } finally { setAirGround(null); }
});

test('AUDIT TESA II G3 with ARENA2: a summit past the Bay read before the trace lands reads its relief\'s ground after (mutants: the fields and tops kept)', { skip: NO_ARENA2 }, async () => {
  const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
  const { MapsFile } = await import('../../../src/formats/mapsFile.js');
  const { setTamrielFit, pictureToBay } = await import('../../../src/world/tamriel/tamrielFrame.js');
  const { setTamrielTrace } = await import('../../../src/world/tamriel/tamrielLand.js');
  const { groundWoods, dropGroundCache } = await import('../../../src/world/tamriel/tamrielGround.js');
  const { lawAirGround } = await import('../../../src/systems/weather/airGround.js');
  const { trace, fit } = await loreWorld();   // built, not yet installed: the trace lands mid-test
  const woods = new WoodsFile(); woods.load(arena2Bytes('WOODS.WLD'));
  const maps = new MapsFile(); maps.load(arena2Bytes('MAPS.BSA'), arena2Bytes('CLIMATE.PAK'), arena2Bytes('POLITIC.PAK'));
  setTamrielTrace(null); dropGroundCache();
  setTamrielFit(fit);
  try {
    const air = lawAirGround({ woods: groundWoods(woods), maps, landforms: false });
    const [sx, sy] = pictureToBay(162.75, 95.75).map(Math.floor);   // a height of the Throat of the World the authored ground leaves low
    const before = air.topAt(sx, sy), groundBefore = air.groundAt((sx + 0.5) * 819.2, (499 - sy + 0.5) * 819.2);
    setTamrielTrace(trace); dropGroundCache();
    const fresh = lawAirGround({ woods: groundWoods(woods), maps, landforms: false });
    const after = air.topAt(sx, sy);
    assert.ok(before < 600, `the authored ground before (${before} m)`);
    assert.equal(after, fresh.topAt(sx, sy), 'the relief\'s after, as a map made now reads it');
    assert.ok(after > 1500, `Skyrim's summit (${after} m)`);
    assert.notEqual(air.groundAt((sx + 0.5) * 819.2, (499 - sy + 0.5) * 819.2), groundBefore, 'the mean ground read afresh');
  } finally { setTamrielTrace(null); setTamrielFit(null); dropGroundCache(); }
});
