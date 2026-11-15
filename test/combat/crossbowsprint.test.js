// The crossbow carried at a run (src/combat/crossbowSprint.js): the forge's layers of the CROSSBOW archive's record 0,
// the metal's crossbow undyed and the hands in the gauntlets worn, else the shipped strip in the bare glove; one
// crossbow carries it with the forge's art on, a pair never; and the rig carries it as it carries a gun's.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import {
  CROSSBOW_SPRINT, crossbowSprintLayer, crossbowSprintFile, loadCrossbowSprint,
} from '../../src/combat/crossbowSprint.js';
import { loadCrossbowArt } from '../../src/combat/crossbowArt.js';
import { createGunSprint, SPRINT_RAISE } from '../../src/combat/gun/gunSprint.js';
import { createPistolLane } from '../../src/combat/gun/pistolLane.js';
import { forgeHeldFile } from '../../src/systems/studioArt/studioArt.js';
import { readPng } from '../../tools/pngIO.mjs';

const S = CROSSBOW_SPRINT;
const METALS = ['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril'];
const io = { fetch: async (file) => readFileSync(`public/${file}`), decode: async (bytes) => readPng(bytes) };
const layer = (r, g, b) => ({ width: S.cellW, height: S.cellH,
  data: new Uint8ClampedArray(S.cellW * S.cellH * 4).map((_, i) => [r, g, b, 255][i % 4]) });

test('CBSPRINT1 a metal\'s carry: its own layer and its own shipped strip, the finest it is made in for a metal it is never made in (mutants: the metal\'s case; the file\'s name)', () => {
  assert.deepEqual([0, 1, 2, 3, 4, 5].map(crossbowSprintLayer), METALS.map((m) => `Crossbow${m}`));
  assert.equal(crossbowSprintFile(4), 'art/crossbow/crossbow-dwarven-sprint.png');
  assert.equal(crossbowSprintLayer(9), 'CrossbowMithril');
  assert.equal(crossbowSprintFile(9), 'art/crossbow/crossbow-mithril-sprint.png');
});

test('CBSPRINT2 the studio lists the crossbow\'s layers among the held ones, its six metals and no other (mutants: the archive unlisted; any metal taken)', () => {
  assert.deepEqual(forgeHeldFile('forge/held/CROSSBOW_0-3_CrossbowElven.png'),
    { path: 'forge/held/CROSSBOW_0-3_CrossbowElven.png', archive: 'CROSSBOW', record: 0, frame: 3, layer: 'CrossbowElven',
      key: 'CROSSBOW_0-3_CrossbowElven' });
  assert.equal(forgeHeldFile('forge/held/CROSSBOW_0-5_HandsDaedric.png')?.layer, 'HandsDaedric');
  assert.equal(forgeHeldFile('forge/held/CROSSBOW_0-0_CrossbowDaedric.png'), null, 'no Daedric crossbow');
});

