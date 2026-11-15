// Moods: a dungeon light's hue from the flame beside it, the type's tone on every light and the ambient, the level kept.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  MOOD_PREF,
  MOOD_SOURCE_M,
  luma,
  hueOf,
  sourceHue,
  TYPE_HUES,
  typeHue,
  moodHues,
  moodColor,
  moodAmbient,
} from '../../../src/systems/dungeon/moodLaw.js';
import { moodsPart, moodStands } from '../../../src/scenes/dungeon/moodsPart.js';
import { interiorLightProperties } from '../../../src/world/interior/interiorLights.js';
import { DUNGEON_TYPES } from '../../../src/formats/mapsFile.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { FEATURES } from '../../../src/systems/features.js';

const rd = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8');
const near = (a, b, e = 1e-5) => Math.abs(a - b) < e;
const same = (a, b) => [0, 1, 2].every((k) => near(a[k], b[k]));

test('a source hue is DFU\'s colour for the record it shows, at a luma of one: a torch is the skull torch, a teal globe the Turkis lamp', () => {
  assert.ok(same(sourceHue(6), hueOf(interiorLightProperties(6).color)));
  assert.ok(same(sourceHue(16), sourceHue(6)), 'record 16, a torch DFU leaves white, burns as the skull torch');
  assert.ok(same(sourceHue(18), sourceHue(6)));
  assert.ok(same(sourceHue(12), hueOf(interiorLightProperties(8).color)), 'the teal globe');
  assert.ok(same(sourceHue(19), sourceHue(0)), 'the brazier on its pedestal: the bowl of fire');
  assert.ok(same(sourceHue(3), sourceHue(2)), 'a plain candle: the pale skull candle');
  assert.equal(sourceHue(7), null, 'an unlit chandelier gives no light');
  assert.equal(sourceHue(10), null);
  assert.equal(sourceHue(undefined), null, 'a flat with no record');
  for (let r = 0; r <= 29; r++) if (sourceHue(r)) assert.ok(near(luma(sourceHue(r)), 1), `record ${r} keeps the level`);
  assert.ok(sourceHue(6)[2] < sourceHue(6)[0], 'a torch is warm');
  assert.ok(sourceHue(12)[0] < sourceHue(12)[1], 'the globe is teal');
});

test('every dungeon type has a tone at a luma of one; a volcanic cave leans red, a crypt cold', () => {
  assert.equal(TYPE_HUES.length, Object.values(DUNGEON_TYPES).filter((v) => v < 255).length);
  for (const h of TYPE_HUES) assert.ok(near(luma(h), 1));
  const volcanic = typeHue(DUNGEON_TYPES.VolcanicCaves);
  assert.ok(volcanic[0] > volcanic[1] && volcanic[1] > volcanic[2]);
  const crypt = typeHue(DUNGEON_TYPES.Crypt);
  assert.ok(crypt[2] > crypt[0]);
  assert.deepEqual([...typeHue(255)], [1, 1, 1], 'a type the table does not know is neutral');
});

test('each light takes the nearest flame flat within reach, leaned to the type; none near, the type alone', () => {
  const flats = [
    { x: 0, y: 2, z: 0, record: 16 },
    { x: 1, y: 2, z: 0, record: 12 },
    { x: 20, y: 2, z: 0, record: 7 },
  ];
  const lights = [
    { x: 0.2, y: 2.3, z: 0 },
    { x: 1.1, y: 2.2, z: 0 },
    { x: 20, y: 2.2, z: 0 },
    { x: 40, y: 2, z: 0 },
    { x: MOOD_SOURCE_M + 0.6, y: 2, z: 0 },
  ];
  const type = DUNGEON_TYPES.Crypt;
  const h = moodHues(lights, flats, type);
  const t = typeHue(type),
    lean = (s) => hueOf([s[0] * t[0], s[1] * t[1], s[2] * t[2]]);
  assert.ok(same(h[0], lean(sourceHue(16))), 'the torch beside it');
  assert.ok(same(h[1], lean(sourceHue(12))), 'the nearer of two flats');
  assert.ok(same(h[2], t), 'beside an unlit chandelier: the tone alone');
  assert.ok(same(h[3], t), 'no flat near');
  assert.ok(same(h[4], lean(sourceHue(12))), 'a flat just within reach');
  for (const x of h) assert.ok(near(luma(x), 1));
});

