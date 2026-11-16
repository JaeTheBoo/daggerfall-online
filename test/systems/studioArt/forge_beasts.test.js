// The beast forge's creatures: each forged archive (a spec in tools/sprite-forge/beasts/specs, which names its
// creature: TEXTURE.255 the rat, 266 the slaughterfish and the rest) rendered from the forge's own 3D beast, worn
// through the studio and snapped to the player's palette as the class sprites are (forge_sprites.test.js holds
// the door).
//
//   - the spec: a creature's table - its animations five views a block, each record's frames, canvas, header scale
//     and place - and the beast module it names; a spec is seeded before its creature is fitted, and its frames'
//     folder marks it worn; a spec drawn `as` another archive (the same pictures in Daggerfall) is that one's table
//   - the facing: a record the game draws mirrored (the rat's idle, RatIdleAnims) is marked so, and no other
//   - the folder: one picture for each frame the spec names, at its record's canvas, its edges hard, the beast on it
//   - the fit: one adjustment a frame, of the kinds a beast's pose takes, within bounds
//   - the shape and colour: finite positive proportions, a camera that looks down, tints and rising grade curves
//   - the seed: a spec is the archive's layout and the game's tables, no picture
//   - (ARENA2) each spec's canvases, frame counts and header scales are its archive's own
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readPng } from '../../../tools/pngIO.mjs';
import { FORGE_FOLDER } from '../../../src/systems/studioArt/studioArt.js';
import { TextureFile, texName } from '../../../src/formats/textureFile.js';
import { VANILLA_ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { stateAnims } from '../../../src/characters/mobile/mobileUnit.js';
import { BLOCKS, flipsInverted, mirrored, seed } from '../../../tools/sprite-forge/beasts/seed.mjs';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const BEASTS = join(root, 'tools/sprite-forge/beasts');
const SPECS = join(BEASTS, 'specs');
const own = readdirSync(SPECS).filter((f) => /^\d+\.json$/.test(f)).sort()
  .map((f) => JSON.parse(readFileSync(join(SPECS, f), 'utf8')));
const byArchive = new Map(own.map((spec) => [spec.archive, spec]));
/** Every spec as the forge reads it: one drawn `as` another archive takes that one's table, its own archive kept. */
const specs = own.map((spec) => (spec.as ? { ...byArchive.get(spec.as), archive: spec.archive, as: spec.as } : spec));
const table = (spec, kind) =>
  JSON.parse(readFileSync(join(SPECS, `${spec.as ?? spec.archive}-${kind}.json`), 'utf8'));
const folderOf = (spec) => join(root, 'public/art/studio', FORGE_FOLDER, String(spec.archive));
/** The specs whose creatures are fitted and worn: a frames folder in the studio. The rest are seeded, not yet fitted. */
const worn = specs.filter((spec) => existsSync(folderOf(spec)));
/** Whether a spec's beast flies or swims (its module's FLIES): it hovers, so no frame need stand on the last row. */
const hovers = (spec) => /^FLIES = True/m.test(readFileSync(join(BEASTS, `${spec.beast}.py`), 'utf8'));
const ARENA2 = process.env.ARENA2_PATH;
/** The enemy whose archive a spec forges. */
const enemyOf = (spec) => Number(Object.keys(VANILLA_ENEMY_BASICS)
  .find((id) => VANILLA_ENEMY_BASICS[id].maleTexture === spec.archive) ?? -1);
const keyOf = (rec, f) => `${rec.anim}:${rec.view}${rec.mirror ? 'm' : ''}:${f}`;

test('B1: each spec is a creature\'s table - its animations five views a block - and names a beast the forge builds', () => {
  const forged = [255, 256, 257, 258, 259, 260, 261, 263, 264, 266, 268, 269, 275, 277, 289, 295, 296, 297];
  assert.deepEqual(worn.map((s) => s.archive), forged, 'the forged creatures are worn');
  for (const spec of specs) {
    assert.ok(existsSync(join(BEASTS, `${spec.beast}.py`)), `${spec.archive}: no beast ${spec.beast}`);
    assert.ok(enemyOf(spec) >= 0, `${spec.archive}: no enemy wears it`);
    assert.ok(spec.elevation > 0 && spec.elevation < 45, `${spec.archive} elevation ${spec.elevation}`);
    spec.records.forEach((rec, r) => {
      const at = `${spec.archive} record ${r}`;
      assert.equal(rec.anim, BLOCKS[Math.floor(r / 5)], at);
      assert.equal(rec.view, r % 5, at);
      assert.ok(Number.isInteger(rec.frames) && rec.frames > 0, `${at} frames`);
      assert.ok(rec.canvas.every((n) => Number.isInteger(n) && n > 0), `${at} canvas`);
      assert.ok(rec.place.every(Number.isInteger), `${at} place`);
      // a header scale shrinks a record toward nothing at -256 and doubles it at 256 (the tiger's far views)
      assert.ok(Number.isInteger(rec.scale) && rec.scale > -256, `${at} scale ${rec.scale}`);
    });
  }
  for (const spec of own.filter((s) => s.as)) {   // a twin names only itself and the archive it is drawn as
    assert.deepEqual(Object.keys(spec).sort(), ['archive', 'as', 'name'], `${spec.archive}`);
    assert.ok(byArchive.get(spec.as) && !byArchive.get(spec.as).as, `${spec.archive}: drawn as ${spec.as}`);
  }
});

test('B2: a record is marked mirrored exactly where the game draws it facing the other way (the rat\'s idle, the scorpion\'s every view)', () => {
  for (const spec of specs) {
    const id = enemyOf(spec);
    const row = VANILLA_ENEMY_BASICS[id];
    const tables = ['move', 'attack', 'hurt', 'idle', 'ranged'].map((s) => stateAnims(s, id, !!row.hasIdle)).filter(Boolean);
    spec.records.forEach((rec, r) => {
      assert.equal(!!rec.mirror, rec.view > 0 && mirrored(tables, r, flipsInverted(id)), `${spec.archive} record ${r}`);
    });
  }
  const rat = specs.find((s) => s.archive === 255);
  assert.deepEqual(rat.records.flatMap((rec, r) => (rec.mirror ? [r] : [])), [16, 17, 18], 'RatIdleAnims');
  const scorpion = ['move', 'attack', 'hurt'].map((st) => stateAnims(st, 20, false));
  assert.deepEqual([1, 2, 3, 6, 11].map((r) => mirrored(scorpion, r, flipsInverted(20))), [true, true, true, true, true],
    'the scorpion\'s flips turned over');
});

test('B3: each folder holds one picture a frame, at its record\'s canvas, its edges hard, the beast drawn on it', () => {
  for (const spec of worn) {
    const a = spec.archive;
    const folder = folderOf(spec);
    const want = spec.records.flatMap((rec, r) => Array.from({ length: rec.frames }, (_, f) => `${a}_${r}-${f}.png`));
    assert.deepEqual(readdirSync(folder).sort(), want.sort(), `${a}`);
    spec.records.forEach((rec, r) => {
      let grounded = false;
      for (let f = 0; f < rec.frames; f++) {
        const p = readPng(readFileSync(join(folder, `${a}_${r}-${f}.png`)));
        assert.deepEqual([p.width, p.height], rec.canvas, `${a}_${r}-${f}`);
        let opaque = 0;
        for (let i = 3; i < p.data.length; i += 4) {
          assert.ok(p.data[i] === 0 || p.data[i] === 255, `${a}_${r}-${f}: alpha ${p.data[i]}`);
          if (p.data[i]) opaque++;
        }
        // a small creature's canvas is small: the beast covers a share of it, not a count of texels; a bat's thin
        // wings raised in a V cover a twentieth of theirs
        assert.ok(opaque > 0.03 * p.width * p.height, `${a}_${r}-${f} draws the beast (${opaque} texels)`);
        const last = (p.height - 1) * p.width * 4;
        for (let x = 0; x < p.width; x++) if (p.data[last + x * 4 + 3]) grounded = true;
      }
      assert.ok(grounded || hovers(spec), `${a} record ${r}: a frame stands on the canvas's last row`);
    });
  }
});

test('B4: each fit holds one adjustment a frame - joint turns, the body\'s turn, its lift - none past its bounds', () => {
  for (const spec of worn) {
    const fit = table(spec, 'fit');
    const want = spec.records.flatMap((rec) => Array.from({ length: rec.frames }, (_, f) => keyOf(rec, f)));
    assert.deepEqual(Object.keys(fit).sort(), [...new Set(want)].sort(), `${spec.archive}`);
    for (const [key, adj] of Object.entries(fit)) {
      const at = `${spec.archive} ${key}`;
      for (const kind of Object.keys(adj)) assert.ok(['rot', 'turn', 'lift'].includes(kind), `${at}: ${kind}`);
      if ('turn' in adj) assert.ok(Math.abs(adj.turn) <= 75, `${at}: turn ${adj.turn}`);
      if ('lift' in adj) assert.ok(Math.abs(adj.lift) <= 0.3, `${at}: lift ${adj.lift} m`);
      for (const [joint, r] of Object.entries(adj.rot ?? {})) {
        assert.equal(r.length, 3, `${at} ${joint}`);
        for (const v of r) assert.ok(Math.abs(v) <= 90, `${at} ${joint}: ${v} degrees`);
      }
    }
  }
});

test('B5: the shape and colour tables - proportions finite and positive, tints positive, grade curves rising in 0-255', () => {
  for (const spec of worn) {
    const shape = table(spec, 'shape');
    for (const [k, v] of Object.entries(shape)) {
      if (k === 'elevation') {   // a camera a little below the creature's middle looks up at it (the tiger's)
        assert.ok(v > -10 && v < 45, `${spec.archive} elevation ${v}`);
        continue;
      }
      for (const x of [v].flat()) assert.ok(Number.isFinite(x) && x > 0.3 && x < 3, `${spec.archive} ${k}: ${x}`);
    }
    for (const [name, f] of Object.entries(table(spec, 'colour'))) {
      assert.equal(f.length, 3, `${spec.archive} ${name}`);
      for (const v of f) assert.ok(Number.isFinite(v) && v > 0, `${spec.archive} ${name}: ${v}`);
    }
    const grade = table(spec, 'grade');
    assert.ok(Object.keys(grade).length > 0, `${spec.archive}`);
    for (const [name, g] of Object.entries(grade)) {
      const at = `${spec.archive} ${name}`;
      if (g.ramp) {   // a hide's brightness onto Daggerfall's colour at that brightness (beastcolour.py ramp)
        const [levels, colours] = g.ramp;
        assert.equal(levels.length, colours.length, at);
        levels.forEach((v, i) => {
          assert.ok(v >= 0 && v <= 255, `${at}: ${v}`);
          if (i) assert.ok(v >= levels[i - 1], `${at}: falls at ${i}`);
        });
        for (const c of colours) assert.ok(c.length === 3 && c.every((v) => v >= 0 && v <= 255), `${at}: ${c}`);
        continue;
      }
      for (const [src, dst] of g.rgb ?? [g.lum]) {
        assert.equal(src.length, dst.length, at);
        for (const side of [src, dst]) {
          side.forEach((v, i) => {
            assert.ok(v >= 0 && v <= 255, `${at}: ${v}`);
            if (i) assert.ok(v >= side[i - 1], `${at}: falls at ${i}`);
          });
        }
      }
    }
  }
});

test('B8: a fitted light table - a key, a fill and a top light, each a direction and a strength, fixed to the creature or, where its beast says so, to the eye', () => {
  for (const spec of worn) {
    const path = join(SPECS, `${spec.as ?? spec.archive}-light.json`);
    if (!existsSync(path)) continue;
    const light = JSON.parse(readFileSync(path, 'utf8'));
    // a beast lit from the camera (were.py LIGHT_MODEL) keeps each view's front as lit as it faces the eye
    const fromEye = /^from were import [^\n]*\bLIGHT_MODEL\b/m.test(readFileSync(join(BEASTS, `${spec.beast}.py`), 'utf8'));
    assert.equal(light.model, !fromEye, `${spec.archive}: fixed to ${fromEye ? 'the eye' : 'the creature'}`);
    for (const k of ['key', 'fill', 'top']) {
      assert.equal(light[k].length, 4, `${spec.archive} ${k}`);
      assert.ok(light[k].every(Number.isFinite), `${spec.archive} ${k}`);
      assert.ok(Math.hypot(...light[k].slice(0, 3)) > 0.1, `${spec.archive} ${k}: a direction`);
      assert.ok(light[k][3] >= 0 && light[k][3] < 20, `${spec.archive} ${k}: strength ${light[k][3]}`);
    }
    assert.ok(light.world >= 0.3 && light.world <= 1.2, `${spec.archive} world ${light.world}`);
  }
});

test('B6: the seed writes the archive\'s layout and the game\'s tables - and nothing of its pictures', () => {
  const sizes = [[65, 67], [54, 31]];
  const tf = { recordCount: 20, getSize: (r) => ({ width: sizes[r % 2][0], height: sizes[r % 2][1] }),
    getFrameCount: (r) => (r < 5 ? 8 : 1), getScale: (r) => ({ width: 0, height: r % 5 ? 0 : -128 }) };
  const spec = seed(0, 'rat', tf);
  assert.equal(spec.archive, 255);
  assert.deepEqual(Object.keys(spec.records[0]).sort(), ['anim', 'canvas', 'frames', 'place', 'scale', 'view']);
  assert.deepEqual(spec.records.flatMap((rec, r) => (rec.mirror ? [r] : [])), [16, 17, 18]);
  assert.deepEqual(spec.records[15], { anim: 'idle', view: 0, frames: 1, canvas: [54, 31], scale: -128, place: [27, 30] });
});

test('B7 (ARENA2): each spec\'s canvases, frame counts and header scales are its archive\'s own, a twin\'s pictures its twin\'s', { skip: !ARENA2 && 'ARENA2_PATH is not set' }, () => {
  for (const spec of specs) {
    const tf = new TextureFile();
    tf.load(new Uint8Array(readFileSync(join(ARENA2, texName(spec.archive)))), texName(spec.archive));
    assert.equal(tf.recordCount, spec.records.length, `${spec.archive}`);
    spec.records.forEach((rec, r) => {
      const at = `${spec.archive} record ${r}`;
      assert.equal(tf.getFrameCount(r), rec.frames, at);
      const { width, height } = tf.getSize(r);
      assert.deepEqual([width, height], rec.canvas, at);
      assert.equal(tf.getScale(r).height, rec.scale, at);
    });
    if (!spec.as) continue;
    const twin = new TextureFile();
    twin.load(new Uint8Array(readFileSync(join(ARENA2, texName(spec.as)))), texName(spec.as));
    spec.records.forEach((rec, r) => {
      for (let f = 0; f < rec.frames; f++) {
        const at = `${spec.archive}_${r}-${f} is ${spec.as}'s`;
        assert.deepEqual(tf.getDFBitmap(r, f).data, twin.getDFBitmap(r, f).data, at);
      }
    });
  }
});
