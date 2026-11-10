// The races of men and mer on the forge's bodies (src/systems/studioArt/forgeRaces.js, forgeRaceSkins.json written by
// tools/sprite-forge/raceskins.mjs). The bare body is rendered once and each race's skin laid on it as a frame is
// composed.
//
//   - the table: six races on both bodies, each a ramp darkest first; each body's skin ramp a view, its mannequin's
//   - the names: every race id the forge's name, the beast races too; nothing else
//   - the ramp: a texel on the body's ramp keeps the body's light in the race's tone at that share; under it, as
//     much darker
//   - the tone: a face under a helm takes the race's skin over the races' mean
//   - the stack: a look's race lays its skin on the body and a painted face, never on gear; no race, no change
//   - the beasts: a Khajiit or an Argonian stacks its own body where its body draws it, in every animation, in a cell
//     of its own round the animation's, placed by its own root; a look's canvas holds every layer it stacks; under a
//     helm or a raised hood its body drawn helmed and its own face in the shade, never a man's; shod, on the bare
//     body's own legs and feet, in what is worn on its feet or down to its ankles
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import SKINS from '../../../src/systems/studioArt/forgeRaceSkins.json' with { type: 'json' };
import { FORGE_RACES, forgeRaceOf, raceSkinLut, raceTone, raceSkinOf } from '../../../src/systems/studioArt/forgeRaces.js';
import { composeFrame, layerPath, layersOf, layerCellOf, lookCell, groundLayerOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { dressedWhole } from '../../../src/systems/studioArt/forgeDressed.js';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { RACES } from '../../../src/systems/races.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const MEN_AND_MER = ['breton', 'redguard', 'nord', 'darkelf', 'highelf', 'woodelf'];
const sum = (c) => c[0] + c[1] + c[2];

test('FR1: six races on both bodies, each ramp darkest first; each body\'s skin a ramp a view, its mannequin\'s grade', () => {
  assert.deepEqual(SKINS.races, MEN_AND_MER);
  for (const body of ['male', 'female']) {
    const own = SKINS.bodies[body];
    assert.deepEqual(Object.keys(own.races), MEN_AND_MER, body);
    for (const race of MEN_AND_MER) {
      const ramp = own.races[race];
      assert.equal(ramp.length, 64, `${body} ${race}`);
      assert.ok(ramp.every((c, k) => !k || sum(c) >= sum(ramp[k - 1]) - 6), `${body} ${race}: darkest first`);
      assert.ok(ramp.flat().every((v) => v >= 0 && v <= 255));
    }
    const grade = JSON.parse(readFileSync(join(root, `tools/sprite-forge/specs/mannequin-${body}.json`), 'utf8')).grade;
    assert.equal(own.skin.length, 5);
    own.skin.forEach((ramp, v) => assert.deepEqual(ramp, grade[`skin@${v}`].ramp[1], `${body} view ${v}: the forge's own skin`));
  }
});

test('FR2: every race id has the forge\'s name, the beast races too; nothing else does', () => {
  assert.deepEqual(Object.keys(FORGE_RACES).map(Number).sort((a, b) => a - b), Object.values(RACES).sort((a, b) => a - b));
  assert.equal(forgeRaceOf(RACES.DarkElf), 'darkelf');
  assert.equal(forgeRaceOf(RACES.Argonian), 'argonian');
  assert.equal(forgeRaceOf(0), null);
  assert.equal(forgeRaceOf(undefined), null);
});

test('FR3: a texel on the body\'s ramp keeps the body\'s light there in the race\'s tone; under the ramp it is as much darker', () => {
  for (const body of ['male', 'female']) {
    const races = Object.values(SKINS.bodies[body].races);
    for (let view = 0; view < 5; view++) {
      const skin = SKINS.bodies[body].skin[view];
      for (const race of MEN_AND_MER) {
        const lut = raceSkinLut(body, race, view);
        assert.equal(lut.length, 768);
        const ramp = SKINS.bodies[body].races[race];
        // the body's middle share: its own colour there, times the race's colour over the races' mean there
        const mid = Math.round(sum(skin[17]) / 3);
        const at = Math.round(((17 + 0.5) / skin.length) * 64 - 0.5);
        // the race's tone smoothed over twelve shares either side, as forgeRaces.js reads it
        const tone = (i, c) => {
          const span = [];
          for (let j = Math.max(0, i - 12); j <= Math.min(63, i + 12); j++) span.push(ramp[j][c] / (races.reduce((t, r) => t + r[j][c], 0) / races.length));
          return span.reduce((t, v) => t + v, 0) / span.length;
        };
        const near = [-2, -1, 0, 1, 2].map((d) => [0, 1, 2].map((c) => skin[17][c] * tone(Math.max(0, Math.min(63, at + d)), c)));
        const got = [...lut.subarray(mid * 3, mid * 3 + 3)];
        const within = (c) => got[c] >= Math.min(...near.map((n) => n[c])) - 4 && got[c] <= Math.max(...near.map((n) => n[c])) + 4;
        assert.ok([0, 1, 2].every(within), `${body} ${race} v${view}: ${got} among ${near.map((n) => n.map(Math.round)).join(' ')}`);
        // Daggerfall's shade kept: the body's darkest share stays about as dark in any race
        const low = Math.round(sum(skin[1]) / 3);
        assert.ok(sum(lut.subarray(low * 3, low * 3 + 3)) / 3 < low * 1.6, `${body} ${race} v${view}: the shade kept`);
        assert.deepEqual([...lut.subarray(0, 3)], [0, 0, 0], 'black stays black');
        for (let b = 1; b < 256; b++) assert.ok(sum(lut.subarray(b * 3, b * 3 + 3)) >= sum(lut.subarray(b * 3 - 3, b * 3)) - 6, `${race}: brighter as the texel is`);
      }
    }
  }
  const grey = raceSkinLut('male', 'darkelf', 0);
  const at = 140 * 3;
  assert.ok(Math.abs(grey[at] - grey[at + 2]) < 16, 'the Dark Elf grey');
  const dark = raceSkinLut('male', 'redguard', 0), pale = raceSkinLut('male', 'nord', 0);
  assert.ok(sum(dark.subarray(at, at + 3)) < sum(pale.subarray(at, at + 3)), 'the Redguard darker than the Nord');
  assert.equal(raceSkinLut('male', 'khajiit', 0), null, 'a beast race keeps a body of its own');
  assert.equal(raceSkinLut('male', null, 0), null);
});

test('FR4: a painted face takes the race\'s tone, its skin over the races\' mean; the body itself takes the ramp; gear neither', () => {
  const tone = raceTone('male', 'darkelf');
  assert.equal(tone.length, 3);
  assert.ok(tone[2] > tone[0], 'the Dark Elf\'s face cooler than the brown it is painted in');
  const face = [132, 98, 64];
  raceSkinOf('face_iron', 'male', 'darkelf', 0)(face);
  assert.ok(Math.abs(face[0] - face[2]) < 30, `a grey face under the helm: ${face}`);
  assert.ok(raceSkinOf('body', 'male', 'redguard', 2));
  assert.ok(raceSkinOf('face_hooded', 'female', 'nord', 1));
  assert.equal(raceSkinOf('helm_iron', 'male', 'darkelf', 0), null);
  assert.equal(raceSkinOf('body', 'male', null, 0), null);
});

test('FR5: a look\'s race lays its skin on the body as the frame is composed, never on its gear; no race, no change', async () => {
  const skin = SKINS.bodies.male.skin[0][20].map(Math.round);
  const looks = {
    bodies: { male: { anims: { idle: { frames: 1, cell: [2, 1], root: [1, 0] } }, layers: { body: ['idle'], helm_iron: ['idle'] } } },
  };
  const strips = {
    [layerPath('male', 'body', 'idle')]: { width: 2, height: 5, data: new Uint8Array(40).map((_, i) => (i % 4 === 3 ? 255 : skin[i % 4])) },
    [layerPath('male', 'body', 'idle', true)]: { width: 2, height: 5, data: new Uint8Array(40).map((_, i) => (i % 4 === 3 ? 255 : i % 4 === 0 ? 117 : 0)) },
    [layerPath('male', 'helm_iron', 'idle')]: { width: 2, height: 5, data: new Uint8Array(40).map((_, i) => (i % 8 < 4 ? [skin[0], skin[1], skin[2], 255][i % 4] : 0)) },
    [layerPath('male', 'helm_iron', 'idle', true)]: { width: 2, height: 5, data: new Uint8Array(40).map((_, i) => (i % 8 === 3 ? 255 : 0)) },
  };
  const strip = async (p) => strips[p] ?? null;
  const look = (race) => ({ body: 'male', gear: ['helm_iron'], weapon: 'none', race });
  const bare = await composeFrame(look(null), 'idle', 0, 0, [2, 1], [1, 0], strip, looks);
  const dark = await composeFrame(look('darkelf'), 'idle', 0, 0, [2, 1], [1, 0], strip, looks);
  assert.deepEqual([...bare.data.subarray(4, 7)], skin, 'no race: the body as rendered');
  const lut = raceSkinLut('male', 'darkelf', 0), b = Math.round(sum(skin) / 3) * 3;
  assert.deepEqual([...dark.data.subarray(4, 7)], [...lut.subarray(b, b + 3)], 'the body in the race\'s skin');
  assert.deepEqual([...dark.data.subarray(0, 3)], [...bare.data.subarray(0, 3)], 'the helm in front keeps its own colours');
});

test('FR6: a beast race stacks its own body where its body draws it, the races of men and mer the bare body', () => {
  const looks = { bodies: { male: { layers: { body: ['idle', 'walk'], body_khajiit: ['idle'], helm_iron: ['idle', 'walk'] } } } };
  const look = (race) => ({ body: 'male', gear: ['helm_iron'], weapon: 'none', race });
  assert.deepEqual(layersOf(look('khajiit'), 'idle', looks), ['body_khajiit', 'helm_iron']);
  assert.deepEqual(layersOf(look('khajiit'), 'walk', looks), ['body', 'helm_iron'], 'not drawn there: the bare body');
  assert.deepEqual(layersOf(look('argonian'), 'idle', looks), ['body', 'helm_iron']);
  assert.deepEqual(layersOf(look('nord'), 'idle', looks), ['body', 'helm_iron']);
  assert.deepEqual(layersOf(look(null), 'idle', looks), ['body', 'helm_iron']);
});

test('FR6b: under a helm or a raised hood a beast wears its body helmed and its own face in the shade, never a man\'s; a man keeps his', () => {
  const layers = Object.fromEntries(['body', 'body_khajiit', 'body_khajiit_helmed', 'face_khajiit', 'face_hooded_khajiit',
    'face_iron', 'face_hooded', 'helm_iron', 'casual_cloak_hooded_drape', 'axe'].map((n) => [n, ['idle']]));
  const looks = { bodies: { male: { layers } } };
  const look = (race, gear) => ({ body: 'male', gear, weapon: 'axe', race, records: [{ anim: 'idle' }], own: [] });
  const helmed = look('khajiit', ['face_iron', 'helm_iron']), hooded = look('khajiit', ['face_hooded', 'casual_cloak_hooded_drape']);
  assert.deepEqual(layersOf(helmed, 'idle', looks), ['body_khajiit_helmed', 'face_khajiit', 'helm_iron', 'axe']);
  assert.deepEqual(layersOf(hooded, 'idle', looks), ['body_khajiit_helmed', 'face_hooded_khajiit', 'casual_cloak_hooded_drape', 'axe']);
  assert.deepEqual(layersOf(look('khajiit', ['helm_iron']), 'idle', looks), ['body_khajiit', 'helm_iron', 'axe'], 'bare-headed: its ears');
  assert.deepEqual(layersOf(look('nord', ['face_iron', 'helm_iron']), 'idle', looks), ['body', 'face_iron', 'helm_iron', 'axe']);
  assert.equal(groundLayerOf(helmed, 'idle', looks), 'body_khajiit_helmed', 'its feet read off the body it wears');
  const argonian = look('argonian', ['face_iron', 'helm_iron']);
  assert.deepEqual(layersOf(argonian, 'idle', looks), ['body', 'face_iron', 'helm_iron', 'axe'], 'no body of its own drawn: a man\'s');
  layers.body_argonian = ['idle'];
  assert.deepEqual(layersOf(argonian, 'idle', looks), ['body_argonian', 'helm_iron', 'axe'], 'no face of its own drawn: none, never a man\'s');
  const listed = new Set(Object.keys(layers).flatMap((n) => [layerPath('male', n, 'idle'), layerPath('male', n, 'idle', true)]));
  assert.ok(dressedWhole(helmed, listed, looks) && dressedWhole(argonian, listed, looks), 'whole: every layer it stacks listed');
  listed.delete(layerPath('male', 'face_khajiit', 'idle'));
  assert.ok(!dressedWhole(helmed, listed, looks), 'its own face drawn but not listed: the look waits');
});

test('FR6c: in what is worn on its feet or down to its ankles a beast stands on the bare body\'s legs and feet, helmed too; drawn where its body draws it', () => {
  const layers = Object.fromEntries(['body', 'body_khajiit', 'body_khajiit_helmed', 'body_khajiit_shod', 'body_khajiit_helmed_shod',
    'face_khajiit', 'face_iron', 'helm_iron', 'shoes', 'greaves_iron', 'breeches', 'axe'].map((n) => [n, ['idle']]));
  const looks = { bodies: { male: { layers } }, shod: ['shoes', 'greaves_iron'] };
  const look = (race, gear) => ({ body: 'male', gear, weapon: 'axe', race, records: [{ anim: 'idle' }], own: [] });
  assert.deepEqual(layersOf(look('khajiit', ['shoes']), 'idle', looks), ['body_khajiit_shod', 'shoes', 'axe']);
  assert.deepEqual(layersOf(look('khajiit', ['greaves_iron']), 'idle', looks)[0], 'body_khajiit_shod', 'greaves to the ankle');
  assert.deepEqual(layersOf(look('khajiit', ['breeches']), 'idle', looks)[0], 'body_khajiit', 'breeches to the calf: its own feet');
  assert.deepEqual(layersOf(look('khajiit', ['face_iron', 'helm_iron', 'shoes']), 'idle', looks),
    ['body_khajiit_helmed_shod', 'face_khajiit', 'helm_iron', 'shoes', 'axe']);
  assert.deepEqual(layersOf(look('nord', ['shoes']), 'idle', looks)[0], 'body', 'a man keeps the bare body');
  delete layers.body_khajiit_helmed_shod;
  assert.equal(layersOf(look('khajiit', ['face_iron', 'helm_iron', 'shoes']), 'idle', looks)[0], 'body_khajiit_helmed', 'not drawn: helmed alone');
  delete layers.body_khajiit_shod;
  assert.equal(layersOf(look('khajiit', ['shoes']), 'idle', looks)[0], 'body_khajiit', 'not drawn: its own feet');
  assert.ok(LOOKS.shod.includes('shoes') && LOOKS.shod.includes('boots_iron') && LOOKS.shod.includes('khajiit_suit'));
  assert.ok(!LOOKS.shod.includes('breeches') && !LOOKS.shod.includes('cuirass_iron'), 'the index: what reaches the ankle alone');
});

test('FR7: a beast\'s body has a cell of its own round the animation\'s, placed by its own root; a look\'s canvas holds every layer it stacks', async () => {
  for (const body of ['male', 'female']) {
    const own = LOOKS.bodies[body];
    for (const race of ['khajiit', 'argonian']) {
      for (const anim of own.layers[`body_${race}`] ?? []) {
        const mine = layerCellOf(LOOKS, body, `body_${race}`, anim), theirs = own.anims[anim];
        assert.ok(mine.root[0] >= theirs.root[0] && mine.root[1] >= theirs.root[1], `${body} ${race} ${anim}: room over and left`);
        assert.ok(mine.cell[0] - mine.root[0] >= theirs.cell[0] - theirs.root[0], `${body} ${race} ${anim}: room right`);
        assert.ok(mine.cell[1] - mine.root[1] >= theirs.cell[1] - theirs.root[1], `${body} ${race} ${anim}: room under`);
        // the canvas is the beast's, grown round the axe where the axe reaches past it (as it lies by a body fallen)
        const box = lookCell({ body, gear: [], weapon: 'axe', race }, anim), axe = layerCellOf(LOOKS, body, 'axe', anim);
        const root = [0, 1].map((i) => Math.max(mine.root[i], axe.root[i]));
        const cell = [0, 1].map((i) => root[i] + Math.max(mine.cell[i] - mine.root[i], axe.cell[i] - axe.root[i]));
        assert.deepEqual(box, { cell, root }, `${body} ${race} ${anim}: the canvas holds the beast and its axe`);
      }
    }
  }
  // a layer of the test's own one texel left of the animation's cell: drawn by its own root
  const looks = {
    bodies: { male: { anims: { idle: { frames: 1, cell: [2, 1], root: [1, 0] } }, layers: { body: ['idle'], body_khajiit: ['idle'] },
      cells: { body_khajiit: { idle: { frames: 1, cell: [3, 1], root: [2, 0] } } } } },
  };
  const pix = (w, fill) => ({ width: w, height: 5, data: new Uint8Array(w * 5 * 4).map((_, i) => fill(Math.floor(i / 4) % w, i % 4)) });
  const strips = {
    [layerPath('male', 'body_khajiit', 'idle')]: pix(3, (x, c) => (c === 3 ? 255 : x === 0 ? 200 : 50)),
    [layerPath('male', 'body_khajiit', 'idle', true)]: pix(3, (x, c) => (c === 3 ? 255 : c === 0 ? 100 : 0)),
  };
  const look = { body: 'male', gear: [], weapon: 'none', race: 'khajiit' };
  const { cell, root } = lookCell(look, 'idle', looks);
  assert.deepEqual([cell, root], [[3, 1], [2, 0]]);
  const pic = await composeFrame(look, 'idle', 0, 0, cell, root, async (p) => strips[p] ?? null, looks);
  assert.deepEqual([...pic.data.subarray(0, 4)], [200, 200, 200, 255], 'its own leftmost column on the canvas\'s left');
  assert.deepEqual([...pic.data.subarray(4, 8)], [50, 50, 50, 255]);
});