test('a light\'s colour keeps the base\'s level in its own hue; a light with none keeps the base; the ambient likewise', () => {
  const base = new Float32Array([0.8, 0.8, 0.8]);
  assert.equal(moodColor(base, {}), base);
  assert.equal(moodColor(base, null), base);
  const c = [...moodColor(base, { moodHue: sourceHue(6) })];
  assert.ok(near(luma(c), luma(base)), 'the level');
  assert.ok(same(c, [...sourceHue(6)].map((v) => v * 0.8)), 'the hue');
  const warm = new Float32Array([1, 0.8, 0.5]);
  assert.ok(near(luma(moodColor(warm, { moodHue: sourceHue(12) })), luma(warm)), 'the lane\'s warm flame keeps its level too');
  const amb = moodAmbient([0.12, 0.12, 0.12], typeHue(DUNGEON_TYPES.VolcanicCaves));
  assert.ok(near(luma(amb), 0.12) && amb[0] > amb[2]);
});

/** A dungeon's api with two layout lights, one by a torch, and its light flats. */
function dungeon(type = DUNGEON_TYPES.VolcanicCaves) {
  const lights = [
    { x: 0, y: 2, z: 0, range: 5 },
    { x: 30, y: 2, z: 0, range: 5 },
  ];
  const api = { lights, iilLightFlats: [{ x: 0, y: 2, z: 0.3, record: 16 }] };
  const part = moodsPart({ plan: { type }, ctx: { api, location: { hasDungeon: true }, blocks: [{ name: 'N0000001.RDB', layout: {} }] } });
  return { part, api, lights };
}

test('the moods part hangs each layout light its hue while the row is on, tones the ambient, and takes it all back', () => {
  setPref(MOOD_PREF, true);
  const d = dungeon();
  assert.equal(d.part.name, 'moods');
  assert.equal(d.lights[0].moodHue, undefined, 'nothing before the first frame');
  assert.deepEqual(d.part.ambient([0.12, 0.12, 0.12]), [0.12, 0.12, 0.12]);
  d.part.frame();
  assert.ok(d.lights[0].moodHue && d.lights[1].moodHue);
  assert.ok(!same(d.lights[0].moodHue, d.lights[1].moodHue), 'the torch\'s light is its own');
  const toned = d.part.ambient([0.12, 0.12, 0.12]);
  assert.ok(toned[0] > toned[2] && near(luma(toned), 0.12));
  // a light hung after the build (a player's campfire) keeps the host's colour
  const later = { x: 5, y: 0, z: 5, range: 4 };
  d.api.lights.push(later);
  d.part.frame();
  assert.equal(later.moodHue, undefined);
  setPref(MOOD_PREF, false);
  d.part.frame();
  assert.equal(d.lights[0].moodHue, null, 'switched off: the classic white');
  assert.deepEqual(d.part.ambient([0.12, 0.12, 0.12]), [0.12, 0.12, 0.12]);
  setPref(MOOD_PREF, true);
  d.part.frame();
  assert.ok(!later.moodHue, 'a light the layout did not hang stays the host\'s when the row comes back');
  d.part.destroy();
  assert.equal(d.lights[0].moodHue, null, 'torn down');
});

test('no mood for a palace, a made level or the arena; the Features row, and the hosts read the hue and the ambient', () => {
  assert.equal(moodStands({ hasDungeon: true }, [{ name: 'S0000999.RDB', layout: { castleBlock: true } }]), false);
  assert.equal(moodStands({ hasDungeon: true }, [{ name: 'N0000001.RDB', layout: {} }]), true);
  assert.equal(moodsPart({ plan: {}, ctx: { api: {}, blocks: [] } }), null, 'no lights, no part');
  const f = FEATURES.find((x) => x.id === 'dungeon-moods');
  assert.deepEqual({ ...f.control }, { store: 'prefs', key: MOOD_PREF, initial: true, online: 'player' });
  assert.match(rd('src/scenes/dungeon/dungeonParts.js'), /\bmoodsPart\b/);
  assert.match(rd('src/scenes/worldModes.js'), /dungeonCtx\.flicker\.ranges, \(light\) => moodColor\(_dgColor, light\), DUNGEON_LIGHT_BLOCK_RANGE\);/);
  assert.match(rd('src/scenes/dungeonContext.js'), /get ambient\(\) \{ return dungeonEngine\.ambient\(ambientAt\(lastPlayerFeet\)\); \},/);
  assert.match(rd('src/scenes/dungeonContext.js'), /iilLightFlats\.push\(\{ x: p\[0\], y: cy, z: p\[2\], record \}\);/, 'a placed campfire\'s flat says what it is');
  assert.match(rd('src/scenes/dungeonBlocksHost.js'), /iilLightFlats\.push\(\{ x: f\.x \+ b\.originX, y: f\.y, z: f\.z \+ b\.originZ, record: f\.record \}\);/);
});
