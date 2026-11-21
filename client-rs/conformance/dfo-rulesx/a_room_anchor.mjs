// A dungeon room's layout word (src/world/smallerDungeons.js dungeonRoomSize) and a Recall anchor's landing
// (src/scenes/world.js anchorLanding) against the Rust (crates/dfo-rulesx). anchorLanding lives inside world.js's boot
// closure: its body is read from the source and run over a fake floating origin and ground, so a change to the JS
// changes the fixture. The ground's own law (restandHeight) is a stub the Rust test repeats.
import { readFileSync } from 'node:fs';
import { dungeonRoomSize } from '../../../src/world/smallerDungeons.js';
import { DEFAULT_TERRAIN_SCALE } from '../../../src/world/terrain/terrainSampler.js';
import { rulesxCases } from './cases.mjs';

const { add, write } = rulesxCases();

// ── dungeonRoomSize ──
for (const dungeon of [undefined, null, {}, { medium: true }, { smaller: true }, { medium: true, smaller: true }, { medium: 1 }, { smaller: 'yes' }])
  for (const curated of [undefined, null, 0, 1, 2, 7, -3, 2.5, '2', NaN, Infinity, 1e21, 123456789]) {
    const loc = dungeon === undefined && curated === undefined ? undefined : { dungeon, curated };
    add('dungeonRoomSize', [loc?.dungeon?.medium === true, loc?.dungeon?.smaller === true, Number.isInteger(curated) ? curated : null], dungeonRoomSize(loc));
  }

// ── anchorLanding ──
{
  const src = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
  const m = src.match(/const anchorLanding = \(a\) => \{[\s\S]*?\n  \};/);
  if (!m) throw new Error('world.js: anchorLanding not found');
  const ground = readFileSync(new URL('../../../src/scenes/groundFrameHost.js', import.meta.url), 'utf8');
  const sc = ground.match(/const scaleOf = \(stamp\) => [^\n]*;/);
  if (!sc) throw new Error('groundFrameHost.js: scaleOf not found');
  const state = { compensation: [0, -37.25, 0], localFromWorld: (x, z) => [x * 0.5 - 1000, z * 0.25 + 300] };
  // the ground's stub: the height, where it stands, the scale and the frame each moving it
  const restandHeight = (y, x, z, was, frame = null) => y + x * 0.001 - z * 0.002 + was * 10 + (frame ?? -1) * 3;
  const make = new Function('state', 'restandHeight', 'DEFAULT_TERRAIN_SCALE', `${sc[0]} ${m[0]} return anchorLanding;`);
  const anchorLanding = make(state, restandHeight, DEFAULT_TERRAIN_SCALE);
  const anchors = [
    { insideDungeon: true, local: [1, 2, 3], nativeX: 5, nativeZ: 6, y: 9 },
    { insideDungeon: true, local: null, nativeX: 5000, nativeZ: 6000, y: 9 },
    { insideDungeon: false, local: [1, 2, 3], nativeX: 5000, nativeZ: 6000, y: 9, terrainScale: 2, groundFrame: 3 },
    { nativeX: 123456.5, nativeZ: -98765.25 },
    { nativeX: 1, nativeZ: 2, y: null, terrainScale: 0 },
    { nativeX: 1, nativeZ: 2, y: 0, terrainScale: -4, groundFrame: 0 },
    { nativeX: 1e7, nativeZ: -3e6, y: 12.375, terrainScale: 1.5, groundFrame: 2 },
    { nativeX: 7, nativeZ: 8, y: NaN, terrainScale: NaN },
    { insideDungeon: 1, local: [0.1, -0.2, 0.3], nativeX: 0, nativeZ: 0 },
  ];
  for (const a of anchors)
    add('anchorLanding', [a.insideDungeon ? true : false, a.local ?? null, a.nativeX, a.nativeZ, a.y ?? null, a.terrainScale ?? NaN, a.groundFrame ?? null], anchorLanding(a));
}

console.log(`dfo-rulesx a_room_anchor: ${write('a_room_anchor.json')} cases`);