test('CBSPRINT3 the strip: the forge\'s record 0 in the metal and the hands worn, else the shipped file; flush at its own size; none when neither is in or the size is wrong (mutants: the gun\'s record; the hands unasked; any size cut)', async () => {
  const asked = [];
  const ask = (archive, record, frame, name) => { asked.push(`${archive}_${record}-${frame}_${name}`); return layer(frame, 0, 0); };
  const ups = [];
  const renderer = { uploadTexture: (k, key) => { ups.push(key); return key; } };
  const got = await loadCrossbowSprint(renderer, { material: 3, hand: 'Daedric', ask });
  assert.deepEqual(asked.filter((a) => a.endsWith('-0_CrossbowElven') || a.endsWith('-0_HandsDaedric')),
    ['CROSSBOW_0-0_CrossbowElven', 'CROSSBOW_0-0_HandsDaedric'], 'the metal\'s crossbow, the hands over it');
  assert.ok(asked.every((a) => a.startsWith('CROSSBOW_0-')), 'its one record');
  assert.equal(got.record.frames.length, S.frames);
  assert.deepEqual(got.anchor, { x: 0, y: 0, w: S.cellW, h: S.cellH });
  assert.deepEqual(got.pose, { widthPct: S.cellW / 320, raise: SPRINT_RAISE, offset: 0, designScale: true });
  assert.equal(ups[0], 'crossbow:art/crossbow/crossbow-elven-sprint.png:sprint:0');
  const none = () => null;
  const shipped = await loadCrossbowSprint(renderer, { material: 4, ask: none, ...io });
  assert.equal(shipped?.record.frames.length, S.frames, 'the shipped strip, cut');
  const missing = async () => { throw new Error('no file'); };
  assert.equal(await loadCrossbowSprint(renderer, { ask: none, fetch: missing }), null, 'no carry drawn');
  const wrong = await loadCrossbowSprint(renderer, { ask: none, fetch: async () => new Uint8Array([1]),
    decode: async () => ({ width: S.cellW * S.frames, height: S.cellH + 1, data: new Uint8ClampedArray(S.cellW * S.frames * (S.cellH + 1) * 4) }) });
  assert.equal(wrong, null, 'a strip of another size is refused');
});

test('CBSPRINT4 every metal ships its carry in the bare glove, six frames at the canvas\'s size, each frame holding the crossbow (mutants: a metal unshipped; a frame empty)', () => {
  for (let material = 0; material < 6; material++) {
    const file = `public/${crossbowSprintFile(material)}`;
    assert.ok(existsSync(file), file);
    const png = readPng(readFileSync(file));
    assert.deepEqual([png.width, png.height], [S.frames * S.cellW, S.cellH], file);
    for (let f = 0; f < S.frames; f++) {
      let drawn = 0;
      for (let y = 0; y < S.cellH; y++) for (let x = f * S.cellW; x < (f + 1) * S.cellW; x++) drawn += png.data[(y * png.width + x) * 4 + 3] >= 128 ? 1 : 0;
      assert.ok(drawn > 2000, `${file} frame ${f}: ${drawn} texels`);
    }
  }
});

test('CBSPRINT5 one crossbow carries the forge\'s carry with its art on; a pair\'s art has none, and the forge\'s art off gives none (mutants: the pair carried; the switch unread)', async () => {
  const renderer = { uploadTexture: (_k, key) => key };
  const ask = () => null;
  const on = await loadCrossbowArt(renderer, { material: 2, forge: true, ask, ...io });
  assert.equal(on.sprint?.record.frames.length, S.frames, 'one crossbow: the carry');
  assert.equal(on.pair?.sprint, undefined, 'a pair keeps its own frames at a run');
  const off = await loadCrossbowArt(renderer, { material: 2, forge: false, ...io });
  assert.equal(off.sprint, null, 'the forge\'s art off: no carry');
  assert.equal(off.records[1].frames.length, on.records[1].frames.length, 'the owner\'s frames either way');
  // the rig draws it as a gun's (weaponRig.js drawThunderlock): the carry up at a run, a pair's art carrying nothing
  const run = createGunSprint();
  for (let i = 0; i < 30; i++) run.step(0.05, { running: true, grounded: true, idle: true, phase: Math.PI });
  assert.equal(run.shot(on).carry?.records[0], on.sprint.record);
  assert.equal(run.shot(on).frame, 3);
  const lane = createPistolLane();
  assert.equal(run.shot(lane.artOf({ hands: () => ['R', 'L'], inPair: true }, on)).carry, null, 'a pair: never carried');
});

test('CBSPRINT6 the rig hands the crossbow\'s loader the gauntlets worn and the palette, as a gun\'s (mutant: the bare glove always)', () => {
  const rig = readFileSync('src/combat/weapon/weaponRig.js', 'utf8');
  assert.match(rig, /loadCrossbowArt\(renderer, \{ material: item\?\.material \?\? 1, magic: type === WEAPON_TYPES\.Crossbow_Magic, hand, handDye: gauntlets\?\.dye \?\? null, palette \}\)/);
});
